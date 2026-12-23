//! European Portuguese vocabulary lockdown and text integrity audit.
//!
//! Flags Brazilian Portuguese terms and stray CJK characters that multilingual
//! models sometimes leak into the prose.
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value};
use std::sync::LazyLock;

/// Brazilian term, European replacement and context.
const BLOCKLIST: &[(&str, &str, &str)] = &[
    ("trem", "comboio", "train"),
    ("ônibus", "autocarro", "bus"),
    ("onibus", "autocarro", "bus"),
    ("celular", "telemóvel", "mobile phone"),
    ("a gente", "nós", "we (colloquial PT-BR)"),
    ("legal", "fixe / giro", "cool"),
    ("sorvete", "gelado", "ice cream"),
    ("suco", "sumo", "juice"),
    ("cafezinho", "café / bica", "coffee"),
    ("festa junina", "santos populares", "June festivals"),
    ("cachorro", "cão", "dog (in neutral kid prose)"),
    ("geladeira", "frigorífico", "fridge"),
    ("banheiro", "casa de banho", "bathroom"),
    ("xícara", "chávena", "cup"),
    ("xicara", "chávena", "cup"),
    ("abacaxi", "ananás", "pineapple"),
    ("bater papo", "conversar", "chat"),
    (
        "vocês estão",
        "vocês estão / estais (check PT-PT tone)",
        "2nd person plural",
    ),
];

static TERMS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    BLOCKLIST
        .iter()
        .map(|(term, ..)| Regex::new(&format!("(?i){}", regex::escape(term))).expect("valid term"))
        .collect()
});
static CJK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\u{4e00}-\u{9fff}\u{3400}-\u{4dbf}\u{3040}-\u{30ff}\u{ac00}-\u{d7af}]+")
        .expect("valid ranges")
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub r#type: &'static str,
    pub term: &'static str,
    pub matched_text: String,
    pub replacement: &'static str,
    pub context: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Page {
    pub word_count: usize,
    pub flags: Vec<Finding>,
    pub flag_count: usize,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub pages: Map<String, Value>,
    pub total_flags: usize,
    pub word_count: usize,
    pub verdict: &'static str,
}

/// Letters and digits, including the accented Latin letters used in Portuguese.
fn in_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, 'À'..='Ö' | 'Ø'..='ö' | 'ø'..='ÿ')
}

pub fn audit_text(text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (regex, (term, replacement, context)) in TERMS.iter().zip(BLOCKLIST) {
        for found in regex.find_iter(text) {
            let before = text[..found.start()].chars().next_back();
            let after = text[found.end()..].chars().next();
            if !before.is_some_and(in_word) && !after.is_some_and(in_word) {
                findings.push(Finding {
                    r#type: "pt_br_drift",
                    term,
                    matched_text: found.as_str().into(),
                    replacement,
                    context,
                });
            }
        }
    }
    findings.extend(CJK.find_iter(text).map(|found| Finding {
        r#type: "unexpected_cjk",
        term: "cjk",
        matched_text: found.as_str().into(),
        replacement: "<translate to PT-PT>",
        context: "stray CJK character in Portuguese prose",
    }));
    findings
}

/// Audit every `page_NN` entry of a narrative.
pub fn audit_narrative(narrative: &Map<String, Value>) -> Report {
    let mut keys: Vec<_> = narrative
        .keys()
        .filter(|key| key.starts_with("page_"))
        .collect();
    keys.sort();
    let mut report = Report {
        pages: Map::new(),
        total_flags: 0,
        word_count: 0,
        verdict: "PASS",
    };
    for key in keys {
        let text = match &narrative[key] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        let flags = audit_text(&text);
        let page = Page {
            word_count: text.split_whitespace().count(),
            flag_count: flags.len(),
            flags,
        };
        report.word_count += page.word_count;
        report.total_flags += page.flag_count;
        report.pages.insert(
            key.clone(),
            serde_json::to_value(page).expect("plain report data"),
        );
    }
    if report.total_flags > 0 {
        report.verdict = "FAIL";
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn brazilian_terms_are_flagged_with_accents_and_capitals() {
        for (text, terms) in [
            ("O trem chegou atrasado na estação.", vec!["trem"]),
            ("Apanhei o Ônibus com o celular.", vec!["ônibus", "celular"]),
            (
                "A gente foi comer sorvete e beber suco.",
                vec!["a gente", "sorvete", "suco"],
            ),
            ("Que LEGAL, abri a geladeira!", vec!["legal", "geladeira"]),
        ] {
            let found: Vec<_> = audit_text(text).iter().map(|hit| hit.term).collect();
            assert_eq!(found, terms, "{text}");
        }
    }

    #[test]
    fn terms_inside_other_words_are_allowed() {
        for text in [
            "O comboio partiu da estação enquanto nós comíamos um gelado.",
            "Os passos tremeram e ela ficou trémula.",
            "Uma ideia ilegal? Nada disso, legalmente falando.",
            "Falou da gente boa daquela terra.",
        ] {
            assert_eq!(audit_text(text), [], "{text}");
        }
    }

    #[test]
    fn stray_cjk_characters_are_flagged() {
        for text in ["Chegou uma carta 运送 pelo vento.", "Olá かな!", "Fim 한글"] {
            let hits = audit_text(text);
            assert_eq!(hits.len(), 1, "{text}");
            assert_eq!(hits[0].r#type, "unexpected_cjk");
        }
    }

    #[test]
    fn report_counts_pages_words_and_flags() {
        let narrative = json!({
            "title": "O trem", "page_02": "O trem partiu.", "page_01": "Tudo bem 运送."
        });
        let report = audit_narrative(narrative.as_object().unwrap());
        assert_eq!(
            report.pages.keys().collect::<Vec<_>>(),
            ["page_01", "page_02"]
        );
        assert_eq!((report.word_count, report.total_flags), (6, 2));
        assert_eq!(report.verdict, "FAIL");
    }
}
