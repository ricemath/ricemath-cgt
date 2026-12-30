//! Given the review gate scope program, its self-test checks the rules for each language.

use std::path::Path;
use std::process::Command;

#[test]
fn given_gate_scope_when_self_test_runs_then_rules_hold_for_each_language() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!(
            "SKIP: tools/gate_scope.py is not in this package, so the gate scope test does not run"
        );
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if !python.is_ok_and(|o| o.status.success()) {
        eprintln!("SKIP: python3 is not available, so the gate scope self-test does not run");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
