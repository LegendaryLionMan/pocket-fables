//! MiniMax `mmx` (1.0.31+) integration. Every multimodal call goes through here.
//!
//! Reading, building and testing existing stories never needs it.
use crate::paths;
use anyhow::{Context, Result, bail, ensure};
use clap::{Args, Subcommand};
use reqwest::blocking::Client as Http;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::{
    env, fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const TEXT_MODEL: &str = "MiniMax-M4";
pub const IMAGE_MODEL: &str = "MiniMax-H3-Image";
pub const VIDEO_MODEL: &str = "MiniMax-H3";
pub const SPEECH_MODEL: &str = "speech-2.8-hd";
pub const ASR_MODEL: &str = "asr-1.0";
pub const VISION_MODEL: &str = "MiniMax-VLM";
pub const MUSIC_MODEL: &str = "music-3.0";

const MUSIC_MODELS: [&str; 2] = ["MiniMax-Music3", MUSIC_MODEL];
const BLOCKED_MUSIC_MODELS: [&str; 7] = [
    "music-2.6",
    "music-2.6-free",
    "music-2.5",
    "music-2.5+",
    "music-2.0",
    "music-1.0",
    "music-1.5",
];
pub const MUSIC_URL: &str = "POCKET_FABLES_MUSIC_API_URL";
const MODALITIES: [&str; 8] = [
    "text.chat",
    "image.generate",
    "video.generate",
    "speech.synthesize",
    "speech.transcribe",
    "vision.describe",
    "search.query",
    "music.generate",
];
/// Exit code of `mmx` for transport errors that are worth one more try.
const RETRY_CODE: i32 = 6;
const TIMEOUT_CODE: i32 = 124;
const MAX_REFERENCES: usize = 16;
const OUTPUT_TYPES: [&str; 15] = [
    ".mp3", ".wav", ".flac", ".opus", ".aac", ".jpg", ".jpeg", ".png", ".webp", ".mp4", ".mov",
    ".webm", ".srt", ".vtt", ".json",
];
/// Largest accepted download, far above any page recording or music track.
const MAX_DOWNLOAD: u64 = 256 * 1024 * 1024;

pub fn latest_models() -> Value {
    json!({
        "text": TEXT_MODEL,
        "text_fast": "MiniMax-M3.1-Flash",
        "image": IMAGE_MODEL,
        "image_legacy": "image-01",
        "video": VIDEO_MODEL,
        "video_legacy": "MiniMax-Hailuo-2.3",
        "speech": SPEECH_MODEL,
        "speech_turbo": "speech-2.8-turbo",
        "asr": ASR_MODEL,
        "vision": VISION_MODEL,
        "music": MUSIC_MODEL,
    })
}

/// One generation or analysis step of the story pipeline.
#[derive(Clone, Debug, Subcommand)]
pub enum Request {
    /// Write or translate text with MiniMax-M4
    Text(Text),
    /// Draw an illustration with MiniMax-H3-Image
    Image(Image),
    /// Animate a clip with MiniMax-H3
    Video(Video),
    /// Synthesize speech through the CLI (use `narrate` for European Portuguese)
    Speech(Speech),
    /// Align a recording with word timestamps
    Transcribe(Transcribe),
    /// Review an illustration or screenshot
    Vision(Vision),
    /// Search the web for story research
    Search(Search),
    /// Compose background music through the MiniMax-Music3 endpoint
    Music(Music),
    /// Show the remaining quota
    Quota,
}

#[derive(Args, Clone, Debug)]
pub struct Text {
    #[arg(long)]
    pub prompt: String,
    #[arg(long)]
    pub system: Option<String>,
    #[arg(long, default_value = TEXT_MODEL)]
    pub model: String,
    #[arg(long, default_value_t = 4096)]
    pub max_tokens: u32,
    #[arg(long)]
    pub temperature: Option<f64>,
    /// Pass the messages in a temporary file (automatic for multi-line prompts)
    #[arg(long)]
    pub messages_file: bool,
    /// Print plain text instead of JSON
    #[arg(long)]
    pub plain: bool,
}

#[derive(Args, Clone, Debug)]
pub struct Image {
    #[arg(long)]
    pub prompt: String,
    /// Output file
    #[arg(long, conflicts_with = "out_dir")]
    pub out: Option<PathBuf>,
    #[arg(long)]
    pub out_dir: Option<PathBuf>,
    #[arg(long, default_value = "page")]
    pub out_prefix: String,
    #[arg(long, default_value = IMAGE_MODEL)]
    pub model: String,
    #[arg(long, default_value = "3:2")]
    pub aspect_ratio: String,
    /// Exact size such as 1536x1024, instead of an aspect ratio and area
    #[arg(long)]
    pub size: Option<String>,
    #[arg(long, default_value = "2K")]
    pub area: String,
    #[arg(long, default_value = "jpg")]
    pub output_format: String,
    /// Character reference (repeat for up to 16)
    #[arg(long = "image")]
    pub references: Vec<PathBuf>,
    #[arg(long)]
    pub seed: Option<i64>,
    #[arg(long)]
    pub prompt_optimizer: bool,
}

#[derive(Args, Clone, Debug)]
pub struct Video {
    #[arg(long)]
    pub prompt: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
    #[arg(long, default_value = VIDEO_MODEL)]
    pub model: String,
    /// First frame
    #[arg(long)]
    pub image: Option<PathBuf>,
    #[arg(long)]
    pub last_frame: Option<PathBuf>,
    /// Character reference (repeatable)
    #[arg(long = "reference-image")]
    pub references: Vec<PathBuf>,
    /// Seconds, from 4 to 15
    #[arg(long, default_value_t = 5)]
    pub duration: u32,
    #[arg(long, default_value = "768P")]
    pub resolution: String,
    #[arg(long, default_value = "16:9")]
    pub ratio: String,
    #[arg(long = "async")]
    pub asynchronous: bool,
}

#[derive(Args, Clone, Debug)]
pub struct Speech {
    #[arg(long)]
    pub text: String,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value = SPEECH_MODEL)]
    pub model: String,
    #[arg(long, default_value = "English_expressive_narrator")]
    pub voice: String,
    #[arg(long)]
    pub speed: Option<f64>,
    #[arg(long)]
    pub volume: Option<f64>,
    #[arg(long, allow_hyphen_values = true)]
    pub pitch: Option<i32>,
    #[arg(long)]
    pub emotion: Option<String>,
    #[arg(long, default_value = "mp3")]
    pub format: String,
    #[arg(long, default_value_t = 32000)]
    pub sample_rate: u32,
    #[arg(long, default_value_t = 128000)]
    pub bitrate: u32,
    #[arg(long)]
    pub language: Option<String>,
}

