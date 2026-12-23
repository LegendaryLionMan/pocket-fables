//! Browser checks of the finished books, shelf and installable site.
use crate::{
    browser::{Browser, Screen, file_url},
    builder::build_book,
    paths::{self, Paths},
    server, site,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::Instant,
};

const STORY: &str = "2026-06-30_estrela-voou";
/// Browsers open at once. Each one holds a 46 MB book.
const PARALLEL: usize = 4;
const READY: &str = "document.documentElement?.dataset.reader === 'ready'";
const OVERFLOW: &str = "document.documentElement.scrollWidth <= window.innerWidth";
const CURRENT_PAGE: &str =
    "Number(document.querySelector('.side-rail-btn.active').dataset.pageTarget)";
const PLAYING: &str =
    "[...document.querySelectorAll('audio, video')].filter(m => !m.paused).map(m => m.id).join()";
const NARRATION: &str = "document.getElementById('narration')";

/// Width, height and whether a page shows text beside its picture.
const SCREENS: [(u32, u32, bool); 10] = [
    (360, 800, false),
    (390, 844, false),
    (412, 915, false),
    (844, 390, true),
    (768, 1024, false),
    (1024, 768, true),
    (1280, 800, true),
    (1366, 768, true),
    (1440, 900, true),
    (1920, 1080, true),
];

struct Site {
    url: String,
    stories: PathBuf,
}

impl Site {
    fn book(&self) -> String {
        format!("{}/{STORY}/book.html", self.url)
    }

    fn open_book(&self, screen: Screen) -> Result<Browser> {
        let mut browser = Browser::launch(screen)?;
        browser.open(&self.book())?;
        browser.until(READY)?;
        Ok(browser)
    }
}

type Check = Box<dyn Fn(&Site) -> Result<()> + Send + Sync>;

fn check(run: impl Fn(&Site) -> Result<()> + Send + Sync + 'static) -> Check {
    Box::new(run)
}

fn rail(page: usize) -> String {
    format!(".side-rail-btn[data-page-target=\"{page}\"]")
}

fn language(code: &str) -> String {
    format!(".lang-btn[data-lang=\"{code}\"]")
}

fn is_page(page: usize) -> String {
    format!("{CURRENT_PAGE} === {page}")
}

fn has_class(id: &str, class: &str) -> String {
    format!("document.getElementById('{id}').classList.contains('{class}')")
}

fn layout(site: &Site, width: u32, height: u32, spread: bool) -> Result<()> {
    let mut browser = site.open_book(Screen {
        touch: width < 1280,
        ..Screen::new(width, height)
    })?;
    // The cover grows from 96% to 100% while it appears.
    browser.pause(900);
    browser.check(OVERFLOW)?;
    browser.check(
        "(() => { const bar = document.querySelector('.bottom-bar').getBoundingClientRect();
          const rail = document.querySelector('.side-rail').getBoundingClientRect();
          return bar.height <= 90 && bar.bottom <= innerHeight + 2 && rail.bottom <= bar.top + 1; })()",
    )?;
    let columns = if spread { 2 } else { 1 };
    browser.check(&format!(
        "getComputedStyle(document.querySelector('.page-card')).gridTemplateColumns.split(' ').length === {columns}"
    ))?;
    let small = browser.eval(
        "[...document.querySelectorAll('button, a[href], [role=slider]')]
           .filter(e => !e.matches('.side-rail-btn, .skip-link') && getComputedStyle(e).display !== 'none')
           .map(e => [e.id || e.className, e.getBoundingClientRect()])
           .filter(([, b]) => b.width > 0 && (b.width < 43.5 || b.height < 43.5))
           .map(([name, b]) => `${name} ${b.width}x${b.height}`)",
    )?;
    ensure!(small == json!([]), "Targets under 44 px: {small}");

    browser.click("#cover-logo-btn")?;
    browser.check(&has_class("cover", "firing"))?;
    for (code, title, text) in [
        ("en", "City of Trains", "Once upon a time"),
        ("de", "Stadt der Züge", "Es war einmal"),
        ("pt", "Cidade dos Comboios", ""),
    ] {
        browser.click(&language(code))?;
        browser.check(&format!(
            "document.getElementById('title').textContent.includes('{title}')
             && document.title.includes('{title}')
             && document.getElementById('page-text-1').textContent.includes('{text}')"
        ))?;
        browser.check(OVERFLOW)?;
    }

    browser.click(&rail(10))?;
    browser.check(&has_class("starfield", "visible"))?;
    browser.check(
        "document.body.classList.contains('page-bg-10')
         && document.querySelectorAll('.starfield').length === 1",
    )?;
    let marked = "document.querySelectorAll('.sentence.sent-active').length";
    browser.pause(700);
    browser.click(".mode-btn[data-mode=let-me-read]")?;
    browser.check(&format!("{marked} === 0"))?;
    browser.click(".mode-btn[data-mode=read-to-me]")?;
    browser.check(&format!("{marked} === 1"))?;

    browser.click("#music-btn")?;
    browser.check(&has_class("music-btn", "active"))?;
    browser.click("#music-btn")?;
    browser.click("#video-btn")?;
    browser.check(&has_class("video-frame", "open"))?;
    browser.click("#video-btn")?;
    browser.click("#celebrate-btn")?;
    browser.check("document.querySelectorAll('#confetti span').length === 80")?;

    let left = "document.getElementById('sticker').getBoundingClientRect().left";
    browser.eval(
        "document.getElementById('sticker').scrollIntoView({block: 'center', behavior: 'instant'})",
    )?;
    let before = browser.number(left)?;
    browser.drag("#sticker", (40.0, 20.0))?;
    browser.until(&format!("{left} - {before} > 25"))?;
    browser.no_errors()
}

