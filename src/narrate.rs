//! Page narration with MiniMax Speech 2.8 HD.
//!
//! Calls `t2a_v2` directly: it keeps `voice_modify`, which softens the European
//! Portuguese voice, and avoids the argument limits of the Windows command line.
use crate::{
    builder::spaced_json,
    mmx::{self, SPEECH_MODEL},
    paths,
};
use anyhow::{Context, Result, bail, ensure};
use md5::{Digest, Md5};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

pub const API_URL: &str = "https://api.minimax.io/v1/t2a_v2";
/// Shorter recordings point to a truncated answer.
const MIN_MP3_BYTES: usize = 8000;
const TIMEOUT: Duration = Duration::from_secs(60);

struct Preset {
    voice: &'static str,
    intensity: i32,
    language: &'static str,
    prefix: &'static str,
}

fn preset(lang: &str) -> Preset {
    match lang {
        "pt" => Preset {
            voice: "Portuguese_AngryMan",
            intensity: -1,
            language: "Portuguese",
            prefix: "Fala com sotaque de Portugal. ",
        },
        "de" => Preset {
            voice: "German_FriendlyMan",
            intensity: 0,
            language: "German",
            prefix: "",
        },
        _ => Preset {
            voice: "English_expressive_narrator",
            intensity: 0,
            language: "English",
            prefix: "",
        },
    }
}

/// What to narrate. Empty options use the preset of the language.
#[derive(Clone, Debug, Default)]
pub struct Narration {
    pub text: String,
    pub lang: String,
    pub voice: Option<String>,
    pub intensity: Option<i32>,
    pub speed: Option<f64>,
}

impl Narration {
    pub fn body(&self) -> Value {
        let preset = preset(&self.lang);
        json!({
            "model": SPEECH_MODEL,
            "text": format!("{}{}", preset.prefix, self.text),
            "voice_setting": {
                "voice_id": self.voice.as_deref().unwrap_or(preset.voice),
                "speed": self.speed.unwrap_or(1.0),
                "vol": 1.0,
                "pitch": 0,
            },
            "voice_modify": {
                "pitch": 0,
                "intensity": self.intensity.unwrap_or(preset.intensity),
                "timbre": 0,
            },
            "audio_setting": {
                "sample_rate": 32000,
                "bitrate": 128000,
                "format": "mp3",
                "channel": 1,
            },
            "language_boost": preset.language,
        })
    }
}

fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut keys: Vec<_> = fields.keys().collect();
            keys.sort();
            let fields: Map<_, _> = keys
                .into_iter()
                .map(|key| (key.clone(), sorted(&fields[key])))
                .collect();
            Value::Object(fields)
        }
        other => other.clone(),
    }
}

