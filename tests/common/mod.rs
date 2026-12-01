//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/exact.tsv` and asks for
//! equality of every output field. The rules of the routes O and X are written in the header
//! of the fixture file and in the doc of [`replay`]. The helper collects every failed check
//! and panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs`
//! proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|a: &[&str]|` that gets the argument fields
//! of the row (split at `;`) and returns `Result<Vec<String>, Error>`: the output fields as
//! text, in the order and format of the column `o`. Parsers for the arguments: [`int`] (any
//! integer type), [`list`] (a list with `,`, `empty` for none), [`dyadic`], [`opt_dyadic`]
//! (`none` for no bound), [`signs`] (`+` and `-` to +1 and -1; another character to 0),
//! [`colors`] (`B` to true, `R` to false), [`game`] (a [`GameTree`]). Formatters for the
//! outputs: [`one`] (one value), [`show_list`], [`show_opt`], [`boolean`]. Example:
//! `|a| Ok(common::one(ricemath_cgt::nim::nim_product(common::int(a[0]), common::int(a[1]))))`.
//!
//! Each test file includes this module with `#[cfg(test)] mod common;`. The test
//! tests `common_parsers_are_used` and `common_formatters_are_used` below name every
//! helper, so no helper is dead code in a test
//! file that uses only some of them.

use core::fmt::{Debug, Display};
use core::str::FromStr;
use std::fs;
use std::path::PathBuf;

use ricemath_cgt::{Dyadic, Error};

/// The fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/exact.tsv`.
    pub(crate) fn read() -> Self {
        let name = "exact.tsv";
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// The fields of a field with `;` between them (`-` is none).
pub(crate) fn fields(field: &str) -> Vec<&str> {
    if field == "-" {
        return Vec::new();
    }
    field.split(';').collect()
}

/// An integer argument.
pub(crate) fn int<T: FromStr>(field: &str) -> T
where
    T::Err: Debug,
{
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad integer {field:?}: {e:?}"))
}

/// A list argument: values with `,` between them, `empty` for none.
pub(crate) fn list<T: FromStr>(field: &str) -> Vec<T>
where
    T::Err: Debug,
{
    if field == "empty" {
        return Vec::new();
    }
    field.split(',').map(int).collect()
}

/// A dyadic rational argument (`n` or `n/d`).
pub(crate) fn dyadic(field: &str) -> Dyadic {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad dyadic {field:?}: {e}"))
}

/// A dyadic rational or `none`.
pub(crate) fn opt_dyadic(field: &str) -> Option<Dyadic> {
    (field != "none").then(|| dyadic(field))
}

/// A sign expansion: `+` is 1, `-` is -1, another character is 0; `empty` is none.
pub(crate) fn signs(field: &str) -> Vec<i8> {
    if field == "empty" {
        return Vec::new();
    }
    field
        .chars()
        .map(|c| match c {
            '+' => 1,
            '-' => -1,
            _ => 0,
        })
        .collect()
}

/// A Blue-Red string: `B` (blue) is true, `R` (red) is false; `empty` is none.
pub(crate) fn colors(field: &str) -> Vec<bool> {
    if field == "empty" {
        return Vec::new();
    }
    field.chars().map(|c| c == 'B').collect()
}

/// A game tree of the fixtures: a number, or the lists of the Left and the Right options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GameTree {
    /// A number (a leaf).
    Number(Dyadic),
    /// `{left | right}`.
    Node(Vec<GameTree>, Vec<GameTree>),
}

/// A game: a number, or `{a,b|c}` with games as options (`{|5}` has no Left option).
pub(crate) fn game(field: &str) -> GameTree {
    fn node(s: &[u8], pos: &mut usize) -> GameTree {
        if s[*pos] != b'{' {
            let start = *pos;
            while *pos < s.len() && !b",|}".contains(&s[*pos]) {
                *pos += 1;
            }
            let text = core::str::from_utf8(&s[start..*pos]).unwrap();
            return GameTree::Number(dyadic(text));
        }
        *pos += 1;
        let (mut left, mut right, mut side) = (Vec::new(), Vec::new(), 0);
        while s[*pos] != b'}' {
            match s[*pos] {
                b'|' => {
                    side = 1;
                    *pos += 1;
                }
                b',' => *pos += 1,
                _ => {
                    let g = node(s, pos);
                    if side == 0 { &mut left } else { &mut right }.push(g);
                }
            }
        }
        *pos += 1;
        GameTree::Node(left, right)
    }
    let mut pos = 0;
    let g = node(field.as_bytes(), &mut pos);
    assert_eq!(pos, field.len(), "bad game {field:?}");
    g
}

