//! Writes the validation report: for each of the 37 functions, the fixture rows, the error rows,
//! the rows equal to `o` and the rows equal to `x`. The output has sorted keys and a fixed layout.
//! A value that differs from its fixture makes the example print the row and exit with code 1.

use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::process::ExitCode;

use core::fmt::Display;
use core::str::FromStr;
use ricemath_cgt::hackenbush::green_graph_value;
use ricemath_cgt::nimfield::{
    nim_discrete_log, nim_inverse_128, nim_is_primitive, nim_power_128, nim_product_128,
    nim_square_128,
};
use ricemath_cgt::nimpos::{
    lasker_nim_grundy, lasker_nim_is_p_position, staircase_nim_winning_move,
};
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::{
    Dyadic, Error, MAX_POINTS, Thermograph, birthday, blue_red_string_value, canonical_options,
    from_sign_expansion, green_tree_value, is_wythoff_p_position, misere_nim_is_p_position,
    moore_nim_is_p_position, nim_inverse, nim_order, nim_power, nim_product, nim_sqrt, nim_square,
    nim_trace, nim_winning_move, octal_grundy, octal_period, sign_expansion, simplest_between,
    subtraction_grundy, subtraction_period, thermograph, thermograph_of_number, wythoff_pair,
    wythoff_winning_move,
};

type Out = Result<Vec<String>, Error>;

fn arg<'a>(a: &[&'a str], i: usize) -> &'a str {
    a.get(i).copied().unwrap_or("")
}

fn cell(r: &[String], i: usize) -> &str {
    r.get(i).map_or("", String::as_str)
}

fn pair(p: Option<(impl ToString, impl ToString)>) -> Vec<String> {
    match p {
        None => vec!["none".to_string()],
        Some((x, y)) => vec![x.to_string(), y.to_string()],
    }
}

fn build(g: &GameTree) -> Result<Thermograph, Error> {
    match g {
        GameTree::Number(x) => thermograph_of_number(*x),
        GameTree::Node(l, r) => {
            let l = l.iter().map(build).collect::<Result<Vec<_>, _>>()?;
            let r = r.iter().map(build).collect::<Result<Vec<_>, _>>()?;
            thermograph(&l, &r)
        }
    }
}

fn thermo_fields(t: &Thermograph) -> Vec<String> {
    let wall = |w: &[[Dyadic; 2]]| {
        let pts: Vec<String> = w
            .iter()
            .map(|p| p.map(|d| d.to_string()).join(":"))
            .collect();
        pts.join(",")
    };
    vec![
        t.mast().to_string(),
        t.temperature().to_string(),
        wall(t.left_wall()),
        wall(t.right_wall()),
    ]
}

fn call(function: &str, a: &[&str]) -> Result<Option<Out>, String> {
    let size = |i: usize| int::<usize>(arg(a, i)).map(|n| vec![0_u32; n]);
    Ok(Some(match function {
        "nim_product" => Ok(one(nim_product(int(arg(a, 0))?, int(arg(a, 1))?))),
        "nim_square" => Ok(one(nim_square(int(arg(a, 0))?))),
        "nim_power" => Ok(one(nim_power(int(arg(a, 0))?, int(arg(a, 1))?))),
        "nim_inverse" => nim_inverse(int(arg(a, 0))?).map(one),
        "nim_sqrt" => Ok(one(nim_sqrt(int(arg(a, 0))?))),
        "nim_trace" => Ok(one(nim_trace(int(arg(a, 0))?))),
        "nim_order" => nim_order(int(arg(a, 0))?).map(one),
        "nim_winning_move" => Ok(pair(nim_winning_move(&list::<u64>(arg(a, 0))?))),
        "misere_nim_is_p_position" => Ok(vec![boolean(misere_nim_is_p_position(&list::<u64>(
            arg(a, 0),
        )?))]),
        "moore_nim_is_p_position" => {
            moore_nim_is_p_position(&list::<u64>(arg(a, 0))?, int(arg(a, 1))?)
                .map(|b| vec![boolean(b)])
        }
        "subtraction_grundy" => {
            let mut out = size(1)?;
            subtraction_grundy(&list::<u32>(arg(a, 0))?, &mut out).map(|()| vec![show_list(&out)])
        }
        "subtraction_period" => subtraction_period(&list::<u32>(arg(a, 0))?)
            .map(|(m, l)| vec![m.to_string(), l.to_string()]),
        "octal_grundy" => {
            let mut out = size(1)?;
            octal_grundy(arg(a, 0), &mut out).map(|()| vec![show_list(&out)])
        }
        "octal_period" => {
            let mut out = size(1)?;
            octal_period(arg(a, 0), &mut out).map(pair)
        }
        "birthday" => Ok(one(birthday(dyadic(arg(a, 0))?))),
        "simplest_between" => {
            simplest_between(opt_dyadic(arg(a, 0))?, opt_dyadic(arg(a, 1))?).map(one)
        }
        "sign_expansion" => {
            let mut out = vec![0_i8; int::<usize>(arg(a, 1))?];
            sign_expansion(dyadic(arg(a, 0))?, &mut out).map(|n| {
                let s: String = out
                    .iter()
                    .take(n)
                    .map(|&v| if v > 0 { '+' } else { '-' })
                    .collect();
                vec![
                    n.to_string(),
                    if s.is_empty() { "empty".to_string() } else { s },
                ]
            })
        }
        "from_sign_expansion" => {
            from_sign_expansion(&signs(a.first().copied().unwrap_or("-"))).map(one)
        }
        "canonical_options" => {
            let (l, r) = canonical_options(dyadic(arg(a, 0))?);
            Ok(vec![show_opt(l), show_opt(r)])
        }
        "blue_red_string_value" => blue_red_string_value(&colors(arg(a, 0))).map(one),
        "green_tree_value" => green_tree_value(&list::<u32>(arg(a, 0))?).map(one),
        "wythoff_pair" => wythoff_pair(int(arg(a, 0))?).map(|p| pair(Some(p))),
        "is_wythoff_p_position" => Ok(vec![boolean(is_wythoff_p_position(
            int(arg(a, 0))?,
            int(arg(a, 1))?,
        ))]),
        "wythoff_winning_move" => Ok(pair(wythoff_winning_move(int(arg(a, 0))?, int(arg(a, 1))?))),
        "thermograph_of_number" => {
            thermograph_of_number(dyadic(arg(a, 0))?).map(|t| thermo_fields(&t))
        }
        "thermograph" => build(&game(arg(a, 0))?).map(|t| thermo_fields(&t)),
        _ => return call_more(function, a),
    }))
}

