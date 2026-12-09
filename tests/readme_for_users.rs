//! Checks that README.md, the crates.io page, is written for users of the crate.

#[cfg(test)]
mod common;

const README: &str = include_str!("../README.md");

/// The line number of the heading line `heading`, if the README has it.
fn heading_line(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

// Given the README, when its first lines are read, then the crate name and a description come first.
#[test]
fn readme_starts_with_crate_name_and_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-cgt"));
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(
        !intro.starts_with('#') && intro.contains("calculates"),
        "{intro}"
    );
}

// Given the README, when its headings are read, then Install, Example and Citations are in order.
#[test]
fn readme_user_headings_are_in_order() {
    let install = heading_line("## Install");
    let example = heading_line("## Example");
    let citations = heading_line("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    let install_text = README.split("## Install").nth(1).unwrap_or_default();
    let install_text = install_text.split("## Example").next().unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-cgt"));
    assert!(install_text.contains("ricemath-cgt = \"0.1\""));
    if let Some(other) = heading_line("## Other languages") {
        assert!(example < Some(other) && Some(other) < citations);
    }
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
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when Other languages is read, then each language has a header, status and link.
#[test]
fn readme_other_languages_have_status_and_link() {
    let section = README
        .split("\n## Other languages\n")
        .nth(1)
        .and_then(|tail| tail.split("\n## ").next())
        .unwrap_or_default();
    let mut previous = 0;
    for (header, link) in [
        ("### Python", "](docs/python.md)"),
        ("### C", "](docs/c-api.md)"),
        ("### WebAssembly and JavaScript", "](docs/wasm.md)"),
        ("### Go", "](docs/go.md)"),
        ("### Perl", "](docs/perl.md)"),
        ("### Excel (Office add-in)", "](docs/excel.md)"),
        ("### Excel (XLL add-in)", "](docs/excel-xll.md)"),
        ("### MATLAB and Octave", "](matlab/)"),
    ] {
        let start = section.find(&format!("{header}\n"));
        assert!(start.is_some_and(|start| start >= previous), "{header}");
        previous = start.unwrap_or_default();
        let body = section
            .get(previous + header.len()..)
            .unwrap_or_default()
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("The repository of this crate also contains"),
            "{header}"
        );
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: complete, published on npm.")
                || body.contains("Status: partial."),
            "{header}"
        );
        assert!(body.contains(link), "{header}");
    }
}
