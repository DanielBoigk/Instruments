//! Project tasks that need more than cargo. Run with `cargo xtask <task>`.
//!
//! * `bundle <plugin> [--release]` — build a plugin crate and package it as a `.clap` bundle in
//!   `target/bundled/`: on Linux and Windows the shared library renamed to `<Name>.clap`, on
//!   macOS a bundle directory `<Name>.clap/Contents/{Info.plist,PkgInfo,MacOS/<Name>}`.
//! * `render-demos [--out DIR] [--no-ogg]` — render the demo set (T-040) with the release build
//!   of `instruments-demos` to `target/demos/` (WAV, Ogg Vorbis, `listing.md`); publish it with
//!   `scripts/publish-demos.sh`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// A plugin that can be bundled: short name, crate, display name, CLAP id.
struct PluginSpec {
    short: &'static str,
    package: &'static str,
    name: &'static str,
    id: &'static str,
}

const PLUGINS: &[PluginSpec] = &[PluginSpec {
    short: "piano",
    package: "instruments-piano",
    name: "Instruments Piano",
    id: "io.github.danielboigk.instruments.piano",
}];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("bundle") => bundle(&args[1..]),
        Some("render-demos") => render_demos(&args[1..]),
        _ => Err(usage()),
    };
    match result {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> String {
    let names: Vec<_> = PLUGINS.iter().map(|p| p.short).collect();
    format!(
        "usage: cargo xtask bundle <{}> [--release]\n       cargo xtask render-demos [--out DIR] [--no-ogg]",
        names.join("|")
    )
}

fn render_demos(args: &[String]) -> Result<PathBuf, String> {
    let root = workspace_root();
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(&root)
        .args([
            "run",
            "--quiet",
            "--release",
            "--package",
            "instruments-demos",
            "--",
            "render",
        ])
        .args(args)
        .status()
        .map_err(|e| format!("running cargo: {e}"))?;
    if !status.success() {
        return Err("render-demos failed".into());
    }
    let out = args
        .iter()
        .position(|a| a == "--out")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target/demos"));
    Ok(out)
}

fn bundle(args: &[String]) -> Result<PathBuf, String> {
    let release = args.iter().any(|a| a == "--release");
    let name = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .ok_or_else(usage)?;
    let plugin = PLUGINS
        .iter()
        .find(|p| p.short == name || p.package == name)
        .ok_or_else(usage)?;

    let root = workspace_root();
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut build = Command::new(cargo);
    build
        .current_dir(&root)
        .args(["build", "--package", plugin.package]);
    if release {
        build.arg("--release");
    }
    let status = build.status().map_err(|e| format!("running cargo: {e}"))?;
    if !status.success() {
        return Err("cargo build failed".into());
    }

    let target = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let profile = if release { "release" } else { "debug" };
    let library = target.join(profile).join(library_file(plugin.package));
    if !library.is_file() {
        return Err(format!("built library not found: {}", library.display()));
    }

    let out_dir = target.join("bundled");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let bundle = out_dir.join(format!("{}.clap", plugin.name));
    if bundle.is_dir() {
        fs::remove_dir_all(&bundle).map_err(|e| e.to_string())?;
    } else if bundle.exists() {
        fs::remove_file(&bundle).map_err(|e| e.to_string())?;
    }

    if cfg!(target_os = "macos") {
        make_macos_bundle(plugin, &library, &bundle)?;
    } else {
        fs::copy(&library, &bundle).map_err(|e| e.to_string())?;
    }
    Ok(bundle)
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask lives in crates/xtask")
        .to_path_buf()
}

/// File name cargo gives a `cdylib` of `package` on this platform.
fn library_file(package: &str) -> String {
    let stem = package.replace('-', "_");
    if cfg!(target_os = "windows") {
        format!("{stem}.dll")
    } else if cfg!(target_os = "macos") {
        format!("lib{stem}.dylib")
    } else {
        format!("lib{stem}.so")
    }
}

fn make_macos_bundle(plugin: &PluginSpec, library: &Path, bundle: &Path) -> Result<(), String> {
    let contents = bundle.join("Contents");
    let macos = contents.join("MacOS");
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::copy(library, macos.join(plugin.name)).map_err(|e| e.to_string())?;
    fs::write(contents.join("PkgInfo"), "BNDL????").map_err(|e| e.to_string())?;
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>English</string>
  <key>CFBundleExecutable</key><string>{name}</string>
  <key>CFBundleIdentifier</key><string>{id}</string>
  <key>CFBundleName</key><string>{name}</string>
  <key>CFBundlePackageType</key><string>BNDL</string>
  <key>CFBundleSignature</key><string>????</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
</dict>
</plist>
"#,
        name = plugin.name,
        id = plugin.id,
        version = env!("CARGO_PKG_VERSION"),
    );
    fs::write(contents.join("Info.plist"), plist).map_err(|e| e.to_string())
}
