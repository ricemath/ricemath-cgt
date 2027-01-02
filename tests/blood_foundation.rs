//! Static checks of the Blood foundation: manifests, isolation, ignore rules and the fault record.
//! The checks read source files only. They start no program and load no library.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_default()
}

fn blood_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != ".blood") {
                blood_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "blood") {
            out.push(path);
        }
    }
}

fn all_blood() -> Vec<PathBuf> {
    let mut out = Vec::new();
    blood_files(&root().join("blood"), &mut out);
    out
}

// Given the manifests, when read, then they match the specified declarations and Cargo.toml.
#[test]
fn workspace_and_package_declarations() {
    let ws = read("blood/workspace.blood");
    assert!(
        ws.contains(r#"members: ["cgt", "check", "example", "bench"]"#)
            && ws.contains(r#"toolchain: "0.0.25""#)
    );
    let lib = read("blood/cgt/package.blood");
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or("none");
    assert!(lib.contains(r#"name: "ricemath_cgt""#));
    assert!(lib.contains(&format!("version: \"{version}\"")));
    assert!(lib.contains("caps: []") && !lib.contains("deps") && !lib.contains("ffi"));
    let check = read("blood/check/package.blood");
    assert!(check.contains(r#"entry: "check.main""#));
    assert!(check.contains(r#"deps: [Dep { name: "ricemath_cgt" }]"#));
    assert!(check.contains("caps: [.Env, .Fs, .Stdio]") && !check.contains("ffi"));
}

// Given the Blood tree, when inspected, then there is no foreign linkage, no math call and no sys use.
#[test]
fn native_isolation() {
    let banned = [
        "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos", "sin_cos",
        "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt", "hypot", "erf",
        "erfc",
    ];
    let files = all_blood();
    assert!(files.len() > 5);
    for path in files {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let name = path.display().to_string();
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for word in ["extern", "ffi"] {
            assert!(!code.contains(word), "{name}: {word}");
        }
        if name.contains("/blood/cgt/") {
            for f in banned {
                assert!(!code.contains(&format!("std.math.{f}(")), "{name}: {f}");
            }
            if !name.ends_with("_tests.blood") {
                assert!(!code.contains("std.sys."), "{name}: std.sys.");
            }
        }
    }
    for pkg in ["blood/cgt/package.blood", "blood/check/package.blood"] {
        assert!(!read(pkg).contains("ffi"), "{pkg}");
    }
    let ignore = read(".gitignore");
    assert!(ignore.lines().any(|l| l == "blood/.blood/"));
    assert!(ignore.lines().any(|l| l == "blood/*/.blood/"));
}

// Given the fault record, when inspected, then it has the outline and no user-page mark.
#[test]
fn compiler_fault_record() {
    let text = read("blood/COMPILER-BUGS.md");
    assert!(text.starts_with("# "));
    assert!(!text.contains("<!-- user-page -->"));
    for part in [
        "Reproducer",
        "Commands",
        "Versions",
        "Expected output",
        "Actual output",
        "Workaround",
        "Notes",
    ] {
        assert!(text.contains(part), "{part}");
    }
}

// Given the ported files, when read, then the private wide type is not public.
#[test]
fn wide_is_private() {
    let text = read("blood/cgt/wide.blood");
    assert!(!text.contains("pub "));
    assert!(text.starts_with("namespace ricemath_cgt"));
}
