//! Given public Rust functions, the documentation gate checks their attached sections.

#[cfg(test)]
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// True when `python3` does not run. The test then prints a reason and skips.
fn python_missing() -> bool {
    let found = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("SKIP: python3 is not available, so this repository tool test does not run");
    }
    !found
}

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
fn given_missing_required_sections_when_checked_then_reports_each_heading() {
    if python_missing() {
        return;
    }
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

    for signature in [
        "pub fn fallible() -> Result<(), Error> { Ok(()) }",
        "pub const fn fallible(\n)\n -> core::result::Result<(), Error> { Ok(()) }",
        "pub fn fallible<F: Fn() -> u8>(f: F) -> Result<u8, Error> { Ok(f()) }",
        "pub fn fallible() -> Result { Ok(()) }",
    ] {
        let output = check(&format!("{SECTIONS}#[must_use]\n{signature}\n"));
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8(output.stdout).unwrap();
        assert!(message.contains("# Errors"), "{message}");
        assert!(!message.contains("# Usage"), "{message}");
    }
}

#[test]
fn given_rust_sources_when_checked_then_only_attached_unfenced_headings_count() {
    if python_missing() {
        return;
    }
    let source = format!(
        "impl Value {{\n{SECTIONS}#[must_use]\n    pub const fn value(self) -> u64 {{ 0 }}\n}}
         {SECTIONS}/// # Errors\n/// Invalid input.\n#[cfg(\n feature = \"std\"\n)]
         pub fn fallible<T>(input: T) -> Result<T, Error> {{ Ok(input) }}
         fn private() {{}}\npub(crate) fn internal() {{}}"
    );
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");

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

    for signature in [
        "pub fn plain(input: Result<(), Error>) {}",
        "pub fn plain() -> Option<Result<(), Error>> { None }",
        "pub fn plain<F: Fn() -> Result<(), Error>>(f: F) {}",
    ] {
        let output = check(&format!("{SECTIONS}{signature}"));
        assert!(output.status.success(), "{output:?}");
    }

    let output = check(
        "/* outer /* inner */ // text */\n\
         const TEXT: &str = r###\"\n\
         pub fn fake() {}\n\
         \"###;\n\
         /* \" // comment\n\
         pub fn fake() {} */\n\
         pub(crate) fn internal() {}",
    );
    assert!(output.status.success(), "{output:?}");
    let output = check("impl Value { pub fn missing() {} }");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("missing")
    );
}

#[test]
fn given_crate_sources_when_gate_checker_runs_then_passes() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
