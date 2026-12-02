//! Replay the original nimber and Wythoff fixtures through the core and C boundary.
#[cfg(test)]
mod tests {
    use core::ptr::null_mut;
    use ricemath_cgt::{Error, nim, nimfield, wythoff};
    use ricemath_cgt_capi::{
        RmCgtPair, rm_cgt_is_wythoff_p_position, rm_cgt_nim_inverse, rm_cgt_nim_order,
        rm_cgt_nim_power, rm_cgt_nim_product, rm_cgt_nim_sqrt, rm_cgt_nim_square, rm_cgt_nim_trace,
        rm_cgt_wythoff_pair, rm_cgt_wythoff_winning_move,
    };

    const FUNCTIONS: [(&str, usize, usize); 10] = [
        ("nim_product", 248, 0),
        ("nim_square", 49, 0),
        ("nim_power", 90, 0),
        ("nim_inverse", 49, 1),
        ("nim_sqrt", 54, 0),
        ("nim_trace", 54, 0),
        ("nim_order", 54, 1),
        ("wythoff_pair", 32, 3),
        ("is_wythoff_p_position", 206, 0),
        ("wythoff_winning_move", 206, 0),
    ];

    fn expected_code(function: &str, error: &str) -> i32 {
        match error {
            "-" => 0,
            "NoValue" => 2,
            _ => {
                let name = error.strip_prefix("InvalidInput:").unwrap();
                let positions = [("nim_inverse", "a", 0), ("nim_order", "a", 0)];
                let position = positions
                    .iter()
                    .find(|(f, n, _)| *f == function && *n == name)
                    .unwrap_or_else(|| panic!("unknown error argument {function}: {name}"))
                    .2;
                1 + 256 * (position + 1)
            }
        }
    }

    fn core_nim(function: &str, a: &[u64]) -> Result<Vec<i128>, Error> {
        let value = match function {
            "nim_product" => nim::nim_product(a[0], a[1]),
            "nim_square" => nim::nim_square(a[0]),
            "nim_power" => nim::nim_power(a[0], a[1]),
            "nim_inverse" => nim::nim_inverse(a[0])?,
            _ => panic!("unknown nim function {function}"),
        };
        Ok(vec![i128::from(value)])
    }

    fn core_nimfield(function: &str, a: &[u64]) -> Result<Vec<i128>, Error> {
        let value = match function {
            "nim_sqrt" => nimfield::nim_sqrt(a[0]),
            "nim_trace" => nimfield::nim_trace(a[0]),
            "nim_order" => nimfield::nim_order(a[0])?,
            _ => panic!("unknown nimfield function {function}"),
        };
        Ok(vec![i128::from(value)])
    }

    fn pair_numbers(pair: Option<(u64, u64)>) -> Vec<i128> {
        pair.map_or_else(
            || vec![0, 0, 0],
            |(a, b)| vec![1, i128::from(a), i128::from(b)],
        )
    }

    fn core_wythoff(function: &str, a: &[u64]) -> Result<Vec<i128>, Error> {
        Ok(match function {
            "wythoff_pair" => pair_numbers(Some(wythoff::wythoff_pair(a[0])?)),
            "is_wythoff_p_position" => vec![i128::from(wythoff::is_wythoff_p_position(a[0], a[1]))],
            "wythoff_winning_move" => pair_numbers(wythoff::wythoff_winning_move(a[0], a[1])),
            _ => panic!("unknown Wythoff function {function}"),
        })
    }

    fn core_call(function: &str, args: &[u64]) -> (i32, Vec<i128>) {
        let result = match function {
            "nim_product" | "nim_square" | "nim_power" | "nim_inverse" => core_nim(function, args),
            "nim_sqrt" | "nim_trace" | "nim_order" => core_nimfield(function, args),
            _ => core_wythoff(function, args),
        };
        match result {
            Ok(numbers) => (0, numbers),
            Err(Error::InvalidInput { name, .. }) => (
                expected_code(function, &format!("InvalidInput:{name}")),
                vec![],
            ),
            Err(Error::NoValue { .. }) => (2, vec![]),
            Err(error) => panic!("unexpected core error: {error}"),
        }
    }

    fn c_nim(function: &str, a: &[u64], out: *mut u64) -> i32 {
        match function {
            "nim_product" => rm_cgt_nim_product(a[0], a[1], out, null_mut()),
            "nim_square" => rm_cgt_nim_square(a[0], out, null_mut()),
            "nim_power" => rm_cgt_nim_power(a[0], a[1], out, null_mut()),
            "nim_inverse" => rm_cgt_nim_inverse(a[0], out, null_mut()),
            _ => panic!("unknown nim function {function}"),
        }
    }

