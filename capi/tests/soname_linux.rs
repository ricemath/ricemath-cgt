//! Checks on Linux that the built shared library has its SONAME and that a program links it by short name.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn target_dir() -> PathBuf {
    match std::env::var("CARGO_TARGET_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

/// The built shared library: the release build of the gate, else the debug build.
/// Run `cargo build -p ricemath-cgt-capi` first.
fn built_library() -> PathBuf {
    let release = target_dir().join("release").join("libricemath_cgt_capi.so");
    if release.exists() {
        return release;
    }
    target_dir().join("debug").join("libricemath_cgt_capi.so")
}

fn dynamic_section(path: &PathBuf) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf does not run: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_names(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_string))
        .collect()
}

#[test]
fn shared_library_has_soname() -> Result<(), String> {
    let lib = built_library();
    if !lib.exists() {
        return Err(format!("missing {}", lib.display()));
    }
    let section = dynamic_section(&lib)?;
    if !section.contains("Library soname: [libricemath_cgt_capi.so]") {
        return Err(format!("wrong SONAME:\n{section}"));
    }
    Ok(())
}

#[test]
fn program_needs_short_name_only() -> Result<(), String> {
    let lib = built_library();
    if !lib.exists() {
        return Err(format!("missing {}", lib.display()));
    }
    let dir = lib
        .parent()
        .ok_or_else(|| format!("library has no folder: {}", lib.display()))?
        .to_path_buf();
    let exe = dir.join("soname_probe_link");
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include"))
        .arg(&src)
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("cc does not run: {e}"))?;
    if !status.success() {
        return Err("link with the full path failed".to_string());
    }
    let needed = needed_names(&dynamic_section(&exe)?);
    if !needed.iter().any(|n| n == "libricemath_cgt_capi.so") {
        return Err(format!("NEEDED list lacks the short name: {needed:?}"));
    }
    if !needed.iter().all(|n| !n.contains('/')) {
        return Err(format!("NEEDED list holds a path: {needed:?}"));
    }
    Ok(())
}