#[derive(Args, Clone, Debug)]
pub struct Transcribe {
    #[arg(long)]
    pub file: PathBuf,
    #[arg(long, default_value = ASR_MODEL)]
    pub model: String,
    #[arg(long, default_value = "verbose_json")]
    pub response_format: String,
    #[arg(long)]
    pub language: Option<String>,
    #[arg(long, default_value = "word")]
    pub timestamp_level: String,
    #[arg(long)]
    pub out: Option<PathBuf>,
}

#[derive(Args, Clone, Debug)]
pub struct Vision {
    #[arg(long)]
    pub image: String,
    #[arg(
        long,
        default_value = "Evaluate this children's storybook page for visual quality and text legibility."
    )]
    pub prompt: String,
    #[arg(long)]
    pub plain: bool,
}

#[derive(Args, Clone, Debug)]
pub struct Search {
    #[arg(long)]
    pub query: String,
    #[arg(long)]
    pub plain: bool,
}

#[derive(Args, Clone, Debug)]
pub struct Music {
    #[arg(long)]
    pub prompt: String,
    #[arg(long)]
    pub out_dir: PathBuf,
    #[arg(long, default_value_t = 60)]
    pub duration: u32,
    #[arg(long, default_value = ".")]
    pub lyrics: String,
    /// Allow singing
    #[arg(long)]
    pub vocals: bool,
    #[arg(long, default_value = MUSIC_MODEL)]
    pub model: String,
}

/// Outcome of one call.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Outcome {
    pub action: String,
    pub args: Vec<String>,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub output_path: Option<String>,
    pub elapsed_sec: f64,
    pub retried: bool,
    pub model: String,
}

impl Outcome {
    pub fn ok(&self) -> bool {
        self.exit_code == 0
    }
}

/// Collects `--flag value` pairs.
struct Flags(Vec<String>);

