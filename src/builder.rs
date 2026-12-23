//! Builds self-contained storybooks and the story shelf.
//!
//! A book holds each illustration, recording, music track and video once, as a
//! data URI, together with its styles and the WebAssembly reader.
use crate::{
    VERSION,
    paths::{self, folder_name, read_json},
};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use reader_core::text::split_sentences;
use serde::Serialize;
use serde_json::{Map, Value, json, ser::Formatter};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const BOOK: &str = include_str!("../web/book.html");
const BOOK_CSS: &str = include_str!("../web/book.css");
const BRIDGE: &str = include_str!("../web/bridge.js");
const SHELF: &str = include_str!("../web/shelf.html");
const FAVICON: &[u8] = include_bytes!("../web/icons/favicon-64.png");
const READER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/reader_wasm.wasm"));

const EXTRA_LANGUAGES: [&str; 4] = ["en", "de", "es", "fr"];
const IMAGE_TYPES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];
/// Background and accent of each page card, repeated after ten pages.
const PALETTES: [(&str, &str); 10] = [
    ("#FFF3F7", "#FFD93D"),
    ("#F2FCF5", "#FFD93D"),
    ("#F0F7FF", "#FFD93D"),
    ("#FFFBEB", "#FF6B9D"),
    ("#F7F2FF", "#FFD93D"),
    ("#FFF5F0", "#FFD93D"),
    ("#FFF0F6", "#FFD93D"),
    ("#F3F0FF", "#FFD93D"),
    ("#EEF4FF", "#FFD93D"),
    ("#FFF9EB", "#9D6BFF"),
];

/// Everything needed to render one book, with its media already encoded.
#[derive(Debug)]
pub struct Story {
    pub slug: String,
    pub title: String,
    pub titles: Value,
    pub subtitles: Value,
    pub age_band: String,
    pub languages: Vec<String>,
    pub default_lang: String,
    pub narratives: Map<String, Value>,
    pub images: Vec<String>,
    pub logo: String,
    /// Recordings by language and page number.
    pub audio: Map<String, Value>,
    pub music: Vec<String>,
    pub video: Option<String>,
    pub video_poster: String,
    pub bubbles: Value,
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

fn data_uri(mime: &str, bytes: &[u8]) -> String {
    let mut uri = format!("data:{mime};base64,");
    STANDARD.encode_string(bytes, &mut uri);
    uri
}

fn mime(path: &Path) -> &'static str {
    let extension = path.extension().unwrap_or_default().to_ascii_lowercase();
    match extension.to_str().unwrap_or_default() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn encode(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("Reading {}", path.display()))?;
    Ok(data_uri(mime(path), &bytes))
}

/// First existing `<stem>.<image type>` in a folder.
fn find_image(folder: &Path, stem: &str) -> Option<PathBuf> {
    IMAGE_TYPES
        .iter()
        .map(|extension| folder.join(format!("{stem}.{extension}")))
        .find(|path| path.is_file())
}

/// Files with an extension, in name order.
fn files(folder: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|found| found.eq_ignore_ascii_case(extension))
        {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Drawing used when a page has no illustration.
fn placeholder_image(page: usize, title: &str) -> String {
    let title = escape(title);
    let svg = format!(
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 540">"##,
            r##"<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">"##,
            r##"<stop offset="0%" stop-color="#FFEAA7"/><stop offset="100%" stop-color="#FF9F5B"/>"##,
            r##"</linearGradient></defs>"##,
            r##"<rect width="800" height="540" rx="24" fill="url(#g)"/>"##,
            r##"<circle cx="660" cy="110" r="56" fill="#FFD93D"/>"##,
            r##"<text x="400" y="260" text-anchor="middle" font-family="system-ui,sans-serif" "##,
            r##"font-size="36" font-weight="800" fill="#1A0A1A">{title}</text>"##,
            r##"<text x="400" y="315" text-anchor="middle" font-family="system-ui,sans-serif" "##,
            r##"font-size="24" font-weight="700" fill="#4A2C1A">Página {page}</text>"##,
            "</svg>"
        ),
        title = title,
        page = page
    );
    data_uri("image/svg+xml", svg.as_bytes())
}

