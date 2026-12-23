//! State machine of the storybook reader.
use crate::{Sound, text::split_sentences};

/// Ignore scroll tracking for this long after the reader scrolls by itself.
const OWN_SCROLL_MS: f64 = 900.0;
/// Pause between the end of a narration and the automatic page turn.
const ADVANCE_MS: u32 = 650;
/// Distance of one arrow-key seek, in seconds.
const SEEK_STEP: f64 = 5.0;

/// A part of the document that can be scrolled to. Pages are 1-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Page(usize),
    Ending,
    Montage,
    Player,
}

/// What asked for playback. The browser answers later with success or failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PlayFrom {
    PageTurn = 0,
    Button = 1,
}

/// Everything the reader needs from the page. Implemented over the DOM in
/// `reader-wasm` and by a recorder in the tests.
pub trait View {
    fn now(&self) -> f64;
    /// Text of a page, falling back to Portuguese.
    fn page_text(&self, lang: &str, page: usize) -> String;
    fn show_sentences(&mut self, page: usize, sentences: &[String]);
    /// Mark one sentence as active, or none.
    fn highlight(&mut self, active: Option<(usize, usize)>);
    /// Translate every label, title, bubble and accessible name.
    fn show_language(&mut self, lang: &str);
    fn show_mode(&mut self, read_to_me: bool);
    fn show_page(&mut self, page: usize, completed: &[bool]);
    fn show_progress(&mut self, percent: f64, elapsed: f64, duration: f64);
    fn show_playing(&mut self, playing: bool);
    fn show_music(&mut self, on: bool, lang: &str);
    fn show_video(&mut self, open: bool, lang: &str);
    fn reveal(&mut self, section: Section);
    fn arrive(&mut self, page: usize);
    fn scroll_to(&mut self, section: Section);
    fn celebrate(&mut self);
    fn breathe_fire(&mut self);
    fn sound(&mut self, sound: Sound);
    /// Point the narration at a page. Returns false when it has no recording.
    fn load_narration(&mut self, lang: &str, page: usize) -> bool;
    fn play_narration(&mut self, from: PlayFrom);
    fn pause_narration(&mut self);
    fn narration_paused(&self) -> bool;
    fn narration_time(&self) -> f64;
    /// Zero or a non-finite value while the duration is unknown.
    fn narration_duration(&self) -> f64;
    fn seek_narration(&mut self, seconds: f64);
    fn load_music(&mut self, track: usize);
    fn play_music(&mut self);
    fn pause_music(&mut self);
    fn play_video(&mut self);
    fn pause_video(&mut self);
    fn start_timer(&mut self, ms: u32);
    fn stop_timer(&mut self);
}

pub struct Reader<V> {
    pub view: V,
    lang: String,
    page: usize,
    completed: Vec<bool>,
    sentences: Vec<usize>,
    active_sentence: Option<usize>,
    read_to_me: bool,
    loaded: Option<(String, usize)>,
    /// Page to open when the auto-advance timer fires.
    next: Option<usize>,
    own_scroll_until: f64,
    /// Visible share of every page, then of the ending and the montage.
    ratios: Vec<f64>,
    tracks: usize,
    track: usize,
    music_on: bool,
    video_open: bool,
}

impl<V: View> Reader<V> {
    pub fn new(view: V, pages: usize, lang: &str, tracks: usize) -> Self {
        Self {
            view,
            lang: lang.to_owned(),
            page: 1,
            completed: vec![false; pages],
            sentences: vec![0; pages],
            active_sentence: None,
            read_to_me: true,
            loaded: None,
            next: None,
            own_scroll_until: 0.0,
            ratios: vec![0.0; pages + 2],
            tracks,
            track: 0,
            music_on: false,
            video_open: false,
        }
    }

    pub fn start(&mut self) {
        let lang = self.lang.clone();
        self.set_language(&lang);
        self.view.show_page(1, &self.completed);
        if self.tracks > 0 {
            self.view.load_music(0);
        }
    }

    pub fn page(&self) -> usize {
        self.page
    }

    fn pages(&self) -> usize {
        self.completed.len()
    }

    fn highlight(&mut self, sentence: usize) {
        let active = (self.read_to_me && self.sentences.get(self.page - 1) > Some(&sentence))
            .then_some((self.page, sentence));
        self.view.highlight(active);
    }

    fn load(&mut self) {
        let wanted = (self.lang.clone(), self.page);
        if self.loaded.as_ref() != Some(&wanted) && self.view.load_narration(&self.lang, self.page)
        {
            self.loaded = Some(wanted);
        }
    }