fn keyboard(site: &Site) -> Result<()> {
    let mut browser = site.open_book(Screen::new(1280, 800))?;
    let focus = |selector: &str| format!("document.querySelector('{selector}').focus()");
    // Space on a focused button presses it and leaves the narration alone.
    browser.eval(&focus(".lang-btn[data-lang=en]"))?;
    browser.key("Space")?;
    browser.check("document.documentElement.lang === 'en'")?;
    browser.check(&format!("{NARRATION}.paused"))?;
    browser.click(&language("pt"))?;

    browser.click(&rail(2))?;
    browser.until(&format!("{NARRATION}.duration > 5"))?;
    browser.eval(&focus("#progress-wrap"))?;
    browser.key("ArrowRight")?;
    browser.until(&format!("Math.round({NARRATION}.currentTime) === 5"))?;
    browser.check(&is_page(2))?;
    browser.key("End")?;
    browser.check(
        "document.getElementById('progress-wrap').getAttribute('aria-valuenow') === '100'",
    )?;

    // Outside a control the same keys turn pages.
    browser.eval("document.activeElement.blur()")?;
    browser.key("ArrowRight")?;
    browser.check(&is_page(3))?;
    browser.key("End")?;
    browser.check(&is_page(10))?;
    browser.key("Home")?;
    browser.check(&is_page(1))?;

    let ended = format!("{NARRATION}.dispatchEvent(new Event('ended'))");
    browser.click(&rail(3))?;
    browser.eval(&ended)?;
    browser.until(&is_page(4))?;
    // Changing the mode during the pause cancels the page turn.
    browser.click(&rail(3))?;
    browser.eval(&format!(
        "{ended}; document.querySelector('.mode-btn[data-mode=let-me-read]').click()"
    ))?;
    browser.pause(900);
    browser.check(&is_page(3))?;

    // Every focused control shows a ring.
    browser.eval("scrollTo({top: 0, behavior: 'instant'}); document.activeElement.blur()")?;
    for _ in 0..24 {
        browser.key("Tab")?;
        browser.check(
            "(() => { const e = document.activeElement;
              if (e === document.body) return true;
              const ring = getComputedStyle(e.querySelector('.progress-track') || e);
              if (ring.outlineStyle === 'auto' || ring.outlineStyle !== 'none' && parseFloat(ring.outlineWidth) >= 2) return true;
              throw Error('No focus ring: ' + e.outerHTML.slice(0, 200)); })()",
        )?;
    }
    browser.no_errors()
}

