//! Connects browser events to the reader.
use crate::{
    dom::{self, DOCUMENT, EVENT, Node, id, story, story_length},
    page::Page,
};
use reader_core::{PlayFrom, Reader, Section, Sound, View};
use std::cell::RefCell;

const TYPING: &str =
    "input, textarea, select, video, [contenteditable=\"\"], [contenteditable=\"true\"]";
const CONTROLS: &str = "button, a[href], [role=\"slider\"]";
const MUSIC_VOLUME: f64 = 0.32;

macro_rules! handlers {
    ($($name:ident),+ $(,)?) => {
        /// Identifies a callback on both sides of the bridge. Zero means nobody.
        #[derive(Clone, Copy)]
        #[repr(u32)]
        pub enum Handler { Nobody, $($name),+ }

        impl Handler {
            fn from_id(id: u32) -> Self {
                $(if id == Self::$name as u32 { return Self::$name; })+
                Self::Nobody
            }
        }
    };
}

handlers!(
    Advance,
    Celebrate,
    ConfettiGone,
    Dot,
    Ended,
    Fire,
    FireOut,
    Key,
    Language,
    Listen,
    Metadata,
    Mode,
    Music,
    MusicEnded,
    Next,
    Paused,
    Play,
    PlayResult,
    Playing,
    Previous,
    ReadAgain,
    Revealed,
    ScrubEnd,
    ScrubMove,
    ScrubStart,
    Scrolled,
    SliderKey,
    StickerDrop,
    StickerHome,
    StickerMove,
    StickerTake,
    Time,
    Video,
);

/// The golden star that children drag around the ending card.
struct Sticker {
    node: Node,
    dragging: bool,
    origin: (f64, f64),
    offset: (f64, f64),
}

impl Sticker {
    fn place(&self, lifted: bool) {
        let (x, y) = self.offset;
        let scale = if lifted { " scale(1.1)" } else { "" };
        self.node
            .style("transform", &format!("translate({x}px, {y}px){scale}"));
    }

    fn pointer() -> (f64, f64) {
        (EVENT.number("clientX"), EVENT.number("clientY"))
    }

    fn take(&mut self) {
        let (x, y) = Self::pointer();
        self.dragging = true;
        self.origin = (x - self.offset.0, y - self.offset.1);
        self.node.class("dragging", true);
        self.node.capture_pointer();
        self.place(true);
    }

    fn drag(&mut self) {
        if self.dragging {
            let (x, y) = Self::pointer();
            self.offset = (x - self.origin.0, y - self.origin.1);
            self.place(true);
        }
    }

    fn release(&mut self) -> bool {
        let dragged = std::mem::take(&mut self.dragging);
        if dragged {
            self.node.class("dragging", false);
            self.place(false);
        }
        dragged
    }

    fn go_home(&mut self) {
        self.offset = (0.0, 0.0);
        self.place(false);
    }
}

struct App {
    reader: Reader<Page>,
    sticker: Sticker,
    scrubbing: bool,
    reveal: Node,
}

impl App {
    fn new() -> Self {
        let page = Page::new();
        let pages = page.cards.len();
        let tracks = story_length("music");
        let lang = match story("default_lang") {
            lang if lang.is_empty() => "pt".into(),
            lang => lang,
        };
        Self {
            reader: Reader::new(page, pages, &lang, tracks),
            sticker: Sticker {
                node: id("sticker"),
                dragging: false,
                origin: (0.0, 0.0),
                offset: (0.0, 0.0),
            },
            scrubbing: false,
            reveal: dom::observer("0px 0px -8% 0px", "0.08", Handler::Revealed as u32),
        }
    }

    fn start(&mut self) {
        self.listen();
        self.watch();
        self.reader.view.draw_stars();
        self.reader.view.music.set_number("volume", MUSIC_VOLUME);
        if story_length("music") == 0 {
            self.reader.view.music_button.style("display", "none");
        }
        self.reader.start();
    }

    fn listen(&self) {
        let on = |node: Node, event: &str, handler: Handler, arg: usize| {
            node.listen(event, handler as u32, arg as u32);
        };
        let page = &self.reader.view;
        for (event, handler) in [
            ("loadedmetadata", Handler::Metadata),
            ("timeupdate", Handler::Time),
            ("play", Handler::Playing),
            ("pause", Handler::Paused),
            ("ended", Handler::Ended),
        ] {
            on(page.narration, event, handler, 0);
        }
        on(page.music, "ended", Handler::MusicEnded, 0);
        for (event, handler) in [
            ("pointerdown", Handler::ScrubStart),
            ("pointermove", Handler::ScrubMove),
            ("pointerup", Handler::ScrubEnd),
            ("pointercancel", Handler::ScrubEnd),
            ("keydown", Handler::SliderKey),
        ] {
            on(page.slider, event, handler, 0);
        }
        for (event, handler) in [
            ("pointerdown", Handler::StickerTake),
            ("pointermove", Handler::StickerMove),
            ("pointerup", Handler::StickerDrop),
            ("pointercancel", Handler::StickerDrop),
            ("dblclick", Handler::StickerHome),
        ] {
            on(self.sticker.node, event, handler, 0);
        }
        for (node, handler) in [
            (page.play_button, Handler::Play),
            (page.previous, Handler::Previous),
            (page.next, Handler::Next),
            (page.music_button, Handler::Music),
            (page.video_button, Handler::Video),
            (id("cover-logo-btn"), Handler::Fire),
            (id("read-again"), Handler::ReadAgain),
            (id("celebrate-btn"), Handler::Celebrate),
        ] {
            on(node, "click", handler, 0);
        }
        for (index, dot) in page.dots.iter().enumerate() {
            on(*dot, "click", Handler::Dot, index + 1);
        }
        for button in DOCUMENT.all(".page-play-chip") {
            if let Ok(number) = button.attr("data-page").parse() {
                on(button, "click", Handler::Listen, number);
            }
        }
        for (index, button) in page.modes.iter().enumerate() {
            on(*button, "click", Handler::Mode, index);
        }
        for (index, button) in page.languages.iter().enumerate() {
            on(*button, "click", Handler::Language, index);
        }
        on(DOCUMENT, "keydown", Handler::Key, 0);
    }