    fn cancel_advance(&mut self) {
        if self.next.take().is_some() {
            self.view.stop_timer();
        }
    }

    fn stop(&mut self) {
        self.cancel_advance();
        if !self.view.narration_paused() {
            self.view.pause_narration();
        }
        self.view.show_playing(false);
    }

    fn scroll_to(&mut self, section: Section) {
        self.own_scroll_until = self.view.now() + OWN_SCROLL_MS;
        self.view.scroll_to(section);
    }

    fn duration(&self) -> Option<f64> {
        let duration = self.view.narration_duration();
        (duration.is_finite() && duration > 0.0).then_some(duration)
    }

    fn open(&mut self, page: usize, scroll: bool, autoplay: bool) {
        if !(1..=self.pages()).contains(&page) {
            return;
        }
        self.page = page;
        self.active_sentence = None;
        self.view.show_page(page, &self.completed);
        self.highlight(0);
        self.load();
        let duration = self.duration().unwrap_or(0.0);
        self.view.show_progress(0.0, 0.0, duration);
        self.view.reveal(Section::Page(page));
        if scroll {
            self.scroll_to(Section::Page(page));
            self.view.arrive(page);
        }
        if autoplay {
            self.view.play_narration(PlayFrom::PageTurn);
        }
    }

    /// Turn to a page on request. Pages outside the story only stop the narration.
    pub fn turn(&mut self, page: usize, with_sound: bool) {
        self.stop();
        if with_sound {
            self.view.sound(Sound::Turn);
        }
        self.open(page, true, false);
    }

    pub fn previous(&mut self) {
        self.turn(self.page - 1, true);
    }

    pub fn next(&mut self) {
        self.turn(self.page + 1, true);
    }

    /// Read one page aloud without moving the document.
    pub fn listen_to(&mut self, page: usize) {
        self.stop();
        self.open(page, false, true);
    }

    pub fn toggle_play(&mut self) {
        self.load();
        if self.view.narration_paused() {
            self.cancel_advance();
            self.view.play_narration(PlayFrom::Button);
        } else {
            self.stop();
        }
    }

    pub fn play_result(&mut self, from: PlayFrom, started: bool) {
        self.view.show_playing(started);
        if started && from == PlayFrom::Button {
            self.scroll_to(Section::Page(self.page));
        }
    }

    pub fn set_mode(&mut self, read_to_me: bool) {
        self.read_to_me = read_to_me;
        if !read_to_me {
            self.cancel_advance();
        }
        self.view.show_mode(read_to_me);
        self.highlight(0);
    }

    pub fn set_language(&mut self, lang: &str) {
        self.lang = lang.to_owned();
        self.stop();
        self.view.show_language(lang);
        for page in 1..=self.pages() {
            let sentences = split_sentences(&self.view.page_text(lang, page));
            self.sentences[page - 1] = sentences.len();
            self.view.show_sentences(page, &sentences);
        }
        self.highlight(0);
        self.view.show_video(self.video_open, lang);
        self.view.show_music(self.music_on, lang);
        self.loaded = None;
        self.load();
    }

    pub fn metadata_loaded(&mut self) {
        let duration = self.view.narration_duration();
        self.view.show_progress(0.0, 0.0, duration);
    }

    pub fn time_changed(&mut self) {
        let Some(duration) = self.duration() else {
            return;
        };
        let elapsed = self.view.narration_time();
        let progress = elapsed / duration;
        self.view.show_progress(progress * 100.0, elapsed, duration);
        let count = self.sentences[self.page - 1];
        if self.read_to_me && count > 0 {
            let sentence = ((progress * count as f64) as usize).min(count - 1);
            if self.active_sentence != Some(sentence) {
                self.active_sentence = Some(sentence);
                self.highlight(sentence);
            }
        }
    }

    pub fn playback_started(&mut self) {
        self.view.show_playing(true);
        self.view.pause_video();
    }

    /// Also fires when the system, a headset or another app pauses the audio.
    /// Browsers send it before `ended`, so it never cancels the next page turn.
    pub fn playback_paused(&mut self) {
        self.view.show_playing(false);
        self.cancel_advance();
    }

