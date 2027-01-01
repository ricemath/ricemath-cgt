//! Number-form coverage for the exact combinatorial game APIs.

#[cfg(test)]
mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

// Given the exact game APIs, when their lists are read, then every function has a reason
// for omitted floating and measured forms, with no unresolved cells or rounded formulas.
#[test]
fn exact_game_functions_have_complete_number_form_lists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !root.join("tools").is_dir() {
        eprintln!("SKIPPED: tools/ is absent from the crate package");
        return;
    }
    for module in [
        "hackenbush",
        "nim",
        "nimfield",
        "nimpos",
        "octal",
        "subtraction",
        "surreal",
        "thermograph",
        "wythoff",
    ] {
        let source = fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        let names: BTreeSet<_> = source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .filter_map(|tail| tail.split_once('(').map(|(name, _)| name))
            .collect();
        let list = fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        let mut listed = BTreeSet::new();
        for line in list.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            let [
                name,
                f64,
                f32,
                uncertain,
                ratio,
                integer,
                formula,
                _,
                reason,
            ]: [&str; 9] = cells.try_into().unwrap();
            assert!(listed.insert(name), "{module}: duplicate {name}");
            assert_eq!([f64, f32, uncertain, ratio, integer], ["-"; 5]);
            assert!(formula.is_empty(), "{module}: {name} has no real formula");
            assert!(!reason.trim().is_empty(), "{module}: {name} needs a reason");
        }
        assert!(!names.is_empty(), "{module}: no functions found");
        assert_eq!(listed, names, "{module}: incomplete number-form list");
    }
}
