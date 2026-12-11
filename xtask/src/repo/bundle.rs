//! The demo islands bundle in `examples/islands/`.
//!
//! `cargo xtask bundle` builds the demo wasm crate (`examples/islands-app/`)
//! with its pinned toolchain, runs `wasm-bindgen` and writes
//! `examples/islands/SOURCE.sha256`. Commit the output.
//!
//! The wasm bytes depend on the checkout path (cargo puts it in the symbol
//! hashes). So CI compares the source hash, not the bytes.
//!
//! The build needs the `wasm32-unknown-unknown` target and
//! `cargo install wasm-bindgen-cli --version 0.2.129`.

use std::path::{Path, PathBuf};

use smop::prelude::*;

/// The demo wasm crate.
const APP: &str = "examples/islands-app";
/// The committed bundle.
const OUT: &str = "examples/islands";
/// The files that make the bundle, in hash order. `src/*.rs` of the demo
/// crate follows `Cargo.lock`, in name order.
const SOURCES: &[&str] = &[
    "Cargo.toml",
    "xtask/src/repo/bundle.rs",
    "examples/islands-app/Cargo.toml",
    "examples/islands-app/Cargo.lock",
    "examples/islands-app/rust-toolchain.toml",
];
/// The files after the demo crate sources.
const CLIENT: &[&str] = &["client/Cargo.toml", "client/src/lib.rs"];

/// The source files, in hash order.
fn sources(root: &Path) -> Result<Vec<PathBuf>> {
    let mut demo: Vec<PathBuf> = std::fs::read_dir(root.join(APP).join("src"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    demo.retain(|path| path.extension().is_some_and(|ext| ext == "rs"));
    demo.sort();
    ensure!(!demo.is_empty(), "{APP}/src has no .rs file");
    Ok(SOURCES
        .iter()
        .map(|file| root.join(file))
        .chain(demo)
        .chain(CLIENT.iter().map(|file| root.join(file)))
        .collect())
}

/// SHA-256 of the source files, one after the other.
fn source_hash(root: &Path) -> Result<String> {
    let mut bytes = Vec::new();
    for file in sources(root)? {
        bytes.extend(fs::read_bytes(&file)?);
    }
    Ok(hash::sha256(bytes))
}

/// A cargo command for the demo crate. The demo crate has its own
/// toolchain file, so the command must not inherit the toolchain of
/// `cargo xtask`.
fn demo_cargo(root: &Path) -> sh::CommandBuilder {
    sh::cmd("cargo")
        .dir(root.join(APP))
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("CARGO")
        .echo()
}

/// Fails when the sources changed after the last `cargo xtask bundle`.
pub fn check(root: &Path) -> Result<()> {
    let want = fs::read_string(root.join(OUT).join("SOURCE.sha256"))?;
    ensure!(
        want.trim() == source_hash(root)?,
        "{OUT}/ is stale: run `cargo xtask bundle` and commit the output"
    );
    println!("{OUT}/ matches its sources");
    Ok(())
}

/// Checks the format of the demo crate and lints it for wasm.
pub fn lint(root: &Path) -> Result<()> {
    demo_cargo(root).args(["fmt", "--", "--check"]).run()?;
    demo_cargo(root)
        .args([
            "clippy",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "--",
            "-D",
            "warnings",
        ])
        .run()?;
    Ok(())
}

/// Builds the bundle and writes its source hash.
pub fn build(root: &Path) -> Result<()> {
    let app = root.join(APP);
    let cargo_home =
        std::env::var("CARGO_HOME").map_or_else(|_| path::home().join(".cargo"), PathBuf::from);
    // Remove machine paths from panic messages.
    let rustflags = format!(
        "{} --remap-path-prefix={}=/cargo --remap-path-prefix={}=/repo",
        std::env::var("RUSTFLAGS").unwrap_or_default(),
        cargo_home.display(),
        root.display()
    );
    demo_cargo(root)
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .env("RUSTFLAGS", rustflags.trim_start())
        .env("CARGO_TARGET_DIR", app.join("target"))
        .run()?;
    sh::cmd("wasm-bindgen")
        .args(["--target", "web", "--no-typescript", "--out-dir"])
        .arg(root.join(OUT))
        .arg(app.join("target/wasm32-unknown-unknown/release/leptos_demo_islands.wasm"))
        .echo()
        .run()?;
    fs::write_string(
        root.join(OUT).join("SOURCE.sha256"),
        format!("{}\n", source_hash(root)?),
    )?;
    println!("wrote {OUT}/");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_source_exists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the xtask crate is in the repository");
        for file in sources(root).expect("the demo crate has sources") {
            assert!(file.is_file(), "{} is missing", file.display());
        }
    }
}
