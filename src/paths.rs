//! Portable project paths and file helpers.
use anyhow::{Context, Result};
use serde_json::Value;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Locations used by the CLI. `POCKET_FABLES_STORIES_DIR` and
/// `POCKET_FABLES_DIST_DIR` replace the project folders.
#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub stories: PathBuf,
    pub dist: PathBuf,
}

fn is_project(path: &Path) -> bool {
    path.join("project-status.json").is_file()
}

impl Paths {
    /// Find the project from the working directory, or from the manifest when
    /// Cargo runs the CLI from elsewhere.
    pub fn discover() -> Result<Self> {
        let cwd = env::current_dir()?;
        let manifest = env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
        let root = cwd
            .ancestors()
            .find(|path| is_project(path))
            .map(Path::to_owned)
            .or(manifest.filter(|path| is_project(path)))
            .unwrap_or(cwd);
        Ok(Self::new(root, |name| env::var_os(name).map(PathBuf::from)))
    }

    fn new(root: PathBuf, var: impl Fn(&str) -> Option<PathBuf>) -> Self {
        let folder = |name: &str, default: &str| {
            var(name)
                .filter(|path| !path.as_os_str().is_empty())
                .unwrap_or_else(|| root.join(default))
        };
        Self {
            stories: folder("POCKET_FABLES_STORIES_DIR", "stories"),
            dist: folder("POCKET_FABLES_DIST_DIR", "dist"),
            root,
        }
    }
}

/// Story folders (those with a `narrative.json`) in name order.
pub fn story_dirs(stories: &Path) -> Result<Vec<PathBuf>> {
    if !stories.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(stories)? {
        let path = entry?.path();
        if path.join("narrative.json").is_file() {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Name of a story folder, used in links.
pub fn folder_name(path: &Path) -> Result<String> {
    let name = match path.file_name() {
        Some(name) => name.to_owned(),
        None => path.canonicalize()?.file_name().unwrap_or_default().into(),
    };
    Ok(name.to_string_lossy().into_owned())
}

pub fn read_json(path: &Path) -> Result<Value> {
    let bytes = fs::read(path).with_context(|| format!("Reading {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("Invalid JSON in {}", path.display()))
}

/// Replace a file only once its new contents are complete.
pub fn write(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(contents.as_ref())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Temporary files are private; published pages must be readable.
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o644))?;
    }
    file.persist(path)
        .with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

/// Decode `%20`-style escapes. Returns nothing for malformed input.
pub fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let mut digit = || (rest.next()? as char).to_digit(16);
            bytes.push((digit()? * 16 + digit()?) as u8);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

pub fn megabytes(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_replaces_project_folders() {
        let root = PathBuf::from("project");
        let paths = Paths::new(root.clone(), |_| None);
        assert_eq!(paths.stories, root.join("stories"));
        let paths = Paths::new(root.clone(), |name| {
            Some(
                if name.contains("STORIES") {
                    "library"
                } else {
                    ""
                }
                .into(),
            )
        });
        assert_eq!(paths.stories, PathBuf::from("library"));
        assert_eq!(paths.dist, root.join("dist"), "empty values are ignored");
    }

    #[test]
    fn escapes_are_decoded() {
        assert_eq!(percent_decode("a%20%C3%A9+b").as_deref(), Some("a é+b"));
        for text in ["%", "%2", "%zz", "%ff"] {
            assert_eq!(percent_decode(text), None, "{text}");
        }
    }

    #[test]
    fn stories_need_a_narrative() {
        let temp = tempfile::tempdir().unwrap();
        for name in ["b", "a", "draft"] {
            fs::create_dir(temp.path().join(name)).unwrap();
        }
        write(&temp.path().join("b/narrative.json"), "{}").unwrap();
        write(&temp.path().join("a/narrative.json"), "{}").unwrap();
        let names: Vec<_> = story_dirs(temp.path())
            .unwrap()
            .iter()
            .map(|path| folder_name(path).unwrap())
            .collect();
        assert_eq!(names, ["a", "b"]);
        assert!(story_dirs(&temp.path().join("none")).unwrap().is_empty());
    }
}
