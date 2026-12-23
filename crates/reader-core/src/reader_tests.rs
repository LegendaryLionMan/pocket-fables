use super::*;

/// Records what the reader asks from the page and simulates one audio element.
#[derive(Default)]
struct Page {
    now: f64,
    playing: bool,
    time: f64,
    duration: f64,
    source: Option<(String, usize)>,
    silent_pages: Vec<usize>,
    active: Option<(usize, usize)>,
    current: usize,
    completed: Vec<bool>,
    progress: (f64, f64, f64),
    button_playing: bool,
    timer: Option<u32>,
    scrolls: Vec<Section>,
    plays: Vec<PlayFrom>,
    sounds: Vec<Sound>,
    celebrations: usize,
    music: (usize, bool),
    video: (bool, bool),
    lang: String,
}

impl View for Page {
    fn now(&self) -> f64 {
        self.now
    }
    fn page_text(&self, lang: &str, page: usize) -> String {
        format!("{lang} {page} primeira. Segunda frase! Terceira?")
    }
    fn show_sentences(&mut self, _: usize, sentences: &[String]) {
        assert_eq!(sentences.len(), 3);
    }
    fn highlight(&mut self, active: Option<(usize, usize)>) {
        self.active = active;
    }
    fn show_language(&mut self, lang: &str) {
        self.lang = lang.into();
    }
    fn show_mode(&mut self, _: bool) {}
    fn show_page(&mut self, page: usize, completed: &[bool]) {
        self.current = page;
        self.completed = completed.to_vec();
    }
    fn show_progress(&mut self, percent: f64, elapsed: f64, duration: f64) {
        self.progress = (percent, elapsed, duration);
    }
    fn show_playing(&mut self, playing: bool) {
        self.button_playing = playing;
    }
    fn show_music(&mut self, on: bool, _: &str) {
        self.music.1 = on;
    }
    fn show_video(&mut self, open: bool, _: &str) {
        self.video.0 = open;
    }
    fn reveal(&mut self, _: Section) {}
    fn arrive(&mut self, _: usize) {}
    fn scroll_to(&mut self, section: Section) {
        self.scrolls.push(section);
    }
    fn celebrate(&mut self) {
        self.celebrations += 1;
    }
    fn breathe_fire(&mut self) {}
    fn sound(&mut self, sound: Sound) {
        self.sounds.push(sound);
    }
    fn load_narration(&mut self, lang: &str, page: usize) -> bool {
        if self.silent_pages.contains(&page) {
            return false;
        }
        self.source = Some((lang.into(), page));
        self.playing = false;
        self.time = 0.0;
        true
    }
    fn play_narration(&mut self, from: PlayFrom) {
        self.plays.push(from);
        self.playing = true;
    }
    fn pause_narration(&mut self) {
        self.playing = false;
    }
    fn narration_paused(&self) -> bool {
        !self.playing
    }
    fn narration_time(&self) -> f64 {
        self.time
    }
    fn narration_duration(&self) -> f64 {
        self.duration
    }
    fn seek_narration(&mut self, seconds: f64) {
        self.time = seconds;
    }
    fn load_music(&mut self, track: usize) {
        self.music.0 = track;
    }
    fn play_music(&mut self) {}
    fn pause_music(&mut self) {}
    fn play_video(&mut self) {
        self.video.1 = true;
    }
    fn pause_video(&mut self) {
        self.video.1 = false;
    }
    fn start_timer(&mut self, ms: u32) {
        self.timer = Some(ms);
    }
    fn stop_timer(&mut self) {
        self.timer = None;
    }
}

fn reader() -> Reader<Page> {
    let page = Page {
        duration: 30.0,
        ..Page::default()
    };
    let mut reader = Reader::new(page, 10, "pt", 2);
    reader.start();
    reader
}

/// Finish the narration like a browser: `pause` first, then `ended`.
fn finish(reader: &mut Reader<Page>) {
    reader.view.playing = false;
    reader.playback_paused();
    reader.playback_ended();
}

#[test]
fn starts_on_page_one_in_the_default_language() {
    let reader = reader();
    assert_eq!(reader.page(), 1);
    assert_eq!(reader.view.source, Some(("pt".into(), 1)));
    assert_eq!(reader.view.active, Some((1, 0)));
    assert!(reader.view.plays.is_empty(), "nothing plays by itself");
}

#[test]
fn reads_continuously_and_celebrates_once_at_the_end() {
    let mut reader = reader();
    reader.toggle_play();
    reader.play_result(PlayFrom::Button, true);
    for page in 1..10 {
        assert_eq!(reader.page(), page);
        finish(&mut reader);
        assert_eq!(reader.view.timer, Some(650));
        reader.timer_fired();
        assert_eq!(reader.view.plays.last(), Some(&PlayFrom::PageTurn));
        assert_eq!(reader.view.source, Some(("pt".into(), page + 1)));
    }
    reader.view.timer = None;
    finish(&mut reader);
    assert_eq!(reader.view.timer, None);
    assert_eq!(reader.view.celebrations, 1);
    assert_eq!(reader.view.scrolls.last(), Some(&Section::Ending));
    assert!(reader.view.completed.iter().all(|done| *done));
    reader.read_again();
    assert_eq!(reader.page(), 1);
    assert!(reader.view.completed.iter().all(|done| !*done));
}

#[test]
fn pause_mode_and_navigation_cancel_the_page_turn() {
    let actions: [fn(&mut Reader<Page>); 5] = [
        |r| r.playback_paused(),
        |r| r.set_mode(false),
        |r| r.turn(3, true),
        |r| r.set_language("de"),
        |r| r.toggle_video(),
    ];
    for action in actions {
        let mut reader = reader();
        reader.turn(3, false);
        finish(&mut reader);
        assert_eq!(reader.view.timer, Some(650));
        action(&mut reader);
        assert_eq!(reader.view.timer, None);
        reader.timer_fired();
        assert_eq!(reader.page(), 3);
    }
}