    pub fn playback_ended(&mut self) {
        self.completed[self.page - 1] = true;
        self.view.show_page(self.page, &self.completed);
        let duration = self.view.narration_duration();
        self.view.show_progress(100.0, duration, duration);
        self.view.show_playing(false);
        self.cancel_advance();
        if self.page == self.pages() {
            self.view.reveal(Section::Ending);
            self.celebrate();
            self.scroll_to(Section::Ending);
        } else if self.read_to_me {
            self.next = Some(self.page + 1);
            self.view.start_timer(ADVANCE_MS);
        }
    }

    pub fn timer_fired(&mut self) {
        if let Some(page) = self.next.take()
            && self.read_to_me
        {
            self.open(page, true, true);
        }
    }

    fn seek(&mut self, seconds: f64, duration: f64) {
        let seconds = seconds.clamp(0.0, duration);
        self.view.seek_narration(seconds);
        self.view
            .show_progress(seconds / duration * 100.0, seconds, duration);
    }

    /// Seek to a share (0 to 1) of the narration.
    pub fn seek_ratio(&mut self, ratio: f64) {
        if let Some(duration) = self.duration() {
            self.seek(ratio * duration, duration);
        }
    }

    /// Handle a key on the progress slider. Returns whether it was used.
    pub fn slider_key(&mut self, key: &str) -> bool {
        let Some(duration) = self.duration() else {
            return false;
        };
        let now = self.view.narration_time();
        let target = match key {
            "ArrowRight" | "ArrowUp" => now + SEEK_STEP,
            "ArrowLeft" | "ArrowDown" => now - SEEK_STEP,
            "Home" => 0.0,
            "End" => duration - 0.05,
            _ => return false,
        };
        self.seek(target, duration);
        true
    }

    /// Handle a document-wide shortcut. `on_control` tells that a button, link or
    /// slider has the focus, which keeps Space for itself.
    pub fn shortcut(&mut self, key: &str, on_control: bool) -> bool {
        match key {
            " " if on_control => return false,
            " " | "k" => self.toggle_play(),
            "ArrowRight" | "PageDown" => self.turn(self.page + 1, false),
            "ArrowLeft" | "PageUp" => self.turn(self.page - 1, false),
            "Home" => self.turn(1, false),
            "End" => self.turn(self.pages(), false),
            _ => return false,
        }
        true
    }

    pub fn toggle_video(&mut self) {
        self.video_open = !self.video_open;
        if self.video_open {
            self.stop();
        }
        self.view.show_video(self.video_open, &self.lang);
        if self.video_open {
            self.view.play_video();
            self.scroll_to(Section::Player);
        } else {
            self.view.pause_video();
        }
    }

    pub fn toggle_music(&mut self) {
        if self.tracks == 0 {
            return;
        }
        self.music_on = !self.music_on;
        if self.music_on {
            self.view.play_music();
        } else {
            self.view.pause_music();
        }
        self.view.show_music(self.music_on, &self.lang);
    }

    pub fn music_ended(&mut self) {
        if self.tracks == 0 {
            return;
        }
        self.track = (self.track + 1) % self.tracks;
        self.view.load_music(self.track);
        if self.music_on {
            self.view.play_music();
        }
    }

    pub fn read_again(&mut self) {
        self.stop();
        self.completed.fill(false);
        self.open(1, true, false);
    }

    pub fn celebrate(&mut self) {
        self.view.sound(Sound::Complete);
        self.view.celebrate();
    }

    pub fn breathe_fire(&mut self) {
        self.view.sound(Sound::Fire);
        self.view.breathe_fire();
    }

    /// Record how much of a section is visible. Follow with [`Self::track_scroll`].
    pub fn section_visible(&mut self, section: Section, ratio: f64) {
        let index = match section {
            Section::Page(page) => page - 1,
            Section::Ending => self.pages(),
            Section::Montage | Section::Player => self.pages() + 1,
        };
        if let Some(slot) = self.ratios.get_mut(index) {
            *slot = ratio;
        }
    }

    /// Follow the most visible section. The page being narrated stays current
    /// while the audio plays, so scrolling around never moves the controls.
    pub fn track_scroll(&mut self) {
        if self.view.now() < self.own_scroll_until || !self.view.narration_paused() {
            return;
        }
        let mut best = None;
        let mut best_ratio = 0.0;
        for (index, ratio) in self.ratios.iter().enumerate() {
            if *ratio > best_ratio {
                best_ratio = *ratio;
                best = Some(index);
            }
        }
        let Some(index) = best else { return };
        let page = (index + 1).min(self.pages());
        if page == self.page {
            return;
        }
        self.page = page;
        self.active_sentence = None;
        self.load();
        self.view.show_page(page, &self.completed);
        self.highlight(0);
    }
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
