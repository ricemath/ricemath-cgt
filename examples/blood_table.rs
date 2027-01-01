//! Prints the comparison table of the Blood port: one line for each case with the function name,
//! the inputs, and the result computed by this library. It reads no file and holds no result.
//!
//! Line: `NAME<TAB>INPUTS<TAB>RESULT`. Integers are decimal, a list uses `,` (`-` for an empty list),
//! the arguments are joined with `;`. A result is the value, `none`, `true` or `false`, or
//! `error:` and the text of the error. The last lines give one row for each kind of error.

use ricemath_cgt::{
    Error, is_wythoff_p_position, nim_inverse, nim_power, nim_product, nim_square,
    subtraction_grundy, subtraction_period, wythoff_pair, wythoff_winning_move,
};

fn list(values: &[u32]) -> String {
    if values.is_empty() {
        return String::from("-");
    }
    let parts: Vec<String> = values.iter().map(u32::to_string).collect();
    parts.join(",")
}

fn text<T: ToString>(r: Result<T, Error>) -> String {
    match r {
        Ok(v) => v.to_string(),
        Err(e) => format!("error:{e}"),
    }
}

fn pair(a: u64, b: u64) -> String {
    format!("{a},{b}")
}

fn row(name: &str, inputs: &str, result: &str, kinds: &mut Vec<String>) {
    if result.starts_with("error:") && !kinds.iter().any(|k| k.as_str() == result) {
        kinds.push(result.to_string());
    }
    println!("{name}\t{inputs}\t{result}");
}

fn main() {
    let mut kinds: Vec<String> = Vec::new();
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (2, 255),
        (16, 256),
        (4294967296, 18446744073709551614),
        (6, 25),
        (21, 5),
        (65536, 65536),
        (17642477894196170002, 17974134908476648745),
        (18446744073709551615, 18446744073709551615),
    ];
    for &(a, b) in cases {
        let result = nim_product(a, b).to_string();
        row("nim_product", &format!("{a};{b}"), &result, &mut kinds);
    }
    let cases: &[u64] = &[
        s0,
        s1,
        18446744073709551615,
    ];
    for &a in cases {
        let result = nim_square(a).to_string();
        row("nim_square", &a.to_string(), &result, &mut kinds);
    }
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (9223372036854775808, 255),
        (18446744073709551615, 65535),
        (9788888233714022127, 18446744073709551614),
        (15432736758895198318, 2),
        (6257623283608349802, 2),
        (0, 1),
        (18446744073709551615, 18446744073709551615),
    ];
    for &(a, b) in cases {
        let result = nim_power(a, b).to_string();
        row("nim_power", &format!("{a};{b}"), &result, &mut kinds);
    }
    let cases: &[u64] = &[
        i0,
        i1,
        0,
        18446744073709551615,
    ];
    for &a in cases {
        let result = text(nim_inverse(a));
        row("nim_inverse", &a.to_string(), &result, &mut kinds);
    }
    let cases: &[(&[u32], usize)] = &[
        (&[], 10),
        (&[0, 2], 10),
        (&[1], 60),
        (&[1, 2, 3], 60),
        (&[3, 5, 8], 60),
        (&[5, 6, 9, 13], 60),
        (&[3, 17, 40, 63], 160),
        (&[7, 11, 29, 30, 41], 160),
        (&[2, 9, 11, 24, 26], 160),
        (&[1, 7, 19, 26, 31], 160),
        (&[7, 17, 30, 31], 160),
        (&[], 5),
        (&[2, 1], 5),
        (&[1, 1], 5),
        (&[0], 5),
        (&[65], 5),
        (&[1, 2], 0),
    ];
    for &(set, n) in cases {
        let result = {
        let mut out = vec![0u32; n];
        text(subtraction_grundy(set, &mut out).map(|()| list(&out)))
    };
        row("subtraction_grundy", &format!("{};{n}", list(set)), &result, &mut kinds);
    }
    let cases: &[&[u32]] = &[
        &[],
        &[0, 2],
        &[1],
        &[1, 2, 3],
        &[3, 5, 8],
        &[5, 6, 9, 13],
        &[3, 17, 40, 63],
        &[7, 11, 29, 30, 41],
        &[2, 9, 11, 24, 26],
        &[1, 7, 19, 26, 31],
        &[7, 17, 30, 31],
        &[2, 1],
        &[1, 1],
        &[0],
        &[65],
    ];
    for &set in cases {
        let result = text(subtraction_period(set).map(|(m, l)| pair(m as u64, l as u64)));
        row("subtraction_period", &list(set), &result, &mut kinds);
    }
    let cases: &[u64] = &[
        k0,
        k1,
        0,
        1,
        18446744073709551615,
        7049000000000000000,
    ];
    for &a in cases {
        let result = text(wythoff_pair(a).map(|(x, y)| pair(x, y)));
        row("wythoff_pair", &a.to_string(), &result, &mut kinds);
    }
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (6, 4),
        (12, 8),
        (18, 12),
        (24, 16),
        (30, 20),
        (36, 24),
        (42, 28),
        (3730932361629093762, 6036775370842787714),
        (5, 3),
        (3, 5),
        (18446744073709551615, 0),
        (0, 18446744073709551615),
        (18446744073709551615, 18446744073709551615),
    ];
    for &(a, b) in cases {
        let result = is_wythoff_p_position(a, b).to_string();
        row("is_wythoff_p_position", &format!("{a};{b}"), &result, &mut kinds);
    }
    let cases: &[(u64, u64)] = &[
        (0, 0),
        (6, 4),
        (12, 8),
        (18, 12),
        (24, 16),
        (30, 20),
        (36, 24),
        (42, 28),
        (3730932361629093762, 6036775370842787714),
        (2, 2),
        (18446744073709551615, 0),
        (0, 18446744073709551615),
        (18446744073709551615, 18446744073709551615),
        (1, 0),
    ];
    for &(a, b) in cases {
        let result = wythoff_winning_move(a, b).map_or_else(|| String::from("none"), |(x, y)| pair(x, y));
        row("wythoff_winning_move", &format!("{a};{b}"), &result, &mut kinds);
    }
    for kind in kinds {
        println!("error\t{}\t{kind}", if kind.starts_with("error:invalid") { "InvalidInput" } else { "NoValue" });
    }
}
