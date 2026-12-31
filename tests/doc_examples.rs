//! Executable README example and checks of the documentation acceptance criteria.

use ricemath_cgt::{
    nim_inverse, nim_product, nim_winning_move, subtraction_grundy, subtraction_period,
};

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
fn readme_indexes_every_root_function() {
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
}

// Given the README, when scanning task headings, then the required sections stay ordered.
#[test]
fn readme_sections_follow_task_order() {
    let readme = include_str!("../README.md");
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
    for tail in include_str!("../README.md")
        .split("/blob/main/docs/guide/")
        .skip(1)
    {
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
    let mut pages = Vec::new();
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

/// One README example: the program text and the printed result that follows it.
struct Example {
    code: String,
    printed: String,
}

/// Every `rust` block of the README that is followed by "Printed result:" and a `text` block.
fn readme_examples() -> Vec<Example> {
    let lines: Vec<&str> = include_str!("../README.md").lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines.get(i).is_some_and(|line| line.trim() == "```rust") {
            let (code, next) = fenced(&lines, i + 1);
            let after_code = lines
                .iter()
                .skip(next)
                .find(|line| !line.trim().is_empty())
                .map(|line| line.trim());
            if after_code == Some("Printed result:") {
                let at = lines
                    .iter()
                    .skip(next)
                    .position(|line| line.trim() == "```text")
                    .map_or(next, |offset| next + offset);
                let (printed, after) = fenced(&lines, at + 1);
                found.push(Example { code, printed });
                i = after;
            } else {
                i = next;
            }
        } else {
            i += 1;
        }
    }
    found
}

/// The text from `start` to the closing fence, without the indent of a list item, and the next index.
fn fenced(lines: &[&str], start: usize) -> (String, usize) {
    let mut text = String::new();
    let mut at = start;
    while let Some(line) = lines.get(at) {
        at += 1;
        if line.trim() == "```" {
            break;
        }
        text.push_str(line.strip_prefix("  ").unwrap_or(line));
        text.push('\n');
    }
    (text, at)
}

/// Collect the library `rlib` files below `dir`.
fn collect_rlibs(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.is_dir() {
            collect_rlibs(&path, found);
        } else if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("rlib"))
        {
            found.push(path);
        }
    }
}

/// The newest library `rlib` of the build, and the folder that holds it.
fn library_rlib() -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
    let exe = std::env::current_exe().unwrap();
    let build = exe
        .ancestors()
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name == "build" || name == "deps")
        })
        .and_then(|path| path.parent())
        .expect("the build folder");
    let mut found = Vec::new();
    collect_rlibs(build, &mut found);
    let rlib = found
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("libricemath_cgt-"))
        })
        .max_by_key(|path| {
            std::fs::metadata(path)
                .and_then(|data| data.modified())
                .ok()
        })
        .expect("the library rlib")
        .clone();
    let mut dependency_dirs = found
        .iter()
        .filter_map(|path| path.parent().map(std::path::Path::to_path_buf))
        .collect::<Vec<_>>();
    dependency_dirs.sort();
    dependency_dirs.dedup();
    (rlib, dependency_dirs)
}

/// The host triple from the `host:` line of `rustc -vV`, or an error when that line is missing.
fn host_triple(rustc_version: &str) -> Result<&str, String> {
    rustc_version
        .lines()
        .find_map(|line| line.strip_prefix("host:"))
        .map(str::trim)
        .ok_or_else(|| "rustc -vV has no host line".to_owned())
}

/// True when rustc builds for the processor `arch` and the system `os` of this test program.
fn host_is_native(rustc_version: &str, arch: &str, os: &str) -> Result<bool, String> {
    let host = host_triple(rustc_version)?;
    let host_arch = host.split('-').next().unwrap_or_default();
    let host_os = if host.contains("linux") {
        "linux"
    } else if host.contains("windows") {
        "windows"
    } else if host.contains("darwin") {
        "macos"
    } else {
        host
    };
    Ok(host_arch == arch && host_os == os)
}

