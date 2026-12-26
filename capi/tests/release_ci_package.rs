//! Checks that `release-ci.yml` tests the unpacked crate package in each of its three jobs.

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// The text of one job: from its `  name:` line to the next job or the end.
fn job(w: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = w
        .find(&head)
        .unwrap_or_else(|| panic!("job {name} missing"));
    let rest = &w[start + head.len()..];
    let end = rest
        .lines()
        .scan(0usize, |pos, l| {
            let here = *pos;
            *pos += l.len() + 1;
            Some((here, l))
        })
        .find(|(_, l)| {
            l.len() > 2 && l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':')
        })
        .map_or(rest.len(), |(p, _)| p);
    rest[..end].to_string()
}

// Given release-ci.yml, when each job is read, then it tests the unpacked package.
#[test]
fn each_job_tests_the_unpacked_package() {
    let w = workflow();
    for name in ["native", "musl", "emulated"] {
        let j = job(&w, name);
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(j.contains("tar -xzf"), "{name}: no unpack step");
        assert!(
            j.contains("${LIB_CRATE}-*") || j.contains("\"$LIB_CRATE\"-*"),
            "{name}: crate name not from LIB_CRATE"
        );
    }
    assert!(job(&w, "emulated").contains("cross test --release --target"));
    assert!(job(&w, "emulated").contains("CROSS_CONFIG"));
    assert!(!w.contains("cargo test --release --locked --workspace"));
}

// Given the native and the Alpine job, when read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_one_crate_file() {
    let w = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&w, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

// Given the native job, when read, then the Windows path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    let j = job(&workflow(), "native");
    assert!(j.contains("RUNNER_OS\" = Windows"));
    assert!(j.contains("cygpath -u"));
}
