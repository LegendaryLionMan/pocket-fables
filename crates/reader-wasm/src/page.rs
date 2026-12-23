//! The reader's view over the storybook document.
use crate::{
    app::Handler,
    dom::{self, DOCUMENT, Node, id, story},
};
use reader_core::{PlayFrom, SKY_STEPS, Section, Sound, View, i18n, sky_step, text::clock};

const CONFETTI_COLORS: [&str; 6] = [
    "#FF6B9D", "#FFD93D", "#6BCB77", "#4D96FF", "#FF9F5B", "#9D6BFF",
];

pub struct Page {
    pub cards: Vec<Node>,
    pub dots: Vec<Node>,
    pub modes: Vec<Node>,
    pub languages: Vec<Node>,
    pub narration: Node,
    pub music: Node,
    pub play_button: Node,
    pub previous: Node,
    pub next: Node,
    pub music_button: Node,
    pub slider: Node,
    pub track: Node,
    pub cover: Node,
    pub montage: Node,
    pub ending: Node,
    pub video_button: Node,
    video: Node,
    body: Node,
    bar: Node,
    slider_fill: Node,
    clock: Node,
    starfield: Node,
    cloud_sweep: Node,
    cloud_puffs: Node,
    confetti: Node,
    sentences: Vec<Vec<Node>>,
    active: Option<(usize, usize)>,
    still: bool,
    advance_timer: u32,
    fire_timer: u32,
    confetti_timer: u32,
}

/// A story text for `lang`, or for Portuguese when it is missing.
fn translated(path: &str, lang: &str, key: &str) -> String {
    let text = story(&format!("{path}/{lang}/{key}"));
    if text.is_empty() {
        story(&format!("{path}/pt/{key}"))
    } else {
        text
    }
}

impl Page {
    pub fn new() -> Self {
        let slider = id("progress-wrap");
        let track = slider.find(".progress-track");
        let cards = DOCUMENT.all("article.page-card");
        Self {
            sentences: cards.iter().map(|card| card.all(".sentence")).collect(),
            cards,
            dots: DOCUMENT.all(".side-rail-btn"),
            modes: DOCUMENT.all(".mode-btn"),
            languages: DOCUMENT.all(".lang-btn"),
            narration: id("narration"),
            music: id("music"),
            play_button: id("play-btn"),
            previous: id("prev-btn"),
            next: id("next-btn"),
            music_button: id("music-btn"),
            slider,
            track: if track.present() { track } else { slider },
            cover: id("cover"),
            montage: DOCUMENT.find(".video-montage"),
            ending: id("reward"),
            video_button: id("video-btn"),
            video: id("video-frame"),
            body: DOCUMENT.related("body"),
            bar: DOCUMENT.find(".bottom-bar"),
            slider_fill: id("progress-bar"),
            clock: id("time-readout"),
            starfield: id("starfield"),
            cloud_sweep: id("cloud-sweep"),
            cloud_puffs: id("cloud-puffs"),
            confetti: id("confetti"),
            active: None,
            still: dom::media("(prefers-reduced-motion: reduce)"),
            advance_timer: 0,
            fire_timer: 0,
            confetti_timer: 0,
        }
    }

    /// Fill the single star field shared by every night page.
    pub fn draw_stars(&self) {
        if !self.starfield.present() || self.starfield.number("childElementCount") > 0.0 {
            return;
        }
        for index in 0..65u32 {
            let star = dom::create("div");
            star.set_string(
                "className",
                match index {
                    i if i % 7 == 0 => "star xl",
                    i if i % 3 == 0 => "star lg",
                    _ => "star",
                },
            );
            let i = f64::from(index);
            star.style("top", &format!("{}%", (i * 19.3) % 85.0));
            star.style("left", &format!("{}%", (i * 37.7) % 98.0));
            star.style(
                "animation-delay",
                &format!("{}s", f64::from(index % 9) * 0.35),
            );
            star.style(
                "animation-duration",
                &format!("{}s", 2.2 + f64::from(index % 4) * 0.6),
            );
            self.starfield.append(star);
            star.release();
        }
        for _ in 0..2 {
            let star = dom::create("span");
            star.set_string("className", "shooting-star");
            self.starfield.append(star);
            star.release();
        }
    }

    pub fn clear_confetti(&self) {
        self.confetti.set_text("");
    }

    pub fn stop_fire(&self) {
        self.cover.class("firing", false);
    }

    fn section(&self, section: Section) -> Option<Node> {
        Some(match section {
            Section::Page(page) => *self.cards.get(page.checked_sub(1)?)?,
            Section::Ending => self.ending,
            Section::Montage => self.montage,
            Section::Player => self.video,
        })
    }

    fn sky(&self, page: usize) {
        let step = sky_step(page, self.cards.len());
        for other in 1..=SKY_STEPS {
            self.body.class(&format!("page-bg-{other}"), other == step);
        }
        self.starfield.class("visible", step >= 8);
        self.cloud_sweep.class("visible", (5..=7).contains(&step));
        self.cloud_puffs.class("visible", step <= 5);
    }