fn md5_hex(text: &str) -> String {
    Md5::digest(text)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Cache file name from the text and the other parameters. The format matches
/// earlier releases, so existing caches stay valid.
pub fn cache_name(text: &str, body: &Value) -> Result<String> {
    let mut params = body.clone();
    if let Some(fields) = params.as_object_mut() {
        fields.shift_remove("text");
    }
    let params = md5_hex(&spaced_json(&sorted(&params))?);
    let voice = body["voice_setting"]["voice_id"].as_str();
    Ok(format!(
        "{}_{}_{}.mp3",
        md5_hex(text),
        voice.unwrap_or("voice"),
        &params[..12]
    ))
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let digits = text
        .chars()
        .map(|digit| digit.to_digit(16).map(|value| value as u8))
        .collect::<Option<Vec<_>>>()?;
    (digits.len() % 2 == 0).then(|| {
        digits
            .chunks(2)
            .map(|pair| pair[0] << 4 | pair[1])
            .collect()
    })
}

/// Read the MP3 out of a `t2a_v2` answer.
fn decode_answer(raw: Vec<u8>) -> Result<Vec<u8>> {
    let audio = match serde_json::from_slice::<Value>(&raw) {
        Ok(answer) => {
            let encoded = [&answer["data"]["audio"], &answer["audio"]]
                .into_iter()
                .filter_map(Value::as_str)
                .find(|audio| !audio.is_empty());
            let Some(encoded) = encoded else {
                let status = &answer["base_resp"];
                bail!(
                    "MiniMax t2a_v2 sent no audio (code {}: {})",
                    status["status_code"],
                    status["status_msg"].as_str().unwrap_or("no message")
                );
            };
            decode_hex(encoded).context("MiniMax t2a_v2 sent audio that is not hexadecimal")?
        }
        Err(_) => {
            ensure!(
                mmx::looks_like_audio(&raw),
                "MiniMax t2a_v2 sent neither JSON nor audio"
            );
            raw
        }
    };
    ensure!(
        audio.len() >= MIN_MP3_BYTES,
        "Suspiciously small MP3 ({} bytes < {MIN_MP3_BYTES}); possible truncation.",
        audio.len()
    );
    Ok(audio)
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Recording {
    pub output: PathBuf,
    pub bytes: usize,
    pub cached: bool,
}

/// Where and how to reach the speech service.
#[derive(Clone, Debug)]
pub struct Service {
    pub url: String,
    pub key: String,
    pub timeout: Duration,
    pub cache: Option<PathBuf>,
}

impl Service {
    /// The MiniMax API with the user's own key.
    pub fn minimax(cache: Option<PathBuf>) -> Result<Self> {
        Ok(Self {
            url: API_URL.into(),
            key: mmx::resolve_api_key()
                .context("No MiniMax API key found (set MINIMAX_API_KEY or login via mmx auth).")?,
            timeout: TIMEOUT,
            cache,
        })
    }

    pub fn narrate(&self, narration: &Narration, output: &Path) -> Result<Recording> {
        let body = narration.body();
        let saved = match &self.cache {
            Some(folder) => Some(folder.join(cache_name(&narration.text, &body)?)),
            None => None,
        };
        let cached = saved.as_ref().is_some_and(|path| path.is_file());
        let audio = match &saved {
            Some(path) if cached => fs::read(path)?,
            _ => decode_answer(mmx::post(&self.url, Some(&self.key), &body, self.timeout)?)?,
        };
        paths::write(output, &audio)?;
        if let Some(path) = saved.filter(|_| !cached) {
            paths::write(&path, &audio)?;
        }
        Ok(Recording {
            output: output.into(),
            bytes: audio.len(),
            cached,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn narration(lang: &str) -> Narration {
        Narration {
            text: "Era uma vez.".into(),
            lang: lang.into(),
            ..Narration::default()
        }
    }

    #[test]
    fn portuguese_keeps_the_soft_european_voice() {
        let body = narration("pt").body();
        assert_eq!(body["model"], "speech-2.8-hd");
        assert_eq!(body["text"], "Fala com sotaque de Portugal. Era uma vez.");
        assert_eq!(body["voice_setting"]["voice_id"], "Portuguese_AngryMan");
        assert_eq!(body["voice_setting"]["speed"], 1.0);
        assert_eq!(body["voice_modify"]["intensity"], -1);
        assert_eq!(body["language_boost"], "Portuguese");
        for lang in ["en", "de"] {
            assert_eq!(narration(lang).body()["text"], "Era uma vez.");
        }
    }

    #[test]
    fn cache_names_match_earlier_releases() {
        for (lang, tail) in [
            ("pt", "Portuguese_AngryMan_0c964115c287.mp3"),
            ("en", "English_expressive_narrator_29d98938bc1c.mp3"),
            ("de", "German_FriendlyMan_d5d98c680c93.mp3"),
        ] {
            let name = cache_name("Era uma vez.", &narration(lang).body()).unwrap();
            assert_eq!(name, format!("a95124b8e6127d5101b5c4def577f70d_{tail}"));
        }
    }

    #[test]
    fn options_replace_the_preset() {
        let body = Narration {
            voice: Some("Other".into()),
            intensity: Some(3),
            speed: Some(0.9),
            ..narration("pt")
        }
        .body();
        assert_eq!(body["voice_setting"]["voice_id"], "Other");
        assert_eq!(body["voice_setting"]["speed"], 0.9);
        assert_eq!(body["voice_modify"]["intensity"], 3);
    }

    #[test]
    fn invalid_answers_are_rejected() {
        let hex = |bytes: usize| "4944".repeat(bytes / 2);
        let answer = |value: Value| decode_answer(value.to_string().into_bytes());
        assert_eq!(
            answer(json!({"data": {"audio": hex(8000)}})).unwrap().len(),
            8000
        );
        assert!(answer(json!({"audio": hex(9000)})).is_ok());
        for (value, message) in [
            (json!({"data": {"audio": hex(7998)}}), "Suspiciously small"),
            (json!({"data": {"audio": "xyz"}}), "not hexadecimal"),
            (json!({"data": {"audio": "é4"}}), "not hexadecimal"),
            (json!({"data": null}), "sent no audio"),
            (json!([]), "sent no audio"),
            (
                json!({"base_resp": {"status_code": 1004, "status_msg": "login fail"}}),
                "1004: login fail",
            ),
        ] {
            let error = answer(value).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        }
        assert!(decode_answer(b"<html>".repeat(2000)).is_err());
        assert!(decode_answer([&b"ID3"[..], &[0; 9000]].concat()).is_ok());
    }
}
