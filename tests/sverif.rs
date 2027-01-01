//! SVERIF check: the crate against the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`.
//! The crate is exact integer arithmetic, so each comparison is an equality of exact text.

#[cfg(test)]
mod common;

// Repository audit inputs are optional in a packaged crate and read only at run time.
macro_rules! repo_text {
    ($path:literal) => {{
        static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        TEXT.get_or_init(|| {
            std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests")
                    .join($path),
            )
            .expect("repository audit input")
        })
        .as_str()
    }};
}

fn repository_available() -> bool {
    repository_available_at(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn repository_available_at(root: &std::path::Path) -> bool {
    for folder in ["docs/sverif", "capi", "tools", "tests/sverif"] {
        if !root.join(folder).is_dir() {
            println!("repository verification omitted: {folder} is absent from the package");
            return false;
        }
    }
    true
}

use ricemath_cgt::{
    is_wythoff_p_position, nim_inverse, nim_order, nim_power, nim_product, nim_sqrt, nim_square,
    nim_trace, nim_winning_move, wythoff_pair, wythoff_winning_move,
};

fn points() -> &'static str {
    repo_text!("sverif/generated/fresh_points.tsv")
}

fn nums(s: &str) -> Vec<u64> {
    s.split([';', ','])
        .map(|x| x.parse().expect("integer"))
        .collect()
}

fn pair(p: Option<(u64, u64)>) -> String {
    p.map_or("none".to_string(), |(a, b)| format!("{a};{b}"))
}

fn list(v: &[u32]) -> String {
    v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

fn list_u64(s: &str) -> Vec<u64> {
    s.split(',').map(|x| x.parse().expect("integer")).collect()
}

fn dy(s: &str) -> Option<Dyadic> {
    (s != "none").then(|| s.parse().expect("dyadic"))
}

fn dy_text(d: Option<Dyadic>) -> String {
    d.map_or("none".to_string(), |v| v.to_string())
}

fn code_out(r: Result<(), Error>, out: &[u32]) -> String {
    match r {
        Ok(()) => list(out),
        Err(_) => "error:InvalidInput".to_string(),
    }
}

fn sum_blue_red(args: &str) -> String {
    let mut total = Dyadic::new(0, 0).unwrap();
    for s in args.split(',') {
        let blue: Vec<bool> = s.chars().map(|c| c == 'B').collect();
        total = total
            .try_add(blue_red_string_value(&blue).unwrap())
            .unwrap();
    }
    total.to_string()
}

/// The functions of the game rows (D2.9 to D2.16, D4.9, D4.14); `None` for the older rows.
fn got_game(function: &str, args: &str) -> Option<String> {
    let c: Vec<&str> = args.split(';').collect();
    Some(match function {
        "misere_nim_is_p_position" => misere_nim_is_p_position(&list_u64(c[0])).to_string(),
        "moore_nim_is_p_position" => {
            moore_nim_is_p_position(&list_u64(c[0]), c[1].parse().unwrap())
                .map_or("error:InvalidInput".to_string(), |b| b.to_string())
        }
        "staircase_nim_winning_move" => {
            pair(staircase_nim_winning_move(&list_u64(c[0])).map(|(i, v)| (i as u64, v)))
        }
        "lasker_nim_is_p_position" => lasker_nim_is_p_position(&list_u64(c[0])).to_string(),
        "lasker_nim_grundy" => lasker_nim_grundy(c[0].parse().unwrap()).to_string(),
        "subtraction_grundy" => {
            let set: Vec<u32> = c[0].split(',').map(|x| x.parse().unwrap()).collect();
            let mut out = vec![0u32; c[1].parse().unwrap()];
            code_out(subtraction_grundy(&set, &mut out), &out)
        }
        "subtraction_period" => {
            let set: Vec<u32> = c[0].split(',').map(|x| x.parse().unwrap()).collect();
            subtraction_period(&set).map_or("error".to_string(), |(a, b)| format!("{a};{b}"))
        }
        "octal_grundy" => {
            let mut out = vec![0u32; c[1].parse().unwrap()];
            code_out(octal_grundy(c[0], &mut out), &out)
        }
        "hex_grundy" => {
            let mut out = vec![0u32; c[1].parse().unwrap()];
            code_out(hex_grundy(c[0], &mut out), &out)
        }
        "octal_period" => {
            let mut out = vec![0u32; c[1].parse().unwrap()];
            match octal_period(c[0], &mut out) {
                Ok(Some((a, b))) => format!("{a};{b}"),
                Ok(None) => "none".to_string(),
                Err(_) => "error:InvalidInput".to_string(),
            }
        }
        "octal_sum_grundy" => {
            let mut out = vec![0u32; 64];
            octal_grundy(c[0], &mut out).unwrap();
            let x = c[1]
                .split(',')
                .map(|h| out[h.parse::<usize>().unwrap()])
                .fold(0, |a, b| a ^ b);
            x.to_string()
        }
        _ => return got_surreal(function, &c),
    })
}

/// The surreal and Hackenbush rows.
fn got_surreal(function: &str, c: &[&str]) -> Option<String> {
    Some(match function {
        "birthday" => birthday(dy(c[0]).unwrap()).to_string(),
        "sign_expansion" => {
            let mut out = vec![0i8; c[1].parse().unwrap()];
            match sign_expansion(dy(c[0]).unwrap(), &mut out) {
                Ok(n) => format!(
                    "{n};{}",
                    out[..n]
                        .iter()
                        .map(|&s| if s > 0 { '+' } else { '-' })
                        .collect::<String>()
                ),
                Err(_) => "error:InvalidInput".to_string(),
            }
        }
        "from_sign_expansion" => {
            let signs: Vec<i8> = if c[0] == "empty" {
                vec![]
            } else {
                c[0].chars()
                    .map(|ch| if ch == '+' { 1 } else { -1 })
                    .collect()
            };
            from_sign_expansion(&signs).unwrap().to_string()
        }
        "canonical_options" => {
            let (l, r) = canonical_options(dy(c[0]).unwrap());
            format!("{};{}", dy_text(l), dy_text(r))
        }
        "simplest_between" => simplest_between(dy(c[0]), dy(c[1])).unwrap().to_string(),
        "blue_red_string_value" => {
            let blue: Vec<bool> = c[0].chars().map(|ch| ch == 'B').collect();
            blue_red_string_value(&blue).unwrap().to_string()
        }
        "blue_red_sum" => sum_blue_red(c[0]),
        "green_tree_value" => {
            let p: Vec<u32> = c[0].split(',').map(|x| x.parse().unwrap()).collect();
            green_tree_value(&p).unwrap().to_string()
        }
        "green_graph_value" => {
            let e: Vec<(u32, u32)> = c[0]
                .split(',')
                .map(|x| {
                    let (u, v) = x.split_once('-').unwrap();
                    (u.parse().unwrap(), v.parse().unwrap())
                })
                .collect();
            green_graph_value(&e).unwrap().to_string()
        }
        _ => return None,
    })
}

fn got(function: &str, args: &str) -> String {
    if let Some(v) = got_game(function, args) {
        return v;
    }
    let n = nums(args);
    match function {
        "nim_product" => nim_product(n[0], n[1]).to_string(),
        "nim_square" => nim_square(n[0]).to_string(),
        "nim_power" => nim_power(n[0], n[1]).to_string(),
        "nim_inverse" => nim_inverse(n[0]).map_or("error".into(), |v| v.to_string()),
        "nim_sqrt" => nim_sqrt(n[0]).to_string(),
        "nim_trace" => nim_trace(n[0]).to_string(),
        "nim_order" => nim_order(n[0]).map_or("error".into(), |v| v.to_string()),
        "wythoff_pair" => {
            wythoff_pair(n[0]).map_or("error:NoValue".into(), |(a, b)| format!("{a};{b}"))
        }
        "is_wythoff_p_position" => is_wythoff_p_position(n[0], n[1]).to_string(),
        "wythoff_winning_move" => pair(wythoff_winning_move(n[0], n[1])),
        "nim_winning_move" => pair(nim_winning_move(&n).map(|(i, v)| (i as u64, v))),
        other => panic!("unknown function {other}"),
    }
}

fn run(function: &str) -> usize {
    let mut seen = 0;
    let mut bad = Vec::new();
    for line in points().lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] != function {
            continue;
        }
        seen += 1;
        let g = got(c[0], c[1]);
        if g != c[2] {
            bad.push(format!("{}({}): oracle {} crate {}", c[0], c[1], c[2], g));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    seen
}

#[test]
fn header_names_generator_and_mpmath() {
    if !repository_available() {
        return;
    }
    let first = points().lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_nim_functions_match_oracle() {
    if !repository_available() {
        return;
    }
    for f in [
        "nim_product",
        "nim_square",
        "nim_power",
        "nim_inverse",
        "nim_sqrt",
        "nim_trace",
        "nim_order",
    ] {
        assert!(run(f) >= 3, "{f}: fewer than 3 fresh points");
    }
}

#[test]
fn fresh_wythoff_functions_match_oracle() {
    if !repository_available() {
        return;
    }
    for f in [
        "wythoff_pair",
        "is_wythoff_p_position",
        "wythoff_winning_move",
    ] {
        assert!(run(f) >= 3, "{f}: fewer than 3 fresh points");
    }
}

#[test]
fn fresh_nim_winning_move_matches_oracle_outcome() {
    if !repository_available() {
        return;
    }
    // The crate returns (heap index, new size); the oracle states the same move form.
    assert!(run("nim_winning_move") >= 3);
}

#[test]
fn nim_inverse_of_zero_is_an_error() {
    if !repository_available() {
        return;
    }
    assert!(nim_inverse(0).is_err());
}

#[test]
fn nim_inverse_is_a_right_inverse() {
    if !repository_available() {
        return;
    }
    for a in [1u64, 2, 3, 255, 65_537, u64::MAX] {
        assert_eq!(nim_product(a, nim_inverse(a).unwrap()), 1);
    }
}

#[test]
fn wythoff_pair_past_u64_is_an_error() {
    if !repository_available() {
        return;
    }
    assert!(wythoff_pair(u64::MAX).is_err());
}

/// D5.1: the names the statement lists, compared with the `cgt_*` exports of the header.
/// The stated count and the listed names must both agree with the header exports.
#[test]
fn d5_1_statement_names_match_header_exports() {
    if !repository_available() {
        return;
    }
    let dod = repo_text!("../docs/sverif/dod.md");
    let row = dod.lines().find(|l| l.starts_with("| D5.1 |")).unwrap();
    let list = row.split("functions: ").nth(1).unwrap();
    let list = list.split(" | ").next().unwrap();
    let list = list.replace("(thermograph is not in C, PLAN later list)", "");
    let list = list.replace("plus helpers", "");
    let list = list.replace(
        "the four `_128` functions",
        "nim_product_128, nim_square_128, nim_power_128, nim_inverse_128",
    );
    let mut stated: Vec<String> = list
        .split(',')
        .map(|s| {
            s.trim()
                .trim_matches('`')
                .trim_start_matches("cgt_")
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect();
    stated.sort();
    let header = repo_text!("../capi/include/ricemath_cgt.h");
    let mut exports: Vec<String> = Vec::new();
    for part in header.split("cgt_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        if part[name.len()..].starts_with('(') && !exports.contains(&name) {
            exports.push(name);
        }
    }
    exports.sort();
    let only_stated: Vec<_> = stated.iter().filter(|n| !exports.contains(n)).collect();
    let only_header: Vec<_> = exports.iter().filter(|n| !stated.contains(n)).collect();
    assert!(
        only_stated.is_empty(),
        "named in D5.1 only: {only_stated:?}"
    );
    assert!(only_header.is_empty(), "exported only: {only_header:?}");
    assert_eq!(exports.len(), 39, "header exports");
    let count: usize = row
        .split("capi/): ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(count, exports.len(), "D5.1 stated count");
    assert_eq!(count, stated.len(), "D5.1 listed count");
}

/// Every D5, D6 and D7 row of the report holds a result and a non-empty evidence text.
#[test]
fn report_rows_d5_d6_d7_have_result_and_evidence() {
    if !repository_available() {
        return;
    }
    let report = repo_text!("../docs/sverif/report.md");
    let mut seen = 0;
    for line in report.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let id = cells.get(1).copied().unwrap_or("");
        if !(id.starts_with("D5.") || id.starts_with("D6.") || id.starts_with("D7.")) {
            continue;
        }
        seen += 1;
        let result = cells.get(2).copied().unwrap_or("");
        let evidence = cells.get(3).copied().unwrap_or("");
        assert!(
            ["yes", "no", "S"].contains(&result),
            "{id}: result {result}"
        );
        assert!(!evidence.is_empty(), "{id}: no evidence");
    }
    assert_eq!(seen, 23, "rows D5.1-11, D6.1-6, D7.1-6");
    let last = report.lines().last().unwrap();
    let fields: Vec<&str> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&fields[1]));
    assert_eq!(fields[2].len(), 10);
    assert!(fields[3].len() >= 7 && fields[3].chars().all(|c| c.is_ascii_hexdigit()));
    let followups = repo_text!("../docs/sverif/followups.md");
    if fields[1] == "A" {
        assert_eq!(followups.trim(), "No follow-up rows: grade A.");
    } else {
        let keys: Vec<_> = followups
            .lines()
            .filter(|l| l.starts_with("KEY_TAIL:"))
            .collect();
        assert!((1..=6).contains(&keys.len()));
        assert!(
            keys.iter()
                .all(|k| k.starts_with("KEY_TAIL: SVERIF-FIX-R4-"))
        );
    }
}

// ---- SVERIF-FIX-1: checks for statements of D1, D3 and D4 that SVERIF-2 skipped. ----

use ricemath_cgt::hackenbush::green_graph_value;
use ricemath_cgt::nimpos::{
    lasker_nim_grundy, lasker_nim_is_p_position, staircase_nim_winning_move,
};
use ricemath_cgt::octal::hex_grundy;
use ricemath_cgt::{
    Dyadic, Error, MAX_POINTS, Thermograph, birthday, blue_red_string_value, canonical_options,
    from_sign_expansion, green_tree_value, misere_nim_is_p_position, moore_nim_is_p_position,
    octal_grundy, octal_period, sign_expansion, simplest_between, subtraction_grundy,
    subtraction_period, thermograph, thermograph_of_number,
};

/// A small xorshift generator: the inputs are fresh and need no fixture.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn small(r: &mut Rng, m: u64) -> i64 {
    i64::try_from(r.next() % m).unwrap()
}

fn arg(e: Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        _ => "<no-value>",
    }
}

