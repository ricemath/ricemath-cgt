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
