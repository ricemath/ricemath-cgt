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

#[test]
fn nimber_arithmetic_block_1() {
    use ricemath_cgt::{nim_inverse, nim_order, nim_power, nim_product};
    use ricemath_cgt::{nim_sqrt, nim_square, nim_trace};
    let (a, b) = (2_u64, 3_u64);
    let inverse = nim_inverse(a).unwrap();
    println!("{a} x {b} = {}, 1/{a} = {inverse}", nim_product(a, b));
    println!("sqrt({b}) = {}, trace = {}", nim_sqrt(b), nim_trace(a));
    assert_eq!(nim_product(a, b), 1);
    assert_eq!(nim_square(a), 3);
    assert_eq!(nim_power(a, 3), 1);
    assert_eq!(inverse, 3);
    assert_eq!(nim_sqrt(b), 2);
    assert_eq!(nim_trace(a), 0);
    assert_eq!(nim_order(a), Ok(3));
}

#[test]
fn nimber_arithmetic_block_2() {
    use ricemath_cgt::{Error, nim_inverse, nim_order};
    match nim_inverse(0) {
        Ok(value) => println!("inverse = {value}"),
        Err(error) => println!("{error}"),
    }
    assert!(matches!(
        nim_inverse(0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        nim_order(0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
}

#[test]
fn nim_winning_moves_block_1() {
    use ricemath_cgt::nim_winning_move;
    use ricemath_cgt::{misere_nim_is_p_position, moore_nim_is_p_position};
    let heaps = [3_u64, 4, 5];
    let winning_move = nim_winning_move(&heaps);
    println!("normal play move (index, tokens left): {winning_move:?}");
    assert_eq!(winning_move, Some((0, 1)));
    let misere = misere_nim_is_p_position(&[1, 1, 1]);
    let moore = moore_nim_is_p_position(&[1, 1, 1], 2).unwrap();
    println!("misere P: {misere}, Nim_2 P: {moore}");
    assert!(misere);
    assert!(moore);
}

#[test]
fn nim_winning_moves_block_2() {
    use ricemath_cgt::{Error, moore_nim_is_p_position, nim_winning_move};
    match nim_winning_move(&[1, 2, 3]) {
        Some((index, left)) => println!("cut heap {index} to {left}"),
        None => println!("no winning move"),
    }
    assert_eq!(nim_winning_move(&[1, 2, 3]), None);
    assert!(matches!(
        moore_nim_is_p_position(&[1], 0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}

#[test]
fn subtraction_game_grundy_values_block_1() {
    use ricemath_cgt::{subtraction_grundy, subtraction_period};
    let set = [1_u32, 2, 3];
    let mut out = [0_u32; 8];
    subtraction_grundy(&set, &mut out).unwrap();
    let (preperiod, period) = subtraction_period(&set).unwrap();
    println!("G(0..8) = {out:?}");
    println!("preperiod = {preperiod}, period = {period}");
    assert_eq!(out, [0, 1, 2, 3, 0, 1, 2, 3]);
    assert_eq!((preperiod, period), (0, 4));
}

#[test]
fn subtraction_game_grundy_values_block_2() {
    use ricemath_cgt::{Error, subtraction_period};
    match subtraction_period(&[2, 1]) {
        Ok((mu, lambda)) => println!("preperiod {mu}, period {lambda}"),
        Err(error) => println!("{error}"),
    }
    for set in [&[][..], &[2, 1], &[0], &[65]] {
        assert!(matches!(
            subtraction_period(set),
            Err(Error::InvalidInput { name: "set", .. })
        ));
    }
}

#[test]
fn octal_game_grundy_values_block_1() {
    use ricemath_cgt::{octal_grundy, octal_period};
    let mut first = [0_u32; 4];
    octal_grundy("0.77", &mut first).unwrap();
    let mut out = [0_u32; 200];
    let certificate = octal_period("0.77", &mut out).unwrap();
    println!("Kayles G(0..4) = {first:?}");
    println!("(start, period) = {certificate:?}");
    assert_eq!(first, [0, 1, 2, 3]);
    assert_eq!(certificate, Some((71, 12)));
}

#[test]
fn octal_game_grundy_values_block_2() {
    use ricemath_cgt::{Error, octal_period};
    let mut short = [0_u32; 20];
    match octal_period("0.77", &mut short) {
        Ok(Some((start, period))) => println!("start {start}, period {period}"),
        Ok(None) => println!("no certificate in {} values", short.len()),
        Err(error) => println!("{error}"),
    }
    assert_eq!(octal_period("0.77", &mut short), Ok(None));
    assert!(matches!(
        octal_period("0.70", &mut short),
        Err(Error::InvalidInput { name: "code", .. })
    ));
}

#[test]
fn surreal_numbers_block_1() {
    use ricemath_cgt::{Dyadic, sign_expansion, simplest_between};
    use ricemath_cgt::{birthday, canonical_options, from_sign_expansion};
    let x = Dyadic::new(3, 2).unwrap();
    let mut buffer = [0_i8; 8];
    let length = sign_expansion(x, &mut buffer).unwrap();
    let signs = &buffer[..length];
    let (left, right) = canonical_options(x);
    println!("x = {x}, birthday = {}, signs = {signs:?}", birthday(x));
    println!("options: {left:?}, {right:?}");
    assert_eq!(birthday(x), 3);
    assert_eq!(signs, [1, -1, 1]);
    assert_eq!(from_sign_expansion(signs), Ok(x));
    assert_eq!((left, right), (Dyadic::new(1, 1).ok(), Some(Dyadic::ONE)));
    let lo = Dyadic::new(5, 4).unwrap();
    let hi = Dyadic::new(1, 1).unwrap();
    let simplest = simplest_between(Some(lo), Some(hi)).unwrap();
    println!("simplest between {lo} and {hi}: {simplest}");
    assert_eq!(Ok(simplest), Dyadic::new(3, 3));
}

#[test]
fn surreal_numbers_block_2() {
    use ricemath_cgt::{Dyadic, Error, from_sign_expansion, simplest_between};
    match simplest_between(Some(Dyadic::ONE), Some(Dyadic::ZERO)) {
        Ok(value) => println!("{value}"),
        Err(error) => println!("{error}"),
    }
    assert!(matches!(
        simplest_between(Some(Dyadic::ONE), Some(Dyadic::ZERO)),
        Err(Error::InvalidInput { name: "hi", .. })
    ));
    assert!(matches!(
        from_sign_expansion(&[0]),
        Err(Error::InvalidInput { name: "signs", .. })
    ));
}

// Given the guide pages, when reading their Rust blocks, then each one is a test here.
#[test]
fn guide_blocks_are_mirrored() {
    for page in [
        include_str!("../docs/guide/nimber-arithmetic.md"),
        include_str!("../docs/guide/nim-winning-moves.md"),
        include_str!("../docs/guide/subtraction-game-grundy-values.md"),
        include_str!("../docs/guide/octal-game-grundy-values.md"),
        include_str!("../docs/guide/surreal-numbers.md"),
    ] {
        // "At most about 70 lines per page".
        assert!(page.lines().count() <= 76);
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_ne!(blocks.len(), 0);
        for block in blocks {
            let body = block.split("```").next().unwrap_or_default();
            let indented = body.lines().fold(String::new(), |mut text, line| {
                text.push_str("    ");
                text.push_str(line);
                text.push('\n');
                text
            });
            assert!(
                include_str!("doc_examples.rs").contains(&indented),
                "{body}"
            );
        }
    }
}
