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
    use ricemath_cgt::{Error, nim_inverse, nim_order, nim_power};
    use ricemath_cgt::{nim_product, nim_sqrt, nim_square, nim_trace};
    let (a, b) = (2_u64, 3_u64);
    let inverse = nim_inverse(a).unwrap();
    println!("{a} x {b} = {}, 1/{a} = {inverse}", nim_product(a, b));
    println!("sqrt({b}) = {}, trace = {}", nim_sqrt(b), nim_trace(a));
    assert_eq!((nim_product(a, b), inverse, nim_sqrt(b)), (1, 3, 2));
    assert_eq!((nim_square(a), nim_power(a, 3), nim_trace(a)), (3, 1, 0));
    assert_eq!(nim_order(a), Ok(3));
    for error in [nim_inverse(0).err(), nim_order(0).err()] {
        assert!(matches!(error, Some(Error::InvalidInput { name: "a", .. })));
    }
}

#[test]
fn nim_winning_moves_block_1() {
    use ricemath_cgt::{Error, misere_nim_is_p_position};
    use ricemath_cgt::{moore_nim_is_p_position, nim_winning_move};
    let winning_move = nim_winning_move(&[3, 4, 5]);
    println!("normal play move (index, tokens left): {winning_move:?}");
    assert_eq!(winning_move, Some((0, 1)));
    assert_eq!(nim_winning_move(&[1, 2, 3]), None);
    let misere = misere_nim_is_p_position(&[1, 1, 1]);
    let moore = moore_nim_is_p_position(&[1, 1, 1], 2).unwrap();
    println!("misere P: {misere}, Nim_2 P: {moore}");
    assert!(misere && moore);
    let error = moore_nim_is_p_position(&[1], 0);
    assert!(matches!(error, Err(Error::InvalidInput { name: "k", .. })));
}

#[test]
fn subtraction_game_grundy_values_block_1() {
    use ricemath_cgt::{Error, subtraction_grundy, subtraction_period};
    let set = [1_u32, 2, 3];
    let mut out = [0_u32; 8];
    subtraction_grundy(&set, &mut out).unwrap();
    let (preperiod, period) = subtraction_period(&set).unwrap();
    println!("G(0..8) = {out:?}");
    println!("preperiod = {preperiod}, period = {period}");
    assert_eq!(out, [0, 1, 2, 3, 0, 1, 2, 3]);
    assert_eq!((preperiod, period), (0, 4));
    for bad in [&[][..], &[2, 1], &[0], &[65]] {
        let e = subtraction_period(bad);
        assert!(matches!(e, Err(Error::InvalidInput { name: "set", .. })));
    }
}

#[test]
fn octal_game_grundy_values_block_1() {
    use ricemath_cgt::{Error, octal_grundy, octal_period};
    let mut first = [0_u32; 4];
    octal_grundy("0.77", &mut first).unwrap();
    let mut out = [0_u32; 200];
    let certificate = octal_period("0.77", &mut out).unwrap();
    println!("Kayles G(0..4) = {first:?}");
    println!("(start, period) = {certificate:?}");
    assert_eq!(first, [0, 1, 2, 3]);
    assert_eq!(certificate, Some((71, 12)));
    assert_eq!(octal_period("0.77", &mut out[..20]), Ok(None));
    let e = octal_period("0.70", &mut out);
    assert!(matches!(e, Err(Error::InvalidInput { name: "code", .. })));
}

#[test]
fn surreal_numbers_block_1() {
    use ricemath_cgt::{Dyadic, Error, birthday, canonical_options};
    use ricemath_cgt::{from_sign_expansion, sign_expansion, simplest_between};
    let x = Dyadic::new(3, 2).unwrap();
    let mut buffer = [0_i8; 8];
    let length = sign_expansion(x, &mut buffer).unwrap();
    let signs = &buffer[..length];
    let (left, right) = canonical_options(x);
    println!("x = {x}, birthday = {}, signs = {signs:?}", birthday(x));
    println!("options: {left:?}, {right:?}");
    assert_eq!((birthday(x), from_sign_expansion(signs)), (3, Ok(x)));
    assert_eq!(signs, [1, -1, 1]);
    assert_eq!((left, right), (Dyadic::new(1, 1).ok(), Some(Dyadic::ONE)));
    let e = simplest_between(Some(x), left);
    assert!(matches!(e, Err(Error::InvalidInput { name: "hi", .. })));
    let simplest = simplest_between(left, Some(x)).unwrap();
    println!("simplest between 1/2 and {x}: {simplest}");
    assert_eq!(Ok(simplest), Dyadic::new(5, 3));
    let e = from_sign_expansion(&[0]);
    assert!(matches!(e, Err(Error::InvalidInput { name: "signs", .. })));
}