fn call_more(function: &str, a: &[&str]) -> Result<Option<Out>, String> {
    let size = |i: usize| int::<usize>(arg(a, i)).map(|n| vec![0_u32; n]);
    Ok(Some(match function {
        "green_graph_value" => green_graph_value(&edges(arg(a, 0))?).map(one),
        "nim_discrete_log" => nim_discrete_log(int(arg(a, 0))?, int(arg(a, 1))?).map(one),
        "nim_is_primitive" => Ok(vec![boolean(nim_is_primitive(int(arg(a, 0))?))]),
        "nim_product_128" => Ok(one(nim_product_128(int(arg(a, 0))?, int(arg(a, 1))?))),
        "nim_square_128" => Ok(one(nim_square_128(int(arg(a, 0))?))),
        "nim_power_128" => Ok(one(nim_power_128(int(arg(a, 0))?, int(arg(a, 1))?))),
        "nim_inverse_128" => nim_inverse_128(int(arg(a, 0))?).map(one),
        "staircase_nim_winning_move" => {
            Ok(pair(staircase_nim_winning_move(&list::<u64>(arg(a, 0))?)))
        }
        "lasker_nim_grundy" => Ok(one(lasker_nim_grundy(int(arg(a, 0))?))),
        "lasker_nim_is_p_position" => Ok(vec![boolean(lasker_nim_is_p_position(&list::<u64>(
            arg(a, 0),
        )?))]),
        "hex_grundy" => {
            let mut out = size(1)?;
            hex_grundy(arg(a, 0), &mut out).map(|()| vec![show_list(&out)])
        }
        _ => return Ok(None),
    }))
}

fn error_ok(want: &str, got: &Out) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

#[derive(Default)]
struct Count {
    rows: usize,
    error_rows: usize,
    o_rows: usize,
    x_rows: usize,
}

/// The extra reference files. Their column line is a comment or a plain line; the six columns are
/// always `function case args error o x`.
const EXTRA: [&str; 5] = [
    "tests/data/hex_games.tsv",
    "tests/data/green_graph.tsv",
    "tests/data/nim_log.tsv",
    "tests/data/nim128.tsv",
    "tests/data/nim_variants.tsv",
];

fn read_extra(name: &str) -> Result<Vec<Vec<String>>, String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t") && !l.trim().is_empty())
        .map(|l| {
            let row: Vec<String> = l.split('\t').map(str::to_string).collect();
            if row.len() == 6 {
                Ok(row)
            } else {
                Err(format!("{name}: bad row {l:?}"))
            }
        })
        .collect()
}

