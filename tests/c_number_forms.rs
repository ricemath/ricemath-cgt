//! C number forms follow the exact-only index and fail closed when it changes.

#[cfg(test)]
mod common;

use std::{fs, path::Path, process::Command};

fn check(root: &Path) -> bool {
    Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn c_number_forms_cover_the_index_and_reject_missing_forms() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        return;
    }
    assert!(check(here));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms");
    for folder in ["tools", "docs", "capi/include"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    for file in [
        "tools/gen_c_number_forms.py",
        "docs/number-forms.tsv",
        "docs/c-number-forms.tsv",
        "capi/include/ricemath_cgt.h",
        "capi/README.md",
    ] {
        fs::copy(here.join(file), root.join(file)).unwrap();
    }
    assert!(check(&root));
    let index = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let enabled = index.replacen("\t-\t-\t-\t-\t-\t", "\t-\trequested_f32\t-\t-\t-\t", 1);
    assert_ne!(index, enabled);
    fs::write(root.join("docs/number-forms.tsv"), enabled).unwrap();
    assert!(
        !check(&root),
        "an enabled form must not be silently omitted"
    );
    fs::write(root.join("docs/number-forms.tsv"), &index).unwrap();
    let header = root.join("capi/include/ricemath_cgt.h");
    let original = fs::read_to_string(&header).unwrap();
    fs::write(
        &header,
        format!("{original}\nint rm_cgt_birthday_ratio(void);\n"),
    )
    .unwrap();
    assert!(!check(&root), "a disabled form must not be exported");
    fs::write(&header, original).unwrap();
    fs::write(root.join("docs/c-number-forms.tsv"), "stale\n").unwrap();
    assert!(!check(&root), "a stale C coverage report must fail");
}
