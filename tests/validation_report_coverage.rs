//! Each documented function is in `docs/validation-report.json` or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Documented items that have no reference rows in the report, with the reason.
const NOT_IN_REPORT: [(&str, &str); 6] = [
    (
        "Thermograph.mast",
        "accessor of a `Thermograph`; checked through `thermograph` rows",
    ),
    (
        "Thermograph.temperature",
        "accessor of a `Thermograph`; checked through `thermograph` rows",
    ),
    (
        "Thermograph.left_wall",
        "accessor of a `Thermograph`; checked through `thermograph` rows",
    ),
    (
        "Thermograph.right_wall",
        "accessor of a `Thermograph`; checked through `thermograph` rows",
    ),
    (
        "Dyadic::new",
        "constructor of `Dyadic`; checked by property tests, no reference rows",
    ),
    (
        "Dyadic::from_int",
        "constructor of `Dyadic`; checked by property tests, no reference rows",
    ),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn documented() -> BTreeSet<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    let text = read("docs/validation-report.json");
    let body = text.split("\"function_count\"").next().unwrap_or("");
    body.lines()
        .filter(|l| l.contains("\"error_rows\""))
        .filter_map(|l| {
            l.trim()
                .strip_prefix('"')?
                .split('"')
                .next()
                .map(str::to_string)
        })
        .collect()
}

#[test]
fn every_documented_function_is_reported_or_listed() {
    // Given the documented functions, when compared with the report and the list, then none is missing.
    let (report, listed) = (reported(), NOT_IN_REPORT.map(|(n, _)| n));
    for name in documented() {
        assert!(
            report.contains(&name) || listed.contains(&name.as_str()),
            "{name} is neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn listed_names_are_documented_not_reported_and_have_a_reason() {
    let (report, docs) = (reported(), documented());
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(docs.contains(name), "{name} is not documented");
        assert!(!reason.is_empty(), "{name} has no reason");
    }
}

#[test]
fn report_count_and_readme_agree() {
    let report = reported();
    let text = read("docs/validation-report.json");
    assert!(text.contains(&format!("\"function_count\": {}", report.len())));
    let readme = read("README.md");
    assert!(readme.contains(&format!("covers {} functions with", report.len())));
}