fn check_rows(
    rows: &[Vec<String>],
    c: [usize; 6],
    counts: &mut BTreeMap<String, Count>,
    out: &mut String,
) -> Result<usize, String> {
    let [cf, cc, ca, ce, co, cx] = c;
    let mut bad = 0_usize;
    for r in rows {
        let function = cell(r, cf);
        let Some(got) = call(function, &fields(cell(r, ca)))? else {
            writeln!(out, "unknown function {function}").ok();
            bad += 1;
            continue;
        };
        let c = counts.entry(function.to_string()).or_default();
        c.rows += 1;
        let at = format!("{function} case={} args={}", cell(r, cc), cell(r, ca));
        if cell(r, ce) != "-" {
            c.error_rows += 1;
            if !error_ok(cell(r, ce), &got) {
                writeln!(out, "{at}: expected {}, got {got:?}", cell(r, ce)).ok();
                bad += 1;
            }
            continue;
        }
        let Ok(y) = got else {
            writeln!(out, "{at}: expected a value, got {got:?}").ok();
            bad += 1;
            continue;
        };
        if y == fields(cell(r, co)) {
            c.o_rows += 1;
        } else {
            writeln!(out, "{at}: got {y:?}, oracle {}", cell(r, co)).ok();
            bad += 1;
        }
        if cell(r, cx) != "-" {
            if x_matches(function, &y, cell(r, cx)) {
                c.x_rows += 1;
            } else {
                writeln!(out, "{at}: got {y:?}, x {}", cell(r, cx)).ok();
                bad += 1;
            }
        }
    }
    Ok(bad)
}

