//! Safe wrappers for the browser functions in `web/bridge.js`.

mod host {
    #[link(wasm_import_module = "browser")]
    unsafe extern "C" {
        pub fn story_text(path: *const u8, len: usize, out: *mut u8, cap: usize) -> usize;
        pub fn story_length(path: *const u8, len: usize) -> usize;
        pub fn story_media(node: u32, path: *const u8, len: usize) -> u32;
        pub fn select(node: u32, selector: *const u8, len: usize, index: i32) -> u32;
        pub fn closest(node: u32, selector: *const u8, len: usize) -> u32;
        pub fn related(node: u32, key: *const u8, len: usize) -> u32;
        pub fn get_attr(node: u32, key: *const u8, len: usize, out: *mut u8, cap: usize) -> usize;
        pub fn get_text(node: u32, key: *const u8, len: usize, out: *mut u8, cap: usize) -> usize;
        pub fn get_number(node: u32, key: *const u8, len: usize) -> f64;
        pub fn set_attr(node: u32, key: *const u8, len: usize, value: *const u8, size: usize);
        pub fn set_text(node: u32, key: *const u8, len: usize, value: *const u8, size: usize);
        pub fn set_number(node: u32, key: *const u8, len: usize, value: f64);
        pub fn set_style(node: u32, key: *const u8, len: usize, value: *const u8, size: usize);
        pub fn set_class(node: u32, name: *const u8, len: usize, active: u32);
        pub fn create(tag: *const u8, len: usize) -> u32;
        pub fn append(node: u32, child: u32);
        pub fn append_text(node: u32, text: *const u8, len: usize);
        pub fn release(node: u32);
        pub fn invoke(node: u32, method: *const u8, len: usize);
        pub fn bounds(node: u32, width: u32) -> f64;
        pub fn scroll_to(node: u32, smooth: u32);
        pub fn capture_pointer(node: u32);
        pub fn listen(node: u32, event: *const u8, len: usize, handler: u32, arg: u32);
        pub safe fn now() -> f64;
        pub safe fn random() -> f64;
        pub fn matches(query: *const u8, len: usize) -> u32;
        pub safe fn timeout(ms: u32, handler: u32) -> u32;
        pub safe fn cancel_timeout(timer: u32);
        pub fn observer(
            margin: *const u8,
            len: usize,
            ratios: *const u8,
            size: usize,
            handler: u32,
        ) -> u32;
        pub fn observe(observer: u32, target: u32, arg: u32);
        pub fn unobserve(observer: u32, target: u32);
        pub fn play(node: u32, handler: u32, arg: u32);
        pub safe fn tone(frequency: f64, delay: f64, triangle: u32);
    }
}

pub use host::{cancel_timeout, now, random, timeout, tone};

/// A browser object. Handle 0 is a missing object, on which every call is a no-op.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Node(u32);

pub const DOCUMENT: Node = Node(1);
/// The event being dispatched. Only valid inside a handler.
pub const EVENT: Node = Node(3);