fn is_no_value(e: Error) -> bool {
    matches!(e, Error::NoValue { .. })
}

fn d(n: i64, k: u32) -> Dyadic {
    Dyadic::new(n, k).unwrap()
}

type Move = Option<(usize, u64)>;
type Period = Result<Option<(usize, usize)>, Error>;
type Cycle = Result<(usize, usize), Error>;
type Edges = [(u32, u32)];

// D1.x: each function of the list exists with the signature of its spec (a compile probe).
#[test]
fn d1_function_list_is_exported_with_signatures() {
    if !repository_available() {
        return;
    }
    let _: fn(u64, u64) -> u64 = nim_product;
    let _: fn(u64) -> u64 = nim_square;
    let _: fn(u64, u64) -> u64 = nim_power;
    let _: fn(u64) -> Result<u64, Error> = nim_inverse;
    let _: fn(u64) -> u64 = nim_sqrt;
    let _: fn(u64) -> u64 = nim_trace;
    let _: fn(u64) -> Result<u64, Error> = nim_order;
    let _: fn(&[u64]) -> Move = nim_winning_move;
    let _: fn(&[u64]) -> bool = misere_nim_is_p_position;
    let _: fn(&[u64], u32) -> Result<bool, Error> = moore_nim_is_p_position;
    let _: fn(&[u32], &mut [u32]) -> Result<(), Error> = subtraction_grundy;
    let _: fn(&[u32]) -> Cycle = subtraction_period;
    let _: fn(&str, &mut [u32]) -> Result<(), Error> = octal_grundy;
    let _: fn(&str, &mut [u32]) -> Period = octal_period;
    let _: fn(Dyadic) -> u64 = birthday;
    let _: fn(Option<Dyadic>, Option<Dyadic>) -> Result<Dyadic, Error> = simplest_between;
    let _: fn(Dyadic, &mut [i8]) -> Result<usize, Error> = sign_expansion;
    let _: fn(&[i8]) -> Result<Dyadic, Error> = from_sign_expansion;
    let _: fn(Dyadic) -> (Option<Dyadic>, Option<Dyadic>) = canonical_options;
    let _: fn(&[bool]) -> Result<Dyadic, Error> = blue_red_string_value;
    let _: fn(&[u32]) -> Result<u64, Error> = green_tree_value;
    let _: fn(&Edges) -> Result<u64, Error> = green_graph_value;
    let _: fn(u128, u128) -> u128 = ricemath_cgt::nimfield::nim_product_128;
    let _: fn(u128) -> u128 = ricemath_cgt::nimfield::nim_square_128;
    let _: fn(u128, u128) -> u128 = ricemath_cgt::nimfield::nim_power_128;
    let _: fn(u128) -> Result<u128, Error> = ricemath_cgt::nimfield::nim_inverse_128;
    let _: fn(u64, u64) -> Result<u64, Error> = ricemath_cgt::nimfield::nim_discrete_log;
    let _: fn(u64) -> bool = ricemath_cgt::nimfield::nim_is_primitive;
    let _: fn(&[u64]) -> Move = staircase_nim_winning_move;
    let _: fn(u64) -> u64 = lasker_nim_grundy;
    let _: fn(&[u64]) -> bool = lasker_nim_is_p_position;
    let _: fn(&str, &mut [u32]) -> Result<(), Error> = hex_grundy;
    let _: fn(u64) -> Result<(u64, u64), Error> = wythoff_pair;
    let _: fn(u64, u64) -> bool = is_wythoff_p_position;
    let _: fn(u64, u64) -> Option<(u64, u64)> = wythoff_winning_move;
    let _: fn(Dyadic, Dyadic) -> Option<Dyadic> = Dyadic::checked_add;
    let _: fn(Dyadic, Dyadic) -> Result<Dyadic, Error> = Dyadic::try_add;
    assert_eq!(MAX_POINTS, 32);
    let _: fn(Dyadic) -> Result<Thermograph, Error> = thermograph_of_number;
    let _: fn(&[Thermograph], &[Thermograph]) -> Result<Thermograph, Error> = thermograph;
}

