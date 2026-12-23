//! Static file server on the loopback interface, for previews and browser checks.
use crate::paths::percent_decode;
use anyhow::{Result, anyhow, ensure};
use std::{
    fs,
    path::{Component, Path, PathBuf},
    sync::Arc,
    thread::{self, JoinHandle},
};
use tiny_http::{Header, Method, Request, Response, Server};

/// Serves a folder until it is dropped.
pub struct Running {
    server: Arc<Server>,
    worker: Option<JoinHandle<()>>,
    pub url: String,
}

/// Start serving `folder` at 127.0.0.1. Port 0 picks a free one.
pub fn start(folder: &Path, port: u16) -> Result<Running> {
    ensure!(folder.is_dir(), "{} is not a folder", folder.display());
    let root = folder.canonicalize()?;
    let server = Server::http(("127.0.0.1", port)).map_err(|error| anyhow!("{error}"))?;
    let server = Arc::new(server);
    let url = format!("http://{}", server.server_addr());
    let requests = Arc::clone(&server);
    let worker = thread::spawn(move || {
        for request in requests.incoming_requests() {
            // A browser may close the connection early; the next request still works.
            let _ = answer(&root, request);
        }
    });
    Ok(Running {
        server,
        worker: Some(worker),
        url,
    })
}

impl Running {
    /// Serve until the process ends.
    pub fn wait(mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.server.unblock();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Find the file of a URL path without ever leaving `root`.
fn resolve(root: &Path, url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next()?;
    let decoded = percent_decode(path)?;
    let relative = Path::new(decoded.trim_start_matches('/'));
    if decoded.contains(['\\', ':', '\0'])
        || !relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return None;
    }
    let mut file = root.join(relative);
    if file.is_dir() {
        file.push("index.html");
    }
    let file = file.canonicalize().ok()?;
    (file.is_file() && file.starts_with(root)).then_some(file)
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("webmanifest") => "application/manifest+json",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("mp3") => "audio/mpeg",
        Some("mp4") => "video/mp4",
        _ => "application/octet-stream",
    }
}

fn answer(root: &Path, request: Request) -> Result<()> {
    if !matches!(request.method(), Method::Get | Method::Head) {
        return Ok(request.respond(Response::empty(405))?);
    }
    let Some(path) = resolve(root, request.url()) else {
        return Ok(request.respond(Response::empty(404))?);
    };
    let mut response = Response::from_file(fs::File::open(&path)?);
    for (name, value) in [
        ("Content-Type", content_type(&path)),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
    ] {
        response.add_header(Header::from_bytes(name, value).map_err(|()| anyhow!("Bad header"))?);
    }
    Ok(request.respond(response)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_files_only_from_its_folder() {
        let temp = tempfile::tempdir().unwrap();
        let site = temp.path().join("site");
        fs::create_dir_all(site.join("a story")).unwrap();
        fs::write(temp.path().join("secret.html"), "secret").unwrap();
        fs::write(site.join("index.html"), "shelf").unwrap();
        fs::write(site.join("a story/book.html"), "book").unwrap();
        let running = start(&site, 0).unwrap();
        let http = reqwest::blocking::Client::builder()
            .no_proxy()
            .build()
            .unwrap();
        let get = |path: &str| {
            let response = http.get(format!("{}{path}", running.url)).send().unwrap();
            (response.status().as_u16(), response.text().unwrap())
        };
        assert_eq!(get("/"), (200, "shelf".into()));
        assert_eq!(get("/a%20story/book.html?page=2"), (200, "book".into()));
        for path in [
            "/missing",
            "/%2e%2e/secret.html",
            "/..%2fsecret.html",
            "/..%5csecret.html",
        ] {
            assert_eq!(get(path).0, 404, "{path}");
        }
        let root = site.canonicalize().unwrap();
        assert_eq!(resolve(&root, "/../secret.html"), None);
        let post = http.post(&running.url).send().unwrap();
        assert_eq!(post.status().as_u16(), 405);
    }
}
