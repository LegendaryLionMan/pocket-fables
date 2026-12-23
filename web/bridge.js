/* Browser host of the Rust reader (crates/reader-wasm). It exposes DOM, media, timer
   and Web Audio primitives; every reading decision is taken in WebAssembly. */
(function () {
  'use strict';

  const story = window.__STORY__;
  const root = document.documentElement;
  const decoder = new TextDecoder();
  const encoder = new TextEncoder();
  // Handles seen by Rust: 0 is "missing", 3 is the event being dispatched.
  const refs = [null, document, window, null];
  const handles = new Map([[document, 1], [window, 2]]);
  const free = [];
  let currentEvent = null;
  let audioContext = null;
  let app;

  function node(handle) { return handle === 3 ? currentEvent : refs[handle]; }
  function ref(value) {
    if (!value) return 0;
    if (!handles.has(value)) {
      const handle = free.pop() || refs.length;
      refs[handle] = value;
      handles.set(value, handle);
    }
    return handles.get(value);
  }
  function read(ptr, len) { return decoder.decode(new Uint8Array(app.memory.buffer, ptr, len)); }
  function write(value, out, cap) {
    const bytes = encoder.encode(value == null ? '' : String(value));
    if (cap >= bytes.length) new Uint8Array(app.memory.buffer, out, bytes.length).set(bytes);
    return bytes.length;
  }
  function lookup(ptr, len) {
    return read(ptr, len).split('/').reduce((value, key) => (value == null ? value : value[key]), story);
  }
  function dispatch(handler, arg, value, event) {
    const previous = currentEvent;
    currentEvent = event || null;
    try { app.dispatch(handler, arg, value); } finally { currentEvent = previous; }
  }

  const browser = {
    // Story data stays in JavaScript, so media is never copied into WebAssembly memory.
    story_text: (ptr, len, out, cap) => write(lookup(ptr, len), out, cap),
    story_length: (ptr, len) => (lookup(ptr, len) || []).length,
    story_media(handle, ptr, len) {
      const source = lookup(ptr, len);
      if (!source || !node(handle)) return 0;
      node(handle).src = source;
      return 1;
    },

    select(handle, ptr, len, index) {
      const found = node(handle)?.querySelectorAll(read(ptr, len)) || [];
      return index < 0 ? found.length : ref(found[index]);
    },
    closest: (handle, ptr, len) => Number(Boolean(node(handle)?.closest?.(read(ptr, len)))),
    related: (handle, ptr, len) => ref(node(handle)?.[read(ptr, len)]),
    get_attr: (handle, ptr, len, out, cap) => write(node(handle)?.getAttribute(read(ptr, len)), out, cap),
    get_text: (handle, ptr, len, out, cap) => write(node(handle)?.[read(ptr, len)], out, cap),
    get_number: (handle, ptr, len) => Number(node(handle)?.[read(ptr, len)]),
    set_attr(handle, ptr, len, value, size) { node(handle)?.setAttribute(read(ptr, len), read(value, size)); },
    set_text(handle, ptr, len, value, size) {
      const target = node(handle);
      if (target) target[read(ptr, len)] = read(value, size);
    },
    set_number(handle, ptr, len, value) {
      const target = node(handle);
      if (target) target[read(ptr, len)] = value;
    },
    set_style(handle, ptr, len, value, size) { node(handle)?.style.setProperty(read(ptr, len), read(value, size)); },
    set_class(handle, ptr, len, active) { node(handle)?.classList.toggle(read(ptr, len), Boolean(active)); },
    create: (ptr, len) => ref(document.createElement(read(ptr, len))),
    append(handle, child) { node(handle)?.appendChild(node(child)); },
    append_text(handle, ptr, len) { node(handle)?.appendChild(document.createTextNode(read(ptr, len))); },
    release(handle) {
      if (handle > 3 && refs[handle]) {
        handles.delete(refs[handle]);
        refs[handle] = null;
        free.push(handle);
      }
    },
    invoke(handle, ptr, len) { node(handle)?.[read(ptr, len)]?.(); },
    bounds(handle, width) {
      const rect = node(handle)?.getBoundingClientRect();
      return rect ? (width ? rect.width : rect.left) : 0;
    },
    scroll_to(handle, smooth) {
      node(handle)?.scrollIntoView({ behavior: smooth ? 'smooth' : 'auto', block: 'center' });
    },
    capture_pointer(handle) {
      try { node(handle).setPointerCapture(currentEvent.pointerId); } catch (_) { /* pointer already gone */ }
    },
    listen(handle, ptr, len, handler, arg) {
      node(handle)?.addEventListener(read(ptr, len), (event) => dispatch(handler, arg, 0, event));
    },

    now: () => Date.now(),
    random: () => Math.random(),
    matches: (ptr, len) => Number(Boolean(window.matchMedia?.(read(ptr, len)).matches)),
    timeout: (ms, handler) => window.setTimeout(() => dispatch(handler, 0, 0), ms),
    cancel_timeout(timer) { window.clearTimeout(timer); },

    // Reports each changed entry (-1 when hidden), then the end of the batch.
    observer(margin, len, ratios, size, handler) {
      if (!('IntersectionObserver' in window)) return 0;
      const targets = new Map();
      const observer = new IntersectionObserver((entries) => {
        for (const entry of entries) {
          dispatch(handler, targets.get(entry.target), entry.isIntersecting ? entry.intersectionRatio : -1);
        }
        dispatch(handler, 0, 0);
      }, { rootMargin: read(margin, len), threshold: read(ratios, size).split(' ').map(Number) });
      observer.targets = targets;
      return ref(observer);
    },
    observe(handle, target, arg) {
      if (!node(target)) return;
      node(handle).targets.set(node(target), arg);
      node(handle).observe(node(target));
    },
    unobserve(handle, target) { node(handle).unobserve(node(target)); },

    play(handle, handler, arg) {
      const report = (started) => { if (handler) dispatch(handler, arg, started); };
      Promise.resolve(node(handle)?.play()).then(() => report(1), () => report(0));
    },
    tone(frequency, delay, triangle) {
      try {
        const Context = window.AudioContext || window.webkitAudioContext;
        if (!Context) return;
        audioContext = audioContext || new Context();
        if (audioContext.state === 'suspended') audioContext.resume().catch(() => {});
        const start = audioContext.currentTime + delay;
        const oscillator = audioContext.createOscillator();
        const gain = audioContext.createGain();
        oscillator.type = triangle ? 'triangle' : 'sine';
        oscillator.frequency.setValueAtTime(frequency, start);
        gain.gain.setValueAtTime(0.0001, start);
        gain.gain.exponentialRampToValueAtTime(0.06, start + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.24);
        oscillator.connect(gain);
        gain.connect(audioContext.destination);
        oscillator.start(start);
        oscillator.stop(start + 0.26);
      } catch (_) { /* sounds are optional */ }
    },
  };

  const bytes = Uint8Array.from(atob('{{READER_WASM}}'), (character) => character.charCodeAt(0));
  // Asynchronous on purpose: browsers may refuse to compile large modules on the main thread.
  WebAssembly.instantiate(bytes, { browser }).then(({ instance }) => {
    app = instance.exports;
    app.start();
    root.dataset.reader = 'ready';
  }).catch((error) => {
    // Without WebAssembly the illustrated text stays readable from top to bottom.
    root.classList.remove('reveal-on');
    root.dataset.reader = 'failed';
    console.error('Pocket Fables reader did not start:', error);
  });
})();
