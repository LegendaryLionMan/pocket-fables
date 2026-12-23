//! Command line of Pocket Fables.
use anyhow::{Result, ensure};
use clap::{Args, Parser, Subcommand};
use pocket_fables::{
    VERSION, audit, branding, builder, documentation, mmx, narrate,
    paths::{self, Paths, folder_name, megabytes},
    qa, server, site,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "pocket-fables",
    version,
    about = "Pocket Fables: kids' storybook generator and self-contained HTML builder"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show lifecycle stage (00-05), focus and stories from project-status.json
    Status,
    /// Check mmx 1.0.31+, login, quota and latest models
    Doctor,
    /// Show the pinned MiniMax model names
    Models,
    /// Audit PT-PT vocabulary and stray CJK characters of a narrative.json
    Audit { narrative: PathBuf },
    /// Build one self-contained HTML storybook
    Build(Build),
    /// Build book.html for every story and the shelf
    BuildAll,
    /// Build only the shelf, stories/index.html
    BuildShelf,
    /// Build the installable GitHub Pages site
    BuildSite {
        /// Output folder [default: dist/site]
        #[arg(long)]
        out: Option<PathBuf>,
        /// Reuse the existing book.html and index.html
        #[arg(long)]
        no_rebuild: bool,
    },
    /// Check that a built site is complete and loads nothing from other hosts
    CheckSite { folder: PathBuf },
    /// Build every story as a single HTML file named for download
    Export {
        /// Output folder [default: dist]
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Preview a folder at 127.0.0.1
    Serve {
        /// Folder to serve [default: stories]
        folder: Option<PathBuf>,
        #[arg(long, default_value_t = 8000)]
        port: u16,
    },
    /// Narrate a text with MiniMax Speech 2.8 HD
    Narrate(Narrate),
    /// Generate or review story media with MiniMax
    Mmx {
        #[command(subcommand)]
        request: mmx::Request,
        /// Print the command without running it
        #[arg(long, global = true)]
        dry_run: bool,
        /// Seconds to wait for each attempt
        #[arg(long, global = true, default_value_t = 180)]
        timeout: u64,
    },
    /// Test the built books in Chrome, Chromium or Edge
    Qa {
        /// Run only the checks with this text in their name
        #[arg(long, default_value = "")]
        only: String,
        /// Save reference screenshots in this folder
        #[arg(long)]
        capture: Option<PathBuf>,
        /// Only measure how a book file opens and starts to play
        #[arg(long, conflicts_with = "capture")]
        measure: Option<PathBuf>,
    },
    /// Check documentation links, anchors, images and diagrams
    DocsCheck {
        /// Review readability instead, without failing
        #[arg(long)]
        advisory: bool,
        #[arg(long)]
        json: bool,
    },
    /// Render the README banner
    Branding {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Render the application icons
    Icons {
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Args)]
struct Build {
    /// Story folder
    story_dir: PathBuf,
    /// Output file [default: <STORY_DIR>/book.html]
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Link back to the shelf
    #[arg(long, default_value = "../index.html")]
    shelf_href: String,
    /// Also rebuild the shelf next to the story
    #[arg(long)]
    shelf: bool,
}

#[derive(Args)]
struct Narrate {
    #[arg(long)]
    text: String,
    #[arg(short, long)]
    output: PathBuf,
    #[arg(long, default_value = "pt", value_parser = ["pt", "en", "de"])]
    lang: String,
    #[arg(long)]
    voice: Option<String>,
    #[arg(long, allow_hyphen_values = true)]
    intensity: Option<i32>,
    #[arg(long)]
    speed: Option<f64>,
    /// Reuse recordings saved in this folder
    #[arg(long)]
    cache_dir: Option<PathBuf>,
}

fn print(value: &impl Serialize) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn story_dirs(paths: &Paths) -> Result<Vec<PathBuf>> {
    let stories = paths::story_dirs(&paths.stories)?;
    ensure!(
        !stories.is_empty(),
        "No stories found in {}",
        paths.stories.display()
    );
    Ok(stories)
}

fn story_names(paths: &Paths) -> Result<Vec<String>> {
    paths::story_dirs(&paths.stories)?
        .iter()
        .map(|path| folder_name(path))
        .collect()
}

fn status(paths: &Paths) -> Result<()> {
    let status = paths::read_json(&paths.root.join("project-status.json"))?;
    let stage = status["stage"].as_str().unwrap_or("??");
    let name = match stage {
        "00" => "Requirements",
        "01" => "Planning",
        "02" => "Implementation",
        "03" => "Testing",
        "04" => "Documentation",
        "05" => "Go-Live",
        _ => "Unknown",
    };
    print(&json!({
        "name": status["name"],
        "version": VERSION,
        "stage": format!("{stage}. {name}"),
        "focus": status["focus"],
        "stories": story_names(paths)?,
        "boilerplate": status["boilerplate"],
    }))
}

fn build(build: &Build) -> Result<()> {
    let output = match &build.output {
        Some(path) => path.clone(),
        None => build.story_dir.join("book.html"),
    };
    let size = builder::build_book(&build.story_dir, &output, &build.shelf_href)?;
    let megabytes = megabytes(size);
    println!(
        "Built autonomous storybook: {} ({megabytes:.2} MB)",
        output.display()
    );
    if build.shelf {
        let story = build.story_dir.canonicalize()?;
        let shelf = builder::build_shelf(story.parent().unwrap_or(Path::new(".")))?;
        println!("Updated story shelf: {}", shelf.display());
    }
    Ok(())
}

fn build_all(paths: &Paths) -> Result<()> {
    for story in story_dirs(paths)? {
        let size = builder::build_book(&story, &story.join("book.html"), "../index.html")?;
        println!(
            "Built {}/book.html ({:.2} MB)",
            folder_name(&story)?,
            megabytes(size)
        );
    }
    let shelf = builder::build_shelf(&paths.stories)?;
    println!("Built shelf index: {}", shelf.display());
    Ok(())
}

fn build_site(paths: &Paths, out: Option<PathBuf>, rebuild: bool) -> Result<()> {
    story_dirs(paths)?;
    let out = out.unwrap_or_else(|| paths.dist.join("site"));
    site::build(&out, &paths.stories, rebuild)?;
    let (mut files, mut bytes) = (0, 0);
    for entry in WalkDir::new(&out).sort_by_file_name() {
        let entry = entry?;
        if entry.file_type().is_file() {
            files += 1;
            bytes += entry.metadata()?.len();
            let name = entry.path().strip_prefix(&out)?;
            println!("  {}", name.to_string_lossy().replace('\\', "/"));
        }
    }
    println!(
        "Built installable site in {} ({files} files, {:.2} MB)",
        out.display(),
        megabytes(bytes)
    );
    Ok(())
}

fn export(paths: &Paths, out: Option<PathBuf>) -> Result<()> {
    let out = out.unwrap_or_else(|| paths.dist.clone());
    for story in story_dirs(paths)? {
        let target = out.join(builder::download_name(&story)?);
        let size = builder::build_book(&story, &target, "../index.html")?;
        println!("Exported {} ({:.2} MB)", target.display(), megabytes(size));
    }
    Ok(())
}

fn narrate(args: Narrate) -> Result<()> {
    let narration = narrate::Narration {
        text: args.text,
        lang: args.lang,
        voice: args.voice,
        intensity: args.intensity,
        speed: args.speed,
    };
    print(&narrate::Service::minimax(args.cache_dir)?.narrate(&narration, &args.output)?)
}

fn generate(request: &mmx::Request, dry_run: bool, timeout: u64) -> Result<bool> {
    if dry_run {
        print(&match request {
            mmx::Request::Music(music) => {
                json!({"model": mmx::validate_music_model(&music.model)?, "endpoint": mmx::MUSIC_URL})
            }
            request => json!({"model": request.model(), "args": request.arguments(None)?}),
        })?;
        return Ok(true);
    }
    let client = mmx::Client {
        timeout: Duration::from_secs(timeout),
        ..mmx::Client::default()
    };
    let outcome = client.run(request)?;
    match request {
        mmx::Request::Quota if outcome.ok() => {
            let payload: Value = serde_json::from_str(&outcome.stdout)?;
            print(&mmx::parse_quota(&payload))?;
        }
        _ => print(&outcome)?,
    }
    Ok(outcome.ok())
}

/// Returns whether the command found everything in order.
fn run(command: Command) -> Result<bool> {
    let paths = Paths::discover()?;
    match command {
        Command::Status => status(&paths)?,
        Command::Doctor => {
            let info = mmx::Client::default().doctor();
            print(&json!({
                "pocket_fables_version": VERSION,
                "stories_found": story_names(&paths)?,
                "mmx": info,
            }))?;
            return Ok(info["installed"] == true);
        }
        Command::Models => print(&mmx::latest_models())?,
        Command::Audit { narrative } => {
            let pages = paths::read_json(&narrative)?;
            let Some(pages) = pages.as_object() else {
                anyhow::bail!("Expected a JSON object in {}", narrative.display());
            };
            let report = audit::audit_narrative(pages);
            print(&report)?;
            return Ok(report.total_flags == 0);
        }
        Command::Build(args) => build(&args)?,
        Command::BuildAll => build_all(&paths)?,
        Command::BuildShelf => {
            let shelf = builder::build_shelf(&paths.stories)?;
            println!("Built shelf index: {}", shelf.display());
        }
        Command::BuildSite { out, no_rebuild } => build_site(&paths, out, !no_rebuild)?,
        Command::CheckSite { folder } => {
            let problems = site::check(&folder)?;
            for problem in &problems {
                eprintln!("- {problem}");
            }
            println!("Site check: {} problem(s)", problems.len());
            return Ok(problems.is_empty());
        }
        Command::Export { out } => export(&paths, out)?,
        Command::Serve { folder, port } => {
            let running = server::start(&folder.unwrap_or(paths.stories), port)?;
            println!("{}/", running.url);
            running.wait();
        }
        Command::Narrate(args) => narrate(args)?,
        Command::Mmx {
            request,
            dry_run,
            timeout,
        } => return generate(&request, dry_run, timeout),
        Command::Qa {
            measure: Some(book),
            ..
        } => print(&qa::measure(&book)?)?,
        Command::Qa { only, capture, .. } => qa::run(&paths, &only, capture.as_deref())?,
        Command::DocsCheck {
            advisory: true,
            json,
        } => {
            let hints = documentation::advise(&paths.root)?;
            if json {
                print(&json!({"advisory": hints}))?;
            } else {
                println!(
                    "Documentation advisory review: {} suggestion(s)",
                    hints.len()
                );
                for hint in &hints {
                    println!("- {hint}");
                }
            }
        }
        Command::DocsCheck { json, .. } => {
            let errors = documentation::check(&paths.root)?;
            if json {
                print(&json!({"errors": errors}))?;
            } else {
                for error in &errors {
                    eprintln!("- {error}");
                }
                println!("Documentation check: {} error(s)", errors.len());
            }
            return Ok(errors.is_empty());
        }
        Command::Branding { out } => {
            let out = out.unwrap_or_else(|| paths.root.join("04. Documentation/header-banner.png"));
            branding::draw_banner(&paths.root, &out)?;
            println!(
                "Rendered {} ({} bytes)",
                out.display(),
                fs::metadata(&out)?.len()
            );
        }
        Command::Icons { out } => {
            let out = out.unwrap_or_else(|| paths.root.join("web/icons"));
            for name in branding::draw_icons(&paths.root, &out)? {
                println!("Rendered {}", out.join(name).display());
            }
        }
    }
    Ok(true)
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