/// Reading aloud: pages, languages, pauses, music and video share one voice.
fn playback(site: &Site) -> Result<()> {
    let mut browser = site.open_book(Screen::new(390, 844))?;
    let advancing = |browser: &mut Browser| -> Result<()> {
        let now = browser.number(&format!("{NARRATION}.currentTime"))?;
        browser.until(&format!("{NARRATION}.currentTime > {now} + 0.2"))
    };
    browser.click("#play-btn")?;
    advancing(&mut browser)?;
    browser.check(&format!("{PLAYING} === 'narration'"))?;
    browser.check("document.getElementById('play-btn').dataset.state === 'playing'")?;

    browser.click("#play-btn")?;
    let paused = browser.number(&format!("{NARRATION}.currentTime"))?;
    browser.pause(200);
    browser.check(&format!(
        "{NARRATION}.paused && {NARRATION}.currentTime === {paused}"
    ))?;
    browser.click("#play-btn")?;
    advancing(&mut browser)?;
    browser.check(&format!("{NARRATION}.currentTime > {paused}"))?;

    // The end of a page starts the next one.
    browser.eval(&format!(
        "{NARRATION}.currentTime = {NARRATION}.duration - 0.2"
    ))?;
    browser.until(&is_page(2))?;
    browser.until(&format!("!{NARRATION}.paused"))?;
    advancing(&mut browser)?;
    browser.check("document.querySelector('.side-rail-btn').dataset.done === '1'")?;

    // A new language keeps the page and waits for the child.
    browser.click(&language("de"))?;
    browser.check(&is_page(2))?;
    browser.check(&format!(
        "{PLAYING} === '' && {NARRATION}.currentTime === 0"
    ))?;
    browser.check(&format!("{NARRATION}.src === __STORY__.audio.de[2]"))?;
    browser.click("#play-btn")?;
    advancing(&mut browser)?;

    browser.click("#music-btn")?;
    browser.until(&format!("{PLAYING} === 'narration,music'"))?;
    browser.check("document.getElementById('music').volume < 0.4")?;
    browser.click(".page-play-chip[data-page=\"5\"]")?;
    browser.check(&is_page(5))?;
    browser.until(&format!("{PLAYING} === 'narration,music'"))?;
    browser.click("#video-btn")?;
    browser.check(&format!("{NARRATION}.paused"))?;
    browser.click("#play-btn")?;
    browser.until(&format!("{PLAYING} === 'narration,music'"))?;
    browser.click("#music-btn")?;
    browser.until(&format!("{PLAYING} === 'narration'"))?;
    browser.no_errors()
}

fn all_visible(selector: &str) -> String {
    format!(
        "[...document.querySelectorAll('{selector}')].every(e => getComputedStyle(e).opacity === '1')"
    )
}

fn accessibility(site: &Site) -> Result<()> {
    let mut browser = site.open_book(Screen {
        reduced_motion: true,
        more_contrast: true,
        ..Screen::new(390, 844)
    })?;
    browser.check(&all_visible(".page-card, .end-card, .video-montage"))?;
    browser.check("matchMedia('(prefers-contrast: more)').matches")?;
    let weak = browser.eval(
        r#"(() => {
          const rgb = text => (text.match(/[\d.]+/g) || []).map(Number);
          const light = ([r, g, b]) => [r, g, b].map(v => v / 255)
            .map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4)
            .reduce((sum, v, i) => sum + v * [.2126, .7152, .0722][i], 0);
          const weak = [];
          for (const e of document.querySelectorAll('.page-text, .page-play-chip, .mode-btn, .lang-btn, .cta-btn, .end-card p, .time-readout, .side-rail-btn')) {
            let back = e;
            while (back && (rgb(getComputedStyle(back).backgroundColor)[3] === 0 && getComputedStyle(back).backgroundImage === 'none')) back = back.parentElement;
            if (!back || getComputedStyle(back).backgroundImage !== 'none') continue;
            const pair = [light(rgb(getComputedStyle(e).color)), light(rgb(getComputedStyle(back).backgroundColor))].sort((a, b) => b - a);
            const ratio = (pair[0] + .05) / (pair[1] + .05);
            if (ratio < 4.5) weak.push(`${e.className} ${ratio.toFixed(2)}`);
          }
          return [...new Set(weak)];
        })()"#,
    )?;
    ensure!(weak == json!([]), "Contrast under 4.5:1: {weak}");
    browser.no_errors()?;

    let mut browser = site.open_book(Screen::new(1280, 800))?;
    browser.media("print")?;
    browser.check(&all_visible(".page-card, .end-card"))?;
    browser.check("getComputedStyle(document.querySelector('.bottom-bar')).display === 'none'")?;
    let pdf = browser.pdf()?;
    let sheets = pdf
        .windows(11)
        .filter(|bytes| bytes.starts_with(b"/Type /Page") && !bytes.ends_with(b"s"))
        .count();
    let sheets = sheets
        - pdf
            .windows(12)
            .filter(|bytes| *bytes == b"/Type /Pages")
            .count();
    ensure!(
        (11..=13).contains(&sheets),
        "Expected the cover, 10 pages and the ending on paper, got {sheets} sheets"
    );
    browser.no_errors()
}