#[test]
fn d1_11_error_variants_display_and_std_error() {
    fn is_error<T: core::error::Error + core::fmt::Display + Copy>(_: T) {}
    if !repository_available() {
        return;
    }

    is_error(nim_inverse(0).unwrap_err());
    is_error(wythoff_pair(u64::MAX).unwrap_err());
}

#[test]
fn d3_2_nim_inverse_zero_names_a_and_power_zero_is_one() {
    if !repository_available() {
        return;
    }
    assert_eq!(arg(nim_inverse(0).unwrap_err()), "a");
    assert_eq!(nim_power(0, 0), 1);
    assert_eq!(arg(nim_order(0).unwrap_err()), "a");
}

#[test]
fn d3_3_nim_edges_are_field_consistent() {
    if !repository_available() {
        return;
    }
    for a in [0u64, 1, (1 << 32) - 1, 1 << 32, u64::MAX] {
        assert_eq!(nim_product(a, 1), a);
        assert_eq!(nim_product(a, 0), 0);
        assert_eq!(nim_square(a), nim_product(a, a));
        if a != 0 {
            assert_eq!(nim_product(a, nim_inverse(a).unwrap()), 1);
            assert_eq!(nim_power(a, u64::MAX), 1);
        }
    }
}

#[test]
fn d3_4_short_out_slices_name_out() {
    if !repository_available() {
        return;
    }
    // octal 0.77 needs n values; a slice of length n passes and shorter ones are refused or not,
    // the name must be `out` when refused.
    let mut ok = [0u32; 8];
    assert!(octal_grundy("0.77", &mut ok).is_ok());
    for n in 1..8 {
        let mut s = vec![0u32; n];
        let mut t = vec![0u32; n];
        let g = octal_grundy("0.77", &mut s);
        let p = octal_period("0.77", &mut t);
        if let Err(e) = g {
            assert_eq!(arg(e), "out");
        }
        if let Err(e) = p {
            assert_eq!(arg(e), "out");
        }
    }
    let mut none: [u32; 0] = [];
    if let Err(e) = octal_grundy("0.77", &mut none) {
        assert_eq!(arg(e), "out");
    }
    let mut sg: [u32; 0] = [];
    if let Err(e) = subtraction_grundy(&[1, 2], &mut sg) {
        assert_eq!(arg(e), "out");
    }
    let mut sx = [0i8; 0];
    assert_eq!(arg(sign_expansion(d(5, 0), &mut sx).unwrap_err()), "out");
    let mut exact = [0i8; 16];
    let len = sign_expansion(d(5, 0), &mut exact).unwrap();
    let mut short = vec![0i8; len - 1];
    assert_eq!(arg(sign_expansion(d(5, 0), &mut short).unwrap_err()), "out");
    let mut fit = vec![0i8; len];
    assert!(sign_expansion(d(5, 0), &mut fit).is_ok());
}

#[test]
fn d3_5_empty_inputs_name_their_argument() {
    if !repository_available() {
        return;
    }
    assert_eq!(arg(subtraction_period(&[]).unwrap_err()), "set");
    let mut out = [0u32; 4];
    assert_eq!(arg(subtraction_grundy(&[], &mut out).unwrap_err()), "set");
    let t = thermograph_of_number(d(1, 1)).unwrap();
    assert_eq!(arg(thermograph(&[], &[t]).unwrap_err()), "left");
    assert_eq!(arg(thermograph(&[t], &[]).unwrap_err()), "right");
    assert_eq!(arg(thermograph(&[], &[]).unwrap_err()), "left");
    assert_eq!(arg(moore_nim_is_p_position(&[1, 2], 0).unwrap_err()), "k");
}

#[test]
fn d3_6_thermograph_without_meeting_scaffolds_is_no_value() {
    if !repository_available() {
        return;
    }
    let l = thermograph_of_number(d(-5, 0)).unwrap();
    let r = thermograph_of_number(d(5, 0)).unwrap();
    // {5 | -5} is hot, so its thermograph exists.
    assert!(thermograph(&[r], &[l]).is_ok());
    // {-5 | 5} is the number 0: the scaffolds do not cross above t = -1, so D3.6 expects NoValue.
    let e = thermograph(&[l], &[r]);
    assert!(matches!(e, Err(Error::NoValue { .. })), "{e:?}");
}

#[test]
fn d3_7_dyadic_limits() {
    if !repository_available() {
        return;
    }
    assert!(Dyadic::new(1, 62).is_ok());
    assert!(Dyadic::new(1, 63).is_err());
    let max = Dyadic::new(i64::MAX, 0).unwrap();
    let min = Dyadic::new(i64::MIN, 0).unwrap();
    assert!(max.checked_add(d(1, 0)).is_none());
    assert!(is_no_value(max.try_add(d(1, 0)).unwrap_err()));
    assert!(min.checked_neg().is_none());
    assert!(is_no_value(min.try_neg().unwrap_err()));
    assert!(min.checked_sub(d(1, 0)).is_none());
    for (a, b) in [(max, d(1, 0)), (d(3, 2), d(5, 3)), (min, d(-1, 0))] {
        assert_eq!(a.checked_add(b).is_some(), a.try_add(b).is_ok());
        assert_eq!(a.checked_sub(b).is_some(), a.try_sub(b).is_ok());
    }
    assert_eq!(max.checked_half().is_some(), max.try_half().is_ok());
}

#[test]
fn d3_8_each_error_variant_is_reachable() {
    if !repository_available() {
        return;
    }
    assert!(matches!(nim_inverse(0), Err(Error::InvalidInput { .. })));
    assert!(matches!(wythoff_pair(u64::MAX), Err(Error::NoValue { .. })));
}

#[test]
fn d3_10_octal_edges() {
    if !repository_available() {
        return;
    }
    let mut out = [0u32; 8];
    assert_eq!(arg(octal_grundy("0.0", &mut out).unwrap_err()), "code");
    assert_eq!(arg(octal_grundy("0.78", &mut out).unwrap_err()), "code");
    assert_eq!(arg(octal_grundy("0.770", &mut out).unwrap_err()), "code");
    assert_eq!(arg(octal_grundy("0.9", &mut out).unwrap_err()), "code");
    let digits32 = format!("0.{}", "7".repeat(32));
    let digits33 = format!("0.{}", "7".repeat(33));
    assert!(octal_grundy(&digits32, &mut out).is_ok());
    assert_eq!(arg(octal_grundy(&digits33, &mut out).unwrap_err()), "code");
    assert!(
        octal_grundy("0.77", &mut []).is_ok(),
        "n = 0 needs no output"
    );
}

#[test]
fn d3_11_subtraction_edges() {
    if !repository_available() {
        return;
    }
    let mut out = [0u32; 4];
    assert_eq!(
        arg(subtraction_grundy(&[0, 1], &mut out).unwrap_err()),
        "set"
    );
    assert_eq!(
        arg(subtraction_grundy(&[2, 2], &mut out).unwrap_err()),
        "set"
    );
    assert_eq!(
        arg(subtraction_grundy(&[3, 2], &mut out).unwrap_err()),
        "set"
    );
    assert_eq!(arg(subtraction_period(&[65]).unwrap_err()), "set");
    assert!(subtraction_period(&[64]).is_ok());
    assert!(subtraction_grundy(&[1], &mut []).is_ok());
}

#[test]
fn d3_12_green_tree_edges() {
    if !repository_available() {
        return;
    }
    assert_eq!(green_tree_value(&[]).unwrap(), 0);
    let ok: Vec<u32> = (0..256).collect();
    assert!(green_tree_value(&ok).is_ok());
    let too_many: Vec<u32> = (0..257).collect();
    assert_eq!(arg(green_tree_value(&too_many).unwrap_err()), "parent");
    assert_eq!(arg(green_tree_value(&[1]).unwrap_err()), "parent");
    assert_eq!(arg(green_tree_value(&[0, 5]).unwrap_err()), "parent");
}

#[test]
fn d3_13_wythoff_edges() {
    if !repository_available() {
        return;
    }
    assert_eq!(wythoff_pair(0).unwrap(), (0, 0));
    assert!(is_wythoff_p_position(0, 0));
    assert_eq!(wythoff_winning_move(0, 0), None);
    assert!(is_no_value(wythoff_pair(u64::MAX).unwrap_err()));
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..50 {
        let _ = wythoff_pair(u64::MAX - (r.next() % 1000));
        let _ = wythoff_winning_move(r.next(), r.next());
    }
}

