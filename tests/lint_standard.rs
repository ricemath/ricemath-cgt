//! Given lint standard v1, configuration and exception checks reject regressions.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn given_repository_when_lint_checker_runs_then_configuration_and_baselines_match() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let message = String::from_utf8(output.stdout).unwrap();
    assert!(message.starts_with("lint standard v1: ok, "), "{message}");
    assert!(message.contains("baseline exceptions"), "{message}");
}

#[test]
fn given_invalid_lint_changes_when_self_test_runs_then_each_change_is_rejected() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "lint standard v1: self-test ok"
    );
}