impl Flags {
    fn new(action: &[&str]) -> Self {
        Self(action.iter().map(ToString::to_string).collect())
    }
    fn on(&mut self, flag: &str) {
        self.0.push(flag.into());
    }
    fn set(&mut self, flag: &str, value: impl ToString) {
        self.0.extend([flag.into(), value.to_string()]);
    }
    fn maybe(&mut self, flag: &str, value: Option<impl ToString>) {
        if let Some(value) = value {
            self.set(flag, value);
        }
    }
    fn file(&mut self, flag: &str, path: &Path) {
        self.set(flag, native(path));
    }
    fn json_unless(&mut self, plain: bool) {
        if !plain {
            self.set("--output", "json");
            self.on("--quiet");
        }
    }
}

/// Path spelled with the separators of the operating system.
fn native(path: &Path) -> String {
    path.components()
        .collect::<PathBuf>()
        .to_string_lossy()
        .into_owned()
}

fn parent(path: &Path) -> PathBuf {
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder.to_owned(),
        _ => PathBuf::from("."),
    }
}

/// Enforce `music-3.0` and reject the retired models.
pub fn validate_music_model(model: &str) -> Result<&str> {
    let model = model.trim();
    if BLOCKED_MUSIC_MODELS.contains(&model) {
        bail!("Blocked music model {model:?}; only {MUSIC_MODELS:?} are allowed");
    }
    ensure!(
        MUSIC_MODELS.contains(&model),
        "Unsupported music model {model:?}; expected one of {MUSIC_MODELS:?}"
    );
    Ok(model)
}

impl Text {
    fn uses_file(&self) -> bool {
        // Windows batch files cut arguments at the first line break.
        let multiline = |text: &str| text.contains(['\n', '\r']);
        self.messages_file
            || multiline(&self.prompt)
            || self.system.as_deref().is_some_and(multiline)
    }

    fn messages(&self) -> Value {
        let system = self
            .system
            .iter()
            .map(|text| json!({"role": "system", "content": text}));
        system
            .chain([json!({"role": "user", "content": self.prompt})])
            .collect()
    }

    /// Never adds `--quiet` to JSON output: answers that only contain reasoning
    /// would then print nothing.
    fn flags(&self, messages: Option<&Path>) -> Flags {
        let mut flags = Flags::new(&["text", "chat"]);
        flags.set("--model", &self.model);
        flags.set("--max-tokens", self.max_tokens);
        if let Some(path) = messages {
            flags.file("--messages-file", path);
        } else {
            flags.maybe("--system", self.system.as_ref());
            flags.set("--message", format!("user:{}", self.prompt));
        }
        flags.maybe("--temperature", self.temperature);
        if !self.plain {
            flags.set("--output", "json");
        }
        flags
    }
}

impl Image {
    fn flags(&self) -> Result<Flags> {
        let mut flags = Flags::new(&["image", "generate"]);
        flags.set("--model", &self.model);
        flags.set("--prompt", &self.prompt);
        if let Some(out) = &self.out {
            flags.file("--out", out);
        } else if let Some(folder) = &self.out_dir {
            flags.file("--out-dir", folder);
            flags.set("--out-prefix", &self.out_prefix);
        }
        let latest = self.model == IMAGE_MODEL;
        let pixels = self.size.as_deref().and_then(|size| {
            let (width, height) = size.trim().split_once(['x', 'X'])?;
            Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))
        });
        match (&self.size, pixels) {
            (Some(size), _) if latest => flags.set("--size", size),
            (Some(_), Some((width, height))) => {
                flags.set("--width", width);
                flags.set("--height", height);
            }
            _ => flags.set("--aspect-ratio", &self.aspect_ratio),
        }
        if latest {
            if self.size.is_none() {
                flags.set("--area", &self.area);
            }
            flags.set("--output-format", &self.output_format);
        }
        flags.maybe("--seed", self.seed);
        if self.prompt_optimizer {
            flags.on("--prompt-optimizer");
        }
        ensure!(
            self.references.len() <= MAX_REFERENCES,
            "Use at most {MAX_REFERENCES} reference images"
        );
        for reference in &self.references {
            flags.file("--image", reference);
        }
        flags.on("--quiet");
        Ok(flags)
    }
}