fn report() -> Result<ExitCode, String> {
    let t = Table::read()?;
    let cols = [
        t.col("function")?,
        t.col("case")?,
        t.col("args")?,
        t.col("error")?,
        t.col("o")?,
        t.col("x")?,
    ];
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    let mut out = String::new();
    let mut bad = check_rows(&t.rows, cols, &mut counts, &mut out)?;
    for name in EXTRA {
        bad += check_rows(
            &read_extra(name)?,
            [0, 1, 2, 3, 4, 5],
            &mut counts,
            &mut out,
        )?;
    }
    let body: Vec<String> = counts
        .iter()
        .map(|(f, c)| {
            format!(
                "    \"{f}\": {{\"error_rows\": {}, \"o_rows\": {}, \"rows\": {}, \"x_rows\": {}}}",
                c.error_rows, c.o_rows, c.rows, c.x_rows
            )
        })
        .collect();
    writeln!(out, "{{\n  \"functions\": {{").ok();
    writeln!(out, "{}", body.join(",\n")).ok();
    writeln!(out, "  }},").ok();
    writeln!(out, "  \"function_count\": {},", counts.len()).ok();
    writeln!(out, "  \"thermograph_max_points\": {MAX_POINTS}").ok();
    writeln!(out, "}}").ok();
    std::io::stdout().write_all(out.as_bytes()).ok();
    if bad == 0 && counts.len() == 37 {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

fn main() -> ExitCode {
    match report() {
        Ok(code) => code,
        Err(error) => {
            writeln!(std::io::stderr(), "{error}").ok();
            ExitCode::from(1)
        }
    }
}

struct Table {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn read() -> Result<Self, String> {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exact.tsv");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&text)
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .ok_or("exact.tsv: no column line")?
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows = lines
            .map(|line| {
                let row: Vec<String> = line.split('\t').map(str::to_string).collect();
                if row.len() == columns.len() {
                    Ok(row)
                } else {
                    Err(format!("exact.tsv: bad row {line:?}"))
                }
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { columns, rows })
    }

    fn col(&self, name: &str) -> Result<usize, String> {
        self.columns
            .iter()
            .position(|column| column == name)
            .ok_or_else(|| format!("exact.tsv: no column {name}"))
    }
}

/// Route X marks a position as `P` or `N` for these functions; the output is a move or a boolean.
fn x_matches(function: &str, y: &[String], field: &str) -> bool {
    let none = y == ["none"];
    match (function, field) {
        ("staircase_nim_winning_move", "P") => none,
        ("staircase_nim_winning_move", "N") => !none,
        ("lasker_nim_is_p_position", "P") => y == ["true"],
        ("lasker_nim_is_p_position", "N") => y == ["false"],
        _ => y == fields(field),
    }
}

fn fields(field: &str) -> Vec<&str> {
    if field == "-" {
        Vec::new()
    } else {
        field.split(';').collect()
    }
}

fn int<T: FromStr>(field: &str) -> Result<T, String> {
    field.parse().map_err(|_| format!("bad integer {field:?}"))
}

fn list<T: FromStr>(field: &str) -> Result<Vec<T>, String> {
    if field == "empty" {
        Ok(Vec::new())
    } else {
        field.split(',').map(int).collect()
    }
}

fn dyadic(field: &str) -> Result<Dyadic, String> {
    field
        .parse()
        .map_err(|error| format!("bad dyadic {field:?}: {error}"))
}

fn opt_dyadic(field: &str) -> Result<Option<Dyadic>, String> {
    if field == "none" {
        Ok(None)
    } else {
        dyadic(field).map(Some)
    }
}

fn signs(field: &str) -> Vec<i8> {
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

fn edges(field: &str) -> Result<Vec<(u32, u32)>, String> {
    if field == "empty" {
        return Ok(Vec::new());
    }
    field
        .split(',')
        .map(|e| {
            let (u, v) = e.split_once('-').ok_or_else(|| format!("bad edge {e:?}"))?;
            Ok((int(u)?, int(v)?))
        })
        .collect()
}

fn colors(field: &str) -> Vec<bool> {
    if field == "empty" {
        Vec::new()
    } else {
        field.chars().map(|c| c == 'B').collect()
    }
}

enum GameTree {
    Number(Dyadic),
    Node(Vec<Self>, Vec<Self>),
}

fn game(field: &str) -> Result<GameTree, String> {
    let mut rest = field;
    let tree = game_node(&mut rest)?;
    if rest.is_empty() {
        Ok(tree)
    } else {
        Err(format!("bad game {field:?}"))
    }
}

fn game_node(rest: &mut &str) -> Result<GameTree, String> {
    if let Some(tail) = rest.strip_prefix('{') {
        *rest = tail;
        let (mut left, mut right, mut right_side) = (Vec::new(), Vec::new(), false);
        loop {
            match rest.as_bytes().first() {
                Some(b'}') => {
                    *rest = rest.get(1..).ok_or("bad game terminator")?;
                    return Ok(GameTree::Node(left, right));
                }
                Some(b'|') => {
                    right_side = true;
                    *rest = rest.get(1..).ok_or("bad game separator")?;
                }
                Some(b',') => *rest = rest.get(1..).ok_or("bad game separator")?,
                Some(_) => {
                    let child = game_node(rest)?;
                    if right_side { &mut right } else { &mut left }.push(child);
                }
                None => return Err("unterminated game".to_string()),
            }
        }
    }
    let end = rest.find([',', '|', '}']).unwrap_or(rest.len());
    let number = dyadic(rest.get(..end).ok_or("bad game number")?)?;
    *rest = rest.get(end..).ok_or("bad game number")?;
    Ok(GameTree::Number(number))
}

fn one(value: impl Display) -> Vec<String> {
    vec![value.to_string()]
}

fn show_list(values: &[impl Display]) -> String {
    if values.is_empty() {
        "empty".to_string()
    } else {
        values
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn show_opt(value: Option<Dyadic>) -> String {
    value.map_or_else(|| "none".to_string(), |x| x.to_string())
}

fn boolean(value: bool) -> String {
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::{GameTree, Table, call, game};
    use ricemath_cgt::Dyadic;

    #[test]
    fn malformed_tables_return_errors() {
        assert!(Table::parse("# comment only").is_err());
        assert!(Table::parse("function\tcase\nnim_square").is_err());
        let table = Table::parse("# comment\nfunction\tcase\nnim_square\tzero");
        assert!(table.is_ok());
        if let Ok(table) = table {
            assert_eq!(table.col("case"), Ok(1));
            assert!(table.col("args").is_err());
        }
    }

    #[test]
    fn malformed_arguments_return_errors() {
        assert!(call("nim_square", &["invalid"]).is_err());
        assert!(call("nim_winning_move", &["1,invalid"]).is_err());
        assert!(call("birthday", &["1/0"]).is_err());
        assert!(call("simplest_between", &["none", "invalid"]).is_err());
        assert!(call("nim_square", &[]).is_err());
        assert!(matches!(call("unknown", &[]), Ok(None)));
    }

    #[test]
    fn game_parser_handles_nested_and_empty_options() {
        let tree = game("{2,{|}|-3}");
        assert!(tree.is_ok());
        if let Ok(GameTree::Node(left, right)) = tree {
            assert_eq!(left.len(), 2);
            assert!(matches!(left.first(), Some(GameTree::Number(n)) if *n == Dyadic::from_int(2)));
            assert!(
                matches!(left.get(1), Some(GameTree::Node(l, r)) if l.is_empty() && r.is_empty())
            );
            assert!(
                matches!(right.first(), Some(GameTree::Number(n)) if *n == Dyadic::from_int(-3))
            );
        } else {
            assert!(false, "expected a game node");
        }
    }

    #[test]
    fn malformed_games_return_errors() {
        for text in ["", "{", "{1|", "{1|2", "1}", "{1|2}tail", "é", "{é|}"] {
            assert!(game(text).is_err(), "{text:?}");
        }
    }
}