#[test]
fn reading_alone_never_turns_pages_or_highlights() {
    let mut reader = reader();
    reader.set_mode(false);
    assert_eq!(reader.view.active, None);
    finish(&mut reader);
    assert_eq!(reader.view.timer, None);
    reader.set_mode(true);
    assert_eq!(reader.view.active, Some((1, 0)));
}

#[test]
fn language_change_midway_keeps_the_page_and_stops_the_old_voice() {
    let mut reader = reader();
    reader.turn(4, true);
    reader.toggle_play();
    reader.play_result(PlayFrom::Button, true);
    reader.set_language("en");
    assert_eq!(reader.page(), 4);
    assert!(!reader.view.playing && !reader.view.button_playing);
    assert_eq!(reader.view.source, Some(("en".into(), 4)));
    assert_eq!(reader.view.lang, "en");
    assert_eq!(reader.view.active, Some((4, 0)));
}

#[test]
fn pause_and_resume_keep_the_position() {
    let mut reader = reader();
    reader.toggle_play();
    reader.view.time = 12.0;
    reader.toggle_play();
    assert!(!reader.view.playing);
    reader.toggle_play();
    assert!(reader.view.playing);
    assert_eq!(reader.view.time, 12.0);
}

#[test]
fn highlight_follows_the_narration() {
    let mut reader = reader();
    for (time, sentence) in [(0.0, 0), (10.0, 1), (19.9, 1), (20.0, 2), (30.0, 2)] {
        reader.view.time = time;
        reader.time_changed();
        assert_eq!(reader.view.active, Some((1, sentence)), "{time}");
    }
    assert_eq!(reader.view.progress, (100.0, 30.0, 30.0));
}

#[test]
fn slider_seeks_within_limits_and_needs_a_duration() {
    let mut reader = reader();
    for (key, time) in [
        ("ArrowLeft", 0.0),
        ("ArrowRight", 5.0),
        ("ArrowUp", 10.0),
        ("ArrowDown", 5.0),
        ("End", 29.95),
        ("ArrowRight", 30.0),
        ("Home", 0.0),
    ] {
        assert!(reader.slider_key(key));
        assert_eq!(reader.view.time, time, "{key}");
    }
    assert!(!reader.slider_key("Tab"));
    reader.seek_ratio(0.5);
    assert_eq!(reader.view.progress, (50.0, 15.0, 30.0));
    reader.seek_ratio(7.0);
    assert_eq!(reader.view.time, 30.0);
    reader.view.duration = f64::NAN;
    assert!(!reader.slider_key("Home"));
    reader.seek_ratio(0.1);
    assert_eq!(reader.view.time, 30.0);
}

#[test]
fn shortcuts_leave_space_to_the_focused_control() {
    let mut reader = reader();
    assert!(!reader.shortcut(" ", true));
    assert!(!reader.view.playing);
    assert!(reader.shortcut(" ", false));
    assert!(reader.view.playing);
    assert!(reader.shortcut("End", true));
    assert_eq!(reader.page(), 10);
    assert!(reader.shortcut("ArrowRight", false));
    assert_eq!(reader.page(), 10, "stays on the last page");
    reader.shortcut("Home", false);
    reader.shortcut("PageUp", false);
    assert_eq!(reader.page(), 1);
    assert!(!reader.shortcut("x", false));
}

#[test]
fn scrolling_moves_the_page_only_while_silent() {
    let mut reader = reader();
    reader.section_visible(Section::Page(5), 0.6);
    reader.section_visible(Section::Page(6), 0.3);
    reader.track_scroll();
    assert_eq!((reader.page(), reader.view.current), (5, 5));
    reader.view.playing = true;
    reader.section_visible(Section::Page(5), 0.0);
    reader.track_scroll();
    assert_eq!(reader.page(), 5);
    reader.view.playing = false;
    reader.track_scroll();
    assert_eq!(reader.page(), 6);
    reader.section_visible(Section::Ending, 0.9);
    reader.track_scroll();
    assert_eq!(reader.page(), 10, "the ending counts as the last page");
    reader.turn(1, true);
    reader.track_scroll();
    assert_eq!(reader.page(), 1, "own scrolling is ignored");
    reader.view.now = 901.0;
    reader.track_scroll();
    assert_eq!(reader.page(), 10);
}

#[test]
fn music_loops_through_tracks_and_video_stops_the_narration() {
    let mut reader = reader();
    reader.toggle_music();
    assert!(reader.view.music.1);
    reader.music_ended();
    assert_eq!(reader.view.music.0, 1);
    reader.music_ended();
    assert_eq!(reader.view.music.0, 0);
    reader.toggle_play();
    reader.toggle_video();
    assert!(!reader.view.playing);
    assert_eq!(reader.view.video, (true, true));
    reader.playback_started();
    assert_eq!(
        reader.view.video,
        (true, false),
        "narration pauses the video"
    );
    reader.toggle_video();
    assert_eq!(reader.view.video, (false, false));
}

#[test]
fn stories_without_music_or_recordings_stay_usable() {
    let page = Page {
        silent_pages: (1..=2).collect(),
        ..Page::default()
    };
    let mut reader = Reader::new(page, 2, "pt", 0);
    reader.start();
    reader.toggle_music();
    reader.music_ended();
    assert!(!reader.view.music.1);
    reader.next();
    assert_eq!(reader.page(), 2);
    reader.play_result(PlayFrom::PageTurn, false);
    assert!(!reader.view.button_playing);
}
