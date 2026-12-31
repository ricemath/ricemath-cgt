//! Checks that each printed result in docs/pages/examples.md is what the library prints.

use ricemath_cgt::{
    nim_inverse, nim_product, nim_winning_move, subtraction_grundy, subtraction_period,
};

const PAGE: &str = include_str!("../docs/pages/examples.md");

/// The printed result lines of each example, computed by the library, in page order.
fn printed_results() -> Vec<Vec<String>> {
    let (a, b) = (2_u64, 3_u64);
    let set = [1_u32, 2, 3];
    let mut out = [0_u32; 8];
    subtraction_grundy(&set, &mut out).unwrap();
    let (preperiod, period) = subtraction_period(&set).unwrap();
    vec![
        vec![format!(
            "winning move (heap index, tokens left): {:?}",
            nim_winning_move(&[3, 4, 5])
        )],
        vec![format!(
            "{a} x {b} = {}, 1/{a} = {}",
            nim_product(a, b),
            nim_inverse(a).unwrap()
        )],
        vec![
            format!("G(0..8) = {out:?}"),
            format!("preperiod = {preperiod}, period = {period}"),
        ],
    ]
}

/// The sections of the page: each starts at a `## ` heading.
fn sections() -> Vec<&'static str> {
    PAGE.split("\n## ").skip(1).collect()
}

/// The text of the first text code block of a section.
fn text_block(section: &str) -> Option<&str> {
    let (_, tail) = section.split_once("```text\n")?;
    tail.split_once("\n```").map(|(block, _)| block)
}

// Given the page, when each example is read, then it has a Rust block, a Python block and a text result.
#[test]
fn every_example_has_rust_python_and_result_blocks() {
    let sections = sections();
    assert!(sections.len() >= 3, "{}", sections.len());
    for section in &sections {
        assert!(section.contains("```rust\n"), "{section}");
        assert!(section.contains("```python\n"), "{section}");
        assert!(text_block(section).is_some(), "{section}");
    }
}

// Given a wrong number in an example, when the page is compared with the library, then it fails.
#[test]
fn printed_results_match_the_library() {
    let expected = printed_results();
    let sections = sections();
    assert_eq!(sections.len(), expected.len());
    for (section, lines) in sections.iter().zip(&expected) {
        assert_eq!(text_block(section).unwrap_or_default(), lines.join("\n"));
    }
}

// Given the page, when the first line is read, then it is the title and it is one sentence.
#[test]
fn page_starts_with_title_and_one_sentence() {
    let mut lines = PAGE.lines();
    assert_eq!(lines.next(), Some("# Worked examples"));
    assert_eq!(lines.next(), Some(""));
}
