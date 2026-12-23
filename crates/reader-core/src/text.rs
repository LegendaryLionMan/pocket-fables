//! Text helpers shared by the page builder and the reader.

/// Split a paragraph into read-along sentences, keeping the punctuation.
///
/// Fragments of up to three characters (such as a closing quote) join the
/// previous sentence.
pub fn split_sentences(text: &str) -> Vec<String> {
    let text = text.trim();
    let mut sentences: Vec<String> = Vec::new();
    let mut push = |part: &str| {
        if part.is_empty() {
            return;
        }
        match sentences.last_mut() {
            Some(last) if part.chars().count() <= 3 => {
                last.push(' ');
                last.push_str(part);
            }
            _ => sentences.push(part.to_owned()),
        }
    };
    let mut start = 0;
    let mut previous = ' ';
    let mut chars = text.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch.is_whitespace() && matches!(previous, '.' | '!' | '?' | '…' | '»' | '"') {
            push(&text[start..index]);
            while chars.next_if(|(_, next)| next.is_whitespace()).is_some() {}
            start = chars.peek().map_or(text.len(), |(next, _)| *next);
        }
        previous = ch;
    }
    push(&text[start..]);
    sentences
}

/// Format seconds as `m:ss`. Unknown durations read `0:00`.
pub fn clock(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return "0:00".into();
    }
    let seconds = seconds as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_keep_punctuation_and_join_fragments() {
        assert_eq!(
            split_sentences("  Olá mundo! Que dia… «Sim.» Fim da história. "),
            ["Olá mundo!", "Que dia…", "«Sim.»", "Fim da história."]
        );
        assert_eq!(
            split_sentences("Disse ela. ❤! Fim."),
            ["Disse ela. ❤!", "Fim."]
        );
        assert_eq!(split_sentences("Um.  \n Outro lado"), ["Um.", "Outro lado"]);
        assert_eq!(split_sentences("Só isto"), ["Só isto"]);
        assert!(split_sentences(" \n").is_empty());
    }

    #[test]
    fn clock_matches_the_player_readout() {
        for (seconds, expected) in [
            (0.0, "0:00"),
            (9.99, "0:09"),
            (75.2, "1:15"),
            (600.0, "10:00"),
            (-1.0, "0:00"),
            (f64::NAN, "0:00"),
            (f64::INFINITY, "0:00"),
        ] {
            assert_eq!(clock(seconds), expected);
        }
    }
}