fn default_bubbles() -> Value {
    let pages = |texts: [&str; 10]| -> Value {
        let numbered = texts.iter().enumerate();
        Value::Object(
            numbered
                .map(|(index, text)| ((index + 1).to_string(), json!(text)))
                .collect(),
        )
    };
    json!({
        "pt": pages(["WOW!", "Olá!", "UOOOH!", "Tão grande!", "Olá!", "Giro!", "ZUUUM!", "Amigos!", "Lindo…", "★ FIM ★"]),
        "en": pages(["WOW!", "Hello!", "WHOA!", "So big!", "Hi!", "So cool!", "ZOOOM!", "Friends!", "Lovely…", "★ END ★"]),
        "de": pages(["WOW!", "Hallo!", "BOAH!", "So groß!", "Hi!", "Cool!", "ZUUUM!", "Freunde!", "Schön…", "★ ENDE ★"]),
    })
}

/// Metadata of a story. A missing `meta.json` leaves every field at its default.
pub fn read_meta(story: &Path) -> Result<Map<String, Value>> {
    let path = story.join("meta.json");
    if !path.is_file() {
        return Ok(Map::new());
    }
    match read_json(&path)? {
        Value::Object(meta) => Ok(meta),
        _ => anyhow::bail!("Expected a JSON object in {}", path.display()),
    }
}

fn read_narrative(path: &Path) -> Result<Map<String, Value>> {
    match read_json(path)? {
        Value::Object(narrative) => Ok(narrative),
        _ => anyhow::bail!("Expected a JSON object in {}", path.display()),
    }
}

/// A metadata field, ignoring empty values.
fn field<'a>(meta: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    meta.get(key).filter(|value| match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(items) => !items.is_empty(),
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::Bool(value) => *value,
    })
}

fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn text(meta: &Map<String, Value>, key: &str) -> Option<String> {
    field(meta, key).map(plain)
}

fn count_pages(narrative: &Map<String, Value>) -> usize {
    narrative
        .keys()
        .filter(|key| key.starts_with("page_"))
        .count()
}

/// Load the texts and media of a story folder.
pub fn load_story(folder: &Path) -> Result<Story> {
    let meta = read_meta(folder)?;
    let source = folder.join("narrative.json");
    ensure!(
        source.is_file(),
        "Missing narrative.json in {}",
        folder.display()
    );
    let portuguese = read_narrative(&source)?;
    let pages = count_pages(&portuguese);
    let mut narratives = Map::new();
    narratives.insert("pt".into(), Value::Object(portuguese));
    for lang in EXTRA_LANGUAGES {
        let path = folder.join(format!("narrative_{lang}.json"));
        if path.is_file() {
            narratives.insert(lang.into(), Value::Object(read_narrative(&path)?));
        }
    }
    let languages: Vec<String> = narratives.keys().cloned().collect();
    let default_lang = text(&meta, "default_lang").unwrap_or_else(|| "pt".into());
    ensure!(
        narratives.contains_key(&default_lang),
        "The default language {default_lang:?} of {} has no narrative",
        folder.display()
    );
    let name = folder_name(folder)?;
    let title = text(&meta, "title").unwrap_or_else(|| name.clone());

    let pictures = folder.join("images");
    let images = (1..=pages)
        .map(|page| match find_image(&pictures, &format!("p{page:02}")) {
            Some(path) => encode(&path),
            None => Ok(placeholder_image(page, &title)),
        })
        .collect::<Result<Vec<_>>>()?;
    let logo = match find_image(&pictures, "logo") {
        Some(path) => encode(&path)?,
        None => images.first().cloned().unwrap_or_default(),
    };

    let recordings = folder.join("audio");
    let mut audio = Map::new();
    for lang in &languages {
        let mut spoken = Map::new();
        for page in 1..=pages {
            let file = format!("p{page:02}.mp3");
            // Portuguese recordings may also live directly in `audio/`.
            let found = [
                Some(recordings.join(lang).join(&file)),
                (lang == "pt").then(|| recordings.join(&file)),
            ]
            .into_iter()
            .flatten()
            .find(|path| path.is_file());
            if let Some(path) = found {
                spoken.insert(page.to_string(), encode(&path)?.into());
            }
        }
        audio.insert(lang.clone(), Value::Object(spoken));
    }
    let music = files(&folder.join("music"), "mp3")?
        .iter()
        .map(|path| encode(path))
        .collect::<Result<_>>()?;

    let videos = folder.join("videos");
    let clips = files(&videos, "mp4")?;
    let montage = clips
        .iter()
        .find(|path| folder_name(path).is_ok_and(|name| name.contains("montage")))
        .or(clips.first());
    let video = montage.map(|path| encode(path)).transpose()?;
    let video_poster = match files(&videos, "gif")?.first() {
        Some(path) => encode(path)?,
        None => images
            .get(2)
            .or(images.first())
            .cloned()
            .unwrap_or_default(),
    };

    let titles = field(&meta, "titles").cloned().unwrap_or_else(|| {
        let same = languages
            .iter()
            .map(|lang| (lang.clone(), json!(title)))
            .collect();
        Value::Object(same)
    });
    let subtitles = field(&meta, "subtitle").cloned().unwrap_or_else(|| {
        json!({
            "pt": "Uma história interativa Pocket Fables",
            "en": "An interactive Pocket Fables story",
            "de": "Eine interaktive Pocket Fables Geschichte",
        })
    });
    Ok(Story {
        slug: text(&meta, "slug").unwrap_or(name),
        title,
        titles,
        subtitles,
        age_band: text(&meta, "age_band").unwrap_or_else(|| "5-7".into()),
        languages,
        default_lang,
        narratives,
        images,
        logo,
        audio,
        music,
        video,
        video_poster,
        bubbles: field(&meta, "comic_bubbles")
            .cloned()
            .unwrap_or_else(default_bubbles),
    })
}

