//! Checks that README.md, the crates.io page, is written for users of the crate.

#[cfg(test)]
mod common;

const README: &str = include_str!("../README.md");

/// The line number of the heading line `heading`, if the README has it.
fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the README, when its first lines are read, then the name, the Languages line and a description come first.
#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-cgt"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(languages.starts_with("**Languages:**"), "{languages}");
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(
        !intro.starts_with('#') && intro.contains("exact answers"),
        "{intro}"
    );
    assert!(heading_line("## Install").is_some_and(|install| install > 4));
}

// Given the README, when its headings are read, then the sections are in the task order.
#[test]
fn readme_user_headings_are_in_order() {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let line = heading_line(heading);
        assert!(line.is_some_and(|line| line > previous), "{heading}");
        previous = line.unwrap_or_default();
    }
    let install_text = README.split("\n## Install\n").nth(1).unwrap_or_default();
    let install_text = install_text
        .split("\n## Quick start")
        .next()
        .unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-cgt"));
    assert!(install_text.contains("ricemath-cgt = \"0.1\""));
    assert!(install_text.contains("use ricemath_cgt::"));
    assert!(heading_line("## Other languages").is_none());
}

// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn readme_has_no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when the release notes are read, then they have dates, and the footer is complete.
#[test]
fn readme_has_release_notes_and_footer() {
    assert!(README.contains("### 0.1.0 (2026-12-07)"));
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.2 (2026-12-14)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given the README, when its function sections are read, then each has all the required parts.
#[test]
fn readme_function_sections_are_complete() {
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|tail| tail.split("\n## Errors\n").next())
        .unwrap_or_default();
    let sections: Vec<&str> = functions.split("\n### `").skip(1).collect();
    assert!(sections.len() >= 26, "{} sections", sections.len());
    for section in sections {
        let name = section.split('`').next().unwrap_or_default();
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{name}: {part}");
        }
    }
}