/// The shared file works from disk without any connection.
fn standalone(site: &Site) -> Result<()> {
    let folder = tempfile::tempdir()?;
    let book = folder.path().join("estrela-e-a-cidade-dos-comboios.html");
    fs::copy(site.stories.join(STORY).join("book.html"), &book)?;
    let mut browser = Browser::launch(Screen::new(768, 1024))?;
    browser.go_offline()?;
    let address = file_url(&book)?;
    browser.open(&address)?;
    browser.until(READY)?;
    browser.until(
        "[...document.images].forEach(i => i.loading = 'eager') ||
         document.images.length === 11 && [...document.images].every(i => i.complete && i.naturalWidth > 0)",
    )?;
    // Decode every recording and compare the whole library.
    let recordings = browser.eval(
        "(async () => {
          let good = 0;
          const context = new OfflineAudioContext(1, 1, 32000);
          for (const lang of ['pt', 'en', 'de']) for (let page = 1; page <= 10; page++) {
            const base64 = __STORY__.audio[lang][page].split(',')[1];
            const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
            if ((await context.decodeAudioData(bytes.buffer)).duration > 3) good++;
          }
          return good;
        })()",
    )?;
    ensure!(recordings == 30, "Only {recordings} of 30 recordings play");
    browser.click("#play-btn")?;
    browser.until(&format!("{NARRATION}.currentTime > 0.2"))?;
    browser.click("#next-btn")?;
    browser.check(&is_page(2))?;
    browser.no_errors()?;
    ensure!(
        browser.requests.iter().all(|url| *url == address),
        "Unexpected requests: {:?}",
        browser.requests
    );

    // Without WebAssembly the story is still there to read.
    let mut browser = Browser::launch(Screen::new(390, 844))?;
    browser.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source": "WebAssembly.instantiate = () => Promise.reject(Error('blocked'))"}),
    )?;
    browser.open(&address)?;
    browser.until("document.documentElement.dataset.reader === 'failed'")?;
    browser.until(&all_visible(".page-card, .end-card"))?;
    browser.check("document.getElementById('page-text-10').textContent.length > 40")
}

fn shelf(site: &Site) -> Result<()> {
    for (width, height) in [(360, 800), (844, 390), (1440, 900)] {
        let mut browser = Browser::launch(Screen::new(width, height))?;
        browser.open(&format!("{}/index.html", site.url))?;
        browser.check(OVERFLOW)?;
        browser.click(".story-card")?;
        browser.until(READY)?;
        browser.click(".shelf-pill")?;
        browser.until("location.pathname.endsWith('/index.html') && document.querySelector('.story-card') !== null")?;
        browser.no_errors()?;
    }
    Ok(())
}