/// Read a string by asking for its size first.
fn string(read: impl Fn(*mut u8, usize) -> usize) -> String {
    let mut bytes = vec![0; read(std::ptr::null_mut(), 0)];
    read(bytes.as_mut_ptr(), bytes.len());
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn id(name: &str) -> Node {
    DOCUMENT.find(&format!("#{name}"))
}

pub fn story(path: &str) -> String {
    string(|out, cap| unsafe { host::story_text(path.as_ptr(), path.len(), out, cap) })
}

pub fn story_length(path: &str) -> usize {
    unsafe { host::story_length(path.as_ptr(), path.len()) }
}

pub fn media(query: &str) -> bool {
    unsafe { host::matches(query.as_ptr(), query.len()) != 0 }
}

pub fn create(tag: &str) -> Node {
    Node(unsafe { host::create(tag.as_ptr(), tag.len()) })
}

pub fn observer(margin: &str, ratios: &str, handler: u32) -> Node {
    Node(unsafe {
        host::observer(
            margin.as_ptr(),
            margin.len(),
            ratios.as_ptr(),
            ratios.len(),
            handler,
        )
    })
}

impl Node {
    pub fn present(self) -> bool {
        self.0 != 0
    }

    pub fn find(self, selector: &str) -> Self {
        Self(unsafe { host::select(self.0, selector.as_ptr(), selector.len(), 0) })
    }

    pub fn all(self, selector: &str) -> Vec<Self> {
        let at = |index| unsafe { host::select(self.0, selector.as_ptr(), selector.len(), index) };
        (0..at(-1)).map(|index| Self(at(index as i32))).collect()
    }

    pub fn closest(self, selector: &str) -> bool {
        unsafe { host::closest(self.0, selector.as_ptr(), selector.len()) != 0 }
    }

    pub fn related(self, key: &str) -> Self {
        Self(unsafe { host::related(self.0, key.as_ptr(), key.len()) })
    }

    pub fn attr(self, key: &str) -> String {
        string(|out, cap| unsafe { host::get_attr(self.0, key.as_ptr(), key.len(), out, cap) })
    }

    pub fn string(self, key: &str) -> String {
        string(|out, cap| unsafe { host::get_text(self.0, key.as_ptr(), key.len(), out, cap) })
    }

    pub fn number(self, key: &str) -> f64 {
        unsafe { host::get_number(self.0, key.as_ptr(), key.len()) }
    }

    pub fn set_attr(self, key: &str, value: &str) {
        unsafe { host::set_attr(self.0, key.as_ptr(), key.len(), value.as_ptr(), value.len()) }
    }

    pub fn set_flag(self, key: &str, value: bool) {
        self.set_attr(key, if value { "true" } else { "false" });
    }

    pub fn set_string(self, key: &str, value: &str) {
        unsafe { host::set_text(self.0, key.as_ptr(), key.len(), value.as_ptr(), value.len()) }
    }

    pub fn set_text(self, value: &str) {
        self.set_string("textContent", value);
    }

    /// Set a numeric or boolean property.
    pub fn set_number(self, key: &str, value: f64) {
        unsafe { host::set_number(self.0, key.as_ptr(), key.len(), value) }
    }

    pub fn style(self, key: &str, value: &str) {
        unsafe { host::set_style(self.0, key.as_ptr(), key.len(), value.as_ptr(), value.len()) }
    }

    pub fn class(self, name: &str, active: bool) {
        unsafe { host::set_class(self.0, name.as_ptr(), name.len(), active as u32) }
    }

    /// Remove and add a class so that its CSS animation runs again.
    pub fn replay_class(self, name: &str) {
        self.class(name, false);
        self.number("offsetWidth");
        self.class(name, true);
    }

    pub fn append(self, child: Self) {
        unsafe { host::append(self.0, child.0) }
    }

    pub fn append_text(self, text: &str) {
        unsafe { host::append_text(self.0, text.as_ptr(), text.len()) }
    }

    /// Let the browser reclaim an object that Rust no longer uses.
    pub fn release(self) {
        unsafe { host::release(self.0) }
    }

    pub fn call(self, method: &str) {
        unsafe { host::invoke(self.0, method.as_ptr(), method.len()) }
    }

    pub fn left(self) -> f64 {
        unsafe { host::bounds(self.0, 0) }
    }

    pub fn width(self) -> f64 {
        unsafe { host::bounds(self.0, 1) }
    }

    pub fn scroll_into_view(self, smooth: bool) {
        unsafe { host::scroll_to(self.0, smooth as u32) }
    }

    pub fn capture_pointer(self) {
        unsafe { host::capture_pointer(self.0) }
    }

    pub fn listen(self, event: &str, handler: u32, arg: u32) {
        unsafe { host::listen(self.0, event.as_ptr(), event.len(), handler, arg) }
    }

    pub fn observe(self, target: Self, arg: u32) {
        unsafe { host::observe(self.0, target.0, arg) }
    }

    pub fn unobserve(self, target: Self) {
        unsafe { host::unobserve(self.0, target.0) }
    }

    /// Use an embedded recording as the media source. Returns whether it exists.
    pub fn load_media(self, path: &str) -> bool {
        unsafe { host::story_media(self.0, path.as_ptr(), path.len()) != 0 }
    }

    /// Start playback and report to `handler` (0 for nobody) once it starts or fails.
    pub fn play(self, handler: u32, arg: u32) {
        unsafe { host::play(self.0, handler, arg) }
    }
}
