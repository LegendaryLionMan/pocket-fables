//! Repeatable documentation checks and a readability review.
use crate::paths::percent_decode;
use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};
use walkdir::WalkDir;

const SKIP_DIRS: [&str; 6] = [
    ".git",
    ".tmp",
    "dist",
    "node_modules",
    "qa_screenshots",
    "target",
];
/// Logs of the past keep their original wording and length.
const LOGS: [&str; 4] = [
    "CHANGELOG.md",
    "BUG_REPORT.md",
    "PROJECT-REVIEW.md",
    "PROJECTS.md",
];
/// Folders whose files exist only after a build.
const GENERATED: [&str; 3] = [".tmp", "dist", "target"];

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid pattern")
}

static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| regex(r"`+[^`\n]*`+"));
static LINK: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r#"(?P<image>!)?\[(?P<label>(?:\\.|[^\[\]\n]|\[[^\[\]\n]*\](?:\([^()\n]*\))?)*)\]\(\s*(?:<(?P<angled>[^>\n]*)>|(?P<href>(?:[^\s()]|\([^()\n]*\))*))(?:[ \t]+(?:"[^"\n]*"|'[^'\n]*'))?\s*\)"#,
    )
});
static REFERENCE: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?m)^[ \t]{0,3}\[[^\]\n]+\]:[ \t]*(?:<([^>\n]+)>|([^\s]+))"));
static HTML_TAG: LazyLock<Regex> = LazyLock::new(|| regex(r"(?is)<(img|a)\b[^>]*>"));
static ATTRIBUTE: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"(?i)([a-z_:][a-z0-9_.:-]*)\s*=\s*(?:"([^"]*)"|'([^']*)')"#));
static HEADING: LazyLock<Regex> = LazyLock::new(|| regex(r"^#{1,6}\s+(.+?)\s*#*\s*$"));
static ANCHOR: LazyLock<Regex> = LazyLock::new(|| regex(r#"\b(?:id|name)="([^"]+)""#));
static PLAIN_LINK: LazyLock<Regex> = LazyLock::new(|| regex(r"!?\[([^\]]*)\]\([^)]+\)"));
static HTML: LazyLock<Regex> = LazyLock::new(|| regex(r"<[^>]+>"));
static WEB_ADDRESS: LazyLock<Regex> = LazyLock::new(|| regex(r"https?://\S+"));
static WORD: LazyLock<Regex> = LazyLock::new(|| regex(r"[\p{L}\p{N}'-]+"));
static STEP: LazyLock<Regex> = LazyLock::new(|| regex(r"^\s*\d+\.\s+(.+)$"));
static PASSIVE: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"(?i)\b(?:is|are|was|were|be|been)\s+(?:[a-z]+ed|written|shown|kept|cleared|stored|sent|run)\s+by\b",
    )
});

/// A Markdown file with its path from the project root.
struct Document {
    name: String,
    text: String,
}

fn documents(root: &Path) -> Result<Vec<Document>> {
    let mut found = Vec::new();
    let entries = WalkDir::new(root).sort_by_file_name().into_iter();
    for entry in entries.filter_entry(|entry| {
        let name = entry.file_name().to_str().unwrap_or_default();
        entry.depth() == 0 || !entry.file_type().is_dir() || !SKIP_DIRS.contains(&name)
    }) {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type().is_file() && path.extension().is_some_and(|ext| ext == "md") {
            let name = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            let text =
                fs::read_to_string(path).with_context(|| format!("{name} is not valid UTF-8"))?;
            found.push(Document { name, text });
        }
    }
    Ok(found)
}

/// Lines outside fenced code, with the others left empty to keep numbering.
fn prose(text: &str) -> Vec<&str> {
    let mut fence: Option<(u8, usize)> = None;
    text.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let marker = trimmed.bytes().next().unwrap_or(b' ');
            let width = trimmed.bytes().take_while(|byte| *byte == marker).count();
            let delimiter = matches!(marker, b'`' | b'~') && width >= 3;
            match fence {
                Some((open, length)) => {
                    let closes = delimiter && marker == open && width >= length;
                    if closes && trimmed[width..].trim().is_empty() {
                        fence = None;
                    }
                    ""
                }
                None if delimiter => {
                    fence = Some((marker, width));
                    ""
                }
                None => line,
            }
        })
        .collect()
}

