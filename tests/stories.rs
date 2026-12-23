//! Books, shelf and site built from small stories, and the real story.
use pocket_fables::{VERSION, builder, paths, site};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

const STORY: &str = "stories/2026-06-30_estrela-voou";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn save(path: PathBuf, value: Value) {
    paths::write(&path, value.to_string()).unwrap();
}

fn demo(stories: &Path) -> PathBuf {
    let story = stories.join("demo-story");
    save(
        story.join("narrative.json"),
        json!({"page_01": "Olá <mundo>! Que dia bonito.", "page_02": "Fim </script>{{TITLE}}."}),
    );
    save(
        story.join("narrative_en.json"),
        json!({"page_01": "Hello world! What a nice day.", "page_02": "The end."}),
    );
    save(
        story.join("meta.json"),
        json!({"title": "Demo & Story", "languages": ["pt", "en"], "age_band": "4-6",
               "download_name": "demo.html"}),
    );
    paths::write(&story.join("audio/pt/p01.mp3"), b"ID3PT".repeat(20)).unwrap();
    paths::write(&story.join("audio/en/p01.mp3"), b"ID3EN".repeat(20)).unwrap();
    // Older stories keep the Portuguese recordings directly in audio/.
    paths::write(&story.join("audio/p02.mp3"), b"ID3P2".repeat(20)).unwrap();
    story
}

#[test]
fn small_story_becomes_one_safe_standalone_file() {
    let temp = tempfile::tempdir().unwrap();
    let story = demo(temp.path());
    let output = temp.path().join("out/book.html");
    let size = builder::build_book(&story, &output, "../a\"b.html").unwrap();
    let page = fs::read_to_string(&output).unwrap();
    assert_eq!(size, page.len() as u64);

    let local = page.replace("http://www.w3.org/2000/svg", "");
    assert!(!local.contains("http://") && !local.contains("https://"));
    for absent in [
        "fetch(",
        "manifest.webmanifest",
        "serviceWorker",
        "apple-touch-icon",
        "data-audio=",
        "<svg class=\"overlay-light-leak\"",
    ] {
        assert!(!page.contains(absent), "{absent}");
    }
    for present in [
        "<meta name=\"theme-color\"",
        "<meta name=\"color-scheme\" content=\"light\">",
        "<title>Demo &amp; Story</title>",
        "Olá &lt;mundo&gt;!",
        "href=\"../a&quot;b.html\"",
        "Fim &lt;/script&gt;{{TITLE}}.",
        "Fim <\\/script>{{TITLE}}.",
        "<span class=\"overlay-light-leak\" aria-hidden=\"true\"></span>",
        "data:image/svg+xml;base64,",
        "AGFzbQ",
    ] {
        assert!(page.contains(present), "{present}");
    }
    assert_eq!(page.matches("data-page-target=\"1\"").count(), 1);
    assert_eq!(page.matches("data:audio/mpeg;base64,").count(), 3);
    assert_eq!(page.matches("</script>").count(), 3);
    let leak = page.split(".overlay-light-leak {").nth(1).unwrap();
    let leak = leak.split('}').next().unwrap();
    assert!(leak.contains("linear-gradient(90deg") && !leak.contains("mix-blend-mode:"));

    let shelf = builder::render_shelf(temp.path()).unwrap();
    assert!(shelf.contains("Demo &amp; Story") && shelf.contains("demo-story/book.html"));
    assert!(shelf.contains("2 páginas · PT, EN"));
}

#[test]
fn incomplete_stories_are_explained() {
    let temp = tempfile::tempdir().unwrap();
    let error = |story: &Path| builder::load_story(story).unwrap_err().to_string();
    assert!(error(temp.path()).contains("Missing narrative.json"));
    save(temp.path().join("narrative.json"), json!([]));
    assert!(error(temp.path()).contains("Expected a JSON object"));
    save(
        temp.path().join("narrative.json"),
        json!({"page_01": "Olá."}),
    );
    save(temp.path().join("meta.json"), json!({"default_lang": "fr"}));
    assert!(error(temp.path()).contains("has no narrative"));
}

#[test]
fn real_story_keeps_its_contents_without_duplicates() {
    let folder = root().join(STORY);
    let story = builder::load_story(&folder).unwrap();
    assert_eq!(story.languages, ["pt", "en", "de"]);
    assert_eq!((story.images.len(), story.music.len()), (10, 2));
    for lang in &story.languages {
        assert_eq!(story.audio[lang].as_object().unwrap().len(), 10, "{lang}");
    }
    assert!(
        story
            .video
            .as_ref()
            .unwrap()
            .starts_with("data:video/mp4;base64,")
    );
    let page = builder::render_book(&story, "../index.html").unwrap();
    assert_eq!(page.matches("data:image/jpeg;base64,").count(), 11);
    assert_eq!(page.matches("data:audio/mpeg;base64,").count(), 32);
    assert_eq!(page.matches("data:video/mp4;base64,").count(), 1);
}