impl Video {
    fn flags(&self) -> Result<Flags> {
        let mut flags = Flags::new(&["video", "generate"]);
        flags.set("--model", &self.model);
        flags.set("--prompt", &self.prompt);
        if self.model == VIDEO_MODEL {
            ensure!(
                (4..=15).contains(&self.duration),
                "{VIDEO_MODEL} clips last from 4 to 15 seconds"
            );
            flags.set("--duration", self.duration);
            flags.set("--resolution", &self.resolution);
            flags.set("--ratio", &self.ratio);
        }
        if let Some(image) = &self.image {
            flags.file("--image", image);
        }
        if let Some(image) = &self.last_frame {
            flags.file("--last-frame", image);
        }
        for reference in &self.references {
            flags.file("--reference-image", reference);
        }
        if let Some(out) = &self.out {
            flags.file("--download", out);
        }
        if self.asynchronous {
            flags.on("--async");
        }
        flags.on("--quiet");
        Ok(flags)
    }
}

impl Speech {
    fn flags(&self) -> Flags {
        let mut flags = Flags::new(&["speech", "synthesize"]);
        flags.set("--model", &self.model);
        flags.set("--text", &self.text);
        flags.set("--voice", &self.voice);
        flags.set("--format", &self.format);
        flags.file("--out", &self.out);
        flags.maybe("--speed", self.speed);
        flags.maybe("--volume", self.volume);
        flags.maybe("--pitch", self.pitch);
        flags.maybe("--emotion", self.emotion.as_ref());
        flags.set("--sample-rate", self.sample_rate);
        flags.set("--bitrate", self.bitrate);
        flags.maybe("--language", self.language.as_ref());
        flags
    }
}

impl Transcribe {
    fn flags(&self) -> Flags {
        let mut flags = Flags::new(&["speech", "transcribe"]);
        flags.file("--file", &self.file);
        flags.set("--model", &self.model);
        flags.set("--response-format", &self.response_format);
        flags.maybe("--language", self.language.as_ref());
        if ["verbose_json", "srt", "vtt"].contains(&self.response_format.as_str()) {
            flags.set("--timestamp-level", &self.timestamp_level);
        }
        if let Some(out) = &self.out {
            flags.file("--out", out);
        }
        flags
    }
}

impl Request {
    pub fn model(&self) -> &str {
        match self {
            Self::Text(text) => &text.model,
            Self::Image(image) => &image.model,
            Self::Video(video) => &video.model,
            Self::Speech(speech) => &speech.model,
            Self::Transcribe(transcribe) => &transcribe.model,
            Self::Vision(_) => VISION_MODEL,
            Self::Search(_) => "minimax-search",
            Self::Music(music) => &music.model,
            Self::Quota => "",
        }
    }

    /// Arguments passed to `mmx`. `messages` replaces the prompt of long texts.
    pub fn arguments(&self, messages: Option<&Path>) -> Result<Vec<String>> {
        let flags = match self {
            Self::Text(text) => text.flags(messages),
            Self::Image(image) => image.flags()?,
            Self::Video(video) => video.flags()?,
            Self::Speech(speech) => speech.flags(),
            Self::Transcribe(transcribe) => transcribe.flags(),
            Self::Vision(vision) => {
                let mut flags = Flags::new(&["vision", "describe"]);
                flags.set("--image", &vision.image);
                flags.set("--prompt", &vision.prompt);
                flags.json_unless(vision.plain);
                flags
            }
            Self::Search(search) => {
                let mut flags = Flags::new(&["search", "query"]);
                flags.set("--q", &search.query);
                flags.json_unless(search.plain);
                flags
            }
            Self::Quota => {
                let mut flags = Flags::new(&["quota", "show"]);
                flags.json_unless(false);
                flags
            }
            Self::Music(_) => bail!("Music uses the {MUSIC_URL} endpoint, not the mmx CLI"),
        };
        Ok(flags.0)
    }

    /// File the caller asked for, and the folder that will contain the result.
    fn destination(&self) -> (Option<&Path>, Option<PathBuf>) {
        let file = match self {
            Self::Image(image) => image.out.as_deref(),
            Self::Video(video) => video.out.as_deref(),
            Self::Speech(speech) => Some(speech.out.as_path()),
            Self::Transcribe(transcribe) => transcribe.out.as_deref(),
            _ => None,
        };
        let folder = match self {
            Self::Image(image) if image.out.is_none() => image.out_dir.clone(),
            _ => file.map(parent),
        };
        (file, folder)
    }

