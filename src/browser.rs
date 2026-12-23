//! Minimal Chrome DevTools Protocol client for browser checks and captures.
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    env, fs,
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

/// Generous, because a book is a 46 MB document.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Find Chrome, Chromium or Edge. `CHROME_BIN` takes precedence.
pub fn executable() -> Result<PathBuf> {
    if let Some(path) = env::var_os("CHROME_BIN").filter(|path| !path.is_empty()) {
        let path = PathBuf::from(path);
        ensure!(
            path.is_file(),
            "CHROME_BIN is not a file: {}",
            path.display()
        );
        return Ok(path);
    }
    let mut candidates = Vec::new();
    for folder in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
        for name in [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
            "chrome.exe",
            "msedge.exe",
        ] {
            candidates.push(folder.join(name));
        }
    }
    for name in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(folder) = env::var_os(name).map(PathBuf::from) {
            candidates.push(folder.join("Google/Chrome/Application/chrome.exe"));
            candidates.push(folder.join("Microsoft/Edge/Application/msedge.exe"));
        }
    }
    candidates.push("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into());
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .context("Install Chrome, Chromium or Edge, or set CHROME_BIN to its executable.")
}

/// Screen and preferences of the emulated device.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    pub touch: bool,
    pub reduced_motion: bool,
    pub more_contrast: bool,
}

impl Screen {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            scale: 1,
            touch: false,
            reduced_motion: false,
            more_contrast: false,
        }
    }
}

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub struct Browser {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    counter: u64,
    loaded: bool,
    /// Address of every request, except data URIs.
    pub requests: Vec<String>,
    /// Uncaught exceptions and console errors.
    pub errors: Vec<String>,
    // Dropped in this order: the browser must release its profile first.
    process: Process,
    _profile: Option<tempfile::TempDir>,
}

impl Browser {
    /// Open a browser that forgets everything afterwards.
    pub fn launch(screen: Screen) -> Result<Self> {
        let profile = tempfile::tempdir()?;
        let mut browser = Self::launch_in(screen, profile.path())?;
        browser._profile = Some(profile);
        Ok(browser)
    }