    fn c_nimfield(function: &str, a: &[u64], out: *mut u64) -> i32 {
        match function {
            "nim_sqrt" => rm_cgt_nim_sqrt(a[0], out, null_mut()),
            "nim_trace" => rm_cgt_nim_trace(a[0], out, null_mut()),
            "nim_order" => rm_cgt_nim_order(a[0], out, null_mut()),
            _ => panic!("unknown nimfield function {function}"),
        }
    }

    fn c_wythoff(function: &str, a: &[u64]) -> (i32, Vec<i128>) {
        let marker = RmCgtPair {
            found: -7,
            a: 13,
            b: 17,
        };
        let mut pair = marker;
        let code = match function {
            "wythoff_pair" => rm_cgt_wythoff_pair(a[0], &raw mut pair, null_mut()),
            "wythoff_winning_move" => {
                rm_cgt_wythoff_winning_move(a[0], a[1], &raw mut pair, null_mut())
            }
            "is_wythoff_p_position" => {
                let mut out = -7;
                let code = rm_cgt_is_wythoff_p_position(a[0], a[1], &raw mut out, null_mut());
                if code != 0 {
                    assert_eq!(out, -7, "{function}: output marker");
                    return (code, vec![]);
                }
                return (code, vec![i128::from(out)]);
            }
            _ => panic!("unknown Wythoff function {function}"),
        };
        if code != 0 {
            assert_eq!(pair, marker, "{function}: output marker");
            return (code, vec![]);
        }
        (
            code,
            vec![
                i128::from(pair.found),
                i128::from(pair.a),
                i128::from(pair.b),
            ],
        )
    }

    fn c_call(function: &str, a: &[u64]) -> (i32, Vec<i128>) {
        let mut out = 42;
        let code = match function {
            "nim_product" | "nim_square" | "nim_power" | "nim_inverse" => {
                c_nim(function, a, &raw mut out)
            }
            "nim_sqrt" | "nim_trace" | "nim_order" => c_nimfield(function, a, &raw mut out),
            _ => return c_wythoff(function, a),
        };
        if code != 0 {
            assert_eq!(out, 42, "{function}: output marker");
            return (code, vec![]);
        }
        (code, vec![i128::from(out)])
    }

    fn oracle_numbers(function: &str, text: &str) -> Vec<i128> {
        match function {
            "wythoff_pair" | "wythoff_winning_move" => {
                if text == "none" {
                    return vec![0, 0, 0];
                }
                let mut numbers = vec![1];
                numbers.extend(text.split(';').map(|s| s.parse::<i128>().unwrap()));
                numbers
            }
            "is_wythoff_p_position" => vec![i128::from(text.parse::<bool>().unwrap())],
            _ => vec![text.parse().unwrap()],
        }
    }

    #[test]
    fn replay_nimbers_and_wythoff() {
        let mut lines = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name| columns.iter().position(|c| *c == name).unwrap();
        let (cf, ca, ce, co, cx) = (
            col("function"),
            col("args"),
            col("error"),
            col("o"),
            col("x"),
        );
        let mut counts = [(0, 0); 10];
        let (mut total, mut errors, mut error_codes) = (0, 0, 0);
        for line in lines {
            let row: Vec<_> = line.split('\t').collect();
            let function = row[cf];
            let Some(index) = FUNCTIONS.iter().position(|(name, _, _)| *name == function) else {
                continue;
            };
            let args: Vec<u64> = row[ca].split(';').map(|s| s.parse().unwrap()).collect();
            let want = expected_code(function, row[ce]);
            let core = core_call(function, &args);
            let c = c_call(function, &args);
            assert_eq!(core.0, want, "core: {line}");
            assert_eq!(c.0, want, "C: {line}");
            assert_eq!(c, core, "C versus core: {line}");
            if want == 0 {
                assert_eq!(c.1, oracle_numbers(function, row[co]), "oracle: {line}");
                if row[cx] != "-" {
                    assert_eq!(c.1, oracle_numbers(function, row[cx]), "route X: {line}");
                }
            }
            counts[index].0 += 1;
            counts[index].1 += usize::from(row[ce] != "-");
            total += 1;
            errors += usize::from(row[ce] != "-");
            error_codes += usize::from(c.0 != 0);
        }
        for ((name, minimum, minimum_errors), (rows, found_errors)) in FUNCTIONS.iter().zip(counts)
        {
            eprintln!("{name}: {rows} rows, {found_errors} error rows");
            assert!(rows >= *minimum, "{name}: {rows} < {minimum}");
            assert!(
                found_errors >= *minimum_errors,
                "{name}: missing error rows"
            );
        }
        eprintln!("replay: {total} rows, {errors} error rows, {error_codes} error codes");
        assert!(total >= 1931 && errors >= 116);
        assert_eq!(error_codes, errors);
    }
}