    /// Generation is retried once after a transport error; questions are not.
    fn retries(&self) -> bool {
        matches!(
            self,
            Self::Image(_) | Self::Video(_) | Self::Speech(_) | Self::Transcribe(_)
        )
    }
}

fn on_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|folder| folder.join(name))
        .find(|path| path.is_file())
}

/// Find the `mmx` command on Windows, macOS and Linux.
pub fn resolve_command() -> PathBuf {
    if let Some(command) = env::var_os("POCKET_FABLES_MMX_CMD").filter(|value| !value.is_empty()) {
        return command.into();
    }
    let names: &[&str] = if cfg!(windows) {
        &["mmx.cmd", "mmx.exe"]
    } else {
        &["mmx"]
    };
    names
        .iter()
        .find_map(|name| on_path(name))
        .or_else(|| {
            env::home_dir()
                .map(|home| home.join("AppData/Roaming/npm/mmx.cmd"))
                .filter(|path| path.is_file())
        })
        .unwrap_or_else(|| "mmx".into())
}

fn config_dir() -> Option<PathBuf> {
    env::var_os("MMX_CONFIG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".mmx")))
}

/// API key from `MINIMAX_API_KEY` or from the login of the `mmx` CLI.
pub fn resolve_api_key() -> Option<String> {
    if let Some(key) = env::var("MINIMAX_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
    {
        return Some(key.trim().into());
    }
    key_from(&config_dir()?)
}

fn key_from(folder: &Path) -> Option<String> {
    ["config.json", "credentials.json"]
        .iter()
        .filter_map(|name| paths::read_json(&folder.join(name)).ok())
        .find_map(|config| {
            ["apiKey", "api_key", "key", "token"]
                .iter()
                .filter_map(|field| config[field].as_str())
                .map(str::trim)
                .find(|key| !key.is_empty())
                .map(str::to_owned)
        })
}

/// Runs `mmx` commands.
#[derive(Clone, Debug)]
pub struct Client {
    pub command: PathBuf,
    pub timeout: Duration,
    pub retry_delay: Duration,
    pub music_url: Option<String>,
}

impl Default for Client {
    fn default() -> Self {
        Self {
            command: resolve_command(),
            timeout: Duration::from_secs(180),
            retry_delay: Duration::from_secs(20),
            music_url: env::var(MUSIC_URL)
                .ok()
                .map(|url| url.trim().to_owned())
                .filter(|url| !url.is_empty()),
        }
    }
}

impl Client {
    /// Run a command and capture its output. Problems become exit codes.
    fn execute(&self, args: &[String], timeout: Duration) -> Outcome {
        let start = Instant::now();
        let (exit_code, stdout, stderr) = self
            .capture(args, timeout)
            .unwrap_or_else(|error| (1, String::new(), format!("{error:#}")));
        Outcome {
            action: args.iter().take(2).cloned().collect::<Vec<_>>().join(" "),
            args: std::iter::once(self.command.to_string_lossy().into_owned())
                .chain(args.iter().cloned())
                .collect(),
            exit_code,
            stdout,
            stderr,
            elapsed_sec: start.elapsed().as_secs_f64(),
            ..Outcome::default()
        }
    }

    fn capture(&self, args: &[String], timeout: Duration) -> Result<(i32, String, String)> {
        // Files instead of pipes: a grandchild can keep a pipe open after a timeout.
        let mut stdout = tempfile::tempfile()?;
        let mut stderr = tempfile::tempfile()?;
        let mut command = Command::new(&self.command);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(stdout.try_clone()?)
            .stderr(stderr.try_clone()?);
        if env::var_os("MMX_CONFIG_DIR").is_none()
            && let Some(folder) = config_dir().filter(|folder| folder.is_dir())
        {
            command.env("MMX_CONFIG_DIR", folder);
        }
        let mut child = command
            .spawn()
            .with_context(|| format!("Starting {}", self.command.display()))?;
        let deadline = Instant::now() + timeout;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill()?;
                child.wait()?;
                let message = format!("TIMEOUT after {:.1}s", timeout.as_secs_f64());
                return Ok((TIMEOUT_CODE, String::new(), message));
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let text = |file: &mut fs::File| -> Result<String> {
            use std::io::Seek;
            let mut bytes = Vec::new();
            file.rewind()?;
            file.read_to_end(&mut bytes)?;
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        };
        Ok((
            status.code().unwrap_or(1),
            text(&mut stdout)?,
            text(&mut stderr)?,
        ))
    }

    pub fn run(&self, request: &Request) -> Result<Outcome> {
        if let Request::Music(music) = request {
            return self.compose(music);
        }
        let messages = match request {
            Request::Text(text) if text.uses_file() => {
                let mut file = tempfile::Builder::new()
                    .prefix("pf_msgs_")
                    .suffix(".json")
                    .tempfile()?;
                file.write_all(text.messages().to_string().as_bytes())?;
                // Closed, because Windows would not let mmx open it otherwise.
                Some(file.into_temp_path())
            }
            _ => None,
        };
        let args = request.arguments(messages.as_deref())?;
        let (file, folder) = request.destination();
        if let Some(folder) = &folder {
            fs::create_dir_all(folder)?;
        }
        let mut outcome = self.execute(&args, self.timeout);
        if outcome.exit_code == RETRY_CODE && request.retries() {
            std::thread::sleep(self.retry_delay);
            outcome = self.execute(&args, self.timeout);
            outcome.retried = true;
        }
        outcome.model = request.model().into();
        if outcome.ok() {
            outcome.output_path = output_path(&outcome.stdout)
                .or_else(|| file.map(native))
                .or_else(|| newest_file(folder.as_deref()?));
        }
        Ok(outcome)
    }

    fn compose(&self, music: &Music) -> Result<Outcome> {
        let model = validate_music_model(&music.model)?;
        let mut outcome = Outcome {
            action: "music.generate".into(),
            model: model.into(),
            ..Outcome::default()
        };
        let Some(url) = &self.music_url else {
            outcome.exit_code = 2;
            outcome.stderr = format!(
                "Upstream mmx-cli >= 1.0.28 retired 'mmx music' because MiniMax Music 3.0 \
                 (music-3.0) moved to open-weights (MiniMaxAI/MiniMax-Music3). \
                 Set {MUSIC_URL} to a MiniMax-Music3 HTTP endpoint."
            );
            return Ok(outcome);
        };
        outcome.args = vec!["POST".into(), url.clone()];
        let start = Instant::now();
        let body = json!({
            "model": model,
            "prompt": music.prompt,
            "lyrics": music.lyrics,
            "duration_sec": music.duration,
            "instrumental": !music.vocals,
        });
        let result = post(url, None, &body, self.timeout).and_then(|bytes| {
            ensure!(
                looks_like_audio(&bytes),
                "The music endpoint did not return audio"
            );
            let name = format!("bgm-{}.mp3", time::UtcDateTime::now().unix_timestamp());
            let path = music.out_dir.join(name);
            paths::write(&path, &bytes)?;
            Ok(native(&path))
        });
        outcome.elapsed_sec = start.elapsed().as_secs_f64();
        match result {
            Ok(path) => {
                outcome.stdout = path.clone();
                outcome.output_path = Some(path);
            }
            Err(error) => {
                outcome.exit_code = 1;
                outcome.stderr = format!("{error:#}");
            }
        }
        Ok(outcome)
    }

    /// Installation, login and model overview. Keys are masked.
    pub fn doctor(&self) -> Value {
        let run = |args: &[&str], seconds| {
            let args: Vec<_> = args.iter().map(ToString::to_string).collect();
            self.execute(&args, Duration::from_secs(seconds))
        };
        let version = run(&["--version"], 10);
        let installed = version.ok() && version.stdout.to_lowercase().contains("mmx");
        let status = installed
            .then(|| run(&["auth", "status", "--output", "json"], 15))
            .filter(Outcome::ok)
            .and_then(|outcome| serde_json::from_str::<Value>(&outcome.stdout).ok())
            .unwrap_or_default();
        let quota = parse_quota(&status["usage"]);
        json!({
            "installed": installed,
            "cmd": self.command.to_string_lossy(),
            "version": installed.then(|| version.stdout.trim().lines().next()).flatten(),
            "auth_ok": status["method"].as_str().is_some_and(|method| !method.is_empty()),
            "auth_method": status["method"],
            "auth_source": status["source"],
            "key_preview": status["key"].as_str().and_then(mask_key),
            "latest_models": latest_models(),
            "modalities": MODALITIES,
            "quota": {
                "general_pct": quota["general_pct"],
                "video_pct": quota["video_pct"],
                "interval_remains_ms": quota["interval_remains_ms"],
            },
        })
    }
}

/// POST JSON and return the body. The key only travels in the header.
pub fn post(url: &str, key: Option<&str>, body: &Value, timeout: Duration) -> Result<Vec<u8>> {
    let http = Http::builder().timeout(timeout).build()?;
    let mut request = http.post(url).json(body);
    if let Some(key) = key {
        request = request.bearer_auth(key);
    }
    let response = request.send()?;
    let status = response.status();
    ensure!(status.is_success(), "{url} answered {status}");
    let mut bytes = Vec::new();
    response.take(MAX_DOWNLOAD + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_DOWNLOAD,
        "{url} sent more than {MAX_DOWNLOAD} bytes"
    );
    Ok(bytes)
}

/// MP3 (tagged or raw), WAV, Ogg or FLAC data.
pub fn looks_like_audio(bytes: &[u8]) -> bool {
    [&b"ID3"[..], b"RIFF", b"OggS", b"fLaC"]
        .iter()
        .any(|magic| bytes.starts_with(magic))
        || matches!(bytes, [0xff, second, ..] if second & 0xe0 == 0xe0)
}

fn mask_key(key: &str) -> Option<String> {
    let chars: Vec<_> = key.chars().collect();
    match chars.len() {
        0 => None,
        1..=10 => Some("***".into()),
        length => Some(format!(
            "{}...{}",
            chars[..4].iter().collect::<String>(),
            chars[length - 4..].iter().collect::<String>()
        )),
    }
}

/// Last output file named in the output of `mmx`.
fn output_path(stdout: &str) -> Option<String> {
    let is_output = |text: &str| {
        let text = text.to_lowercase();
        OUTPUT_TYPES
            .iter()
            .any(|extension| text.ends_with(extension))
    };
    let mut found = None;
    for line in stdout.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Ok(Value::Object(fields)) = serde_json::from_str(line) {
            let keys = ["path", "file", "saved", "out", "output_path"];
            for value in keys.iter().filter_map(|key| fields.get(*key)?.as_str()) {
                if !value.is_empty() {
                    found = Some(value.to_owned());
                }
            }
            continue;
        }
        let drive = line.as_bytes().get(1) == Some(&b':');
        let candidate = if line.starts_with('/') || drive {
            line
        } else if let Some((_, tail)) = line.split_once(':') {
            tail.trim().trim_matches(['"', '\''])
        } else {
            continue;
        };
        if is_output(candidate) {
            found = Some(candidate.to_owned());
        }
    }
    found
}

fn newest_file(folder: &Path) -> Option<String> {
    fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((meta.modified().ok()?, entry.path()))
        })
        .max()
        .map(|(_, path)| native(&path))
}

