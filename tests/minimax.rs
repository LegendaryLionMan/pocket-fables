//! MiniMax contracts against a local simulator. No account, key or paid service.
use pocket_fables::{
    mmx::{Client, Image, Music, Request, Speech, Text},
    narrate::{Narration, Service},
};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

/// Command that records its arguments, one call per line, and runs a script.
fn simulator(folder: &Path, windows: &str, unix: &str) -> PathBuf {
    let calls = folder.join("calls.txt");
    let calls = calls.display();
    if cfg!(windows) {
        let path = folder.join("mmx.cmd");
        let script = format!("@echo off\r\necho %*>>\"{calls}\"\r\n{windows}\r\n");
        fs::write(&path, script).unwrap();
        path
    } else {
        let path = folder.join("mmx");
        fs::write(
            &path,
            format!("#!/bin/sh\necho \"$@\" >>\"{calls}\"\n{unix}\n"),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }
}

fn calls(folder: &Path) -> Vec<String> {
    // Windows writes the file in its own code page.
    let bytes = fs::read(folder.join("calls.txt")).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    text.lines().map(|line| line.trim().to_owned()).collect()
}

fn client(command: PathBuf) -> Client {
    Client {
        command,
        timeout: Duration::from_secs(20),
        retry_delay: Duration::from_millis(5),
        music_url: None,
    }
}

fn text(prompt: &str) -> Request {
    Request::Text(Text {
        prompt: prompt.into(),
        system: None,
        model: "MiniMax-M4".into(),
        max_tokens: 100,
        temperature: None,
        messages_file: false,
        plain: false,
    })
}

fn image(folder: &Path) -> Request {
    Request::Image(Image {
        prompt: "Estrela".into(),
        out: Some(folder.join("images/p01.jpg")),
        out_dir: None,
        out_prefix: "page".into(),
        model: "MiniMax-H3-Image".into(),
        aspect_ratio: "3:2".into(),
        size: None,
        area: "2K".into(),
        output_format: "jpg".into(),
        references: Vec::new(),
        seed: None,
        prompt_optimizer: false,
    })
}

#[test]
fn successful_calls_report_their_output() {
    let temp = tempfile::tempdir().unwrap();
    let command = simulator(
        temp.path(),
        "echo Saved: out/p01.jpg",
        "echo Saved: out/p01.jpg",
    );
    let outcome = client(command).run(&image(temp.path())).unwrap();
    assert!(outcome.ok() && !outcome.retried);
    assert_eq!(outcome.action, "image generate");
    assert_eq!(outcome.output_path.as_deref(), Some("out/p01.jpg"));
    assert!(temp.path().join("images").is_dir());
    assert!(calls(temp.path())[0].contains("--model MiniMax-H3-Image"));
}

#[test]
fn long_prompts_travel_in_a_temporary_file() {
    let temp = tempfile::tempdir().unwrap();
    // The simulator prints the file that follows --messages-file.
    let command = simulator(
        temp.path(),
        ":next\r\nif \"%~1\"==\"\" exit /b 3\r\nif \"%~1\"==\"--messages-file\" (type \"%~2\" & exit /b 0)\r\nshift\r\ngoto next",
        "while [ $# -gt 0 ]; do if [ \"$1\" = --messages-file ]; then cat \"$2\"; exit 0; fi; shift; done; exit 3",
    );
    let outcome = client(command)
        .run(&text("Olá,\n\"Estrela\" & 100%"))
        .unwrap();
    assert!(outcome.ok(), "{outcome:?}");
    let messages: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        messages,
        json!([{"role": "user", "content": "Olá,\n\"Estrela\" & 100%"}])
    );
    let index = outcome.args.iter().position(|arg| arg == "--messages-file");
    assert!(!Path::new(&outcome.args[index.unwrap() + 1]).exists());
}

#[test]
fn only_generation_is_retried_and_only_once() {
    let temp = tempfile::tempdir().unwrap();
    let client = client(simulator(
        temp.path(),
        "echo down 1>&2\r\nexit /b 6",
        "echo down >&2; exit 6",
    ));
    let outcome = client.run(&image(temp.path())).unwrap();
    assert_eq!((outcome.exit_code, outcome.retried), (6, true));
    assert!(outcome.stderr.contains("down") && outcome.output_path.is_none());
    assert_eq!(calls(temp.path()).len(), 2);
    let outcome = client.run(&text("Olá")).unwrap();
    assert_eq!((outcome.exit_code, outcome.retried), (6, false));
    assert_eq!(calls(temp.path()).len(), 3);
}

