//! Pocket Fables: storybook generation, packaging and verification.
pub mod audit;
pub mod branding;
pub mod browser;
pub mod builder;
pub mod documentation;
pub mod mmx;
pub mod narrate;
pub mod paths;
pub mod qa;
pub mod server;
pub mod site;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