/// Heading anchors as GitHub generates them, plus explicit HTML ones.
fn anchors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut counts = BTreeMap::<String, usize>::new();
    for line in prose(text) {
        found.extend(ANCHOR.captures_iter(line).map(|id| id[1].to_owned()));
        let Some(heading) = HEADING.captures(line) else {
            continue;
        };
        let title = PLAIN_LINK.replace_all(&heading[1], "$1").to_lowercase();
        let slug: String = HTML
            .replace_all(&title, "")
            .trim()
            .chars()
            .filter(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | ' '))
            .map(|ch| if ch == ' ' { '-' } else { ch })
            .collect();
        let count = counts.entry(slug.clone()).or_default();
        found.insert(match *count {
            0 => slug,
            repeated => format!("{slug}-{repeated}"),
        });
        *count += 1;
    }
    found
}

fn external(href: &str) -> bool {
    let drive = href.as_bytes().get(1) == Some(&b':');
    !drive && (href.starts_with("//") || url::Url::parse(href).is_ok())
}

/// Path from the root of a link found in `document`.
fn target(document: &str, file: &str) -> Option<PathBuf> {
    let decoded = percent_decode(file)?.replace('\\', "/");
    if decoded.contains(':') {
        return None;
    }
    let mut path = Path::new(document).parent()?.to_owned();
    for component in Path::new(&decoded).components() {
        match component {
            Component::Normal(part) => path.push(part),
            Component::CurDir => {}
            Component::ParentDir if path.pop() => {}
            _ => return None,
        }
    }
    Some(path)
}

fn check_link(root: &Path, document: &Document, href: &str) -> Result<(), String> {
    let href = href.trim();
    if href.is_empty() || external(href) {
        return Ok(());
    }
    let (file, anchor) = href.split_once('#').unwrap_or((href, ""));
    let file = file.split('?').next().unwrap_or_default();
    let path = if file.is_empty() {
        PathBuf::from(&document.name)
    } else {
        target(&document.name, file).ok_or("link leaves the project")?
    };
    let generated = path.components().next().is_some_and(
        |first| matches!(first, Component::Normal(name) if GENERATED.iter().any(|dir| name == *dir)),
    );
    let full = root.join(&path);
    if generated {
        return Ok(());
    }
    let real = full.canonicalize().map_err(|_| "missing local target")?;
    if !real.starts_with(root) {
        return Err("link leaves the project".into());
    }
    if anchor.is_empty() || path.extension().is_none_or(|extension| extension != "md") {
        return Ok(());
    }
    let text = fs::read_to_string(&full).map_err(|error| error.to_string())?;
    let anchor = percent_decode(anchor).ok_or("invalid anchor")?;
    if anchors(&text).contains(&anchor) {
        Ok(())
    } else {
        Err("missing anchor".into())
    }
}