#[test]
fn missing_and_slow_commands_fail_cleanly() {
    let temp = tempfile::tempdir().unwrap();
    let outcome = client(temp.path().join("nothing"))
        .run(&text("Olá"))
        .unwrap();
    assert_eq!(outcome.exit_code, 1);
    assert!(outcome.stderr.contains("Starting"));
    let slow = Client {
        timeout: Duration::from_millis(300),
        ..client(simulator(
            temp.path(),
            "ping -n 6 127.0.0.1 >nul",
            "sleep 5",
        ))
    };
    let outcome = slow.run(&text("Olá")).unwrap();
    assert_eq!(outcome.exit_code, 124);
    assert!(outcome.stderr.contains("TIMEOUT") && outcome.elapsed_sec < 4.0);
}

#[test]
fn doctor_masks_the_key_and_survives_invalid_answers() {
    let temp = tempfile::tempdir().unwrap();
    let status = r#"{"method":"api-key","source":"config","key":"abcdefghijklmnop","usage":{"model_remains":[{"model_name":"general","current_interval_remaining_percent":85,"remains_time":60000}]}}"#;
    fs::write(temp.path().join("status.json"), status).unwrap();
    let file = temp.path().join("status.json");
    let file = file.display();
    let command = simulator(
        temp.path(),
        &format!("if \"%~1\"==\"--version\" (echo mmx 1.0.31) else (type \"{file}\")"),
        &format!("if [ \"$1\" = --version ]; then echo mmx 1.0.31; else cat \"{file}\"; fi"),
    );
    let info = client(command).doctor();
    assert_eq!(
        (&info["installed"], &info["auth_ok"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(info["version"], "mmx 1.0.31");
    assert_eq!(info["key_preview"], "abcd...mnop");
    assert_eq!(info["quota"]["general_pct"], 85);
    assert!(!info.to_string().contains("abcdefgh"));

    fs::write(temp.path().join("status.json"), "<html>").unwrap();
    let info = client(
        temp.path()
            .join(if cfg!(windows) { "mmx.cmd" } else { "mmx" }),
    )
    .doctor();
    assert_eq!(
        (&info["installed"], &info["auth_ok"]),
        (&json!(true), &json!(false))
    );
    let info = client(temp.path().join("nothing")).doctor();
    assert_eq!(info["installed"], false);
}

type Received = Arc<Mutex<Vec<(Value, Option<String>)>>>;

/// HTTP service that records requests and always gives the same answer.
fn service(status: u16, body: Vec<u8>, delay: Duration) -> (String, Received) {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", server.server_addr());
    let received = Received::default();
    let log = Arc::clone(&received);
    thread::spawn(move || {
        for mut request in server.incoming_requests() {
            let value = serde_json::from_reader(request.as_reader()).unwrap();
            let key = request
                .headers()
                .iter()
                .find(|header| header.field.equiv("Authorization"))
                .map(|header| header.value.to_string());
            log.lock().unwrap().push((value, key));
            thread::sleep(delay);
            let response = tiny_http::Response::from_data(body.clone()).with_status_code(status);
            let _ = request.respond(response);
        }
    });
    (url, received)
}

fn narration() -> Narration {
    Narration {
        text: "Era uma vez.".into(),
        lang: "pt".into(),
        ..Narration::default()
    }
}

#[test]
fn narration_is_saved_and_reused_from_the_cache() {
    let temp = tempfile::tempdir().unwrap();
    let audio = "4944".repeat(5000);
    let answer = json!({"data": {"audio": audio}}).to_string().into_bytes();
    let (url, received) = service(200, answer, Duration::ZERO);
    let service = Service {
        url,
        key: "dummy".into(),
        timeout: Duration::from_secs(10),
        cache: Some(temp.path().join("cache")),
    };
    let output = temp.path().join("audio/pt/p01.mp3");
    let first = service.narrate(&narration(), &output).unwrap();
    assert_eq!((first.bytes, first.cached), (10_000, false));
    assert_eq!(fs::read(&output).unwrap().len(), 10_000);
    assert!(service.narrate(&narration(), &output).unwrap().cached);
    let received = received.lock().unwrap();
    assert_eq!(received.len(), 1, "the second call uses the cache");
    assert_eq!(received[0].0, narration().body());
    assert_eq!(received[0].1.as_deref(), Some("Bearer dummy"));
}

#[test]
fn failed_narration_leaves_the_previous_recording() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("p01.mp3");
    fs::write(&output, "previous").unwrap();
    let error = json!({"base_resp": {"status_code": 1008, "status_msg": "insufficient balance"}});
    for (status, body, delay, message) in [
        (401, vec![], 0, "401"),
        (429, vec![], 0, "429"),
        (
            200,
            error.to_string().into_bytes(),
            0,
            "insufficient balance",
        ),
        (200, b"<html>".to_vec(), 0, "neither JSON nor audio"),
        (200, b"ID3".to_vec(), 0, "Suspiciously small"),
        (200, vec![], 900, "error"),
    ] {
        let (url, _) = service(status, body, Duration::from_millis(delay));
        let service = Service {
            url,
            key: "dummy".into(),
            timeout: Duration::from_millis(if delay > 0 { 200 } else { 5000 }),
            cache: None,
        };
        let error = format!("{:#}", service.narrate(&narration(), &output).unwrap_err());
        assert!(error.contains(message), "{message}: {error}");
        assert!(!error.contains("dummy"));
        assert_eq!(fs::read_to_string(&output).unwrap(), "previous");
    }
}

fn music(folder: &Path, model: &str) -> Request {
    Request::Music(Music {
        prompt: "caixa de música".into(),
        out_dir: folder.join("music"),
        duration: 60,
        lyrics: ".".into(),
        vocals: false,
        model: model.into(),
    })
}

#[test]
fn music_needs_an_endpoint_and_checks_what_it_sends() {
    let temp = tempfile::tempdir().unwrap();
    let offline = client("unused".into());
    let outcome = offline.run(&music(temp.path(), "music-3.0")).unwrap();
    assert_eq!(outcome.exit_code, 2);
    assert!(outcome.stderr.contains("POCKET_FABLES_MUSIC_API_URL"));
    assert!(offline.run(&music(temp.path(), "music-2.6")).is_err());

    let (url, received) = service(200, b"ID3music".to_vec(), Duration::ZERO);
    let online = Client {
        music_url: Some(url),
        ..offline.clone()
    };
    let outcome = online.run(&music(temp.path(), "music-3.0")).unwrap();
    assert_eq!(fs::read(outcome.output_path.unwrap()).unwrap(), b"ID3music");
    let sent = received.lock().unwrap()[0].0.clone();
    assert_eq!(
        (&sent["duration_sec"], &sent["instrumental"]),
        (&json!(60), &json!(true))
    );

    let (url, _) = service(200, b"<html>".to_vec(), Duration::ZERO);
    let broken = Client {
        music_url: Some(url),
        ..offline
    };
    let outcome = broken.run(&music(temp.path(), "music-3.0")).unwrap();
    assert_eq!(outcome.exit_code, 1);
    assert!(outcome.output_path.is_none() && outcome.stderr.contains("did not return audio"));
}

#[test]
fn speech_reports_the_requested_file() {
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path().join("voice/p01.mp3");
    let request = Request::Speech(Speech {
        text: "Hello".into(),
        out: out.clone(),
        model: "speech-2.8-hd".into(),
        voice: "English_expressive_narrator".into(),
        speed: None,
        volume: None,
        pitch: None,
        emotion: None,
        format: "mp3".into(),
        sample_rate: 32000,
        bitrate: 128_000,
        language: None,
    });
    let outcome = client(simulator(temp.path(), "rem", ":"))
        .run(&request)
        .unwrap();
    assert_eq!(outcome.output_path.map(PathBuf::from), Some(out));
}

/// Existing stories need no account, key or `mmx` installation.
#[test]
fn commands_work_without_minimax() {
    let temp = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_pocket-fables"))
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env_remove("MINIMAX_API_KEY")
            .env("MMX_CONFIG_DIR", temp.path())
            .env("POCKET_FABLES_MMX_CMD", temp.path().join("nothing"))
            .env("POCKET_FABLES_DIST_DIR", temp.path())
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        (
            output.status.code(),
            text,
            String::from_utf8(output.stderr).unwrap(),
        )
    };
    let (code, text, _) = run(&["status"]);
    let status: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((code, &status["name"]), (Some(0), &json!("Pocket Fables")));
    assert_eq!(run(&["models"]).0, Some(0));
    let narrative = "stories/2026-06-30_estrela-voou/narrative.json";
    let (code, text, _) = run(&["audit", narrative]);
    assert_eq!(code, Some(0));
    assert!(text.contains("\"verdict\": \"PASS\""));
    let bad = temp.path().join("bad.json");
    fs::write(&bad, r#"{"page_01": "O trem 运送 chegou."}"#).unwrap();
    let (code, text, _) = run(&["audit", bad.to_str().unwrap()]);
    assert_eq!(code, Some(1));
    assert!(text.contains("\"total_flags\": 2"));
    let (code, text, _) = run(&["export"]);
    assert_eq!(code, Some(0));
    assert!(text.contains("estrela-e-a-cidade-dos-comboios.html"));
    assert!(
        temp.path()
            .join("estrela-e-a-cidade-dos-comboios.html")
            .is_file()
    );

    let (code, text, _) = run(&["doctor"]);
    assert_eq!(code, Some(1));
    assert!(text.contains("\"installed\": false"));
    let output = temp.path().join("a.mp3");
    let (code, _, error) = run(&["narrate", "--text", "Olá", "-o", output.to_str().unwrap()]);
    assert_eq!(code, Some(1));
    assert!(error.contains("No MiniMax API key found"));
    let (code, text, _) = run(&["mmx", "--dry-run", "image", "--prompt", "Estrela"]);
    assert_eq!(code, Some(0));
    assert!(text.contains("MiniMax-H3-Image"));
    assert_eq!(run(&["unknown"]).0, Some(2));
}