/// Fill `{{NAME}}` marks in one pass, so inserted text is never read as a mark.
pub fn render<'a>(template: &str, value: impl Fn(&str) -> Option<&'a str>) -> Result<String> {
    let mut page = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        page.push_str(&rest[..start]);
        rest = &rest[start + 2..];
        let end = rest.find("}}").context("Unclosed template mark")?;
        let name = &rest[..end];
        page.push_str(value(name).with_context(|| format!("Unknown template mark {name}"))?);
        rest = &rest[end + 2..];
    }
    page.push_str(rest);
    Ok(page)
}

/// Writes `", "` and `": "` like the JSON of earlier releases.
struct Spaced;

impl Formatter for Spaced {
    fn begin_array_value<W: ?Sized + io::Write>(
        &mut self,
        out: &mut W,
        first: bool,
    ) -> io::Result<()> {
        out.write_all(if first { b"" } else { b", " })
    }
    fn begin_object_key<W: ?Sized + io::Write>(
        &mut self,
        out: &mut W,
        first: bool,
    ) -> io::Result<()> {
        out.write_all(if first { b"" } else { b", " })
    }
    fn begin_object_value<W: ?Sized + io::Write>(&mut self, out: &mut W) -> io::Result<()> {
        out.write_all(b": ")
    }
}

pub fn spaced_json(value: &impl Serialize) -> Result<String> {
    let mut bytes = Vec::new();
    value.serialize(&mut serde_json::Serializer::with_formatter(
        &mut bytes, Spaced,
    ))?;
    Ok(String::from_utf8(bytes)?)
}

fn favicon_tag() -> String {
    let icon = data_uri("image/png", FAVICON);
    format!(r#"<link rel="icon" type="image/png" sizes="64x64" href="{icon}">"#)
}

/// The text of a language in `{"pt": ..., "en": ...}`.
fn localized<'a>(texts: &'a Value, lang: &str) -> Option<&'a str> {
    texts[lang].as_str().filter(|text| !text.is_empty())
}

