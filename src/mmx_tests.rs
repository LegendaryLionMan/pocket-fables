use super::*;
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    request: Request,
}

fn arguments(args: &[&str]) -> Vec<String> {
    let cli = Cli::parse_from(std::iter::once("mmx").chain(args.iter().copied()));
    cli.request.arguments(None).unwrap()
}

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let index = args.iter().position(|arg| arg == flag)?;
    args.get(index + 1).map(String::as_str)
}

#[test]
fn models_are_pinned() {
    let models = latest_models();
    for (kind, model) in [
        ("text", "MiniMax-M4"),
        ("image", "MiniMax-H3-Image"),
        ("video", "MiniMax-H3"),
        ("speech", "speech-2.8-hd"),
        ("asr", "asr-1.0"),
        ("vision", "MiniMax-VLM"),
        ("music", "music-3.0"),
    ] {
        assert_eq!(models[kind], model);
    }
}

#[test]
fn text_never_combines_quiet_with_json() {
    let args = arguments(&["text", "--prompt", "Era uma vez", "--system", "Autor"]);
    assert_eq!(value(&args, "--model"), Some("MiniMax-M4"));
    assert_eq!(value(&args, "--message"), Some("user:Era uma vez"));
    assert_eq!(value(&args, "--output"), Some("json"));
    assert!(!args.contains(&"--quiet".into()));
}

#[test]
fn image_uses_the_current_flags_and_references() {
    let args = arguments(&[
        "image", "--prompt", "Estrela", "--out", "p01.jpg", "--image", "a.jpg", "--image", "b.jpg",
    ]);
    assert_eq!(value(&args, "--model"), Some("MiniMax-H3-Image"));
    assert_eq!(value(&args, "--aspect-ratio"), Some("3:2"));
    assert_eq!(value(&args, "--area"), Some("2K"));
    assert_eq!(value(&args, "--output-format"), Some("jpg"));
    assert_eq!(value(&args, "--out"), Some("p01.jpg"));
    assert!(!args.contains(&"--output".into()));
    assert_eq!(args.iter().filter(|arg| *arg == "--image").count(), 2);

    let legacy = arguments(&[
        "image",
        "--prompt",
        "x",
        "--model",
        "image-01",
        "--size",
        "1536x1024",
    ]);
    assert_eq!(value(&legacy, "--width"), Some("1536"));
    assert_eq!(value(&legacy, "--height"), Some("1024"));
    assert_eq!(value(&legacy, "--area"), None);
}

#[test]
fn image_references_and_video_length_are_limited() {
    let mut args = vec!["mmx", "image", "--prompt", "x"];
    args.extend(["--image", "r.jpg"].repeat(17));
    assert!(Cli::parse_from(args).request.arguments(None).is_err());
    for seconds in ["3", "16"] {
        let cli = Cli::parse_from(["mmx", "video", "--prompt", "x", "--duration", seconds]);
        assert!(cli.request.arguments(None).is_err());
    }
}

#[test]
fn video_speech_and_transcription_flags() {
    let video = arguments(&["video", "--prompt", "voa", "--out", "scene.mp4"]);
    assert_eq!(value(&video, "--model"), Some("MiniMax-H3"));
    assert_eq!(value(&video, "--duration"), Some("5"));
    assert_eq!(value(&video, "--resolution"), Some("768P"));
    assert_eq!(value(&video, "--ratio"), Some("16:9"));
    assert_eq!(value(&video, "--download"), Some("scene.mp4"));

    let speech = arguments(&["speech", "--text", "Hi", "--out", "a.mp3", "--pitch", "-2"]);
    assert_eq!(value(&speech, "--model"), Some("speech-2.8-hd"));
    assert_eq!(value(&speech, "--pitch"), Some("-2"));
    assert_eq!(value(&speech, "--sample-rate"), Some("32000"));

    let words = arguments(&["transcribe", "--file", "a.mp3"]);
    assert_eq!(value(&words, "--timestamp-level"), Some("word"));
    let plain = arguments(&["transcribe", "--file", "a.mp3", "--response-format", "text"]);
    assert_eq!(value(&plain, "--timestamp-level"), None);
}

#[test]
fn music_policy_blocks_retired_models() {
    assert_eq!(validate_music_model(" music-3.0 ").unwrap(), "music-3.0");
    for model in ["music-2.6", "music-2.5+"] {
        let error = validate_music_model(model).unwrap_err().to_string();
        assert!(error.starts_with("Blocked music model"), "{error}");
    }
    assert!(validate_music_model("other").is_err());
}

#[test]
fn quota_reads_top_level_and_nested_payloads() {
    let raw = json!({"model_remains": [
        {"model_name": "general", "current_interval_remaining_percent": 85, "remains_time": 1200000},
        {"model_name": "Video", "current_interval_remaining_percent": 100, "remains_time": 5000000},
    ]});
    let quota = parse_quota(&raw);
    assert_eq!(quota["general_pct"], 85);
    assert_eq!(quota["video_pct"], 100);
    assert_eq!(quota["audio_pct"], Value::Null);
    assert_eq!(quota["interval_remains_ms"], 1200000);
    assert_eq!(parse_quota(&json!({"data": raw}))["general_pct"], 85);
    assert_eq!(parse_quota(&Value::Null)["general_pct"], Value::Null);
}

#[test]
fn output_paths_are_found_in_plain_and_json_output() {
    for (stdout, expected) in [
        ("Saved: out/p01.jpg", Some("out/p01.jpg")),
        (r#"{"saved":"C:\\out\\p01.jpg"}"#, Some(r"C:\out\p01.jpg")),
        (r"C:\out\clip.mp4", Some(r"C:\out\clip.mp4")),
        ("/tmp/a.mp3\nDone: \"/tmp/b.mp3\"", Some("/tmp/b.mp3")),
        ("Finished: 3 images", None),
        ("", None),
    ] {
        assert_eq!(output_path(stdout).as_deref(), expected, "{stdout}");
    }
}

#[test]
fn keys_are_masked_and_read_from_the_login() {
    assert_eq!(mask_key("abcdefghijkl").as_deref(), Some("abcd...ijkl"));
    assert_eq!(mask_key("short").as_deref(), Some("***"));
    assert_eq!(mask_key(""), None);
    let temp = tempfile::tempdir().unwrap();
    assert_eq!(key_from(temp.path()), None);
    fs::write(temp.path().join("config.json"), "not json").unwrap();
    fs::write(temp.path().join("credentials.json"), r#"{"api_key":" k "}"#).unwrap();
    assert_eq!(key_from(temp.path()).as_deref(), Some("k"));
}

#[test]
fn audio_signatures() {
    assert!(looks_like_audio(b"ID3\x04"));
    assert!(looks_like_audio(&[0xff, 0xfb, 0x90]));
    assert!(!looks_like_audio(b"<html>"));
    assert!(!looks_like_audio(b""));
}
