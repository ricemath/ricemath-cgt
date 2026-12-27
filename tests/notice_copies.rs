//! Each package that carries compiled code ships the same NOTICE as the root: the wheel, the npm
//! package and the C archive. The test reads the packaging scripts and checks that each one copies
//! NOTICE next to LICENSE-MIT and LICENSE-APACHE.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).expect("packaging file is readable")
}

#[test]
fn npm_package_copies_notice_and_lists_it() {
    let script = read("wasm/build-npm.sh");
    assert!(script.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    let manifest = read("wasm/js/package.json");
    assert!(manifest.contains("\"NOTICE\""));
}

#[test]
fn c_archive_copies_notice() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
}

#[test]
fn wheel_copies_notice_next_to_the_licences() {
    let workflow = read(".github/workflows/wheels.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    let gate = read("tools/gate.sh");
    assert!(gate.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}

#[test]
fn source_package_workflows_use_the_sdist_wrapper() {
    let workflow = read(".github/workflows/wheels.yml");
    assert!(workflow.contains("bash tools/python/build_sdist.sh sdist-out"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(root).expect("workflow directory is readable") {
        let path = entry.expect("workflow entry is readable").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("yml") {
            continue;
        }
        let contents = fs::read_to_string(&path).expect("workflow file is readable");
        for (line_number, line) in contents.lines().enumerate() {
            assert!(
                !line.contains("maturin sdist"),
                "{}:{} invokes maturin sdist directly",
                path.display(),
                line_number + 1
            );
        }
    }
}