fn page_card(story: &Story, page: usize) -> String {
    let lang = &story.default_lang;
    let (background, accent) = PALETTES[(page - 1) % PALETTES.len()];
    let text = story.narratives[lang][format!("page_{page:02}")]
        .as_str()
        .unwrap_or_default();
    let sentences: Vec<_> = split_sentences(text)
        .iter()
        .enumerate()
        .map(|(index, sentence)| {
            let sentence = escape(sentence);
            format!(r#"<span class="sentence" data-s="{index}">{sentence}</span>"#)
        })
        .collect();
    let bubbles = match &story.bubbles[lang] {
        Value::Null => &story.bubbles["pt"],
        found => found,
    };
    format!(
        r#"<article class="page-card" id="page-{page}" data-page="{page}" style="--card-bg:{background};--card-accent:{accent};">
  <figure class="page-illustration-wrap" style="margin:0;">
    <img class="page-illustration-img" src="{image}" alt="Ilustração da página {page}" decoding="async" loading="{loading}">
    <span class="overlay-light-leak" aria-hidden="true"></span>
    <span class="page-num-badge" data-i18n-aria="page_num" data-page-num="{page}" aria-label="Página {page} de {pages}">{page}</span>
    <span class="comic-bubble" aria-hidden="true">{bubble}</span>
  </figure>
  <div class="page-text-wrap">
    <p class="page-text" id="page-text-{page}">{sentences}</p>
    <button class="page-play-chip" type="button" data-page="{page}" data-i18n="listen_page">🔊 Ouvir página</button>
  </div>
</article>"#,
        image = story.images[page - 1],
        loading = if page <= 2 { "eager" } else { "lazy" },
        pages = story.images.len(),
        bubble = escape(localized(bubbles, &page.to_string()).unwrap_or_default()),
        sentences = sentences.join(" "),
    )
}

fn video_section(story: &Story, shelf: &str) -> String {
    let Some(video) = &story.video else {
        return String::new();
    };
    format!(
        r#"
<section class="video-montage" aria-labelledby="video-heading">
  <h2 id="video-heading" class="video-montage__title" data-i18n="video_title">★ Vídeo: a Estrela em movimento! ★</h2>
  <p class="video-montage__sub" data-i18n="video_sub">Carrega no botão para ver a Estrela a voar pela cidade dos comboios.</p>
  <div class="video-montage__actions">
    <button id="video-btn" class="cta-btn cta-btn--primary" type="button" data-i18n="watch_video">▶ Ver a Estrela em movimento</button>
    <a href="{shelf}" class="cta-btn" data-i18n="back_full">↩ Voltar à prateleira</a>
  </div>
  <video id="video-frame" class="video-player" controls playsinline preload="none" poster="{poster}">
    <source src="{video}" type="video/mp4">
  </video>
</section>"#,
        poster = story.video_poster,
    )
}

/// Render a complete book. `shelf_href` is where "back to the shelf" leads.
pub fn render_book(story: &Story, shelf_href: &str) -> Result<String> {
    let lang = story.default_lang.as_str();
    let pages = story.images.len();
    let title = escape(localized(&story.titles, lang).unwrap_or(&story.title));
    let subtitle = escape(localized(&story.subtitles, lang).unwrap_or_default());
    let opening: String = story.narratives[lang]["page_01"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .take(160)
        .collect();
    let shelf = escape(shelf_href);
    let rail: String = (1..=pages)
        .map(|page| {
            format!(
                r#"<button class="side-rail-btn" type="button" data-page-target="{page}" data-i18n-aria="rail_btn" aria-label="Ir para página {page}">{page:02}</button>"#
            )
        })
        .collect();
    let languages: String = story
        .languages
        .iter()
        .map(|code| {
            let current = code == lang;
            format!(
                r#"<button class="lang-btn{}" type="button" data-lang="{}" aria-pressed="{current}">{}</button>"#,
                if current { " active" } else { "" },
                escape(code),
                escape(&code.to_uppercase()),
            )
        })
        .collect();
    let cards: String = (1..=pages).map(|page| page_card(story, page)).collect();
    // Illustrations are already in the page; the script needs the rest once.
    let data = json!({
        "slug": story.slug,
        "title": story.title,
        "titles": story.titles,
        "subtitles": story.subtitles,
        "default_lang": lang,
        "languages": story.languages,
        "page_count": pages,
        "narratives": story.narratives,
        "audio": story.audio,
        "music": story.music,
        "bubbles": story.bubbles,
    });
    // "</" would end the script element early.
    let data = spaced_json(&data)?.replace("</", "<\\/");
    let wasm = STANDARD.encode(READER);
    let script = render(BRIDGE, |name| (name == "READER_WASM").then_some(&wasm))?;
    let favicon = favicon_tag();
    let description = escape(&opening);
    let age_band = escape(&story.age_band);
    let video = video_section(story, &shelf);
    render(BOOK, |name| {
        Some(match name {
            "AGE_BAND" => &age_band,
            "CSS" => BOOK_CSS,
            "DESCRIPTION" => &description,
            "FAVICON" => &favicon,
            "LANGUAGES" => &languages,
            "LOGO" => &story.logo,
            "PAGES" => &cards,
            "RAIL" => &rail,
            "READER_JS" => &script,
            "SHELF_HREF" => &shelf,
            "STORY_JSON" => &data,
            "SUBTITLE" => &subtitle,
            "TITLE" => &title,
            "VIDEO" => &video,
            _ => return None,
        })
    })
}

/// Build the book of a story folder and return its size in bytes.
pub fn build_book(story: &Path, output: &Path, shelf_href: &str) -> Result<u64> {
    let page = render_book(&load_story(story)?, shelf_href)?;
    paths::write(output, &page)?;
    Ok(page.len() as u64)
}

fn shelf_card(folder: &Path) -> Result<String> {
    let meta = read_meta(folder)?;
    let name = folder_name(folder)?;
    let title = escape(&text(&meta, "title").unwrap_or_else(|| name.clone()));
    let pages = match text(&meta, "pages") {
        Some(pages) => pages,
        None => count_pages(&read_narrative(&folder.join("narrative.json"))?).to_string(),
    };
    let languages = match field(&meta, "languages") {
        Some(Value::Array(codes)) => codes
            .iter()
            .map(|code| plain(code).to_uppercase())
            .collect::<Vec<_>>()
            .join(", "),
        _ => "PT".into(),
    };
    let images = folder.join("images");
    let cover = ["logo.jpg", "logo.png", "p01.jpg"]
        .iter()
        .map(|file| images.join(file))
        .find(|path| path.is_file());
    let thumbnail = match cover {
        Some(path) => encode(&path)?,
        None => placeholder_image(1, &title),
    };
    Ok(format!(
        r#"<a class="story-card" href="{href}">
  <div class="story-thumb-wrap">
    <img class="story-thumb" src="{thumbnail}" alt="Capa: {title}">
    <span class="story-badge">{age} anos</span>
  </div>
  <div class="story-body">
    <h2 class="story-title">{title}</h2>
    <p class="story-meta">{pages} páginas · {languages} · Offline</p>
    <span class="story-cta">📖 Ler agora</span>
  </div>
</a>"#,
        href = escape(&format!("{name}/book.html")),
        age = escape(&text(&meta, "age_band").unwrap_or_else(|| "5-7".into())),
        languages = escape(&languages),
    ))
}

pub fn render_shelf(stories: &Path) -> Result<String> {
    let cards = paths::story_dirs(stories)?
        .iter()
        .map(|folder| shelf_card(folder))
        .collect::<Result<String>>()?;
    let favicon = favicon_tag();
    render(SHELF, |name| {
        Some(match name {
            "FAVICON" => &favicon,
            "STORIES" => &cards,
            "VERSION" => VERSION,
            _ => return None,
        })
    })
}

/// Write `index.html` next to the stories and return its path.
pub fn build_shelf(stories: &Path) -> Result<PathBuf> {
    let output = stories.join("index.html");
    paths::write(&output, render_shelf(stories)?)?;
    Ok(output)
}

/// File name of the shareable book, from `download_name` or the folder name.
pub fn download_name(story: &Path) -> Result<String> {
    let name = match text(&read_meta(story)?, "download_name") {
        Some(name) => name,
        None => format!("{}.html", folder_name(story)?),
    };
    ensure!(
        !name.contains(['/', '\\', ':']) && name.ends_with(".html"),
        "Invalid download_name in {}: {name:?}",
        story.join("meta.json").display()
    );
    Ok(name)
}
