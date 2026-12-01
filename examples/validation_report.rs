//! Writes the validation report: for each of the 26 functions, the fixture rows, the error rows,
//! the rows equal to `o` and the rows equal to `x`. The output has sorted keys and a fixed layout.
//! A value that differs from its fixture makes the example print the row and exit with code 1.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    clippy::expect_used,
    dead_code,
    reason = "shared test helper reused by the validation report example"
)]
mod common;

use std::collections::BTreeMap;
use std::process::ExitCode;

use common::{GameTree, boolean, colors, dyadic, game, int, list, one, opt_dyadic, show_list};
use common::{show_opt, signs};
use ricemath_cgt::{
    Dyadic, Error, MAX_POINTS, Thermograph, birthday, blue_red_string_value, canonical_options,
    from_sign_expansion, green_tree_value, is_wythoff_p_position, misere_nim_is_p_position,
    moore_nim_is_p_position, nim_inverse, nim_order, nim_power, nim_product, nim_sqrt, nim_square,
    nim_trace, nim_winning_move, octal_grundy, octal_period, sign_expansion, simplest_between,
    subtraction_grundy, subtraction_period, thermograph, thermograph_of_number, wythoff_pair,
    wythoff_winning_move,
};

type Out = Result<Vec<String>, Error>;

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
        let pts: Vec<String> = w.iter().map(|p| format!("{}:{}", p[0], p[1])).collect();
        pts.join(",")
    };
    vec![
        t.mast().to_string(),
        t.temperature().to_string(),
        wall(t.left_wall()),
        wall(t.right_wall()),
    ]
}

fn call(function: &str, a: &[&str]) -> Option<Out> {
    let size = |i: usize| vec![0_u32; int::<usize>(a[i])];
    Some(match function {
        "nim_product" => Ok(one(nim_product(int(a[0]), int(a[1])))),
        "nim_square" => Ok(one(nim_square(int(a[0])))),
        "nim_power" => Ok(one(nim_power(int(a[0]), int(a[1])))),
        "nim_inverse" => nim_inverse(int(a[0])).map(one),
        "nim_sqrt" => Ok(one(nim_sqrt(int(a[0])))),
        "nim_trace" => Ok(one(nim_trace(int(a[0])))),
        "nim_order" => nim_order(int(a[0])).map(one),
        "nim_winning_move" => Ok(pair(nim_winning_move(&list::<u64>(a[0])))),
        "misere_nim_is_p_position" => {
            Ok(vec![boolean(misere_nim_is_p_position(&list::<u64>(a[0])))])
        }
        "moore_nim_is_p_position" => {
            moore_nim_is_p_position(&list::<u64>(a[0]), int(a[1])).map(|b| vec![boolean(b)])
        }
        "subtraction_grundy" => {
            let mut out = size(1);
            subtraction_grundy(&list::<u32>(a[0]), &mut out).map(|()| vec![show_list(&out)])
        }
        "subtraction_period" => {
            subtraction_period(&list::<u32>(a[0])).map(|(m, l)| vec![m.to_string(), l.to_string()])
        }
        "octal_grundy" => {
            let mut out = size(1);
            octal_grundy(a[0], &mut out).map(|()| vec![show_list(&out)])
        }
        "octal_period" => {
            let mut out = size(1);
            octal_period(a[0], &mut out).map(pair)
        }
        "birthday" => Ok(one(birthday(dyadic(a[0])))),
        "simplest_between" => simplest_between(opt_dyadic(a[0]), opt_dyadic(a[1])).map(one),
        "sign_expansion" => {
            let mut out = vec![0_i8; int::<usize>(a[1])];
            sign_expansion(dyadic(a[0]), &mut out).map(|n| {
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
            let (l, r) = canonical_options(dyadic(a[0]));
            Ok(vec![show_opt(l), show_opt(r)])
        }
        "blue_red_string_value" => blue_red_string_value(&colors(a[0])).map(one),
        "green_tree_value" => green_tree_value(&list::<u32>(a[0])).map(one),
        "wythoff_pair" => wythoff_pair(int(a[0])).map(|p| pair(Some(p))),
        "is_wythoff_p_position" => Ok(vec![boolean(is_wythoff_p_position(int(a[0]), int(a[1])))]),
        "wythoff_winning_move" => Ok(pair(wythoff_winning_move(int(a[0]), int(a[1])))),
        "thermograph_of_number" => thermograph_of_number(dyadic(a[0])).map(|t| thermo_fields(&t)),
        "thermograph" => build(&game(a[0])).map(|t| thermo_fields(&t)),
        _ => return None,
    })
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

fn main() -> ExitCode {
    let t = common::Table::read();
    let (cf, cc, ca) = (t.col("function"), t.col("case"), t.col("args"));
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    let mut bad = 0_usize;
    for r in &t.rows {
        let function = r[cf].as_str();
        let Some(got) = call(function, &common::fields(&r[ca])) else {
            eprintln!("unknown function {function}");
            bad += 1;
            continue;
        };
        let c = counts.entry(function.to_string()).or_default();
        c.rows += 1;
        let at = format!("{function} case={} args={}", r[cc], r[ca]);
        if r[ce] != "-" {
            c.error_rows += 1;
            if !error_ok(&r[ce], &got) {
                eprintln!("{at}: expected {}, got {got:?}", r[ce]);
                bad += 1;
            }
            continue;
        }
        let Ok(y) = got else {
            eprintln!("{at}: expected a value, got {got:?}");
            bad += 1;
            continue;
        };
        if y == common::fields(&r[co]) {
            c.o_rows += 1;
        } else {
            eprintln!("{at}: got {y:?}, oracle {}", r[co]);
            bad += 1;
        }
        if r[cx] != "-" {
            if y == common::fields(&r[cx]) {
                c.x_rows += 1;
            } else {
                eprintln!("{at}: got {y:?}, x {}", r[cx]);
                bad += 1;
            }
        }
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
    println!("{{\n  \"functions\": {{");
    println!("{}", body.join(",\n"));
    println!("  }},");
    println!("  \"function_count\": {},", counts.len());
    println!("  \"thermograph_max_points\": {MAX_POINTS}");
    println!("}}");
    if bad == 0 && counts.len() == 26 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
