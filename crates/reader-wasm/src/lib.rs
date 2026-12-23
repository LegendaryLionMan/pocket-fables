//! WebAssembly side of the storybook reader.
//!
//! `dom` wraps the primitives supplied by `web/bridge.js`, `page` implements the
//! reader's view over the document and `app` connects browser events to it.
#![cfg(target_arch = "wasm32")]

mod app;
mod dom;
mod page;
