//! Given public Rust functions, the documentation gate checks their attached sections.

#[cfg(test)]
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: &str) -> Output {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import pathlib, runpy, sys; m = runpy.run_path(sys.argv[1]); \
             errors = m['check_source'](pathlib.Path('src/sample.rs'), sys.stdin.read()); \
             print('\\n'.join(errors)); sys.exit(bool(errors))",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const SECTIONS: &str =
    "/// # Usage\n/// Use it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";

#[test]
fn given_missing_sections_when_checked_then_reports_location_and_each_heading() {
    let output = check("pub fn undocumented() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stdout).unwrap();
    for expected in [
        "src/sample.rs:1",
        "undocumented",
        "# Usage",
        "# Examples",
        "# See also",
    ] {
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn given_result_return_when_errors_missing_then_rejected() {
    for signature in [
        "pub fn fallible() -> Result<(), Error> { Ok(()) }",
        "pub const fn fallible(\n)\n -> core::result::Result<(), Error> { Ok(()) }",
    ] {
        let output = check(&format!("{SECTIONS}#[must_use]\n{signature}\n"));
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8(output.stdout).unwrap();
        assert!(message.contains("# Errors"), "{message}");
        assert!(!message.contains("# Usage"), "{message}");
    }
}

#[test]
fn given_attached_sections_when_checked_then_accepts_public_methods_and_functions() {
    let source = format!(
        "impl Value {{\n{SECTIONS}#[must_use]\n    pub const fn value(self) -> u64 {{ 0 }}\n}}
         {SECTIONS}/// # Errors\n/// Invalid input.\n#[cfg(\n feature = \"std\"\n)]
         pub fn fallible<T>(input: T) -> Result<T, Error> {{ Ok(input) }}
         fn private() {{}}\npub(crate) fn internal() {{}}"
    );
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_unattached_or_fenced_headings_when_checked_then_rejected() {
    for source in [
        format!("{SECTIONS}fn private() {{}}\npub fn missing() {{}}"),
        "/// ```\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}"
            .to_owned(),
        "// pub fn fake() {}\nconst TEXT: &str = \"pub fn fake() {}\";".to_owned(),
    ] {
        let output = check(&source);
        if source.contains("missing") {
            assert_eq!(output.status.code(), Some(1), "{output:?}");
        } else {
            assert!(output.status.success(), "{output:?}");
        }
    }
}

#[test]
fn given_crate_sources_when_gate_checker_runs_then_passes() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