    /// Open a browser that keeps its data in a folder, to continue later.
    pub fn launch_in(screen: Screen, profile: &Path) -> Result<Self> {
        let port_file = profile.join("DevToolsActivePort");
        if port_file.exists() {
            fs::remove_file(&port_file)?;
        }
        let mut command = Command::new(executable()?);
        command
            .args([
                "--headless=new",
                "--hide-scrollbars",
                "--mute-audio",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-default-apps",
                "--disable-dev-shm-usage",
                "--disable-extensions",
                "--disable-sync",
                "--no-proxy-server",
                "--remote-debugging-port=0",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut process = Process(command.spawn().context("Starting the browser")?);
        let deadline = Instant::now() + TIMEOUT;
        let port: u16 = loop {
            let contents = fs::read_to_string(&port_file).unwrap_or_default();
            if let Some(port) = contents.lines().next().and_then(|line| line.parse().ok()) {
                break port;
            }
            ensure!(
                process.0.try_wait()?.is_none(),
                "The browser closed before DevTools opened"
            );
            ensure!(Instant::now() < deadline, "DevTools did not open");
            std::thread::sleep(Duration::from_millis(30));
        };
        let http = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(TIMEOUT)
            .build()?;
        // The control port may answer before the first tab exists.
        let address = loop {
            let targets: Value = http
                .get(format!("http://127.0.0.1:{port}/json/list"))
                .send()?
                .json()?;
            let page = targets.as_array().and_then(|targets| {
                let page = targets.iter().find(|target| target["type"] == "page")?;
                page["webSocketDebuggerUrl"].as_str()
            });
            if let Some(address) = page {
                break address.to_owned();
            }
            ensure!(Instant::now() < deadline, "The browser opened no page");
            std::thread::sleep(Duration::from_millis(30));
        };
        let (mut socket, _) = tungstenite::connect(address.as_str())?;
        if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
            stream.set_read_timeout(Some(TIMEOUT))?;
            stream.set_write_timeout(Some(TIMEOUT))?;
        }
        let mut browser = Self {
            socket,
            counter: 0,
            loaded: false,
            requests: Vec::new(),
            errors: Vec::new(),
            process,
            _profile: None,
        };
        for domain in ["Page", "Runtime", "Network", "Log"] {
            browser.call(&format!("{domain}.enable"), json!({}))?;
        }
        browser.screen(screen)?;
        Ok(browser)
    }

    pub fn screen(&mut self, screen: Screen) -> Result<()> {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width": screen.width,
                "height": screen.height,
                "deviceScaleFactor": screen.scale,
                "mobile": false,
            }),
        )?;
        self.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled": screen.touch}),
        )?;
        let on = |active, value: &str| {
            if active {
                value.to_owned()
            } else {
                "no-preference".into()
            }
        };
        self.call(
            "Emulation.setEmulatedMedia",
            json!({"features": [
                {"name": "prefers-reduced-motion", "value": on(screen.reduced_motion, "reduce")},
                {"name": "prefers-contrast", "value": on(screen.more_contrast, "more")},
            ]}),
        )?;
        Ok(())
    }

    /// Apply the print or screen stylesheet.
    pub fn media(&mut self, media: &str) -> Result<()> {
        self.call("Emulation.setEmulatedMedia", json!({"media": media}))?;
        Ok(())
    }

    /// Cut every network connection of the page.
    pub fn go_offline(&mut self) -> Result<()> {
        self.call(
            "Network.emulateNetworkConditions",
            json!({"offline": true, "latency": 0, "downloadThroughput": 0, "uploadThroughput": 0}),
        )?;
        Ok(())
    }

    fn send(&mut self, method: &str, params: Value) -> Result<u64> {
        self.counter += 1;
        let message = json!({"id": self.counter, "method": method, "params": params});
        self.socket
            .send(Message::Text(message.to_string().into()))?;
        Ok(self.counter)
    }

    fn read(&mut self) -> Result<Value> {
        loop {
            let Message::Text(text) = self.socket.read()? else {
                continue;
            };
            let event: Value = serde_json::from_str(&text)?;
            let params = &event["params"];
            match event["method"].as_str() {
                Some("Page.loadEventFired") => self.loaded = true,
                Some("Runtime.exceptionThrown") => {
                    self.errors.push(params["exceptionDetails"].to_string());
                }
                Some("Runtime.consoleAPICalled") if params["type"] == "error" => {
                    self.errors.push(params["args"].to_string());
                }
                Some("Log.entryAdded") if params["entry"]["level"] == "error" => {
                    self.errors.push(params["entry"].to_string());
                }
                Some("Network.requestWillBeSent") => {
                    if let Some(url) = params["request"]["url"].as_str()
                        && !url.starts_with("data:")
                    {
                        self.requests.push(url.to_owned());
                    }
                }
                _ => {}
            }
            return Ok(event);
        }
    }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.send(method, params)?;
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let event = self.read().with_context(|| format!("DevTools {method}"))?;
            if event["id"] == id {
                ensure!(
                    event["error"].is_null(),
                    "DevTools {method}: {}",
                    event["error"]
                );
                return Ok(event["result"].clone());
            }
            ensure!(Instant::now() < deadline, "DevTools {method} timed out");
        }
    }

    /// Evaluate JavaScript with the rights of a user action.
    pub fn eval(&mut self, expression: &str) -> Result<Value> {
        let result = self.call(
            "Runtime.evaluate",
            json!({
                "expression": expression,
                "returnByValue": true,
                "awaitPromise": true,
                "userGesture": true,
            }),
        )?;
        ensure!(
            result["exceptionDetails"].is_null(),
            "JavaScript error: {} in {expression}",
            result["exceptionDetails"]
        );
        Ok(result["result"]["value"].clone())
    }

    pub fn number(&mut self, expression: &str) -> Result<f64> {
        let value = self.eval(expression)?;
        value
            .as_f64()
            .with_context(|| format!("Expected a number: {expression} = {value}"))
    }

    /// Require a condition to be true now.
    pub fn check(&mut self, condition: &str) -> Result<()> {
        let value = self.eval(condition)?;
        ensure!(value == true, "Check failed: {condition} = {value}");
        Ok(())
    }

    /// Wait for a condition to become true.
    pub fn until(&mut self, condition: &str) -> Result<()> {
        let deadline = Instant::now() + TIMEOUT / 3;
        while self.eval(condition)? != true {
            if Instant::now() >= deadline {
                bail!("Timed out waiting for: {condition}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Ok(())
    }

    pub fn pause(&mut self, ms: u64) {
        std::thread::sleep(Duration::from_millis(ms));
    }

    pub fn open(&mut self, address: &str) -> Result<()> {
        self.loaded = false;
        let result = self.call("Page.navigate", json!({"url": address}))?;
        ensure!(
            result["errorText"].is_null(),
            "Opening {address}: {}",
            result["errorText"]
        );
        let deadline = Instant::now() + TIMEOUT;
        while !self.loaded {
            self.read()?;
            ensure!(Instant::now() < deadline, "{address} did not load");
        }
        Ok(())
    }

    /// Centre of an element once it rests there without anything on top.
    fn target(&mut self, selector: &str) -> Result<(f64, f64)> {
        let selector = json!(selector);
        let point = self.eval(&format!(
            r#"(async () => {{
                const element = document.querySelector({selector});
                if (!element) throw Error('No element ' + {selector});
                const point = () => {{
                    const box = element.getBoundingClientRect();
                    const x = box.left + box.width / 2, y = box.top + box.height / 2;
                    const top = document.elementFromPoint(x, y);
                    return box.width && element.contains(top) ? [x, y] : null;
                }};
                // Wait until smooth scrolling and entrance animations have settled.
                for (let frame = 0, still = 0, last = null; frame < 180; frame++) {{
                    const now = point();
                    if (!now) element.scrollIntoView({{block: 'center', behavior: 'instant'}});
                    still = last && now && Math.hypot(last[0] - now[0], last[1] - now[1]) < 0.5 ? still + 1 : 0;
                    if (still === 4) return now;
                    last = now;
                    await new Promise(requestAnimationFrame);
                }}
                throw Error('Covered or hidden: ' + {selector});
            }})()"#
        ))?;
        point[0]
            .as_f64()
            .zip(point[1].as_f64())
            .context("Element without a position")
    }

    fn mouse(&mut self, kind: &str, (x, y): (f64, f64)) -> Result<()> {
        let mut params = json!({"type": kind, "x": x, "y": y});
        if kind != "mouseMoved" {
            params["button"] = "left".into();
            params["clickCount"] = 1.into();
        } else {
            params["buttons"] = 1.into();
        }
        self.call("Input.dispatchMouseEvent", params)?;
        Ok(())
    }

    pub fn click(&mut self, selector: &str) -> Result<()> {
        let point = self.target(selector)?;
        self.mouse("mousePressed", point)?;
        self.mouse("mouseReleased", point)
    }

    /// Press the centre of an element and move it by an offset.
    pub fn drag(&mut self, selector: &str, (dx, dy): (f64, f64)) -> Result<()> {
        let (x, y) = self.target(selector)?;
        self.mouse("mousePressed", (x, y))?;
        for step in 1..=6 {
            let share = f64::from(step) / 6.0;
            self.mouse("mouseMoved", (x + dx * share, y + dy * share))?;
        }
        self.mouse("mouseReleased", (x + dx, y + dy))
    }

    pub fn key(&mut self, key: &str) -> Result<()> {
        let (name, code) = match key {
            "Space" => (" ", 32),
            "Tab" => ("Tab", 9),
            "Enter" => ("Enter", 13),
            "End" => ("End", 35),
            "Home" => ("Home", 36),
            "ArrowLeft" => ("ArrowLeft", 37),
            "ArrowRight" => ("ArrowRight", 39),
            _ => bail!("Unsupported key {key}"),
        };
        for kind in ["keyDown", "keyUp"] {
            let mut params =
                json!({"type": kind, "key": name, "code": key, "windowsVirtualKeyCode": code});
            if kind == "keyDown" && matches!(key, "Space" | "Enter") {
                params["text"] = if key == "Space" { " " } else { "\r" }.into();
            }
            self.call("Input.dispatchKeyEvent", params)?;
        }
        Ok(())
    }

    /// PNG of the visible page. Transparent pages keep their alpha channel.
    pub fn screenshot(&mut self, transparent: bool) -> Result<Vec<u8>> {
        if transparent {
            self.call(
                "Emulation.setDefaultBackgroundColorOverride",
                json!({"color": {"r": 0, "g": 0, "b": 0, "a": 0}}),
            )?;
        }
        let image = self.call("Page.captureScreenshot", json!({"format": "png"}))?;
        Ok(STANDARD.decode(image["data"].as_str().context("Empty screenshot")?)?)
    }

    pub fn pdf(&mut self) -> Result<Vec<u8>> {
        let pdf = self.call("Page.printToPDF", json!({"preferCSSPageSize": true}))?;
        Ok(STANDARD.decode(pdf["data"].as_str().context("Empty PDF")?)?)
    }

    /// Fail when the page reported an error since it was opened.
    pub fn no_errors(&mut self) -> Result<()> {
        self.eval("0")?;
        ensure!(self.errors.is_empty(), "Page errors: {:#?}", self.errors);
        Ok(())
    }

    /// Memory held by JavaScript objects and strings, in bytes.
    pub fn heap(&mut self) -> Result<f64> {
        self.call("HeapProfiler.collectGarbage", json!({}))?;
        let usage = self.call("Runtime.getHeapUsage", json!({}))?;
        usage["usedSize"].as_f64().context("No heap size")
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.send("Browser.close", json!({}));
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if matches!(self.process.0.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// `file://` address of a local file.
pub fn file_url(path: &Path) -> Result<String> {
    let mut path = path.canonicalize()?;
    // Browsers do not accept the `\\?\` form that Windows returns.
    if let Some(plain) = path.to_string_lossy().strip_prefix(r"\\?\") {
        path = PathBuf::from(plain);
    }
    let url = url::Url::from_file_path(&path).ok();
    Ok(url
        .with_context(|| format!("No file address for {}", path.display()))?
        .into())
}