// Given rustc -vV text, when comparing the host with this program, then only a match is native.
#[test]
fn host_match_decides_native_build() {
    let text = |host: &str| format!("rustc 1.90.0\nbinary: rustc\nhost: {host}\n");
    let linux = text("x86_64-unknown-linux-gnu");
    assert_eq!(host_is_native(&linux, "x86_64", "linux"), Ok(true));
    assert_eq!(host_is_native(&linux, "aarch64", "linux"), Ok(false));
    assert_eq!(host_is_native(&linux, "x86_64", "windows"), Ok(false));
    assert_eq!(host_is_native(&linux, "x86_64", "macos"), Ok(false));
    let darwin = text("x86_64-apple-darwin");
    assert_eq!(host_is_native(&darwin, "x86_64", "macos"), Ok(true));
    assert_eq!(host_is_native(&darwin, "x86_64", "linux"), Ok(false));
    assert!(host_is_native("rustc 1.90.0\nrelease: 1.90.0\n", "x86_64", "linux").is_err());
}

/// The skip message when rustc builds for another system, or the failure when the gate requires the examples.
fn foreign_host_message(host: &str, arch: &str, os: &str) -> String {
    format!("skipped: rustc builds for {host}; this program runs on {arch} {os}")
}

fn skip_for_foreign_host() -> bool {
    let version = std::process::Command::new("rustc")
        .arg("-vV")
        .output()
        .unwrap();
    let version = String::from_utf8_lossy(&version.stdout).into_owned();
    let (arch, os) = (std::env::consts::ARCH, std::env::consts::OS);
    match host_is_native(&version, arch, os) {
        Ok(true) => false,
        Ok(false) => {
            let host = host_triple(&version).unwrap_or_default();
            let message = foreign_host_message(host, arch, os);
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "{message}: RICEMATH_REPO_TESTS=1 requires the examples to run"
            );
            println!("{message}");
            true
        }
        Err(message) => panic!("{message}"),
    }
}

// Given the README examples, when they are built and run, then each prints the block after it.
#[test]
fn readme_examples_print_their_results() {
    use core::fmt::Write as _;
    if skip_for_foreign_host() {
        return;
    }
    let examples = readme_examples();
    assert!(examples.len() >= 28, "found {} examples", examples.len());
    let mut program = String::new();
    let mut calls = String::new();
    for (index, example) in examples.iter().enumerate() {
        let body = if example.code.contains("fn main()") {
            example.code.replace("fn main()", "pub fn main()")
        } else {
            format!("pub fn main() {{\n{}}}\n", example.code)
        };
        writeln!(program, "mod ex{index} {{\n{body}}}").unwrap();
        writeln!(
            calls,
            "    println!(\"@@{index}\");\n    ex{index}::main();"
        )
        .unwrap();
    }
    writeln!(program, "fn main() {{\n{calls}}}").unwrap();
    let (rlib, dependency_dirs) = library_rlib();
    let dir = std::env::temp_dir().join(format!("readme_examples_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.rs");
    let binary = dir.join("main_bin");
    std::fs::write(&source, program).unwrap();
    let build = std::process::Command::new("rustc")
        .args(["--edition", "2024", "--crate-name", "readme_examples"])
        .args(["-A", "warnings", "-o"])
        .arg(&binary)
        .args(dependency_dirs.iter().flat_map(|directory| {
            [
                "-L".to_owned(),
                format!("dependency={}", directory.display()),
            ]
        }))
        .arg("--extern")
        .arg(format!("ricemath_cgt={}", rlib.display()))
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&binary).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap();
    let actual: Vec<String> = stdout
        .split("@@")
        .skip(1)
        .map(|part| part.split_once('\n').unwrap().1.trim_end().to_owned())
        .collect();
    // The actual output stays in target/ so that a failure can be read in full.
    std::fs::write(dir.join("readme_examples_actual.txt"), actual.join("\u{1}")).unwrap();
    assert_eq!(actual.len(), examples.len());
    for (example, got) in examples.iter().zip(&actual) {
        assert_eq!(
            example.printed.trim_end(),
            got,
            "example:\n{}",
            example.code
        );
    }
}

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