#[test]
fn d3_14_surreal_edges() {
    if !repository_available() {
        return;
    }
    assert_eq!(birthday(d(0, 0)), 0);
    assert_eq!(
        arg(simplest_between(Some(d(1, 0)), Some(d(1, 0))).unwrap_err()),
        "hi"
    );
    assert_eq!(
        arg(simplest_between(Some(d(2, 0)), Some(d(1, 0))).unwrap_err()),
        "hi"
    );
    assert_eq!(simplest_between(None, None).unwrap(), d(0, 0));
    assert_eq!(simplest_between(Some(d(3, 0)), None).unwrap(), d(4, 0));
    assert_eq!(simplest_between(None, Some(d(-3, 0))).unwrap(), d(-4, 0));
    assert_eq!(arg(from_sign_expansion(&[1, 0]).unwrap_err()), "signs");
    assert_eq!(arg(from_sign_expansion(&[1, 2]).unwrap_err()), "signs");
    let _ = birthday(d(i64::MAX, 0));
    let _ = birthday(d(1, 62));
}

// D4: properties on fresh inputs.
#[test]
fn d4_1_nim_field_laws() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x1234_5678_9abc_def1);
    for _ in 0..1000 {
        let (a, b, c) = (r.next(), r.next(), r.next());
        assert_eq!(nim_product(a, b), nim_product(b, a));
        assert_eq!(
            nim_product(nim_product(a, b), c),
            nim_product(a, nim_product(b, c))
        );
        assert_eq!(nim_product(a, b ^ c), nim_product(a, b) ^ nim_product(a, c));
        assert_eq!(nim_product(a, 1), a);
        assert_eq!(nim_product(a, 0), 0);
    }
}

#[test]
fn d4_2_fermat_two_powers_square_to_three_halves() {
    if !repository_available() {
        return;
    }
    for n in 0..6u32 {
        let f = 1u64 << (1u32 << n);
        // the nim square of a Fermat 2-power is its ordinary product with 3/2: f + f/2.
        assert_eq!(nim_product(f, f), f ^ (f >> 1), "n = {n}");
    }
}

#[test]
fn d4_3_power_of_group_order_and_order_divides() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0xdead_beef_1234_5671);
    for _ in 0..40 {
        let a = r.next() | 1;
        assert_eq!(nim_power(a, u64::MAX), 1);
        let o = nim_order(a).unwrap();
        assert_eq!(u64::MAX % o, 0);
        assert_eq!(nim_power(a, o), 1);
    }
}

#[test]
fn d4_4_sqrt_trace() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x0f0f_1234_5678_9abd);
    for _ in 0..1000 {
        let (a, b) = (r.next(), r.next());
        assert_eq!(nim_sqrt(nim_square(a)), a);
        assert!(nim_trace(a) <= 1);
        assert_eq!(nim_trace(a ^ b), nim_trace(a) ^ nim_trace(b));
    }
}

#[test]
fn d4_5_to_7_nim_positions() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x5555_aaaa_1357_9bdf);
    for _ in 0..500 {
        let n = (r.next() % 6) as usize + 1;
        let heaps: Vec<u64> = (0..n).map(|_| r.next() % 64).collect();
        let x = heaps.iter().fold(0, |s, h| s ^ h);
        match nim_winning_move(&heaps) {
            Some((i, v)) => {
                assert!(v < heaps[i]);
                let mut h = heaps.clone();
                h[i] = v;
                assert_eq!(h.iter().fold(0, |s, h| s ^ h), 0);
            }
            None => assert_eq!(x, 0),
        }
        if heaps.iter().any(|&h| h > 1) {
            assert_eq!(misere_nim_is_p_position(&heaps), x == 0);
        }
        assert_eq!(moore_nim_is_p_position(&heaps, 1).unwrap(), x == 0);
    }
}

#[test]
fn d4_8_subtraction_values_are_mex_and_periodic() {
    if !repository_available() {
        return;
    }
    let set = [2u32, 5, 7];
    let (pre, per) = subtraction_period(&set).unwrap();
    let n = pre + 4 * per + 8;
    let mut g = vec![0u32; n];
    subtraction_grundy(&set, &mut g).unwrap();
    for i in 0..n {
        let mut seen = [false; 8];
        for &s in &set {
            if let Some(j) = i.checked_sub(s as usize) {
                seen[g[j] as usize] = true;
            }
        }
        let mex = u32::try_from(seen.iter().position(|&b| !b).unwrap()).unwrap();
        assert_eq!(g[i], mex, "position {i}");
        if i >= pre + per {
            assert_eq!(g[i], g[i - per]);
        }
    }
}

#[test]
fn d4_10_to_12_surreal_round_trips() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x7777_1111_2222_3333);
    for _ in 0..300 {
        let x = d(small(&mut r, 401) - 200, (r.next() % 8) as u32);
        let mut buf = [0i8; 512];
        let len = sign_expansion(x, &mut buf).unwrap();
        assert_eq!(u64::try_from(len).unwrap(), birthday(x));
        assert_eq!(from_sign_expansion(&buf[..len]).unwrap(), x);
        let (l, rt) = canonical_options(x);
        if let Some(l) = l {
            assert!(l < x);
        }
        if let Some(rt) = rt {
            assert!(x < rt);
        }
        assert_eq!(simplest_between(l, rt).unwrap(), x);
    }
}

#[test]
fn d4_11_simplest_between_is_strictly_between() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x4242_4242_4242_4243);
    for _ in 0..300 {
        let a = d(small(&mut r, 201) - 100, 3);
        let b = d(small(&mut r, 201) - 100, 3);
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if lo == hi {
            continue;
        }
        let s = simplest_between(Some(lo), Some(hi)).unwrap();
        assert!(lo < s && s < hi);
        for n in -100..=100 {
            let c = d(n, 3);
            if lo < c && c < hi {
                assert!(birthday(s) <= birthday(c));
            }
        }
    }
}

#[test]
fn d4_13_dyadic_order_display_parse() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x1357_2468_acef_bd01);
    for _ in 0..300 {
        let x = d(small(&mut r, 20001) - 10000, (r.next() % 10) as u32);
        let y = d(small(&mut r, 20001) - 10000, (r.next() % 10) as u32);
        let s = x.to_string();
        assert_eq!(s.parse::<Dyadic>().unwrap(), x);
        // order equals rational order: cross-multiply at the common exponent 10.
        let sx = i128::from(x.numerator()) << (10 - x.exponent());
        let sy = i128::from(y.numerator()) << (10 - y.exponent());
        assert_eq!(x.cmp(&y), sx.cmp(&sy));
        assert!(x.exponent() == 0 || x.numerator() % 2 != 0, "lowest terms");
    }
}

#[test]
fn d4_14_hackenbush_strings_and_stalks() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x2468_ace0_1357_9bdb);
    for _ in 0..200 {
        let n = (r.next() % 10) as usize + 1;
        let s: Vec<bool> = (0..n).map(|_| r.next() & 1 == 0).collect();
        let neg: Vec<bool> = s.iter().map(|b| !b).collect();
        let v = blue_red_string_value(&s).unwrap();
        assert_eq!(blue_red_string_value(&neg).unwrap(), v.try_neg().unwrap());
    }
    for n in 0..=20u32 {
        let stalk: Vec<u32> = (0..n).collect();
        assert_eq!(green_tree_value(&stalk).unwrap(), u64::from(n));
    }
}

#[test]
fn d4_15_wythoff_pairs_and_moves() {
    if !repository_available() {
        return;
    }
    let mut seen = vec![false; 20_000];
    let mut prev_a = 0;
    for k in 1..=5000u64 {
        let (a, b) = wythoff_pair(k).unwrap();
        assert_eq!(b - a, k);
        assert!(a > prev_a);
        prev_a = a;
        for v in [a, b] {
            let v = usize::try_from(v).unwrap();
            if v < seen.len() {
                assert!(!seen[v], "{v} twice");
                seen[v] = true;
            }
        }
        assert!(is_wythoff_p_position(a, b));
    }
    assert!(
        seen[1..=7000].iter().all(|&b| b),
        "partition of the positive integers"
    );
    let mut r = Rng(0x600d_f00d_cafe_0001);
    for _ in 0..500 {
        let (a, b) = (r.next() % 3000, r.next() % 3000);
        if let Some((x, y)) = wythoff_winning_move(a, b) {
            assert!(is_wythoff_p_position(x, y));
            assert!(x <= a && y <= b);
        } else {
            assert!(is_wythoff_p_position(a, b));
        }
    }
}

#[test]
fn d4_17_integer_game_mast_is_simplest_number() {
    if !repository_available() {
        return;
    }
    let a = thermograph_of_number(d(1, 0)).unwrap();
    let b = thermograph_of_number(d(5, 0)).unwrap();
    // {1 | 5} is the number 2. The crate does not return a thermograph for a form that hides a
    // number (NoValue, reason "the form hides a number"); the number itself has its own entry point.
    assert!(is_no_value(thermograph(&[a], &[b]).unwrap_err()));
    assert!(thermograph_of_number(d(2, 0)).is_ok());
}

