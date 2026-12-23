//! Compiles the reader to WebAssembly so that the CLI carries it ready to embed.
//!
//! The two reader crates have no dependencies, so `rustc` builds them directly.
//! A nested Cargo process would wait for the lock held by the outer build.
use std::{env, error::Error, path::Path, process::Command};

const CRATES: [(&str, &str); 2] = [("reader_core", "rlib"), ("reader_wasm", "cdylib")];

fn main() -> Result<(), Box<dyn Error>> {
    let out = env::var("OUT_DIR")?;
    let out = Path::new(&out);
    for (name, kind) in CRATES {
        let source = Path::new("crates").join(name.replace('_', "-")).join("src");
        println!("cargo::rerun-if-changed={}", source.display());
        let mut rustc = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
        rustc
            .args(["--edition=2024", "--target=wasm32-unknown-unknown"])
            .args(["-Copt-level=z", "-Cpanic=abort", "-Cstrip=symbols"])
            .args(["--crate-name", name, "--crate-type", kind, "--out-dir"])
            .arg(out)
            .arg(source.join("lib.rs"));
        if kind == "cdylib" {
            rustc.args(["-Clto=fat", "--extern"]).arg(format!(
                "reader_core={}",
                out.join("libreader_core.rlib").display()
            ));
        }
        if !rustc.status()?.success() {
            return Err(format!(
                "Could not compile {name} to WebAssembly. Run: rustup target add wasm32-unknown-unknown"
            )
            .into());
        }
    }
    Ok(())
}
