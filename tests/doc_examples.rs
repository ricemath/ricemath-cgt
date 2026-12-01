//! Executable README example and checks of the documentation acceptance criteria.

#[cfg(test)]
mod common;

#[test]
fn readme_quick_start_block_1() {
    use ricemath_cgt::nim_winning_move;
    let mut heaps = [1_u64, 2];
    let winning_move = nim_winning_move(&heaps);
    assert_eq!(winning_move, Some((1, 1)));
    if let Some((index, remaining)) = winning_move {
        heaps[index] = remaining;
    }
    let nim_sum = heaps.iter().fold(0, |sum, heap| sum ^ heap);
    assert_eq!(nim_sum, 0);
    assert_eq!(nim_winning_move(&heaps), None);
}

// Given the root exports, when reading the README, then every function is indexed.
#[test]
fn readme_indexes_every_root_function_and_mirrors_example() {
    let readme = include_str!("../README.md");
    for statement in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let Some((exports, _)) = statement.split_once(';') else {
            continue;
        };
        let Some((_, names)) = exports.split_once("::{") else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| [`{name}`]")), "{name}");
            }
        }
    }
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap_or_default();
        assert_eq!(body.lines().count(), 10);
        let indented = body.lines().fold(String::new(), |mut text, line| {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
            text
        });
        assert!(include_str!("doc_examples.rs").contains(&indented));
    }
}

// Given the README, when scanning task headings, then the required sections stay ordered.
#[test]
fn readme_sections_follow_task_order() {
    let readme = include_str!("../README.md");
    let mut previous = 0;
    for heading in [
        "## What you can compute",
        "## Install and find a winning nim move",
        "## Find a public function",
        "## Handle errors and exact inputs",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let position = readme.find(heading);
        assert!(
            position.is_some_and(|position| position > previous),
            "{heading}"
        );
        previous = position.unwrap_or_default();
    }
}

// Given package metadata, when checking search fields, then all documented limits hold.
#[test]
fn package_metadata_meets_search_limits() {
    assert!(env!("CARGO_PKG_DESCRIPTION").chars().count() <= 200);
    let package = include_str!("../Cargo.toml");
    let keywords = string_array(package, "keywords");
    assert!((1..=5).contains(&keywords.len()));
    assert!(keywords.iter().all(|word| *word == word.to_lowercase()));
    for category in string_array(package, "categories") {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata.split('"').nth(1).unwrap_or_default();
    assert!(!description.is_empty() && description.chars().count() <= 350);
    for (key, min, max) in [("topics", 1, 20), ("search_phrases", 10, 20)] {
        let values = string_array(metadata, key);
        assert!((min..=max).contains(&values.len()), "{key}");
        if key == "topics" {
            assert!(values.iter().all(|value| {
                value
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            }));
        }
    }
}

// These metadata arrays contain plain quoted strings without escape sequences.
fn string_array<'a>(source: &'a str, key: &str) -> Vec<&'a str> {
    source
        .split_once(&format!("{key} = ["))
        .and_then(|(_, tail)| tail.split_once(']'))
        .map_or("", |(array, _)| array)
        .split('"')
        .skip(1)
        .step_by(2)
        .collect()
}