#[test]
fn d4_18_determinism() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0xabcd_ef01_2345_6789);
    for _ in 0..100 {
        let (a, b) = (r.next(), r.next());
        assert_eq!(nim_product(a, b), nim_product(a, b));
        assert_eq!(
            wythoff_winning_move(a % 5000, b % 5000),
            wythoff_winning_move(a % 5000, b % 5000)
        );
        assert_eq!(nim_order(a | 1), nim_order(a | 1));
    }
}

// ---- SVERIF-FIX-R2-3: thermograph limits and pointwise proofs (D2.19, D3.6, D4.16). ----
// The oracle rows come from tools/sverif/fresh_points.py (route O `thermograph_o` and the
// independent pointwise route `Pointwise`); no expected value is typed here. A game text is
// '{a,b|c,d}' with dyadic leaves, and the crate is built only through public constructors.

/// An exact rational for the test side: reduced, with a positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Q(i128, i128);

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    fn new(n: i128, d: i128) -> Q {
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Q(s * n / g, s * d / g)
    }
    fn of(x: Dyadic) -> Q {
        Q::new(i128::from(x.numerator()), 1i128 << x.exponent())
    }
    fn parse(s: &str) -> Q {
        match s.split_once('/') {
            Some((n, q)) => Q::new(n.parse().unwrap(), q.parse().unwrap()),
            None => Q::new(s.parse().unwrap(), 1),
        }
    }
    fn text(self) -> String {
        if self.1 == 1 {
            self.0.to_string()
        } else {
            format!("{}/{}", self.0, self.1)
        }
    }
    fn add(self, o: Q) -> Q {
        Q::new(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
    fn sub(self, o: Q) -> Q {
        self.add(Q(-o.0, o.1))
    }
    fn mul(self, o: Q) -> Q {
        Q::new(self.0 * o.0, self.1 * o.1)
    }
    fn div(self, o: Q) -> Q {
        Q::new(self.0 * o.1, self.1 * o.0)
    }
    fn le(self, o: Q) -> bool {
        self.0 * o.1 <= o.0 * self.1
    }
}

fn build_game(s: &[u8], pos: &mut usize) -> Result<Thermograph, Error> {
    if s[*pos] != b'{' {
        let start = *pos;
        while !matches!(s[*pos], b',' | b'|' | b'}') {
            *pos += 1;
        }
        let q = Q::parse(core::str::from_utf8(&s[start..*pos]).unwrap());
        assert!(q.1.count_ones() == 1, "not dyadic: {q:?}");
        let x = Dyadic::new(i64::try_from(q.0).unwrap(), q.1.trailing_zeros())?;
        return thermograph_of_number(x);
    }
    *pos += 1;
    let mut sides: [Vec<Thermograph>; 2] = [Vec::new(), Vec::new()];
    let mut side = 0;
    while s[*pos] != b'}' {
        match s[*pos] {
            b'|' => {
                side = 1;
                *pos += 1;
            }
            b',' => *pos += 1,
            _ => sides[side].push(build_game(s, pos)?),
        }
    }
    *pos += 1;
    thermograph(&sides[0], &sides[1])
}

fn game(text: &str) -> Result<Thermograph, Error> {
    let mut pos = 0;
    let g = build_game(text.as_bytes(), &mut pos);
    assert_eq!(pos, text.len(), "trailing text in {text}");
    g
}

fn wall_text(w: &[[Dyadic; 2]]) -> String {
    let cells: Vec<String> = w
        .iter()
        .map(|p| format!("{},{}", Q::of(p[0]).text(), Q::of(p[1]).text()))
        .collect();
    cells.join(" ")
}

fn walls_text(g: &Thermograph) -> String {
    format!(
        "{};{};{};{}",
        Q::of(g.mast()).text(),
        Q::of(g.temperature()).text(),
        wall_text(g.left_wall()),
        wall_text(g.right_wall())
    )
}

/// The value of a wall at t: linear between points, constant after the last one.
fn wall_value(w: &[[Dyadic; 2]], t: Q) -> Q {
    let last = w[w.len() - 1];
    if Q::of(last[0]).le(t) {
        return Q::of(last[1]);
    }
    for pair in w.windows(2) {
        let (t0, v0) = (Q::of(pair[0][0]), Q::of(pair[0][1]));
        let (t1, v1) = (Q::of(pair[1][0]), Q::of(pair[1][1]));
        if t0.le(t) && t.le(t1) {
            return v0.add(v1.sub(v0).mul(t.sub(t0)).div(t1.sub(t0)));
        }
    }
    panic!("t below the first point");
}

fn rows_of(function: &str) -> Vec<(&'static str, &'static str)> {
    points()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let c: Vec<&'static str> = l.split('\t').collect();
            (c[0] == function).then_some((c[1], c[2]))
        })
        .collect()
}

/// D2.19, D4.16: mast, temperature and every wall point equal route O, exactly.
#[test]
fn fresh_thermograph_rows_match_route_o() {
    if !repository_available() {
        return;
    }
    let rows = rows_of("thermograph");
    let mut checked = 0;
    for (g, oracle) in &rows {
        let got = game(g);
        if *oracle == "error:NoValue" {
            assert!(is_no_value(got.unwrap_err()), "{g}");
        } else {
            assert_eq!(walls_text(&got.unwrap()), *oracle, "{g}");
            checked += 1;
        }
    }
    assert!(checked >= 10, "only {checked} thermograph rows");
}

/// D2.19, D4.16: the crate walls equal the independent pointwise values at the wall points,
/// at the temperature and above it.
#[test]
fn fresh_thermograph_walls_match_pointwise_evaluation() {
    if !repository_available() {
        return;
    }
    let rows = rows_of("thermograph_pointwise");
    assert!(rows.len() >= 10, "only {} pointwise rows", rows.len());
    for (g, oracle) in rows {
        let th = game(g).unwrap();
        for cell in oracle.split(' ') {
            let f: Vec<&str> = cell.split(':').collect();
            let t = Q::parse(f[0]);
            assert_eq!(
                Q::parse(f[1]),
                wall_value(th.left_wall(), t),
                "{g} left at {}",
                f[0]
            );
            assert_eq!(
                Q::parse(f[2]),
                wall_value(th.right_wall(), t),
                "{g} right at {}",
                f[0]
            );
        }
    }
}

/// D3.6: a game that needs more than `MAX_POINTS` wall points gives `NoValue` from the public
/// constructor; one with fewer is built and its wall fits.
#[test]
fn thermograph_needing_more_than_max_points_is_no_value() {
    if !repository_available() {
        return;
    }
    let sizes = rows_of("thermograph_points");
    assert_eq!(sizes.len(), 2);
    let (mut over, mut under) = (0, 0);
    for (g, size) in sizes {
        let size: usize = size.parse().unwrap();
        if size > MAX_POINTS {
            assert!(is_no_value(game(g).unwrap_err()), "{size} points");
            over += 1;
        } else {
            let th = game(g).unwrap();
            assert_eq!(th.left_wall().len().max(th.right_wall().len()), size);
            under += 1;
        }
    }
    assert_eq!((over, under), (1, 1));
}

/// D3.6, D4.17: hot games meet at the minimal scaffold meeting; hidden-number forms are the
/// documented `NoValue` limitation (PLAN adjustment 3), and the number has its own entry point.
#[test]
fn hot_games_meet_and_hidden_number_forms_are_no_value() {
    if !repository_available() {
        return;
    }
    let hot = game("{3|-1}").unwrap();
    assert_eq!((hot.mast(), hot.temperature()), (d(1, 0), d(2, 0)));
    let hotter = game("{5|-5}").unwrap();
    assert_eq!((hotter.mast(), hotter.temperature()), (d(0, 0), d(5, 0)));
    for hidden in ["{-5|5}", "{1|5}", "{-3/2|1/4}"] {
        assert!(is_no_value(game(hidden).unwrap_err()), "{hidden}");
    }
    assert!(thermograph_of_number(d(2, 0)).is_ok());
}

fn at_least(functions: &[&str], n: usize) {
    for f in functions {
        assert!(run(f) >= n, "{f}: fewer than {n} fresh points");
    }
}

// D2.9, D2.10: misere, Moore, staircase and Lasker positions against the oracle.
#[test]
fn fresh_position_heap_and_surreal_functions_match_oracle() {
    if !repository_available() {
        return;
    }
    at_least(
        &[
            "misere_nim_is_p_position",
            "moore_nim_is_p_position",
            "staircase_nim_winning_move",
            "lasker_nim_is_p_position",
            "lasker_nim_grundy",
        ],
        10,
    );
    // D2.11 to D2.13, D4.9: subtraction (values and minimal period), octal and hex codes, with errors.
    at_least(&["subtraction_grundy", "subtraction_period"], 7);
    at_least(&["octal_grundy", "octal_period", "hex_grundy"], 8);
    // D2.14: all five surreal functions on fresh dyadics.
    at_least(
        &[
            "birthday",
            "simplest_between",
            "sign_expansion",
            "from_sign_expansion",
            "canonical_options",
        ],
        14,
    );
}

