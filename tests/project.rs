//! Repository structure, governance files and skill parity.
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ROOT_FILES: [&str; 15] = [
    ".editorconfig",
    ".gitattributes",
    ".gitignore",
    ".security-ignore.json",
    "AGENTS.md",
    "CHANGELOG.md",
    "CLAUDE.md",
    "Cargo.lock",
    "Cargo.toml",
    "GEMINI.md",
    "LICENSE",
    "README.md",
    "SECURITY.md",
    "build.rs",
    "project-status.json",
];
const ROOT_FOLDERS: [&str; 19] = [
    ".agents",
    ".claude",
    ".git",
    ".github",
    ".tmp",
    "00. Requirements",
    "01. Planning",
    "02. Implementation",
    "03. Testing",
    "04. Documentation",
    "05. Go-Live",
    "crates",
    "dist",
    "qa_screenshots",
    "src",
    "stories",
    "target",
    "tests",
    "tools",
];
const SKILLS: [&str; 6] = [
    "maintain-pocket-fables-docs",
    "pocket-fables-mmx",
    "pocket-fables-mobile-ux",
    "pocket-fables-qa",
    "pocket-fables-story-pipeline",
    "security-and-deps",
];
const REQUIRED: &str = "
.github/CONTRIBUTING.md
.github/ISSUE_TEMPLATE/bug_report.md
.github/ISSUE_TEMPLATE/feature_request.md
.github/PULL_REQUEST_TEMPLATE.md
.github/copilot-instructions.md
.github/dependabot.yml
.github/workflows/auto-release.yml
.github/workflows/ci.yml
.github/workflows/dependency-review.yml
.github/workflows/deps-check.yml
.github/workflows/pages.yml
.github/workflows/release.yml
.github/workflows/security-scan.yml
00. Requirements/REQUIREMENTS.md
01. Planning/IDEAS.md
01. Planning/PLAN.md
02. Implementation/MODULES.md
02. Implementation/README.md
02. Implementation/RUST-MIGRATION.md
03. Testing/BUG_REPORT.md
03. Testing/TESTING.md
04. Documentation/GLOSSARY.md
04. Documentation/HARNESS-RULES.md
04. Documentation/SKILLS.md
04. Documentation/STRUCTURE-POLICY.md
04. Documentation/TECHNICAL.md
04. Documentation/USER_MANUAL.md
04. Documentation/VISUAL-GUIDE.md
04. Documentation/WRITING-GUIDE.md
04. Documentation/header-banner.png
05. Go-Live/RELEASE.md
stories/index.html
tools/branding.json
tools/deps-policy.json
tools/release.json
web/book.css
web/book.html
web/bridge.js
web/icons/favicon-64.png
web/shelf.html
web/sw.js";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(name: &str) -> String {
    fs::read_to_string(root().join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn json(name: &str) -> Value {
    serde_json::from_str(&read(name)).unwrap()
}

/// Files of the project, without local build output.
fn files(folder: &Path) -> Vec<PathBuf> {
    let skipped = [
        ".git",
        ".tmp",
        "target",
        "dist",
        "qa_screenshots",
        ".claude",
    ];
    walkdir::WalkDir::new(folder)
        .into_iter()
        .filter_entry(|entry| !skipped.iter().any(|name| entry.file_name() == *name))
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect()
}

#[test]
fn required_files_exist() {
    for name in ROOT_FILES {
        assert!(
            name == ".security-ignore.json" || root().join(name).is_file(),
            "{name}"
        );
    }
    for name in REQUIRED.trim().lines() {
        assert!(root().join(name).is_file(), "{name}");
    }
}

#[test]
fn root_stays_tidy() {
    for entry in fs::read_dir(root()).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let known = if entry.file_type().unwrap().is_dir() {
            name == "web" || ROOT_FOLDERS.contains(&name.as_str())
        } else {
            // Git worktrees keep a `.git` file.
            name == ".git" || ROOT_FILES.contains(&name.as_str())
        };
        assert!(known, "{name}: see 04. Documentation/STRUCTURE-POLICY.md");
    }
}