fn check_links(root: &Path, document: &Document, errors: &mut Vec<String>) {
    let text = prose(&document.text)
        .iter()
        // Keep code-formatted link labels, but not links shown as code.
        .map(|line| INLINE_CODE.replace_all(line, "x"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut report = |offset: usize, message: &str, href: &str| {
        let line = text[..offset].matches('\n').count() + 1;
        errors.push(format!("{}:{line}: {message}: {href}", document.name));
    };
    for found in LINK.captures_iter(&text) {
        let offset = found.get(0).map_or(0, |all| all.start());
        let href = found.name("angled").or(found.name("href"));
        let href = href.map_or("", |href| href.as_str());
        if found.name("image").is_some() && found["label"].trim().is_empty() {
            report(offset, "image without alt text", href);
        }
        if let Err(message) = check_link(root, document, href) {
            report(offset, &message, href);
        }
        // A badge is an image inside the label of a link.
        for image in LINK.captures_iter(&found["label"]) {
            let href = image.name("href").map_or("", |href| href.as_str());
            if let Err(message) = check_link(root, document, href) {
                report(offset, &message, href);
            }
        }
    }
    for found in REFERENCE.captures_iter(&text) {
        let offset = found.get(0).map_or(0, |all| all.start());
        let href = found.get(1).or(found.get(2));
        let href = href.map_or("", |href| href.as_str());
        if let Err(message) = check_link(root, document, href) {
            report(offset, &message, href);
        }
    }
    for tag in HTML_TAG.captures_iter(&text) {
        let offset = tag.get(0).map_or(0, |all| all.start());
        let attributes: BTreeMap<String, &str> = ATTRIBUTE
            .captures_iter(&tag[0])
            .map(|found| {
                let value = found.get(2).or(found.get(3));
                let value = value.map_or("", |value| value.as_str());
                (found[1].to_lowercase(), value)
            })
            .collect();
        let image = tag[1].eq_ignore_ascii_case("img");
        let href = attributes.get(if image { "src" } else { "href" });
        let href = href.copied().unwrap_or_default();
        if image
            && attributes
                .get("alt")
                .is_none_or(|alt| alt.trim().is_empty())
        {
            report(offset, "image without alt text", href);
        }
        if let Err(message) = check_link(root, document, href) {
            report(offset, &message, href);
        }
    }
}

/// Every Mermaid diagram needs its meaning in words within the same section.
fn check_diagrams(document: &Document, errors: &mut Vec<String>) {
    let lines: Vec<_> = document.text.lines().collect();
    let words = prose(&document.text);
    for (index, line) in lines.iter().enumerate() {
        if !line.trim_start().starts_with("```mermaid") {
            continue;
        }
        let heading = |line: &&str| line.starts_with('#');
        let start = words[..index].iter().rposition(heading);
        let start = start.map_or(0, |found| found + 1);
        let end = words[index..].iter().position(heading);
        let end = end.map_or(words.len(), |found| index + found);
        let explained = words[start..end].iter().any(|line| {
            let line = line.trim();
            !line.starts_with("<!--") && line.chars().any(char::is_alphabetic)
        });
        if !explained {
            errors.push(format!(
                "{}:{}: diagram without a written equivalent",
                document.name,
                index + 1
            ));
        }
    }
}

/// Broken links and anchors, and images or diagrams without a text equivalent.
pub fn check(root: &Path) -> Result<Vec<String>> {
    let root = root.canonicalize()?;
    let mut errors = Vec::new();
    for document in documents(&root)? {
        check_links(&root, &document, &mut errors);
        check_diagrams(&document, &mut errors);
    }
    Ok(errors)
}

/// A readability suggestion.
#[derive(Debug, Serialize)]
pub struct Hint {
    pub path: String,
    pub line: usize,
    pub rule: &'static str,
    pub message: String,
}

impl fmt::Display for Hint {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}:{}: {}", self.path, self.line, self.message)
    }
}

fn plain(text: &str) -> String {
    let text = INLINE_CODE.replace_all(text, "code");
    let text = PLAIN_LINK.replace_all(&text, "$1");
    let text = WEB_ADDRESS.replace_all(&text, "address");
    HTML.replace_all(&text, " ").replace(['*', '~'], "")
}

fn count_words(text: &str) -> usize {
    WORD.find_iter(text).count()
}

struct Review<'a> {
    path: &'a str,
    hints: Vec<Hint>,
    paragraph: String,
    paragraph_line: usize,
    steps: usize,
    steps_line: usize,
}

impl Review<'_> {
    fn hint(&mut self, line: usize, rule: &'static str, message: String) {
        self.hints.push(Hint {
            path: self.path.into(),
            line,
            rule,
            message,
        });
    }

    fn end_steps(&mut self) {
        let steps = std::mem::take(&mut self.steps);
        if steps > 6 {
            let message = format!("Procedure with {steps} steps (aim for 6)");
            self.hint(self.steps_line, "advisory.procedure_too_long", message);
        }
    }

    fn end_paragraph(&mut self) {
        let text = plain(&std::mem::take(&mut self.paragraph));
        let line = self.paragraph_line;
        let sentences: Vec<_> = text.split_inclusive(['.', '!', '?']).collect();
        // Only a mark followed by a space ends a sentence.
        let mut joined = vec![String::new()];
        for part in sentences {
            if part.starts_with(char::is_whitespace)
                && joined.last().is_some_and(|s| s.ends_with(['.', '!', '?']))
            {
                joined.push(String::new());
            }
            if let Some(last) = joined.last_mut() {
                last.push_str(part);
            }
        }
        let (count, words) = (joined.len(), count_words(&text));
        if count > 6 || words > 90 {
            let message =
                format!("Paragraph with {count} sentences and {words} words (aim for 6 and 90)");
            self.hint(line, "advisory.paragraph_too_long", message);
        }
        let longest = joined.iter().map(|text| count_words(text)).max();
        if let Some(words) = longest.filter(|words| *words > 25) {
            let message = format!("Sentence with {words} words (aim for 25)");
            self.hint(line, "advisory.sentence_too_long", message);
        }
    }
}