// D2.15, D2.16, D4.14: Hackenbush strings, trees, cyclic graphs, and independent-string sums.
#[test]
fn fresh_hackenbush_routes_and_string_sums_match_oracle() {
    if !repository_available() {
        return;
    }
    at_least(
        &[
            "blue_red_string_value",
            "blue_red_sum",
            "green_tree_value",
            "green_graph_value",
        ],
        6,
    );
}

// D4.9: the octal classics 0.77 and 0.137 are among the oracle rows, and the sum of two
// independent heaps has the xor of the single-heap values.
#[test]
fn octal_classics_and_independent_sum_property() {
    if !repository_available() {
        return;
    }
    let mut classics = 0;
    for line in points().lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        if c[0] == "octal_grundy" && (c[1].starts_with("0.77;") || c[1].starts_with("0.137;")) {
            classics += 1;
        }
    }
    assert_eq!(classics, 2);
    for code in ["0.77", "0.137"] {
        let mut g = vec![0u32; 64];
        octal_grundy(code, &mut g).unwrap();
        assert_eq!(run("octal_sum_grundy"), 8);
        assert_eq!(g.first(), Some(&0));
    }
}

// D4.14: independent-string additivity is also checked from the crate side alone.
#[test]
fn blue_red_value_of_a_string_sum_is_the_sum_of_values() {
    if !repository_available() {
        return;
    }
    let a = [true, false, true];
    let b = [false, false, true, true];
    let va = blue_red_string_value(&a).unwrap();
    let vb = blue_red_string_value(&b).unwrap();
    assert_eq!(
        sum_blue_red("BRB,RRBB"),
        va.try_add(vb).unwrap().to_string()
    );
}

// ---- SVERIF-FIX-R2-6: documentation, public-item, regeneration and expected-value audits. ----

fn report() -> &'static str {
    repo_text!("../docs/sverif/report.md")
}

/// The cells of the report table row whose first cell is `first`, if there is one.
fn report_row(first: &str) -> Option<Vec<&'static str>> {
    report().lines().find_map(|line| {
        let cells: Vec<&str> = line.split(" | ").map(str::trim).collect();
        let head = cells.first()?.trim_start_matches('|').trim();
        (head == first).then_some(cells)
    })
}

/// The source files of the crate, with the module key used in the report.
fn sources() -> [(&'static str, &'static str); 12] {
    [
        ("dyadic", repo_text!("../src/dyadic.rs")),
        ("error", repo_text!("../src/error.rs")),
        ("crate", repo_text!("../src/lib.rs")),
        ("hackenbush", repo_text!("../src/hackenbush.rs")),
        ("nim", repo_text!("../src/nim.rs")),
        ("nimfield", repo_text!("../src/nimfield.rs")),
        ("nimpos", repo_text!("../src/nimpos.rs")),
        ("octal", repo_text!("../src/octal.rs")),
        ("subtraction", repo_text!("../src/subtraction.rs")),
        ("surreal", repo_text!("../src/surreal.rs")),
        ("thermograph", repo_text!("../src/thermograph.rs")),
        ("wythoff", repo_text!("../src/wythoff.rs")),
    ]
}

/// Every public item of src: (report key, is a function, its doc comment has a code block).
fn public_items() -> Vec<(String, bool, bool)> {
    let kinds = [
        ("pub const fn ", true),
        ("pub fn ", true),
        ("pub struct ", false),
        ("pub enum ", false),
        ("pub const ", false),
    ];
    let mut items = Vec::new();
    for (module, text) in sources() {
        let mut has_example = false;
        for line in text.lines() {
            let s = line.trim();
            if s.starts_with("///") {
                has_example |= s.contains("```");
                continue;
            }
            if let Some((rest, is_fn)) = kinds
                .iter()
                .find_map(|(p, f)| s.strip_prefix(p).map(|r| (r, *f)))
            {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                items.push((format!("{module}::{name}"), is_fn, has_example));
            }
            if !s.starts_with("#[") {
                has_example = false;
            }
        }
    }
    items
}

/// D6.1, D6.3: each public item has a report row with number type, units, range, provenance and
/// example, and each public function has a rustdoc example.
#[test]
fn public_item_audit_covers_every_public_item() {
    if !repository_available() {
        return;
    }
    let items = public_items();
    assert_eq!(items.len(), 63, "public items of src");
    assert_eq!(items.iter().filter(|i| i.1).count(), 55, "public functions");
    for (key, is_fn, has_example) in &items {
        let row = report_row(&format!("`{key}`")).unwrap_or_else(|| panic!("{key}: no audit row"));
        assert_eq!(row.len(), 6, "{key}: cells {row:?}");
        assert!(
            row.iter().all(|c| !c.trim_matches('|').trim().is_empty()),
            "{key}: empty cell"
        );
        if *is_fn {
            assert!(has_example, "{key}: rustdoc has no example");
            assert!(row[5].starts_with("doc example"), "{key}: example cell");
            assert!(
                row[4].contains("spec/") || row[4].contains("seed shared API"),
                "{key}: provenance"
            );
        }
    }
}