    fn mark(&self, active: Option<(usize, usize)>, on: bool) {
        if let Some((page, sentence)) = active
            && let Some(span) = self.sentences.get(page - 1).and_then(|s| s.get(sentence))
        {
            span.class("sent-active", on);
        }
    }
}

/// Highlight one button of a group of alternatives.
fn choose(buttons: &[Node], attribute: &str, value: &str) {
    for button in buttons {
        let active = button.attr(attribute) == value;
        button.class("active", active);
        button.set_flag("aria-pressed", active);
    }
}

impl View for Page {
    fn now(&self) -> f64 {
        dom::now()
    }

    fn page_text(&self, lang: &str, page: usize) -> String {
        translated("narratives", lang, &format!("page_{page:02}"))
    }

    fn show_sentences(&mut self, page: usize, sentences: &[String]) {
        let Some(card) = self.cards.get(page - 1) else {
            return;
        };
        let paragraph = card.find(".page-text");
        paragraph.set_text("");
        if self.active.is_some_and(|(active, _)| active == page) {
            self.active = None;
        }
        let spans = sentences
            .iter()
            .enumerate()
            .map(|(index, sentence)| {
                if index > 0 {
                    paragraph.append_text(" ");
                }
                let span = dom::create("span");
                span.set_string("className", "sentence");
                span.set_attr("data-s", &index.to_string());
                span.set_text(sentence);
                paragraph.append(span);
                span
            })
            .collect();
        for old in std::mem::replace(&mut self.sentences[page - 1], spans) {
            old.release();
        }
    }

    fn highlight(&mut self, active: Option<(usize, usize)>) {
        self.mark(self.active, false);
        self.mark(active, true);
        self.active = active;
    }

    fn show_language(&mut self, lang: &str) {
        let text = |key: &str| i18n::text(lang, key);
        let root = DOCUMENT.related("documentElement");
        root.set_string("lang", if lang == "pt" { "pt-PT" } else { lang });
        choose(&self.languages, "data-lang", lang);

        let title = match story(&format!("titles/{lang}")) {
            title if title.is_empty() => story("title"),
            title => title,
        };
        id("title").set_text(&title);
        DOCUMENT.set_string("title", &title);
        id("subtitle").set_text(&story(&format!("subtitles/{lang}")));

        for node in DOCUMENT.all("[data-i18n]") {
            if let Some(value) = text(&node.attr("data-i18n")) {
                node.set_text(value);
            }
        }
        let pages = self.cards.len().to_string();
        for node in DOCUMENT.all("[data-i18n-aria]") {
            let key = node.attr("data-i18n-aria");
            let page = match key.as_str() {
                "rail_btn" => node.attr("data-page-target"),
                "page_num" => node.attr("data-page-num"),
                _ => String::new(),
            };
            if let Some(value) = text(&key) {
                node.set_attr(
                    "aria-label",
                    &value.replace("{p}", &page).replace("{n}", &pages),
                );
            }
        }
        id("sticker").set_attr("title", text("sticker_hint").unwrap_or_default());

        // Bubbles fall back as a whole language, like the page built by the CLI.
        let has_bubbles = !story(&format!("bubbles/{lang}")).is_empty();
        let bubbles = if has_bubbles { lang } else { "pt" };
        for (index, card) in self.cards.iter().enumerate() {
            let page = (index + 1).to_string();
            card.find(".comic-bubble")
                .set_text(&story(&format!("bubbles/{bubbles}/{page}")));
            if let Some(alt) = text("img_alt") {
                card.find(".page-illustration-img")
                    .set_attr("alt", &alt.replace("{p}", &page));
            }
        }
    }

    fn show_mode(&mut self, read_to_me: bool) {
        let mode = if read_to_me {
            "read-to-me"
        } else {
            "let-me-read"
        };
        choose(&self.modes, "data-mode", mode);
    }

    fn show_page(&mut self, page: usize, completed: &[bool]) {
        for (index, dot) in self.dots.iter().enumerate() {
            let current = index + 1 == page;
            dot.class("active", current);
            dot.set_flag("aria-current", current);
            let done = completed.get(index) == Some(&true);
            dot.set_attr("data-done", if done { "1" } else { "0" });
        }
        for (index, card) in self.cards.iter().enumerate() {
            card.class("is-current", index + 1 == page);
        }
        let disable = |button: Node, disabled: bool| {
            button.set_number("disabled", f64::from(u8::from(disabled)));
        };
        disable(self.previous, page <= 1);
        disable(self.next, page >= self.cards.len());
        self.sky(page);
    }