#[test]
fn project_status_is_valid() {
    let status = json("project-status.json");
    let stages = ["00", "01", "02", "03", "04", "05"];
    assert!(stages.contains(&status["stage"].as_str().unwrap()));
    assert_eq!(status["kind"], "project");
    for field in ["name", "focus"] {
        assert!(!status[field].as_str().unwrap().trim().is_empty());
    }
    for field in ["repo", "version", "revision", "synced_at"] {
        assert!(!status["boilerplate"][field].is_null(), "{field}");
    }
    let topics = status["github"]["topics"].as_array().unwrap();
    assert!(
        (1..=20).contains(&topics.len()),
        "GitHub accepts up to 20 topics"
    );
    for topic in topics.iter().map(|topic| topic.as_str().unwrap()) {
        let valid = |ch: char| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-';
        assert!(topic.len() <= 50 && topic.chars().all(valid), "{topic}");
    }
}

#[test]
fn skills_are_identical_for_every_agent() {
    let content = |tree: &str| -> BTreeSet<(PathBuf, Vec<u8>)> {
        let folder = root().join(tree);
        files(&folder)
            .into_iter()
            .map(|path| {
                let bytes = fs::read(&path).unwrap();
                (path.strip_prefix(&folder).unwrap().to_owned(), bytes)
            })
            .collect()
    };
    let agents = content(".agents/skills");
    assert!(
        agents == content(".github/skills"),
        "Copy .agents/skills to .github/skills"
    );
    let names: BTreeSet<_> = agents
        .iter()
        .filter_map(|(path, _)| path.iter().next()?.to_str())
        .collect();
    assert_eq!(names, SKILLS.into_iter().collect());
}

#[test]
fn versions_agree() {
    assert_eq!(json("tools/branding.json")["version"], VERSION);
    assert!(read("README.md").contains(&format!("v{VERSION}")));
    assert!(read("CHANGELOG.md").contains(&format!("## [v{VERSION}]")));
}

#[test]
fn documentation_is_sound() {
    let errors = pocket_fables::documentation::check(root()).unwrap();
    assert_eq!(errors, Vec::<String>::new());
    for path in files(root()) {
        if path.extension().is_some_and(|extension| extension == "md") {
            let text = fs::read(&path).unwrap();
            assert!(!text.contains(&0), "{}", path.display());
        }
    }
}

/// The Rust version replaces the Python one instead of living beside it.
#[test]
fn no_python_is_left() {
    for path in files(root()) {
        let name = path.file_name().unwrap().to_str().unwrap();
        let python = name.ends_with(".py") || name == "pyproject.toml";
        assert!(
            !python && !name.starts_with("requirements.txt"),
            "{}",
            path.display()
        );
    }
    for path in files(&root().join(".github/workflows")) {
        let text = fs::read_to_string(&path).unwrap().to_lowercase();
        assert!(
            !text.contains("python") && !text.contains("pip "),
            "{}",
            path.display()
        );
    }
}

#[test]
fn browser_code_stays_small_and_local() {
    let scripts: Vec<_> = files(root())
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "js" || extension == "ts")
        })
        .map(|path| {
            path.strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(scripts, ["web/bridge.js", "web/sw.js"]);
    for name in [
        "web/book.css",
        "web/book.html",
        "web/bridge.js",
        "web/shelf.html",
    ] {
        // A link that the reader may follow is not a file that the page loads.
        let text = read(name)
            .replace("http://www.w3.org/2000/svg", "")
            .replace(
                "<a href=\"https://github.com/LegendaryLionMan/pocket-fables/releases/",
                "",
            );
        assert!(
            !text.contains("http://") && !text.contains("https://"),
            "{name}"
        );
    }
}

#[test]
fn reader_crates_have_no_dependencies() {
    // build.rs compiles them with rustc alone.
    let lock: String = read("Cargo.lock").replace("\r\n", "\n");
    let package = |name: &str| {
        let start = lock.find(&format!("name = \"{name}\"")).unwrap();
        lock[start..].split("\n\n").next().unwrap().to_owned()
    };
    assert!(!package("reader-core").contains("dependencies"));
    let wasm = package("reader-wasm");
    assert!(
        wasm.contains("dependencies = [\n \"reader-core\",\n]"),
        "{wasm}"
    );
}

#[test]
fn text_files_use_line_feeds() {
    let output = Command::new("git")
        .args(["ls-files", "--eol"])
        .current_dir(root())
        .output();
    let Ok(output) = output else { return };
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        assert!(
            !line.starts_with("i/crlf") && !line.starts_with("i/mixed"),
            "{line}"
        );
    }
}
