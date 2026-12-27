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

fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_names(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_string))
        .collect()
}

#[test]
fn shared_library_has_soname() {
    let lib = built_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let section = dynamic_section(&lib);
    assert!(
        section.contains("Library soname: [libricemath_cgt_capi.so]"),
        "wrong SONAME:\n{section}"
    );
}

#[test]
fn program_needs_short_name_only() {
    let lib = built_library();
    let dir = lib.parent().expect("library folder").to_path_buf();
    assert!(lib.exists(), "missing {}", lib.display());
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
        .expect("cc runs");
    assert!(status.success(), "link with the full path failed");
    let needed = needed_names(&dynamic_section(&exe));
    assert!(
        needed.iter().any(|n| n == "libricemath_cgt_capi.so"),
        "NEEDED list lacks the short name: {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED list holds a path: {needed:?}"
    );
}