    /// Sections numbered from 1: every page, the ending and the montage.
    fn sections(&self) -> Vec<(Section, Node)> {
        let page = &self.reader.view;
        let pages = page.cards.iter().enumerate();
        pages
            .map(|(index, card)| (Section::Page(index + 1), *card))
            .chain([
                (Section::Ending, page.ending),
                (Section::Montage, page.montage),
            ])
            .collect()
    }

    /// Follow scrolling and reveal each section the first time it is seen.
    fn watch(&self) {
        let scroll = dom::observer(
            "-25% 0px -45% 0px",
            "0 0.15 0.35 0.6",
            Handler::Scrolled as u32,
        );
        for (index, (_, node)) in self.sections().into_iter().enumerate() {
            if scroll.present() {
                scroll.observe(node, index as u32 + 1);
                self.reveal.observe(node, index as u32 + 1);
            } else {
                node.class("in-view", true);
            }
        }
    }

    fn scrub(&mut self) {
        let track = self.reader.view.track;
        let width = track.width();
        if width > 0.0 {
            let ratio = (EVENT.number("clientX") - track.left()) / width;
            self.reader.seek_ratio(ratio.clamp(0.0, 1.0));
        }
    }

    fn key(&mut self) {
        if ["ctrlKey", "metaKey", "altKey"]
            .iter()
            .any(|key| EVENT.number(key) != 0.0)
        {
            return;
        }
        let target = EVENT.related("target");
        if target.closest(TYPING) {
            return;
        }
        if self
            .reader
            .shortcut(&EVENT.string("key"), target.closest(CONTROLS))
        {
            EVENT.call("preventDefault");
        }
    }

    fn handle(&mut self, handler: Handler, arg: usize, value: f64) {
        let reader = &mut self.reader;
        match handler {
            Handler::Nobody => {}
            Handler::Advance => reader.timer_fired(),
            Handler::Celebrate => reader.celebrate(),
            Handler::ConfettiGone => reader.view.clear_confetti(),
            Handler::Dot => reader.turn(arg, true),
            Handler::Ended => reader.playback_ended(),
            Handler::Fire => reader.breathe_fire(),
            Handler::FireOut => reader.view.stop_fire(),
            Handler::Key => self.key(),
            Handler::Language => {
                let lang = reader.view.languages[arg].attr("data-lang");
                reader.set_language(&lang);
            }
            Handler::Listen => reader.listen_to(arg),
            Handler::Metadata => reader.metadata_loaded(),
            Handler::Mode => {
                let mode = reader.view.modes[arg].attr("data-mode");
                reader.set_mode(mode == "read-to-me");
            }
            Handler::Music => reader.toggle_music(),
            Handler::MusicEnded => reader.music_ended(),
            Handler::Next => reader.next(),
            Handler::Paused => reader.playback_paused(),
            Handler::Play => reader.toggle_play(),
            Handler::PlayResult => {
                let from = if arg == PlayFrom::Button as usize {
                    PlayFrom::Button
                } else {
                    PlayFrom::PageTurn
                };
                reader.play_result(from, value != 0.0);
            }
            Handler::Playing => reader.playback_started(),
            Handler::Previous => reader.previous(),
            Handler::ReadAgain => reader.read_again(),
            Handler::Revealed => {
                if value > 0.0
                    && let Some((_, node)) = arg
                        .checked_sub(1)
                        .and_then(|i| self.sections().get(i).copied())
                {
                    node.class("in-view", true);
                    self.reveal.unobserve(node);
                }
            }
            Handler::ScrubStart => {
                self.scrubbing = true;
                reader.view.slider.capture_pointer();
                self.scrub();
            }
            Handler::ScrubMove if self.scrubbing => self.scrub(),
            Handler::ScrubMove => {}
            Handler::ScrubEnd => self.scrubbing = false,
            Handler::Scrolled => match arg.checked_sub(1) {
                Some(index) => {
                    if let Some((section, _)) = self.sections().get(index) {
                        self.reader.section_visible(*section, value.max(0.0));
                    }
                }
                None => reader.track_scroll(),
            },
            Handler::SliderKey => {
                if reader.slider_key(&EVENT.string("key")) {
                    EVENT.call("preventDefault");
                    EVENT.call("stopPropagation");
                }
            }
            Handler::StickerDrop => {
                if self.sticker.release() {
                    reader.view.sound(Sound::Turn);
                }
            }
            Handler::StickerHome => self.sticker.go_home(),
            Handler::StickerMove => self.sticker.drag(),
            Handler::StickerTake => self.sticker.take(),
            Handler::Time => reader.time_changed(),
            Handler::Video => reader.toggle_video(),
        }
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
extern "C" fn start() {
    APP.with_borrow_mut(|app| app.insert(App::new()).start());
}

/// Called by the bridge. Media calls report their events later, so a handler
/// never runs inside another one.
#[unsafe(no_mangle)]
extern "C" fn dispatch(handler: u32, arg: u32, value: f64) {
    APP.with_borrow_mut(|app| {
        if let Some(app) = app {
            app.handle(Handler::from_id(handler), arg as usize, value);
        }
    });
}