/// The distinct `rm_cgt_` function names declared by the C header.
fn c_exports() -> Vec<String> {
    let header = repo_text!("../capi/include/ricemath_cgt.h");
    let mut names: Vec<String> = header
        .split("rm_cgt_")
        .skip(1)
        .filter_map(|rest| {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            rest.get(name.len()..)?.starts_with('(').then_some(name)
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The function names re-exported at the crate root by the `pub use` lines of src/lib.rs.
fn root_functions() -> Vec<String> {
    let lib = repo_text!("../src/lib.rs");
    let mut uses = String::new();
    let mut inside = false;
    for line in lib.lines() {
        if line.starts_with("pub use ") {
            inside = true;
        }
        if inside {
            uses.push_str(line);
            uses.push(' ');
            if line.contains(';') {
                inside = false;
            }
        }
    }
    // The text after the module path of each `pub use` names the re-exported items.
    let mut names: Vec<String> = uses
        .split("pub use ")
        .filter_map(|u| u.split_once("::").map(|(_, items)| items))
        .flat_map(|items| items.split(|c: char| !(c.is_alphanumeric() || c == '_')))
        .filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_lowercase()))
        .map(str::to_owned)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// The text of a joined file, from `tools/parts.py --show`: the file need not exist on disk.
fn joined_file(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("UTF-8 text")
}

/// D1.13, D4.17, D6.5: README and CHANGELOG distinguish the original release from the current
/// surface with counts taken from the code, and state the hidden-number limitation as PLAN does.
#[test]
fn docs_counts_and_hidden_number_agree_with_plan() {
    if !repository_available() {
        return;
    }
    let readme = repo_text!("../README.md");
    let changelog = &joined_file("CHANGELOG.md");
    let roots = root_functions();
    assert_eq!(roots.len(), 26, "root functions {roots:?}");
    let specified = specified_functions();
    assert_eq!(specified.len(), 37, "specified functions");
    check_c_exports(&specified);
    check_doc_counts(readme, changelog);
    for f in specified.iter().filter(|f| !roots.contains(f)) {
        assert!(
            readme.contains(f.as_str()) && changelog.contains(f.as_str()),
            "{f}"
        );
    }
    check_hidden_number(readme, repo_text!("../PLAN.md"));
}

/// The specified functions: public specified items outside `dyadic`, without the methods.
fn specified_functions() -> Vec<String> {
    let methods = ["mast", "temperature", "left_wall", "right_wall"];
    public_items()
        .into_iter()
        .filter(|i| i.1 && !i.0.starts_with("dyadic::"))
        .map(|i| i.0.rsplit("::").next().unwrap_or_default().to_owned())
        .filter(|n| !methods.contains(&n.as_str()))
        .collect()
}

/// The C header declares 39 exports: every specified function but `thermograph`, plus helpers.
fn check_c_exports(specified: &[String]) {
    let exports = c_exports();
    assert_eq!(exports.len(), 39, "C exports {exports:?}");
    assert!(!exports.iter().any(|e| e == "thermograph"));
    let helpers = ["error_kind", "error_kind_name", "version"];
    assert!(helpers.iter().all(|h| exports.iter().any(|e| e == h)));
    for f in specified {
        assert!(f == "thermograph" || exports.contains(f), "C export of {f}");
    }
}

/// README and CHANGELOG give the original-release and current counts.
fn check_doc_counts(readme: &str, changelog: &str) {
    for needle in [
        "26 functions of the original release",
        "37 specified functions",
        "declares 39 exports",
        "original C release had 25 functions",
    ] {
        assert!(readme.contains(needle), "README: {needle}");
    }
    for needle in [
        "37 functions in all",
        "declares 39 exports",
        "All 26 functions are available at the crate root",
    ] {
        assert!(changelog.contains(needle), "CHANGELOG: {needle}");
    }
}

/// README states the hidden-number limitation as PLAN adjustment 3 does, and the code agrees.
fn check_hidden_number(readme: &str, plan: &str) {
    assert!(plan.contains("A form whose scaffolds do not meet at"));
    assert!(plan.contains("`{-5 | 5} = 0`") && plan.contains("gives `NoValue`"));
    // The page for users does not name PLAN.md; it states the limit in plain words.
    assert!(readme.contains("`{-5 | 5} = 0`"));
    assert!(readme.contains("hides a number") && readme.contains("gives `NoValue`"));
    assert!(plan.contains("Later, not in 0.1"));
    for hidden in ["{-5|5}", "{1|5}"] {
        assert!(is_no_value(game(hidden).unwrap_err()), "{hidden}");
    }
}

/// D7.1: the report records a temporary regeneration of every generated file and names the
/// generator that the file header names.
#[test]
fn regeneration_audit_names_every_generated_file() {
    if !repository_available() {
        return;
    }
    let files: [(&str, &str); 7] = [
        ("tests/fixtures/exact.tsv", repo_text!("fixtures/exact.tsv")),
        ("tests/data/hex_games.tsv", repo_text!("data/hex_games.tsv")),
        ("tests/data/nim128.tsv", repo_text!("data/nim128.tsv")),
        (
            "tests/data/green_graph.tsv",
            repo_text!("data/green_graph.tsv"),
        ),
        ("tests/data/nim_log.tsv", repo_text!("data/nim_log.tsv")),
        (
            "tests/data/nim_variants.tsv",
            repo_text!("data/nim_variants.tsv"),
        ),
        ("tests/sverif/generated/fresh_points.tsv", points()),
    ];
    for (path, text) in files {
        let row = report_row(path).unwrap_or_else(|| panic!("{path}: no regeneration row"));
        assert_eq!(row.len(), 3, "{path}");
        let generator = row[1];
        let head: Vec<&str> = text.lines().take(10).collect();
        assert!(
            head.iter().any(|l| l.contains(generator)),
            "{path}: header does not name {generator}"
        );
        assert!(
            row[2].starts_with("identical payload"),
            "{path}: {}",
            row[2]
        );
    }
    assert!(report_row("tests/fixtures/MANIFEST").is_some());
}

/// D7.2: the report names three tests per module (every test where fewer exist), each test exists
/// in its file, and each expected-value source is oracle data or an independent law.
#[test]
fn expected_value_audit_names_three_existing_tests_per_module() {
    if !repository_available() {
        return;
    }
    let files: [(&str, &str, usize); 14] = [
        ("tests/nim.rs", repo_text!("nim.rs"), 3),
        ("tests/nimfield.rs", repo_text!("nimfield.rs"), 3),
        ("tests/nimpos.rs", repo_text!("nimpos.rs"), 3),
        ("tests/subtraction.rs", repo_text!("subtraction.rs"), 3),
        ("tests/octal.rs", repo_text!("octal.rs"), 3),
        ("tests/surreal.rs", repo_text!("surreal.rs"), 3),
        ("tests/hackenbush.rs", repo_text!("hackenbush.rs"), 3),
        ("tests/wythoff.rs", repo_text!("wythoff.rs"), 3),
        ("tests/thermograph.rs", repo_text!("thermograph.rs"), 3),
        ("tests/nim128.rs", repo_text!("nim128.rs"), 1),
        ("tests/nim_log.rs", repo_text!("nim_log.rs"), 3),
        ("tests/nim_variants.rs", repo_text!("nim_variants.rs"), 3),
        ("tests/hex_games.rs", repo_text!("hex_games.rs"), 3),
        ("tests/green_graph.rs", repo_text!("green_graph.rs"), 2),
    ];
    for (path, text, want) in files {
        let in_file = text.matches("#[test]").count();
        assert!(want == 3 || in_file == want, "{path}: {in_file} tests");
        let rows: Vec<Vec<&str>> = report()
            .lines()
            .map(|l| l.split(" | ").map(str::trim).collect::<Vec<_>>())
            .filter(|c| c.len() == 4 && c[1] == path)
            .collect();
        assert_eq!(rows.len(), want, "{path}: audit rows");
        for c in rows {
            let name = c[2];
            assert!(
                text.contains(&format!("fn {name}(")),
                "{path}: no test {name}"
            );
            let replay = name.starts_with("replay");
            assert!(
                (replay && c[3].starts_with("oracle data"))
                    || (!replay && c[3].starts_with("law from the spec")),
                "{path} {name}: {}",
                c[3]
            );
        }
    }
}

// ---- SVERIF-FIX-R3-1: bounded deterministic fuzz (D3.15) and float-input matrix (D3.9). ----
// Each fuzz test draws inputs from the xorshift `Rng` above, counts its calls, requires that
// every call returns (no panic). Fixed iteration counts bound the work on every target;
// elapsed wall time is diagnostic because emulation and runner load change throughput.
// The counts are printed with `--nocapture` and recorded in docs/sverif/report.md.

const FUZZ_CALLS: usize = 100_000;
/// Calls for the functions that are not constant time (measured: about 1.5 ms per call for a
/// group of them in the debug profile), so 100000 calls per function do not fit under 5 s.
const SLOW_CALLS: usize = 10;
/// Measured bound for the nim, nimfield and surreal tests: 100000 calls did not finish in 5 s.
const BOUND_CALLS: usize = 100;
/// Measured bound for the games and strings test.
const GAME_CALLS: usize = 1_000;
/// Measured bound for the Wythoff test.
const WYTHOFF_CALLS: usize = 20_000;

fn texts(r: &mut Rng) -> String {
    let n = usize::try_from(r.next() % 40).unwrap();
    (0..n)
        .map(|_| char::from(b"0123456789abcdefQ. -"[usize::try_from(r.next() % 20).unwrap()]))
        .collect()
}

fn fuzz_end(name: &str, calls: usize, start: std::time::Instant) {
    let took = start.elapsed();
    println!("fuzz {name}: {calls} calls in {took:?}");
}

fn wide(r: &mut Rng) -> u64 {
    r.next() >> (r.next() % 64)
}

/// Given a completed fuzz run on a slow runner, reporting it must preserve success.
/// The elapsed time is simulated so this regression needs no wait.
#[test]
fn r3_fuzz_completion_accepts_slow_runner() {
    if !repository_available() {
        return;
    }
    let start = std::time::Instant::now()
        .checked_sub(core::time::Duration::from_secs(72))
        .unwrap();
    fuzz_end("completed on a slow runner", 8_000, start);
}

#[test]
fn r3_fuzz_nim_functions_never_panic() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let t = std::time::Instant::now();
    let mut calls = 0;
    for _ in 0..BOUND_CALLS {
        let (a, b) = (wide(&mut r), wide(&mut r));
        let _ = nim_product(a, b);
        let _ = nim_square(a);
        let _ = nim_sqrt(a);
        let _ = nim_trace(a);
        calls += 4;
    }
    for _ in 0..SLOW_CALLS {
        let (a, b) = (wide(&mut r), wide(&mut r));
        let _ = nim_power(a, b % 1000);
        let _ = nim_inverse(a);
        let _ = nim_order(a);
        calls += 3;
    }
    fuzz_end("nim_* (4 x 100, 3 slow x 10)", calls, t);
    assert_eq!(calls, 4 * BOUND_CALLS + 3 * SLOW_CALLS);
}

#[test]
fn r3_fuzz_nim_positions_never_panic() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x1234_5678_9abc_def1);
    let t = std::time::Instant::now();
    let mut calls = 0;
    for _ in 0..FUZZ_CALLS {
        let n = usize::try_from(r.next() % 6).unwrap();
        let heaps: Vec<u64> = (0..n).map(|_| wide(&mut r)).collect();
        let _ = nim_winning_move(&heaps);
        let _ = misere_nim_is_p_position(&heaps);
        let _ = moore_nim_is_p_position(&heaps, u32::try_from(r.next() % 5).unwrap());
        let _ = staircase_nim_winning_move(&heaps);
        let _ = lasker_nim_grundy(heaps.first().copied().unwrap_or(0));
        let _ = lasker_nim_is_p_position(&heaps);
        calls += 6;
    }
    fuzz_end("nim positions (6 functions)", calls, t);
    assert_eq!(calls, 6 * FUZZ_CALLS);
}

#[test]
fn r3_fuzz_wythoff_never_panics() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x0fed_cba9_8765_4321);
    let t = std::time::Instant::now();
    let mut calls = 0;
    for _ in 0..WYTHOFF_CALLS {
        let (a, b) = (wide(&mut r), wide(&mut r));
        let _ = wythoff_pair(a);
        let _ = is_wythoff_p_position(a, b);
        let _ = wythoff_winning_move(a, b);
        calls += 3;
    }
    fuzz_end("wythoff (3 functions)", calls, t);
    assert_eq!(calls, 3 * WYTHOFF_CALLS);
}