/// Install the site, read an opened book offline, then update it.
fn installed(site: &Site) -> Result<()> {
    let folder = tempfile::tempdir()?;
    let stories = folder.path().join("stories");
    let source = site.stories.join(STORY);
    let story = stories.join(STORY);
    for part in ["images", "audio/pt"] {
        fs::create_dir_all(story.join(part))?;
    }
    for file in [
        "narrative.json",
        "meta.json",
        "images/logo.jpg",
        "audio/pt/p01.mp3",
    ] {
        fs::copy(source.join(file), story.join(file)).with_context(|| file.to_owned())?;
    }
    let output = folder.path().join("site");
    site::build(&output, &stories, true)?;
    let caches = "caches.keys().then(names => names.filter(n => n.startsWith('pocket-fables-')))";

    let profile = folder.path().join("profile");
    let open = || Browser::launch_in(Screen::new(390, 844), &profile);
    let running = server::start(&output, 0)?;
    let port = url::Url::parse(&running.url)?.port().context("No port")?;
    let home = format!("{}/", running.url);
    let book = format!("{home}{STORY}/book.html");
    let mut browser = open()?;
    browser.open(&home)?;
    browser.until(
        "navigator.serviceWorker.ready.then(() => navigator.serviceWorker.controller !== null)",
    )?;
    let problems = browser.call("Page.getInstallabilityErrors", json!({}))?;
    ensure!(
        problems["installabilityErrors"] == json!([]),
        "Not installable: {problems}"
    );
    let first = browser.eval(caches)?;
    browser.open(&book)?;
    browser.until("caches.match(location.href).then(found => found !== undefined)")?;
    browser.no_errors()?;

    // Airplane mode: the app is opened again and the server is gone.
    drop(browser);
    drop(running);
    let read_offline = || -> Result<()> {
        let mut browser = open()?;
        browser.open(&home)?;
        browser.check("document.querySelector('.story-card') !== null")?;
        browser.click(".story-card")?;
        browser.until(READY)?;
        browser.check(&format!("location.href === '{book}'"))?;
        browser.click("#play-btn")?;
        browser.until(&format!("{NARRATION}.currentTime > 0.1"))
    };
    read_offline()?;

    // A new version replaces the cache but keeps the opened book.
    let meta = fs::read_to_string(story.join("meta.json"))?;
    let changed = meta.replace("\"5-7\"", "\"6-8\"");
    ensure!(meta != changed, "The update must change the site");
    fs::write(story.join("meta.json"), changed)?;
    site::build(&output, &stories, true)?;
    let running = server::start(&output, port)?;
    let mut browser = open()?;
    browser.open(&home)?;
    let old = first[0].as_str().context("No cache")?;
    browser.until(&format!(
        "{caches}.then(names => names.length === 1 && names[0] !== '{old}')"
    ))?;
    drop(browser);
    drop(running);
    read_offline()
}

/// Wait for smooth scrolling and every animation that ends by itself.
fn settle(browser: &mut Browser) -> Result<()> {
    browser.eval(
        "(async () => {
           for (let still = 0, last = -1; still < 10;) {
             await new Promise(requestAnimationFrame);
             const moving = scrollY !== last || document.getAnimations().some(a =>
               a.playState === 'running' && a.effect.getComputedTiming().endTime !== Infinity);
             last = scrollY;
             still = moving ? 0 : still + 1;
           }
         })()",
    )?;
    Ok(())
}

fn save(browser: &mut Browser, folder: &Path, name: &str) -> Result<()> {
    browser.check(OVERFLOW)?;
    browser.no_errors()?;
    paths::write(&folder.join(name), browser.screenshot(false)?)
}

fn double(width: u32, height: u32) -> Screen {
    Screen {
        scale: 2,
        ..Screen::new(width, height)
    }
}

/// A page of the book once everything on it rests.
fn capture_page(site: &Site, screen: Screen, lang: &str, page: usize) -> Result<Browser> {
    let mut browser = site.open_book(screen)?;
    if lang != "pt" {
        browser.click(&language(lang))?;
    }
    browser.click(&rail(page))?;
    settle(&mut browser)?;
    Ok(browser)
}

/// Checks that save the reference views, at the sizes used by earlier releases.
fn captures(folder: &Path) -> Vec<(String, Check)> {
    let page = |name: &'static str, screen: Screen, lang: &'static str, number: usize| -> Check {
        let folder = folder.to_owned();
        check(move |site| {
            save(
                &mut capture_page(site, screen, lang, number)?,
                &folder,
                name,
            )
        })
    };
    let phone_landscape = Screen {
        touch: true,
        ..double(844, 390)
    };
    let (cover, ending, shelf) = (folder.to_owned(), folder.to_owned(), folder.to_owned());
    vec![
        (
            "capture cover".into(),
            check(move |site| {
                let mut browser = site.open_book(double(390, 844))?;
                settle(&mut browser)?;
                browser.click("#cover-logo-btn")?;
                browser.pause(300);
                save(&mut browser, &cover, "01_mobile_cover.png")
            }),
        ),
        (
            "capture night".into(),
            page("02_mobile_page_night.png", double(390, 844), "pt", 10),
        ),
        (
            "capture tablet portrait".into(),
            page("03_tablet_portrait.png", double(768, 1024), "en", 4),
        ),
        (
            "capture tablet landscape".into(),
            page("04_tablet_landscape.png", double(1024, 768), "pt", 6),
        ),
        (
            "capture ending".into(),
            check(move |site| {
                let mut browser = site.open_book(Screen::new(1280, 800))?;
                browser.eval("document.getElementById('reward').scrollIntoView({block: 'center', behavior: 'instant'})")?;
                settle(&mut browser)?;
                browser.click("#celebrate-btn")?;
                browser.pause(700);
                save(&mut browser, &ending, "05_desktop_end_card.png")
            }),
        ),
        (
            "capture shelf".into(),
            check(move |site| {
                let mut browser = Browser::launch(double(390, 844))?;
                browser.open(&format!("{}/index.html", site.url))?;
                settle(&mut browser)?;
                save(&mut browser, &shelf, "06_shelf_mobile.png")
            }),
        ),
        (
            "capture phone landscape".into(),
            page("07_phone_landscape.png", phone_landscape, "pt", 3),
        ),
    ]
}