/// One output value as its fields.
pub(crate) fn one<T: Display>(v: T) -> Vec<String> {
    vec![v.to_string()]
}

/// A list output: values with `,` between them, `empty` for none.
pub(crate) fn show_list<T: Display>(v: &[T]) -> String {
    if v.is_empty() {
        return "empty".to_string();
    }
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// A dyadic output or `none`.
pub(crate) fn show_opt(v: Option<Dyadic>) -> String {
    match v {
        Some(x) => x.to_string(),
        None => "none".to_string(),
    }
}

/// `true` or `false`.
pub(crate) fn boolean(b: bool) -> String {
    b.to_string()
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
}

/// Checks an error row: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
/// `Error::InvalidInput` with that name.
fn error_ok<V>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

/// Replays every row of `function` of `exact.tsv` through `f(args)`.
///
/// - Column `error`: as in [`error_ok`].
/// - Route O, other rows: the output fields equal the fields of `o` (the same number, every
///   text equal).
/// - Route X: the output fields equal the fields of `x` where the row has `x` (the generator
///   checked `x == o`).
pub(crate) fn replay<F: Fn(&[&str]) -> Result<Vec<String>, Error>>(function: &str, f: F) -> Report {
    let t = Table::read();
    let (cf, cc, ca) = (t.col("function"), t.col("case"), t.col("args"));
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let at = format!("{} {function} case={} args={}", t.name, r[cc], r[ca]);
        let got = f(&fields(&r[ca]));
        if r[ce] != "-" {
            report.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        match got {
            Ok(y) => {
                if y != fields(&r[co]) {
                    failures.push(format!("{at}: route O: got {y:?}, oracle {}", r[co]));
                }
                if r[cx] != "-" {
                    report.x_rows += 1;
                    if y != fields(&r[cx]) {
                        failures.push(format!("{at}: route X: got {y:?}, x {}", r[cx]));
                    }
                }
            }
            Err(err) => failures.push(format!("{at}: expected a value, got the error {err:?}")),
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    finish(&t.name, &failures);
    eprintln!("{} {function}: {report:?}", t.name);
    report
}

/// Names every parser, so that none is dead code in a test file that uses only some.
#[test]
fn common_parsers_are_used() {
    assert!(Table::read().rows.len() > 1000);
    assert_eq!(fields("-").len(), 0);
    assert_eq!(fields("1;2"), vec!["1", "2"]);
    assert_eq!(int::<u64>("18446744073709551615"), u64::MAX);
    assert_eq!(list::<u32>("1,3,4"), vec![1, 3, 4]);
    assert_eq!(list::<u32>("empty").len(), 0);
    assert_eq!(dyadic("-6/8").to_string(), "-3/4");
    assert_eq!(opt_dyadic("none"), None);
    assert_eq!(signs("+-x"), vec![1, -1, 0]);
    assert_eq!(signs("empty").len() + colors("empty").len(), 0);
    assert_eq!(colors("BR"), vec![true, false]);
    let star = GameTree::Node(
        vec![GameTree::Number(Dyadic::ZERO)],
        vec![GameTree::Number(Dyadic::ZERO)],
    );
    assert_eq!(
        game("{1/2,{0|0}|}"),
        GameTree::Node(vec![GameTree::Number(dyadic("1/2")), star], Vec::new())
    );
}

/// Names every formatter and the replay, so that none is dead code in a test file that uses
/// only some.
#[test]
fn common_formatters_are_used() {
    assert_eq!(one(7_u8), vec!["7"]);
    assert_eq!(show_list::<u32>(&[]), "empty");
    assert_eq!(show_list(&[1, 2]), "1,2");
    assert_eq!(show_opt(Some(Dyadic::ONE)), "1");
    assert_eq!(boolean(true), "true");
    finish("none", &[]);
    let r = replay("nim_product", |a| {
        Ok(one(ricemath_cgt::nim::nim_product(int(a[0]), int(a[1]))))
    });
    assert!(r.rows > 0 && r.x_rows == 0);
    assert_eq!(Report::default().rows, 0);
    assert!(error_ok::<()>(
        "NoValue",
        &Err(Error::NoValue { reason: "x" })
    ));
}