/// Suggest shorter steps, sentences and paragraphs. Never blocks anything.
pub fn advise(root: &Path) -> Result<Vec<Hint>> {
    let mut hints = Vec::new();
    for document in documents(root)? {
        let file = document.name.rsplit('/').next().unwrap_or_default();
        if LOGS.contains(&file) {
            continue;
        }
        let mut review = Review {
            path: &document.name,
            hints: Vec::new(),
            paragraph: String::new(),
            paragraph_line: 0,
            steps: 0,
            steps_line: 0,
        };
        let mut front_matter = document.text.starts_with("---");
        for (index, raw) in prose(&document.text).into_iter().enumerate() {
            let (line, text) = (index + 1, raw.trim());
            if front_matter {
                front_matter = index == 0 || text != "---";
                continue;
            }
            if text.is_empty() || text.starts_with(['#', '|', '>', '<']) || text == "---" {
                review.end_paragraph();
                if text.starts_with('#') {
                    review.end_steps();
                }
                continue;
            }
            if let Some(step) = STEP.captures(raw) {
                review.end_paragraph();
                if review.steps == 0 {
                    review.steps_line = line;
                }
                review.steps += 1;
                let words = count_words(&plain(&step[1]));
                if words > 20 {
                    let message = format!("Step with {words} words (aim for 20)");
                    review.hint(line, "advisory.step_too_long", message);
                }
            } else {
                review.end_steps();
                if text.starts_with("- ") || text.starts_with("* ") {
                    review.end_paragraph();
                } else {
                    if review.paragraph.is_empty() {
                        review.paragraph_line = line;
                    }
                    review.paragraph.push_str(text);
                    review.paragraph.push(' ');
                }
            }
            if PASSIVE.is_match(&plain(text)) {
                let message = "Consider the active voice".into();
                review.hint(line, "advisory.passive_voice", message);
            }
        }
        review.end_paragraph();
        review.end_steps();
        hints.append(&mut review.hints);
    }
    Ok(hints)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let temp = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let path = temp.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        temp
    }

    #[test]
    fn valid_links_anchors_and_examples_pass() {
        let guide = r#"# Guia rápido: `build` & mais
## Passos
## Passos
<a id="extra"></a>
[Topo](#guia-rápido-build--mais) [Outro](#passos-1) [Extra](#extra)
[Raiz](<../read me.md#início>) [Escapado](../read%20me.md?x=1#in%C3%ADcio)
![Imagem](../a.png "título") [![Selo](../a.png)](https://example.com)
<img alt='Uma' src="../a.png"> [Gerado](../dist/x.html) [Referência][ref]
[ref]: ../a.png
`[exemplo](nada.md)`
```markdown
![](nada.png)
```
"#;
        let temp = project(&[
            ("docs/guide.md", guide),
            ("read me.md", "# Início"),
            ("a.png", ""),
        ]);
        assert_eq!(check(temp.path()).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn broken_documents_are_reported_with_their_line() {
        let temp = project(&[
            (
                "docs/guide.md",
                "[a](missing.md)\n![](../a.png)\n<img src='../a.png' alt=' '>\n[b](../../x.md)\n[c](%2e%2e/%2e%2e/x.md)\n[d](#nada)\n[e]: gone.md\n[![f](gone.png)](https://example.com)\n",
            ),
            ("diagram.md", "# A\n```mermaid\na-->b\n```\n# B\nText\n"),
            ("a.png", ""),
        ]);
        let errors = check(temp.path()).unwrap();
        for expected in [
            "docs/guide.md:1: missing local target",
            "docs/guide.md:2: image without alt text",
            "docs/guide.md:3: image without alt text",
            "docs/guide.md:4: link leaves the project",
            "docs/guide.md:5: link leaves the project",
            "docs/guide.md:6: missing anchor",
            "docs/guide.md:7: missing local target",
            "docs/guide.md:8: missing local target",
            "diagram.md:2: diagram without a written equivalent",
        ] {
            let found = errors.iter().any(|error| error.starts_with(expected));
            assert!(found, "{expected} not in {errors:#?}");
        }
        assert_eq!(errors.len(), 9);
    }

    #[test]
    fn advice_covers_length_and_skips_logs() {
        let long = "palavra ".repeat(30);
        let steps = "1. Abre o livro.\n".repeat(7);
        let temp = project(&[
            (
                "guide.md",
                &format!("---\n{long}\n---\n# T\n{long}\n\n1. {long}\n\n# U\n{steps}"),
            ),
            ("CHANGELOG.md", &long),
        ]);
        let hints = advise(temp.path()).unwrap();
        let rules: Vec<_> = hints.iter().map(|hint| (hint.line, hint.rule)).collect();
        assert_eq!(
            rules,
            [
                (5, "advisory.sentence_too_long"),
                (7, "advisory.step_too_long"),
                (10, "advisory.procedure_too_long"),
            ]
        );
    }
}