/// Run the checks whose name contains `only` and report all failures together.
pub fn run(paths: &Paths, only: &str, capture: Option<&Path>) -> Result<()> {
    let book = paths.stories.join(STORY);
    build_book(&book, &book.join("book.html"), "../index.html")?;
    let running = server::start(&paths.stories, 0)?;
    let site = Site {
        url: running.url.clone(),
        stories: paths.stories.clone(),
    };
    let mut checks: Vec<(String, Check)> = vec![
        ("playback".into(), check(playback)),
        ("standalone file".into(), check(standalone)),
        ("installed site".into(), check(installed)),
        ("keyboard".into(), check(keyboard)),
        ("accessibility and print".into(), check(accessibility)),
        ("shelf".into(), check(shelf)),
    ];
    for (width, height, spread) in SCREENS {
        checks.push((
            format!("layout {width}x{height}"),
            check(move |site| layout(site, width, height, spread)),
        ));
    }
    if let Some(folder) = capture {
        checks.extend(captures(folder));
    }
    checks.retain(|(name, _)| name.contains(only));
    ensure!(!checks.is_empty(), "No browser check is called {only:?}");
    let total = checks.len();
    let queue = Mutex::new(checks.into_iter());
    let failures = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..PARALLEL {
            scope.spawn(|| {
                loop {
                    let next = queue.lock().ok().and_then(|mut queue| queue.next());
                    let Some((name, check)) = next else { break };
                    let start = Instant::now();
                    let result = check(&site);
                    let seconds = start.elapsed().as_secs_f64();
                    match result {
                        Ok(()) => println!("ok     {name} ({seconds:.1} s)"),
                        Err(error) => {
                            println!("FAILED {name} ({seconds:.1} s): {error:#}");
                            if let Ok(mut failures) = failures.lock() {
                                failures.push(name);
                            }
                        }
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap_or_default();
    ensure!(
        failures.is_empty(),
        "{} of {total} browser checks failed: {}",
        failures.len(),
        failures.join(", ")
    );
    println!("{total} browser checks passed");
    Ok(())
}

/// Measure a book from disk: opening, first sound and script memory. Works with
/// books of earlier releases too, so versions can be compared.
pub fn measure(book: &Path) -> Result<Value> {
    let address = file_url(book)?;
    let mut runs = Vec::new();
    for _ in 0..5 {
        let mut browser = Browser::launch(Screen::new(390, 844))?;
        let start = Instant::now();
        browser.open(&address)?;
        // Both generations fill the star field when their reader starts.
        browser.until("document.querySelectorAll('#starfield .star').length > 0")?;
        let open = start.elapsed().as_secs_f64() * 1000.0;
        let heap = browser.heap()? / (1024.0 * 1024.0);
        browser.pause(500);
        let sound = browser.number(&format!(
            "new Promise(done => {{
               const start = performance.now();
               {NARRATION}.addEventListener('playing', () => done(performance.now() - start), {{once: true}});
               document.getElementById('play-btn').click();
             }})"
        ))?;
        runs.push([open, sound, heap]);
    }
    let median = |index: usize| {
        let mut values: Vec<_> = runs.iter().map(|run| run[index]).collect();
        values.sort_by(f64::total_cmp);
        (values[values.len() / 2] * 10.0).round() / 10.0
    };
    Ok(json!({
        "bytes": fs::metadata(book)?.len(),
        "runs": runs.len(),
        "open_ms": median(0),
        "first_sound_ms": median(1),
        "script_memory_mb": median(2),
    }))
}
