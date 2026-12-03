//! Emits native ABI results for all six fixture tables, checking each row's error column.
use core::fmt::Write as _;
use ricemath_cgt::Dyadic;
use ricemath_cgt_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write as _};

type R<T> = Result<T, Box<dyn core::error::Error>>;

fn at<'a>(fields: &[&'a str], i: usize) -> R<&'a str> {
    fields.get(i).copied().ok_or_else(|| "missing field".into())
}
fn integer(s: &str) -> R<f64> {
    Ok(f64::from_bits(s.parse()?))
}
fn number(s: &str) -> R<f64> {
    Ok(f64::from(s.parse::<u32>()?))
}
fn dyadic(s: &str) -> R<Vec<f64>> {
    let d: Dyadic = s.parse()?;
    Ok(vec![
        f64::from_bits(u64::from_ne_bytes(d.numerator().to_ne_bytes())),
        f64::from(d.exponent()),
    ])
}
fn list(s: &str, parse: fn(&str) -> R<f64>) -> R<Vec<f64>> {
    if s == "empty" {
        return Ok(Vec::new());
    }
    s.split(',').map(parse).collect()
}
// Split only at the current game-tree level.
fn parts(s: &str, separator: char) -> Vec<&str> {
    let mut depth = 0;
    s.split(|c| {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        c == separator && depth == 0
    })
    .collect()
}
fn game(s: &str) -> R<Vec<f64>> {
    let Some(inner) = s.strip_prefix('{').and_then(|x| x.strip_suffix('}')) else {
        let mut out = vec![0.0];
        out.extend(dyadic(s)?);
        return Ok(out);
    };
    let sides = parts(inner, '|');
    let left = parts(at(&sides, 0)?, ',');
    let right = parts(at(&sides, 1)?, ',');
    let count = |side: &[&str]| -> R<f64> {
        Ok(f64::from(u32::try_from(
            side.iter().filter(|s| !s.is_empty()).count(),
        )?))
    };
    let mut out = vec![1.0, count(&left)?, count(&right)?];
    for child in left.iter().chain(&right).filter(|s| !s.is_empty()) {
        out.extend(game(child)?);
    }
    Ok(out)
}
fn arguments(function: u32, text: &str) -> R<Vec<f64>> {
    let a: Vec<_> = text.split(';').collect();
    let first = at(&a, 0)?;
    match function {
        0 | 30 => Ok(if first == "empty" {
            Vec::new()
        } else {
            first
                .chars()
                .map(|c| {
                    if function == 0 {
                        f64::from(u8::from(c == 'B'))
                    } else {
                        match c {
                            '+' => 1.0,
                            '-' => -1.0,
                            _ => 0.0,
                        }
                    }
                })
                .collect()
        }),
        1 | 26 => list(first, number),
        2 => {
            if first == "empty" {
                return Ok(Vec::new());
            }
            first
                .split(',')
                .flat_map(|edge| edge.split('-'))
                .map(number)
                .collect()
        }
        3..=11 | 20 | 34..=36 => a.iter().map(|s| integer(s)).collect(),
        12..=15 => {
            let mut out = Vec::new();
            for s in a {
                let n: u128 = s.parse()?;
                out.extend([
                    f64::from_bits(u64::try_from(n & u128::from(u64::MAX))?),
                    f64::from_bits(u64::try_from(n >> 64)?),
                ]);
            }
            Ok(out)
        }
        16 | 17 | 19 | 21 => list(first, integer),
        18 => {
            let mut out = vec![number(at(&a, 1)?)?];
            out.extend(list(first, integer)?);
            Ok(out)
        }
        22..=25 => {
            let mut out = vec![number(at(&a, 1)?)?];
            if function == 25 {
                out.extend(list(first, number)?);
            } else {
                out.extend(first.chars().map(|c| f64::from(u32::from(c))));
            }
            Ok(out)
        }
        27 | 31 | 32 => dyadic(first),
        28 => {
            let mut out = Vec::new();
            for bound in a {
                out.push(f64::from(u8::from(bound != "none")));
                out.extend(dyadic(if bound == "none" { "0" } else { bound })?);
            }
            Ok(out)
        }
        29 => {
            let mut out = dyadic(first)?;
            out.push(number(at(&a, 1)?)?);
            Ok(out)
        }
        33 => game(first),
        _ => Err("unknown function".into()),
    }
}
fn bits(values: &[f64]) -> R<String> {
    if values.is_empty() {
        return Ok("-".into());
    }
    let mut out = String::new();
    for (i, value) in values.iter().enumerate() {
        if i != 0 {
            out.push(',');
        }
        write!(out, "{:016x}", value.to_bits())?;
    }
    Ok(out)
}
fn row(fields: &[&str], stdout: &mut impl io::Write) -> R<()> {
    let (name, case, text, error) = (
        at(fields, 0)?,
        at(fields, 1)?,
        at(fields, 2)?,
        at(fields, 3)?,
    );
    let function = u32::try_from(
        FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
            .ok_or("unknown fixture function")?,
    )?;
    let args = arguments(function, text)?;
    let mut out = Vec::new();
    let (status, field) = match call(function, &args, &mut out) {
        Ok(()) if error == "-" => (0, String::from("-")),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let field: String = detail
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| u8::try_from(*c).map(char::from))
                .collect::<Result<_, _>>()?;
            let valid = (error == "NoValue" && detail.code % 256 == 2)
                || (error.strip_prefix("InvalidInput:") == Some(field.as_str())
                    && detail.code % 256 == 1);
            if !valid {
                return Err(format!("{name} {case}: expected {error}, got {detail:?}").into());
            }
            (
                detail.code,
                if field.is_empty() {
                    String::from("-")
                } else {
                    field
                },
            )
        }
        other => return Err(format!("{name} {case}: expected {error}, got {other:?}").into()),
    };
    writeln!(
        stdout,
        "R\t{function}\t{name}\t{case}\t{}\t{}\t{status}\t{field}",
        bits(&args)?,
        bits(&out)?
    )?;
    Ok(())
}
fn run() -> R<()> {
    let tables = [
        include_str!("../../tests/fixtures/exact.tsv"),
        include_str!("../../tests/data/green_graph.tsv"),
        include_str!("../../tests/data/hex_games.tsv"),
        include_str!("../../tests/data/nim128.tsv"),
        include_str!("../../tests/data/nim_log.tsv"),
        include_str!("../../tests/data/nim_variants.tsv"),
    ];
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    let mut failures = Vec::new();
    for table in tables {
        for line in table
            .lines()
            .filter(|s| !s.starts_with('#') && !s.starts_with("function\t") && !s.is_empty())
        {
            let fields: Vec<_> = line.split('\t').collect();
            if let Err(error) = row(&fields, &mut stdout) {
                failures.push(error.to_string());
            }
            count += 1;
        }
    }
    if !failures.is_empty() {
        return Err(failures.join("\n").into());
    }
    writeln!(stdout, "END {count}")?;
    stdout.flush()?;
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "fixture_results: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