// Given the guide pages, when reading their Rust blocks, then each one is a test here.
#[test]
fn guide_blocks_are_mirrored() {
    // Removing one indent level turns test bodies back into page blocks.
    let tests = include_str!("doc_examples.rs").replace("\n    ", "\n");
    for page in [
        include_str!("../docs/guide/nimber-arithmetic.md"),
        include_str!("../docs/guide/nim-winning-moves.md"),
        include_str!("../docs/guide/subtraction-game-grundy-values.md"),
        include_str!("../docs/guide/octal-game-grundy-values.md"),
        include_str!("../docs/guide/hackenbush-values.md"),
        include_str!("../docs/guide/wythoff-winning-moves.md"),
        include_str!("../docs/guide/thermograph-mean-and-temperature.md"),
        include_str!("../docs/guide/surreal-numbers.md"),
    ] {
        // "At most about 70 lines per page".
        assert!(page.lines().count() <= 70);
        assert_ne!(page.split("```rust\n").skip(1).count(), 0);
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            assert!(tests.contains(body), "{body}");
        }
    }
}

// Given README task links, when opening the index, then every task has a guide entry.
#[test]
fn guide_index_covers_readme_tasks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    for tail in include_str!("../README.md").split("](docs/guide/").skip(1) {
        let name = tail.split(')').next().unwrap();
        assert!(
            name == "index.md" || index.contains(name),
            "missing index entry: {name}"
        );
    }
}

// Given README and guides, when following links, then every target exists locally.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for tail in text.split("](").skip(1) {
            let target = tail.split(')').next().unwrap();
            assert!(!target.contains("://"), "external link: {target}");
            let file = target.split('#').next().unwrap();
            assert!(
                page.parent().unwrap().join(file).exists(),
                "{}: {target}",
                page.display()
            );
        }
    }
}

#[test]
fn hackenbush_values_block_1() {
    use ricemath_cgt::{Dyadic, Error, blue_red_string_value, green_tree_value};
    let value = blue_red_string_value(&[true, false]).unwrap();
    assert_eq!(Ok(value), Dyadic::new(1, 1));
    assert_eq!(green_tree_value(&[0, 1]), Ok(2));
    assert_eq!(green_tree_value(&[0, 0]), Ok(0));
    assert_eq!(blue_red_string_value(&[]), Ok(Dyadic::ZERO));
    assert_eq!(green_tree_value(&[]), Ok(0));
    let error = green_tree_value(&[1]);
    assert!(matches!(
        error,
        Err(Error::InvalidInput { name: "parent", .. })
    ));
    println!("Blue-Red value: {value}");
}

#[test]
fn wythoff_winning_moves_block_1() {
    use ricemath_cgt::{Error, is_wythoff_p_position, wythoff_pair, wythoff_winning_move};
    let pair = wythoff_pair(1).unwrap();
    assert_eq!(pair, (1, 2));
    assert!(is_wythoff_p_position(pair.0, pair.1));
    assert!(is_wythoff_p_position(pair.1, pair.0));
    assert_eq!(wythoff_winning_move(pair.0, pair.1), None);
    assert_eq!(wythoff_winning_move(2, 2), Some((2, 1)));
    assert_eq!(wythoff_pair(0), Ok((0, 0)));
    assert!(matches!(wythoff_pair(u64::MAX), Err(Error::NoValue { .. })));
    println!("Wythoff pair: {pair:?}");
}

#[test]
fn thermograph_mean_and_temperature_block_1() {
    use ricemath_cgt::{Dyadic, Error, thermograph, thermograph_of_number};
    let left = thermograph_of_number(Dyadic::ONE).unwrap();
    let right = thermograph_of_number(Dyadic::from_int(-1)).unwrap();
    let game = thermograph(&[left], &[right]).unwrap();
    assert_eq!(game.mast(), Dyadic::ZERO);
    assert_eq!(game.temperature(), Dyadic::ONE);
    assert_eq!(left.temperature(), Dyadic::from_int(-1));
    for wall in [game.left_wall(), game.right_wall()] {
        assert_eq!(wall.last(), Some(&[game.temperature(), game.mast()]));
    }
    let error = thermograph(&[], &[right]);
    assert!(matches!(
        error,
        Err(Error::InvalidInput { name: "left", .. })
    ));
    println!(
        "mean = {}, temperature = {}",
        game.mast(),
        game.temperature()
    );
}
