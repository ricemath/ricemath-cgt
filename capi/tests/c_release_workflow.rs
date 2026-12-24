//! Checks the C release workflow file and its documentation.

#[cfg(test)]
mod common {
    use std::fs;

    pub(super) fn read(path: &str) -> String {
        let full = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
        fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {full}: {e}"))
    }

    pub(super) fn check_workflow(w: &str) -> Result<(), String> {
        for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
            if !w.contains(t) {
                return Err(format!("missing trigger {t}"));
            }
        }
        for line in w.lines().filter(|l| l.contains("uses:")) {
            let spec = line.split("uses:").nth(1).unwrap_or("").trim();
            let sha = spec
                .split('@')
                .nth(1)
                .unwrap_or("")
                .split_whitespace()
                .next()
                .unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("unpinned action: {line}"));
            }
        }
        for t in [
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
            "x86_64-pc-windows-msvc",
        ] {
            if !w.contains(t) {
                return Err(format!("missing target {t}"));
            }
        }
        if !w.contains("SHA256SUMS.txt") {
            return Err("no SHA256SUMS.txt".into());
        }
        let release = w.split("\n  release:").nth(1).ok_or("no release job")?;
        let cond = release
            .lines()
            .find(|l| l.trim_start().starts_with("if:"))
            .ok_or("release job has no if")?;
        if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
            return Err("release job is not gated on push".into());
        }
        Ok(())
    }
}

use common::{check_workflow, read};

#[test]
fn workflow_passes_checks() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_fails_when_release_not_gated() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_when_sha_pin_removed() {
    let w = read(".github/workflows/c-release.yml").replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_describe_prebuilt_archives() {
    let d = read("docs/c-api.md");
    for t in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-cgt/releases",
        "ricemath-cgt-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(t), "docs/c-api.md lacks {t}");
    }
}

fn check_nuget(w: &str) -> Result<(), String> {
    if !w.contains("tags: ['v*']") || !w.contains("workflow_dispatch:") {
        return Err("missing v* tag or manual trigger".into());
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).ok_or("no uses spec")?.trim();
        if spec.starts_with("ricemath/") {
            return Err(format!("uses a workflow of another repository: {line}"));
        }
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    let publish = w.split("\n  publish:").nth(1).ok_or("no publish job")?;
    let cond = publish
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("publish job has no if")?;
    if !cond.contains("github.ref_type == 'tag'")
        || !cond.contains("startsWith(github.ref_name, 'v')")
    {
        return Err("publish job is not gated on a v* tag".into());
    }
    if !publish.contains("environment: nuget") {
        return Err("publish job lacks environment nuget".into());
    }
    Ok(())
}

#[test]
fn nuget_workflow_passes_checks() {
    check_nuget(&read(".github/workflows/nuget.yml")).unwrap();
}

#[test]
fn nuget_workflow_fails_when_publish_not_gated() {
    let w = read(".github/workflows/nuget.yml").replace("github.ref_type == 'tag' && ", "");
    assert!(check_nuget(&w).is_err());
}

#[test]
fn nuget_workflow_fails_when_sha_pin_removed() {
    let w = read(".github/workflows/nuget.yml").replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_nuget(&w).is_err());
}

#[test]
fn nuget_workflow_fails_on_foreign_workflow() {
    let w = read(".github/workflows/nuget.yml").replacen(
        "uses: actions/download-artifact@",
        "uses: ricemath/x/.github/workflows/y.yml@",
        1,
    );
    assert!(check_nuget(&w).is_err());
}

#[test]
fn workflow_uses_native_macos_15_runners() {
    let workflow = read(".github/workflows/c-release.yml");
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        let entry = format!("- target: {target}\n            os: {runner}\n");
        assert!(workflow.contains(&entry), "{target} must use {runner}");
    }
}

#[test]
fn workflow_has_ten_matrix_entries_levels_and_count() {
    let w = read(".github/workflows/c-release.yml");
    let matrix = w.split("    runs-on:").next().unwrap_or("");
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("aarch64-pc-windows-msvc"));
    assert!(w.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
}

#[test]
fn docs_list_archives_normal_first() {
    let d = read("docs/c-api.md");
    let normal = d.find("baseline | Normal and recommended");
    let level = d.find("x86-64-v3 | Optional");
    assert!(normal.is_some() && level.is_some() && normal < level);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