    fn show_progress(&mut self, percent: f64, elapsed: f64, duration: f64) {
        let percent = if percent.is_nan() { 0.0 } else { percent };
        let percent = percent.clamp(0.0, 100.0);
        self.slider_fill.style("width", &format!("{percent}%"));
        let readout = format!("{} / {}", clock(elapsed), clock(duration));
        self.slider
            .set_attr("aria-valuenow", &((percent + 0.5) as u32).to_string());
        self.slider.set_attr("aria-valuetext", &readout);
        self.clock.set_text(&readout);
    }

    fn show_playing(&mut self, playing: bool) {
        self.bar.class("is-playing", playing);
        self.play_button.set_text(if playing { "❚❚" } else { "▶" });
        self.play_button
            .set_attr("data-state", if playing { "playing" } else { "paused" });
    }

    fn show_music(&mut self, on: bool, lang: &str) {
        let button = self.music_button;
        button
            .find(".music-icon")
            .set_text(if on { "🔊" } else { "🎵" });
        let label = i18n::text(lang, if on { "music_off" } else { "music_on" });
        button
            .find(".music-label")
            .set_text(label.unwrap_or_default());
        button.class("active", on);
        button.set_flag("aria-pressed", on);
    }

    fn show_video(&mut self, open: bool, lang: &str) {
        self.video.class("open", open);
        let label = i18n::text(lang, if open { "hide_video" } else { "watch_video" });
        self.video_button.set_text(label.unwrap_or_default());
    }

    fn reveal(&mut self, section: Section) {
        if let Some(node) = self.section(section) {
            node.class("in-view", true);
        }
    }

    fn arrive(&mut self, page: usize) {
        if !self.still
            && let Some(card) = self.section(Section::Page(page))
        {
            card.replay_class("arrive");
        }
    }

    fn scroll_to(&mut self, section: Section) {
        if let Some(node) = self.section(section) {
            node.scroll_into_view(!self.still);
        }
    }

    fn celebrate(&mut self) {
        self.ending.replay_class("celebrating");
        self.clear_confetti();
        for index in 0..80usize {
            let piece = dom::create("span");
            piece.style("left", &format!("{}vw", dom::random() * 100.0));
            piece.style("background", CONFETTI_COLORS[index % CONFETTI_COLORS.len()]);
            piece.style("animation-delay", &format!("{}s", dom::random() * 1.4));
            piece.style(
                "animation-duration",
                &format!("{}s", 2.1 + dom::random() * 1.6),
            );
            piece.style("border-radius", if index % 3 == 0 { "50%" } else { "3px" });
            if index % 4 == 1 {
                piece.style("width", "8px");
                piece.style("height", "16px");
            }
            let drift = ((dom::random() - 0.5) * 140.0).round();
            piece.style("--drift", &format!("{drift}px"));
            self.confetti.append(piece);
            piece.release();
        }
        dom::cancel_timeout(self.confetti_timer);
        self.confetti_timer = dom::timeout(5000, Handler::ConfettiGone as u32);
    }

    fn breathe_fire(&mut self) {
        self.cover.replay_class("firing");
        dom::cancel_timeout(self.fire_timer);
        self.fire_timer = dom::timeout(2400, Handler::FireOut as u32);
    }

    fn sound(&mut self, sound: Sound) {
        for (index, frequency) in sound.notes().iter().enumerate() {
            dom::tone(
                *frequency,
                index as f64 * 0.08,
                u32::from(sound == Sound::Fire),
            );
        }
    }

    fn load_narration(&mut self, lang: &str, page: usize) -> bool {
        let loaded = self.narration.load_media(&format!("audio/{lang}/{page}"))
            || self.narration.load_media(&format!("audio/pt/{page}"));
        if loaded {
            self.narration.set_number("currentTime", 0.0);
        }
        loaded
    }

    fn play_narration(&mut self, from: PlayFrom) {
        self.narration.play(Handler::PlayResult as u32, from as u32);
    }

    fn pause_narration(&mut self) {
        self.narration.call("pause");
    }

    fn narration_paused(&self) -> bool {
        self.narration.number("paused") != 0.0
    }

    fn narration_time(&self) -> f64 {
        self.narration.number("currentTime")
    }

    fn narration_duration(&self) -> f64 {
        self.narration.number("duration")
    }

    fn seek_narration(&mut self, seconds: f64) {
        self.narration.set_number("currentTime", seconds);
    }

    fn load_music(&mut self, track: usize) {
        self.music.load_media(&format!("music/{track}"));
    }

    fn play_music(&mut self) {
        self.music.play(0, 0);
    }

    fn pause_music(&mut self) {
        self.music.call("pause");
    }

    fn play_video(&mut self) {
        self.video.play(0, 0);
    }

    fn pause_video(&mut self) {
        self.video.call("pause");
    }

    fn start_timer(&mut self, ms: u32) {
        self.advance_timer = dom::timeout(ms, Handler::Advance as u32);
    }

    fn stop_timer(&mut self) {
        dom::cancel_timeout(self.advance_timer);
    }
}