/// Normalize the quota of `mmx` 1.0.31, whose times are in milliseconds.
pub fn parse_quota(payload: &Value) -> Value {
    let remains = [&payload["model_remains"], &payload["data"]["model_remains"]]
        .into_iter()
        .find(|value| !value.is_null());
    let Some(models) = remains.and_then(Value::as_array) else {
        let mut quota = Map::new();
        for key in [
            "general_pct",
            "video_pct",
            "audio_pct",
            "interval_remains_ms",
        ] {
            quota.insert(key.into(), payload[key].clone());
        }
        return Value::Object(quota);
    };
    let percent = |names: &[&str]| {
        models
            .iter()
            .rfind(|model| {
                let name = model["model_name"].as_str().unwrap_or_default();
                names.contains(&name.to_lowercase().as_str())
            })
            .map_or(Value::Null, |model| {
                model["current_interval_remaining_percent"].clone()
            })
    };
    let interval = models
        .iter()
        .find_map(|model| model["remains_time"].as_i64())
        .unwrap_or(0);
    json!({
        "general_pct": percent(&["general"]),
        "video_pct": percent(&["video"]),
        "audio_pct": percent(&["speech", "audio", "tts"]),
        "interval_remains_ms": interval,
        "model_remains": models,
    })
}

#[cfg(test)]
#[path = "mmx_tests.rs"]
mod tests;
