//! Installable web site for GitHub Pages.
//!
//! Only these copies of the shelf and books reference the manifest, icons and
//! service worker. The book that people download stays a standalone file.
use crate::{
    VERSION,
    builder::{build_book, build_shelf, render, spaced_json},
    paths::{self, folder_name},
};
use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use walkdir::WalkDir;

const WORKER: &str = include_str!("../web/sw.js");
pub const ICONS: [(&str, &[u8]); 4] = [
    ("icon-192.png", include_bytes!("../web/icons/icon-192.png")),
    ("icon-512.png", include_bytes!("../web/icons/icon-512.png")),
    (
        "icon-maskable-512.png",
        include_bytes!("../web/icons/icon-maskable-512.png"),
    ),
    (
        "apple-touch-icon.png",
        include_bytes!("../web/icons/apple-touch-icon.png"),
    ),
];
const HEAD_MARK: &str = "<!-- PWA-HEAD -->";
const BODY_MARK: &str = "<!-- PWA-BODY -->";

pub fn manifest() -> Value {
    json!({
        "id": "./",
        "name": "Pocket Fables — Histórias da Estrela",
        "short_name": "Pocket Fables",
        "description": "Livros de histórias ilustrados e narrados para crianças, em português, inglês e alemão. Funcionam sem internet depois de abertos uma vez.",
        "lang": "pt-PT",
        "dir": "ltr",
        "start_url": "./",
        "scope": "./",
        "display": "standalone",
        "orientation": "any",
        "background_color": "#FFD93D",
        "theme_color": "#FFD93D",
        "categories": ["books", "kids", "education"],
        "icons": [
            {"src": "icons/icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any"},
            {"src": "icons/icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any"},
            {"src": "icons/icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"},
        ],
    })
}

fn head_tags(prefix: &str) -> String {
    format!(
        r#"<link rel="manifest" href="{prefix}manifest.webmanifest">
<link rel="apple-touch-icon" href="{prefix}icons/apple-touch-icon.png">
<meta name="mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-title" content="Pocket Fables">
<meta name="apple-mobile-web-app-status-bar-style" content="default">
"#
    )
}

/// Service workers need a secure context: HTTPS or a loopback host.
fn register_script(prefix: &str) -> String {
    let scope = if prefix.is_empty() { "./" } else { prefix };
    format!(
        "<script>
if ('serviceWorker' in navigator && (location.protocol === 'https:' ||
    location.hostname === 'localhost' || location.hostname === '127.0.0.1')) {{
  window.addEventListener('load', function () {{
    navigator.serviceWorker.register('{prefix}sw.js', {{ scope: '{scope}' }}).catch(function () {{}});
  }});
}}
</script>
"
    )
}

/// Add the app tags to a page that lives `prefix` away from the site root.
fn installable(page: &str, prefix: &str) -> Result<String> {
    let after = |page: &str, mark: &str, tags: String| -> Result<String> {
        let at = page
            .find(mark)
            .with_context(|| format!("The page has no {mark} mark"))?
            + mark.len();
        Ok(format!("{}\n{tags}{}", &page[..at], &page[at..]))
    };
    let page = after(page, HEAD_MARK, head_tags(prefix))?;
    after(&page, BODY_MARK, register_script(prefix))
}

/// Refuse to empty a folder that does not look like an earlier site build.
fn clear(output: &Path) -> Result<()> {
    if !output.exists() {
        return Ok(());
    }
    let empty = output.is_dir() && fs::read_dir(output)?.next().is_none();
    ensure!(
        empty || output.join("sw.js").is_file() && output.join("manifest.webmanifest").is_file(),
        "{} already exists and is not a site build. Choose another folder.",
        output.display()
    );
    fs::remove_dir_all(output)?;
    Ok(())
}

/// Build the site into `output`. Without `rebuild`, existing books are reused.
pub fn build(output: &Path, stories: &Path, rebuild: bool) -> Result<()> {
    clear(output)?;
    let mut content = Sha256::new();
    let mut add = |name: &str, bytes: &[u8]| -> Result<()> {
        content.update(name);
        content.update(bytes);
        paths::write(&output.join(name), bytes)
    };
    for folder in paths::story_dirs(stories)? {
        let book = folder.join("book.html");
        if rebuild || !book.is_file() {
            build_book(&folder, &book, "../index.html")?;
        }
        let page = installable(&fs::read_to_string(&book)?, "../")?;
        add(
            &format!("{}/book.html", folder_name(&folder)?),
            page.as_bytes(),
        )?;
    }
    let shelf = if rebuild {
        build_shelf(stories)?
    } else {
        stories.join("index.html")
    };
    add(
        "index.html",
        installable(&fs::read_to_string(shelf)?, "")?.as_bytes(),
    )?;
    for (name, bytes) in ICONS {
        add(&format!("icons/{name}"), bytes)?;
    }
    let manifest = serde_json::to_string_pretty(&manifest())? + "\n";
    add("manifest.webmanifest", manifest.as_bytes())?;

    let shell: Vec<_> = ["./", "./index.html", "./manifest.webmanifest"]
        .into_iter()
        .map(String::from)
        .chain(ICONS.iter().map(|(name, _)| format!("./icons/{name}")))
        .collect();
    let shell = spaced_json(&shell)?;
    // The content makes every deployment a new cache, even within one version.
    let digest: String = content
        .finalize()
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let cache = format!("pocket-fables-v{VERSION}-{digest}");
    let worker = render(WORKER, |name| {
        Some(match name {
            "CACHE" => &cache,
            "SHELL" => &shell,
            _ => return None,
        })
    })?;
    paths::write(&output.join("sw.js"), worker)?;
    paths::write(&output.join(".nojekyll"), "")
}

/// Problems that would stop a built site from being installed or read offline.
pub fn check(output: &Path) -> Result<Vec<String>> {
    let external = Regex::new(
        r#"(?i)(?:\bsrc\s*=\s*"|<link[^>]*\bhref\s*=\s*"|@import\s+(?:url\()?["']?|url\(["']?)((?:https?:)?//[^"')\s]+)"#,
    )?;
    let mut problems = Vec::new();
    for entry in WalkDir::new(output).sort_by_file_name() {
        let entry = entry?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            for found in external.captures_iter(&fs::read_to_string(path)?) {
                problems.push(format!("{} loads {}", path.display(), &found[1]));
            }
        }
    }
    let manifest = paths::read_json(&output.join("manifest.webmanifest"))?;
    let icons = manifest["icons"].as_array().into_iter().flatten();
    for name in icons
        .filter_map(|icon| icon["src"].as_str())
        .chain(["index.html", "sw.js"])
    {
        if !output.join(name).is_file() {
            problems.push(format!("Missing {name}"));
        }
    }
    Ok(problems)
}
