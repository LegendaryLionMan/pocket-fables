//! Reading logic of Pocket Fables, free of browser and operating-system dependencies.
//!
//! The native builder and the WebAssembly reader share this crate, so sentence
//! splitting and interface texts cannot drift between the page and its script.
pub mod i18n;
mod reader;
pub mod text;

pub use reader::{PlayFrom, Reader, Section, View};

/// Number of steps in the sky, from morning (1) to starry midnight (10).
pub const SKY_STEPS: usize = 10;

/// Sky step for a 1-based page of a story with `pages` pages.
pub fn sky_step(page: usize, pages: usize) -> usize {
    let ratio = page as f64 / pages.max(1) as f64;
    ((ratio * SKY_STEPS as f64 + 0.5).floor() as usize).clamp(1, SKY_STEPS)
}

/// Notes of the short synthesised sounds, in hertz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Turn,
    Fire,
    Complete,
}

impl Sound {
    pub fn notes(self) -> &'static [f64] {
        match self {
            Self::Turn => &[587.33, 880.0],
            Self::Fire => &[220.0, 330.0, 440.0],
            Self::Complete => &[523.25, 659.25, 783.99, 1046.5],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_covers_ten_pages_and_scales_other_lengths() {
        let steps: Vec<_> = (1..=10).map(|page| sky_step(page, 10)).collect();
        assert_eq!(steps, (1..=10).collect::<Vec<_>>());
        assert_eq!(sky_step(1, 40), 1);
        assert_eq!(sky_step(2, 4), 5);
        assert_eq!(sky_step(4, 4), 10);
        assert_eq!(sky_step(1, 0), 10);
    }

    #[test]
    fn interface_texts_are_complete_and_fall_back_to_portuguese() {
        for (key, pt, en, de) in i18n::TEXTS {
            assert!(!pt.is_empty() && !en.is_empty() && !de.is_empty(), "{key}");
            assert_eq!(i18n::TEXTS.iter().filter(|row| row.0 == *key).count(), 1);
        }
        assert_eq!(i18n::text("en", "read_to_me"), Some("Read to me"));
        assert_eq!(i18n::text("es", "read_to_me"), Some("Lê-me"));
        assert_eq!(i18n::text("pt", "missing"), None);
    }
}