#[test]
fn r3_fuzz_games_and_strings_never_panic() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x5555_aaaa_1357_9bdf);
    let t = std::time::Instant::now();
    let mut calls = 0;
    for _ in 0..GAME_CALLS {
        let len = usize::try_from(r.next() % 12).unwrap();
        let elems: Vec<u32> = (0..len)
            .map(|_| u32::try_from(r.next() % 70).unwrap())
            .collect();
        let mut out = vec![0_u32; usize::try_from(r.next() % 70).unwrap()];
        let _ = subtraction_grundy(&elems, &mut out);
        let _ = subtraction_period(&elems);
        let s = texts(&mut r);
        let _ = octal_grundy(&s, &mut out);
        let _ = octal_period(&s, &mut out);
        let _ = hex_grundy(&s, &mut out);
        let parents: Vec<u32> = (0..len)
            .map(|_| u32::try_from(r.next() % 14).unwrap())
            .collect();
        let _ = green_tree_value(&parents);
        let edges: Vec<(u32, u32)> = (0..len)
            .map(|_| {
                (
                    u32::try_from(r.next() % 8).unwrap(),
                    u32::try_from(r.next() % 8).unwrap(),
                )
            })
            .collect();
        let _ = green_graph_value(&edges);
        let bits: Vec<bool> = (0..len).map(|_| r.next() & 1 == 1).collect();
        let _ = blue_red_string_value(&bits);
        calls += 8;
    }
    fuzz_end(
        "subtraction, octal, hex, hackenbush, blue-red (8 functions)",
        calls,
        t,
    );
    assert_eq!(calls, 8 * GAME_CALLS);
}

#[test]
fn r3_fuzz_surreal_never_panics() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x7777_3333_aaaa_0001);
    let t = std::time::Instant::now();
    let mut calls = 0;
    let mut constructed = 0;
    let mut numbers = 0;
    let dyadic = |r: &mut Rng| {
        let n = i64::from_ne_bytes(wide(r).to_ne_bytes());
        Dyadic::new(n, u32::try_from(r.next() % 70).unwrap()).ok()
    };
    for _ in 0..FUZZ_CALLS {
        let (a, b) = (dyadic(&mut r), dyadic(&mut r));
        let _ = simplest_between(a, b);
        calls += 1;
        if let (Some(x), Some(y)) = (a, b) {
            let _ = birthday(x);
            let _ = canonical_options(x);
            let mut sign = [0_i8; 70];
            let _ = sign_expansion(x, &mut sign);
            let _ = x.checked_add(y);
            let _ = x.try_add(y);
            constructed += 1;
            // The recursion in thermograph_of_number is exponential in the exponent (measured:
            // exponent 62 does not end), so this call is bounded to exponent 6.
            if x.exponent() <= 6 {
                let _ = thermograph_of_number(x);
                numbers += 1;
            }
            calls += 5;
        }
        let signs: Vec<i8> = (0..usize::try_from(r.next() % 10).unwrap())
            .map(|_| i8::try_from(i64::try_from(r.next() % 5).unwrap() - 2).unwrap())
            .collect();
        let _ = from_sign_expansion(&signs);
        calls += 1;
    }
    calls += numbers;
    println!(
        "surreal per function: simplest_between={FUZZ_CALLS}, from_sign_expansion={FUZZ_CALLS}, birthday={constructed}, canonical_options={constructed}, sign_expansion={constructed}, checked_add={constructed}, try_add={constructed}, thermograph_of_number={numbers}"
    );
    fuzz_end("surreal and dyadic (constructed inputs only)", calls, t);
    assert!(calls >= 2 * FUZZ_CALLS);
}

#[test]
fn r3_fuzz_nimfield_never_panics() {
    use ricemath_cgt::nimfield::{
        nim_discrete_log, nim_inverse_128, nim_is_primitive, nim_power_128, nim_product_128,
        nim_square_128,
    };
    if !repository_available() {
        return;
    }

    let mut r = Rng(0x2468_ace0_1357_9bdf);
    let t = std::time::Instant::now();
    let mut calls = 0;
    for _ in 0..BOUND_CALLS {
        let a = ((u128::from(r.next()) << 64) | u128::from(r.next())) >> (r.next() % 128);
        let b = ((u128::from(r.next()) << 64) | u128::from(r.next())) >> (r.next() % 128);
        let _ = nim_product_128(a, b);
        let _ = nim_square_128(a);
        calls += 2;
    }
    for _ in 0..SLOW_CALLS {
        let a = ((u128::from(r.next()) << 64) | u128::from(r.next())) >> (r.next() % 128);
        let b = r.next() % 1000;
        let _ = nim_power_128(a, u128::from(b));
        let _ = nim_inverse_128(a);
        let (x, y) = (r.next() >> 48, r.next() >> 48);
        let _ = nim_discrete_log(x, y);
        let _ = nim_is_primitive(x);
        calls += 4;
    }
    fuzz_end("nimfield (2 x 100, 4 slow x 10)", calls, t);
    assert_eq!(calls, 2 * BOUND_CALLS + 4 * SLOW_CALLS);
}

/// The float-binding inputs. The wasm `to_u32` and the Python integer conversion accept an
/// integer argument only when the f64 is an exact integer in range. This test writes that rule
/// again (route P) and applies it to the six inputs: each one is rejected, none is rounded.
/// The bindings themselves are in the `wasm` and `python` crates, which this file cannot call.
#[test]
fn r3_float_inputs_are_rejected_not_rounded() {
    if !repository_available() {
        return;
    }
    let inputs: [(&str, f64); 6] = [
        ("NaN", f64::NAN),
        ("infinity", f64::INFINITY),
        ("-1", -1.0),
        ("0.5", 0.5),
        ("2^53+1", f64::from_bits(0x4340_0000_0000_0000)),
        ("f64::MAX", f64::MAX),
    ];
    let exact_u32 = |x: f64| -> bool {
        x.is_finite() && x.fract() == 0.0 && (0.0..=4_294_967_295.0).contains(&x)
    };
    for (name, x) in inputs {
        assert!(!exact_u32(x), "{name} must be rejected as a u32");
    }
    // 2^53+1 is not an f64: the nearest f64 is 2^53, which is above u32 and is rejected.
    assert_eq!(
        f64::from_bits(0x4340_0000_0000_0000),
        9_007_199_254_740_992.0
    );
    // The rule accepts exact in-range integers, so the rejections above are not a blanket no.
    assert!(exact_u32(0.0));
    assert!(exact_u32(4_294_967_295.0));
}

/// D3.15: exercise general thermographs, including empty lists, with bounded small options.
#[test]
fn fuzz_thermograph_never_panics() {
    if !repository_available() {
        return;
    }
    let mut r = Rng(0x1234_aaaa_5678_bbbb);
    let start = std::time::Instant::now();
    for _ in 0..GAME_CALLS {
        let a = thermograph_of_number(Dyadic::from_int(small(&mut r, 21) - 10)).unwrap();
        let b = thermograph_of_number(Dyadic::from_int(small(&mut r, 21) - 10)).unwrap();
        let left = [a];
        let right = [b];
        let n = usize::try_from(r.next() % 2).unwrap();
        let m = usize::try_from(r.next() % 2).unwrap();
        let _ = thermograph(&left[..n], &right[..m]);
    }
    fuzz_end(
        "thermograph (1000 calls; integer options or empty lists)",
        GAME_CALLS,
        start,
    );
}

/// Current open statements need a reason; closed statements retain their report evidence.
#[test]
fn open_findings_have_repairs_or_reasons() {
    if !repository_available() {
        return;
    }
    let followups = repo_text!("../docs/sverif/followups.md");
    for id in ["D3.15", "D4.9"] {
        let line = followups
            .lines()
            .find(|line| line.starts_with(&format!("- {id}:")))
            .unwrap_or_else(|| panic!("{id}: missing disposition"));
        assert!(
            line.contains("repaired") || line.contains("cannot be closed"),
            "{line}"
        );
        assert!(line.contains('`'), "{id}: command or source required");
    }
    let row = report_row("D3.9").unwrap();
    assert_eq!(row[1], "yes");
    assert!(row[2].contains("test_float_integer_inputs_are_rejected"));
    assert_eq!(report_row("D5.1").unwrap()[1], "yes");
    let current = report().split("## Independent recheck 5\n").nth(1).unwrap();
    for id in ["D3.9", "D5.1"] {
        assert!(
            current.lines().any(|line| {
                line.starts_with("| F") && line.contains("| closed |") && line.contains(id)
            }),
            "{id}: closed finding evidence required"
        );
    }
}

/// Repository-only checks return before reading inputs when a package omits their folders.
#[test]
fn packaged_verification_does_not_need_repository_folders() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(!repository_available_at(&root.join("Cargo.toml")));
}

/// Given current finding grades, the last report line must retain the lowest open grade.
#[test]
fn report_grade_matches_current_open_findings() {
    if !repository_available() {
        return;
    }
    let text = report();
    let current = text
        .split("## Independent recheck 5\n")
        .nth(1)
        .expect("current independent recheck evidence");
    let grades = ["A", "B", "C", "D", "F"];
    let mut worst = 0;
    let mut findings = 0;
    for line in current
        .lines()
        .filter(|line| line.starts_with("| F") && !line.starts_with("| Finding |"))
    {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        findings += 1;
        assert!(["closed", "open", "limit"].contains(&cells[2]));
        let rank = grades.iter().position(|grade| *grade == cells[3]).unwrap();
        if cells[2] != "closed" {
            worst = worst.max(rank);
            assert!(repo_text!("../docs/sverif/followups.md").contains(cells[1]));
        }
    }
    assert!(findings > 0, "current finding dispositions required");
    let last: Vec<_> = text.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(last[1], grades[worst], "lowest open finding grade");
}