/// The migration must not touch the sources of the published story.
#[test]
fn real_story_sources_are_unchanged() {
    let folder = root().join(STORY);
    let list = fs::read_to_string(root().join("tests/story-sources.sha256")).unwrap();
    let mut count = 0;
    for line in list.lines() {
        let (expected, name) = line.split_once("  ").unwrap();
        let digest: String = Sha256::digest(fs::read(folder.join(name)).unwrap())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(digest, expected, "{name}");
        count += 1;
    }
    assert!(count > 45, "{count} sources");
}

#[test]
fn committed_shelf_is_current() {
    let stories = root().join("stories");
    let shelf = fs::read_to_string(stories.join("index.html")).unwrap();
    assert!(
        shelf == builder::render_shelf(&stories).unwrap(),
        "Run: cargo run -- build-shelf"
    );
    assert!(shelf.contains(&format!("v{VERSION}")));
}

#[test]
fn site_adds_the_app_only_to_its_copies() {
    let temp = tempfile::tempdir().unwrap();
    let stories = temp.path().join("stories");
    let story = demo(&stories);
    let output = temp.path().join("site");
    site::build(&output, &stories, true).unwrap();
    assert_eq!(site::check(&output).unwrap(), Vec::<String>::new());
    let read = |name: &str| fs::read_to_string(output.join(name)).unwrap();

    let shelf = read("index.html");
    assert!(shelf.contains(r#"<link rel="manifest" href="manifest.webmanifest">"#));
    assert!(shelf.contains("navigator.serviceWorker.register('sw.js', { scope: './' })"));
    let book = read("demo-story/book.html");
    assert!(book.contains(r#"<link rel="manifest" href="../manifest.webmanifest">"#));
    assert!(book.contains("navigator.serviceWorker.register('../sw.js', { scope: '../' })"));
    assert!(book.contains(r#"href="../icons/apple-touch-icon.png""#));
    let worker = read("sw.js");
    assert!(worker.contains(&format!("const CACHE = 'pocket-fables-v{VERSION}-")));
    assert!(worker.contains("\"./index.html\"") && !worker.contains("{{"));
    assert!(output.join(".nojekyll").is_file());
    let standalone = fs::read_to_string(story.join("book.html")).unwrap();
    assert!(!standalone.contains("manifest.webmanifest") && !standalone.contains("serviceWorker"));

    // The same content gives the same cache; new content gives another one.
    site::build(&output, &stories, true).unwrap();
    assert_eq!(read("sw.js"), worker);
    save(
        story.join("narrative.json"),
        json!({"page_01": "Outra história."}),
    );
    site::build(&output, &stories, false).unwrap();
    assert_eq!(read("sw.js"), worker, "existing books are reused");
    site::build(&output, &stories, true).unwrap();
    assert_ne!(read("sw.js"), worker);

    fs::write(
        output.join("index.html"),
        r#"<img src="https://example.com/a.png">"#,
    )
    .unwrap();
    fs::remove_file(output.join("icons/icon-192.png")).unwrap();
    assert_eq!(site::check(&output).unwrap().len(), 2);
}

#[test]
fn site_never_empties_an_unrelated_folder() {
    let temp = tempfile::tempdir().unwrap();
    let stories = temp.path().join("stories");
    demo(&stories);
    let documents = temp.path().join("documents");
    paths::write(&documents.join("letter.txt"), "keep").unwrap();
    assert!(site::build(&documents, &stories, true).is_err());
    assert!(documents.join("letter.txt").is_file());
}

#[test]
fn manifest_makes_the_shelf_installable() {
    let manifest = site::manifest();
    assert_eq!(manifest["display"], "standalone");
    assert_eq!(
        (&manifest["start_url"], &manifest["scope"]),
        (&json!("./"), &json!("./"))
    );
    assert_eq!(manifest["lang"], "pt-PT");
    let icons = manifest["icons"].as_array().unwrap();
    for (size, purpose) in [
        ("192x192", "any"),
        ("512x512", "any"),
        ("512x512", "maskable"),
    ] {
        assert!(
            icons
                .iter()
                .any(|icon| icon["sizes"] == size && icon["purpose"] == purpose)
        );
    }
}

#[test]
fn download_names_are_safe_and_match_the_readme() {
    let temp = tempfile::tempdir().unwrap();
    let story = demo(temp.path());
    assert_eq!(builder::download_name(&story).unwrap(), "demo.html");
    for name in ["../evil.html", "a\\b.html", "c:evil.html", "book.exe"] {
        save(story.join("meta.json"), json!({"download_name": name}));
        assert!(builder::download_name(&story).is_err(), "{name}");
    }
    save(story.join("meta.json"), json!({}));
    assert_eq!(builder::download_name(&story).unwrap(), "demo-story.html");

    let name = builder::download_name(&root().join(STORY)).unwrap();
    assert_eq!(name, "estrela-e-a-cidade-dos-comboios.html");
    let readme = fs::read_to_string(root().join("README.md")).unwrap();
    assert!(readme.contains(&format!("releases/latest/download/{name}")));
}
