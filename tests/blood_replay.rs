//! Static checks of the Blood port of Wythoff and of the replay program. The checks read source
//! files only. They start no program and load no library. Each test ends early when the folder
//! `blood/` is absent (the unpacked crate file has no such folder).

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> Option<String> {
    if !root().join("blood").is_dir() {
        println!("blood/ is absent: skipped");
        return None;
    }
    Some(fs::read_to_string(root().join(path)).unwrap_or_default())
}

const PORTED: [&str; 9] = [
    "nim_product",
    "nim_square",
    "nim_power",
    "nim_inverse",
    "subtraction_grundy",
    "subtraction_period",
    "wythoff_pair",
    "is_wythoff_p_position",
    "wythoff_winning_move",
];

// Given the Rust functions, when the Blood module is read, then each public function is ported.
#[test]
fn wythoff_module_has_the_three_functions() {
    let Some(src) = read("blood/cgt/wythoff.blood") else {
        return;
    };
    assert!(src.starts_with("namespace ricemath_cgt"));
    for name in [
        "wythoff_pair",
        "is_wythoff_p_position",
        "wythoff_winning_move",
    ] {
        assert!(src.contains(&format!("pub fn {name}(")), "{name}");
    }
    let tests = read("blood/cgt/wythoff_tests.blood").unwrap_or_default();
    assert!(tests.starts_with("namespace ricemath_cgt"));
}

// Given the example, when read, then it prints every ported function and the error rows.
#[test]
fn table_example_covers_every_function() {
    let Some(src) = read("examples/blood_table.rs") else {
        return;
    };
    for name in PORTED {
        assert!(src.contains(&format!("\"{name}\"")), "{name}");
    }
    assert!(src.contains("error\\t"));
    assert!(!src.contains("read_to_string") && !src.contains("std::fs"));
}

// Given the case list, when read, then it holds inputs of every ported function and no results.
#[test]
fn replay_program_lists_every_function_and_reports_errors() {
    let Some(cases) = read("blood/check/cases.blood") else {
        return;
    };
    let check = read("blood/check/check.blood").unwrap_or_default();
    for name in PORTED {
        assert!(cases.contains(&format!("\"{name}\\t")), "{name}");
        assert!(check.contains(&format!("name == \"{name}\"")), "{name}");
    }
    assert!(check.contains("ERROR: the Blood functions and the table"));
}

// Given the Blood sources, when read, then no foreign function and no forbidden call is present.
#[test]
fn port_has_no_foreign_link() {
    for path in ["blood/cgt/wythoff.blood", "blood/check/check.blood"] {
        let Some(src) = read(path) else {
            return;
        };
        for word in ["extern", "ffi", "std.sys.", "std.math"] {
            if path.contains("check") && word == "std.sys." {
                continue;
            }
            assert!(!src.contains(word), "{path}: {word}");
        }
    }
}
