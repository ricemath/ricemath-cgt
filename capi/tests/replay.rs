//! Replay the 25 scoped C functions and compare caller-owned results across threads.
#[cfg(test)]
mod tests {
    use core::{fmt::Debug, ptr::null_mut, str::FromStr};
    use ricemath_cgt::{
        Dyadic, Error, hackenbush::*, nim::*, nimfield::*, nimpos::*, octal::*, subtraction::*,
        surreal::*, thermograph::*, wythoff::*,
    };
    use ricemath_cgt_capi::*;
    use std::ffi::CString;

    #[rustfmt::skip]
    const FUNCTIONS: [(&str, usize, usize); 25] = [
        ("nim_product", 248, 0), ("nim_square", 49, 0),
        ("nim_power", 90, 0), ("nim_inverse", 49, 1),
        ("nim_sqrt", 54, 0), ("nim_trace", 54, 0),
        ("nim_order", 54, 1), ("wythoff_pair", 32, 3),
        ("is_wythoff_p_position", 206, 0), ("wythoff_winning_move", 206, 0),
        ("moore_nim_is_p_position", 134, 11), ("sign_expansion", 130, 65),
        ("simplest_between", 88, 5), ("from_sign_expansion", 72, 3),
        ("birthday", 68, 0), ("canonical_options", 68, 0),
        ("octal_grundy", 55, 6), ("blue_red_string_value", 45, 2),
        ("misere_nim_is_p_position", 41, 0), ("nim_winning_move", 41, 0),
        ("subtraction_grundy", 34, 5), ("green_tree_value", 33, 3),
        ("subtraction_period", 33, 5), ("octal_period", 31, 6),
        ("thermograph_of_number", 16, 0),
    ];

    fn int<T: FromStr>(s: &str) -> T
    where
        T::Err: Debug,
    {
        s.parse().unwrap()
    }
    fn list<T: FromStr>(s: &str) -> Vec<T>
    where
        T::Err: Debug,
    {
        if s == "empty" {
            vec![]
        } else {
            s.split(',').map(int).collect()
        }
    }
    fn bound(s: &str) -> Option<Dyadic> {
        (s != "none").then(|| int(s))
    }
    fn signs(s: &str) -> Vec<i8> {
        if s == "empty" {
            vec![]
        } else {
            s.chars()
                .map(|c| match c {
                    '+' => 1,
                    '-' => -1,
                    _ => 0,
                })
                .collect()
        }
    }
    fn colors(s: &str) -> Vec<bool> {
        if s == "empty" {
            vec![]
        } else {
            s.chars().map(|c| c == 'B').collect()
        }
    }
    trait Numbers {
        fn numbers(&self) -> Vec<i128>;
    }
    macro_rules! scalars { ($($t:ty),*) => { $(impl Numbers for $t {
        fn numbers(&self) -> Vec<i128> { vec![i128::try_from(*self).unwrap()] }
    })* }; }
    scalars!(u64, u32, usize, i32, i8, bool);
    impl<T: Numbers> Numbers for Vec<T> {
        fn numbers(&self) -> Vec<i128> {
            self.iter().flat_map(Numbers::numbers).collect()
        }
    }
    impl Numbers for Dyadic {
        fn numbers(&self) -> Vec<i128> {
            vec![i128::from(self.numerator()), i128::from(self.exponent())]
        }
    }
    impl Numbers for RmCgtDyadic {
        fn numbers(&self) -> Vec<i128> {
            vec![i128::from(self.num), i128::from(self.exp)]
        }
    }
    macro_rules! record { ($t:ty, $($field:ident),*) => { impl Numbers for $t {
        fn numbers(&self) -> Vec<i128> { [$(self.$field.numbers()),*].concat() }
    } }; }
    record!(RmCgtPair, found, a, b);
    record!(RmCgtNimMove, found, heap, size);
    record!(RmCgtPeriod, found, start, period);
    record!(RmCgtOptions, has_left, has_right, left, right);
    impl Numbers for RmCgtThermograph {
        fn numbers(&self) -> Vec<i128> {
            let mut n = [
                self.mast.numbers(),
                self.temperature.numbers(),
                self.left_len.numbers(),
                self.right_len.numbers(),
            ]
            .concat();
            for wall in [&self.left[..self.left_len], &self.right[..self.right_len]] {
                n.extend(wall.iter().flatten().flat_map(Numbers::numbers));
            }
            n
        }
    }
    fn optional<A: Numbers, B: Numbers>(p: Option<(A, B)>) -> Vec<i128> {
        p.map_or_else(
            || vec![0, 0, 0],
            |(a, b)| [vec![1], a.numbers(), b.numbers()].concat(),
        )
    }
    const D: RmCgtDyadic = RmCgtDyadic { num: 9, exp: 99 };
    #[rustfmt::skip]
    const PERIOD: RmCgtPeriod = RmCgtPeriod { found: -7, start: 13, period: 17 };
    #[rustfmt::skip]
    const ZERO: RmCgtErrorDetail = RmCgtErrorDetail {
        code: 0, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
    };
    fn output<T: Copy + PartialEq + Debug + Numbers>(
        marker: T,
        call: impl FnOnce(*mut T) -> i32,
    ) -> (i32, Vec<i128>) {
        let mut out = marker;
        let code = call(&raw mut out);
        if code != 0 {
            assert_eq!(out, marker, "output marker");
        }
        (code, out.numbers())
    }
    fn inputs(f: &str) -> &[&str] {
        match f {
            "nim_inverse" | "nim_order" => &["a"],
            "moore_nim_is_p_position" => &["heaps", "heaps_len", "k"],
            "subtraction_grundy" | "subtraction_period" => &["set"],
            "octal_grundy" | "octal_period" => &["code"],
            "green_tree_value" => &["parent"],
            "blue_red_string_value" => &["blue"],
            "simplest_between" => &["has_lo", "lo", "has_hi", "hi"],
            "sign_expansion" => &["x", "out"],
            "from_sign_expansion" => &["signs"],
            _ => &[],
        }
    }
    fn expected_code(error: &str) -> i32 {
        match error {
            "-" => 0,
            "NoValue" => 2,
            _ => {
                let name = error.strip_prefix("InvalidInput:").unwrap();
                let position = match name {
                    "a" | "set" | "code" | "parent" | "blue" | "signs" => 0,
                    "lo" | "out" => 1,
                    "k" => 2,
                    "hi" => 3,
                    _ => panic!("unknown error argument {name}"),
                };
                1 + 256 * (position + 1)
            }
        }
    }
    #[rustfmt::skip]
    fn core_scalar(f: &str, a: &[&str]) -> Result<Vec<i128>, Error> {
        Ok(match f {
            "nim_product" => nim_product(int(a[0]), int(a[1])).numbers(),
            "nim_square" => nim_square(int(a[0])).numbers(),
            "nim_power" => nim_power(int(a[0]), int(a[1])).numbers(),
            "nim_inverse" => nim_inverse(int(a[0]))?.numbers(),
            "nim_sqrt" => nim_sqrt(int(a[0])).numbers(),
            "nim_trace" => nim_trace(int(a[0])).numbers(),
            "nim_order" => nim_order(int(a[0]))?.numbers(),
            "wythoff_pair" => optional(Some(wythoff_pair(int(a[0]))?)),
            "is_wythoff_p_position" => is_wythoff_p_position(int(a[0]), int(a[1])).numbers(),
            "wythoff_winning_move" => optional(wythoff_winning_move(int(a[0]), int(a[1]))),
            "birthday" => birthday(int(a[0])).numbers(),
            "nim_winning_move" => optional(nim_winning_move(&list(a[0]))),
            "misere_nim_is_p_position" => misere_nim_is_p_position(&list(a[0])).numbers(),
            "moore_nim_is_p_position" => moore_nim_is_p_position(&list(a[0]), int(a[1]))?.numbers(),
            "blue_red_string_value" => blue_red_string_value(&colors(a[0]))?.numbers(),
            "green_tree_value" => green_tree_value(&list(a[0]))?.numbers(),
            _ => return core_games(f, a),
        })
    }
    #[rustfmt::skip]
    fn core_games(f: &str, a: &[&str]) -> Result<Vec<i128>, Error> {
        Ok(match f {
            "subtraction_grundy" | "octal_grundy" | "octal_period" => {
                let mut out = vec![42_u32; int(a[1])];
                let p = match f {
                    "subtraction_grundy" => { subtraction_grundy(&list(a[0]), &mut out)?; None }
                    "octal_grundy" => { octal_grundy(a[0], &mut out)?; None }
                    _ => octal_period(a[0], &mut out)?,
                };
                let mut n = out.numbers();
                if f == "octal_period" { n.extend(optional(p)); }
                n
            }
            "subtraction_period" => optional(Some(subtraction_period(&list(a[0]))?)),
            "simplest_between" => simplest_between(bound(a[0]), bound(a[1]))?.numbers(),
            "from_sign_expansion" => from_sign_expansion(&signs(a[0]))?.numbers(),
            "sign_expansion" => {
                let mut out = vec![42_i8; int(a[1])];
                let len = sign_expansion(int(a[0]), &mut out)?;
                [out.numbers(), len.numbers()].concat()
            }
            "canonical_options" => {
                let (l, r) = canonical_options(int(a[0]));
                [l.is_some().numbers(), r.is_some().numbers(), l.unwrap_or(Dyadic::ZERO).numbers(), r.unwrap_or(Dyadic::ZERO).numbers()].concat()
            }
            "thermograph_of_number" => {
                let t = thermograph_of_number(int(a[0]))?;
                let mut n = [t.mast().numbers(), t.temperature().numbers(), t.left_wall().len().numbers(), t.right_wall().len().numbers()].concat();
                n.extend([t.left_wall(), t.right_wall()].into_iter().flatten().flatten().flat_map(Numbers::numbers));
                n
            }
            _ => panic!("unknown core function {f}"),
        })
    }
    #[rustfmt::skip]
    fn c_scalar(f: &str, a: &[&str], d: *mut RmCgtErrorDetail) -> (i32, Vec<i128>) {
        let x = || dyadic_out(int(a[0]));
        match f {
            "nim_product" => output(42_u64, |o| rm_cgt_nim_product(int(a[0]), int(a[1]), o, d)),
            "nim_square" => output(42_u64, |o| rm_cgt_nim_square(int(a[0]), o, d)),
            "nim_power" => output(42_u64, |o| rm_cgt_nim_power(int(a[0]), int(a[1]), o, d)),
            "nim_inverse" => output(42_u64, |o| rm_cgt_nim_inverse(int(a[0]), o, d)),
            "nim_sqrt" => output(42_u64, |o| rm_cgt_nim_sqrt(int(a[0]), o, d)),
            "nim_trace" => output(42_u64, |o| rm_cgt_nim_trace(int(a[0]), o, d)),
            "nim_order" => output(42_u64, |o| rm_cgt_nim_order(int(a[0]), o, d)),
            "birthday" => { let x = x(); output(42_u64, |o| rm_cgt_birthday(&raw const x, o, d)) }
            "wythoff_pair" | "wythoff_winning_move" => output(RmCgtPair { found: -7, a: 13, b: 17 }, |o| {
                if f == "wythoff_pair" { rm_cgt_wythoff_pair(int(a[0]), o, d) }
                else { rm_cgt_wythoff_winning_move(int(a[0]), int(a[1]), o, d) }
            }),
            "is_wythoff_p_position" => output(-7, |o| rm_cgt_is_wythoff_p_position(int(a[0]), int(a[1]), o, d)),
            _ => c_positions(f, a, d),
        }
    }
    #[rustfmt::skip]
    fn c_positions(f: &str, a: &[&str], d: *mut RmCgtErrorDetail) -> (i32, Vec<i128>) {
        match f {
            "nim_winning_move" | "misere_nim_is_p_position" | "moore_nim_is_p_position" => {
                let h: Vec<u64> = list(a[0]);
                match f {
                    "nim_winning_move" => output(RmCgtNimMove { found: -7, heap: 13, size: 17 }, |o| rm_cgt_nim_winning_move(h.as_ptr(), h.len(), o, d)),
                    "misere_nim_is_p_position" => output(-7, |o| rm_cgt_misere_nim_is_p_position(h.as_ptr(), h.len(), o, d)),
                    _ => output(-7, |o| rm_cgt_moore_nim_is_p_position(h.as_ptr(), h.len(), int(a[1]), o, d)),
                }
            }
            "blue_red_string_value" => {
                let b: Vec<u8> = colors(a[0]).into_iter().map(u8::from).collect();
                output(D, |o| rm_cgt_blue_red_string_value(b.as_ptr(), b.len(), o, d))
            }
            "green_tree_value" => { let p: Vec<u32> = list(a[0]); output(42_u64, |o| rm_cgt_green_tree_value(p.as_ptr(), p.len(), o, d)) }
            "subtraction_period" => { let s: Vec<u32> = list(a[0]); output(PERIOD, |o| rm_cgt_subtraction_period(s.as_ptr(), s.len(), o, d)) }
            "subtraction_grundy" | "octal_grundy" | "octal_period" => c_arrays(f, a, d),
            _ => c_surreal(f, a, d),
        }
    }
    #[rustfmt::skip]
    fn c_arrays(f: &str, a: &[&str], d: *mut RmCgtErrorDetail) -> (i32, Vec<i128>) {
        let mut out = vec![42_u32; int(a[1])];
        let mut p = PERIOD;
        let s: Vec<u32> = if f == "subtraction_grundy" { list(a[0]) } else { vec![] };
        let text = CString::new(a[0]).unwrap();
        let code = match f {
            "subtraction_grundy" => rm_cgt_subtraction_grundy(s.as_ptr(), s.len(), out.as_mut_ptr(), out.len(), d),
            "octal_grundy" => rm_cgt_octal_grundy(text.as_ptr(), out.as_mut_ptr(), out.len(), d),
            _ => rm_cgt_octal_period(text.as_ptr(), out.as_mut_ptr(), out.len(), &raw mut p, d),
        };
        if code != 0 { assert_eq!(p, PERIOD); }
        let mut n = out.numbers();
        if f == "octal_period" { n.extend(p.numbers()); }
        (code, n)
    }
    #[rustfmt::skip]
    fn c_surreal(f: &str, a: &[&str], d: *mut RmCgtErrorDetail) -> (i32, Vec<i128>) {
        match f {
            "simplest_between" => {
                let (l, h) = (bound(a[0]), bound(a[1]));
                let (lo, hi) = (l.map_or(D, dyadic_out), h.map_or(D, dyadic_out));
                output(D, |o| rm_cgt_simplest_between(i32::from(l.is_some()), &raw const lo, i32::from(h.is_some()), &raw const hi, o, d))
            }
            "from_sign_expansion" => { let s = signs(a[0]); output(D, |o| rm_cgt_from_sign_expansion(s.as_ptr(), s.len(), o, d)) }
            _ => {
                let x = dyadic_out(int(a[0]));
                match f {
                    "canonical_options" => output(RmCgtOptions { has_left: -7, has_right: -7, left: D, right: D }, |o| rm_cgt_canonical_options(&raw const x, o, d)),
                    "thermograph_of_number" => output(RmCgtThermograph { mast: D, temperature: D, left_len: 13, right_len: 17, left: [[D;2];32], right: [[D;2];32] }, |o| rm_cgt_thermograph_of_number(&raw const x, o, d)),
                    "sign_expansion" => {
                        let mut out = vec![42_i8; int(a[1])];
                        let (code, len) = output(42_usize, |o| rm_cgt_sign_expansion(&raw const x, out.as_mut_ptr(), out.len(), o, d));
                        (code, [out.numbers(), len].concat())
                    }
                    _ => panic!("unknown C function {f}"),
                }
            }
        }
    }
    type Row = Vec<&'static str>;
    type ResultRow = (i32, Vec<i128>, RmCgtErrorDetail);
    fn rows() -> (Vec<Row>, usize) {
        let all: Vec<Row> = include_str!("../../tests/fixtures/exact.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').collect())
            .collect();
        let n = all.len();
        let selected: Vec<_> = all
            .into_iter()
            .filter(|r| FUNCTIONS.iter().any(|(f, _, _)| *f == r[0]))
            .collect();
        let dropped = n - selected.len();
        (selected, dropped)
    }
    fn c_call(row: &Row) -> ResultRow {
        let a: Vec<_> = row[2].split(';').collect();
        #[rustfmt::skip]
        let mut detail = RmCgtErrorDetail {
            code: -7, set: 31, expected: 13, found: 17, index: 19,
            expected_value: 23.0, found_value: 29.0, field: [7; 32], reason: [9; 128],
        };
        let (code, n) = c_scalar(row[0], &a, &raw mut detail);
        (code, n, detail)
    }
    fn verify(row: &Row) -> ResultRow {
        let a: Vec<_> = row[2].split(';').collect();
        let core = core_scalar(row[0], &a);
        let c = c_call(row);
        assert_eq!(c.0, expected_code(row[3]), "C code: {row:?}");
        match core {
            Ok(n) => {
                assert_eq!(c.0, 0);
                assert_eq!(c.1, n, "C versus core: {row:?}");
                assert_eq!(c.2, ZERO, "success detail: {row:?}");
            }
            Err(e) => {
                assert_ne!(c.0, 0, "core error: {row:?}");
                assert_eq!(
                    c.2,
                    fault_of(&e, inputs(row[0])).detail(),
                    "error detail: {row:?}"
                );
                assert_eq!(
                    c_scalar(row[0], &a, null_mut()).0,
                    c.0,
                    "null detail: {row:?}"
                );
            }
        }
        c
    }
    #[test]
    fn replay_all_scoped_functions() {
        let (rows, dropped) = rows();
        let mut counts = [(0, 0); 25];
        let mut codes = 0;
        for row in &rows {
            let i = FUNCTIONS.iter().position(|(f, _, _)| *f == row[0]).unwrap();
            counts[i].0 += 1;
            counts[i].1 += usize::from(row[3] != "-");
            codes += usize::from(verify(row).0 != 0);
        }
        for ((f, min, err), (n, e)) in FUNCTIONS.iter().zip(counts) {
            eprintln!("{f}: {n} rows, {e} error rows");
            assert!(n >= *min && e >= *err, "{f}: missing rows");
        }
        let errors: usize = counts.iter().map(|(_, e)| e).sum();
        eprintln!(
            "replay: {} rows, {errors} error rows, {codes} error codes, {dropped} dropped rows",
            rows.len()
        );
        assert!(rows.len() >= 1931 && errors >= 116);
        assert_eq!(codes, errors);
        assert_eq!(counts.iter().filter(|(n, _)| *n > 0).count(), 25);
    }
    #[test]
    fn replay_four_threads_three_rounds() {
        let (rows, _) = rows();
        let single: Vec<_> = rows.iter().map(c_call).collect();
        std::thread::scope(|scope| {
            for start in 0..4 {
                let (rows, single) = (&rows, &single);
                scope.spawn(move || {
                    for j in 0..rows.len() * 3 {
                        let i = (j + start * rows.len() / 4) % rows.len();
                        assert_eq!(c_call(&rows[i]), single[i], "thread {start}: {:?}", rows[i]);
                    }
                });
            }
        });
    }

    /// Run the oracle rows of the three arithmetic exports; `corrupt` may change an expected text
    /// (in memory only). Returns the number of rows checked, or the first mismatch.
    fn oracle_rows(corrupt: impl Fn(&str) -> String) -> Result<usize, String> {
        let log = include_str!("../../tests/data/nim_log.tsv");
        let wide = include_str!("../../tests/data/nim128.tsv");
        let mut checked = 0;
        let mut seen = [0_usize; 3];
        for line in log
            .lines()
            .chain(wide.lines())
            .filter(|l| !l.starts_with('#'))
        {
            let c: Vec<&str> = line.split('\t').collect();
            let which = match c[0] {
                "nim_discrete_log" => 0,
                "nim_is_primitive" => 1,
                "nim_inverse_128" => 2,
                _ => continue,
            };
            let a: Vec<&str> = c[2].split(';').collect();
            let expected = if c[3] == "-" {
                corrupt(c[4])
            } else {
                c[4].to_string()
            };
            let code;
            let got = match which {
                0 => {
                    let (r, o) = output(42_u64, |o| {
                        rm_cgt_nim_discrete_log(int(a[0]), int(a[1]), o, null_mut())
                    });
                    code = r;
                    o.first().map(ToString::to_string)
                }
                1 => {
                    let (r, o) = output(-7_i32, |o| {
                        rm_cgt_nim_is_primitive(int(a[0]), o, null_mut())
                    });
                    code = r;
                    o.first().map(|v| (*v == 1).to_string())
                }
                _ => {
                    let x: u128 = int(a[0]);
                    let mut out = RmCgtU128 { lo: 11, hi: 13 };
                    code = rm_cgt_nim_inverse_128(
                        u64::try_from(x & u128::from(u64::MAX)).unwrap(),
                        u64::try_from(x >> 64).unwrap(),
                        &raw mut out,
                        null_mut(),
                    );
                    Some((u128::from(out.hi) << 64 | u128::from(out.lo)).to_string())
                }
            };
            seen[which] += 1;
            checked += 1;
            if c[3] == "-" {
                if code != 0 || got.as_deref() != Some(expected.as_str()) {
                    return Err(format!(
                        "mismatch {line}: code {code} got {got:?} want {expected}"
                    ));
                }
            } else if code != oracle_error_code(which, c[3]) {
                return Err(format!("error code {code} for {line}"));
            }
        }
        if seen.iter().any(|n| *n < 10) {
            return Err(format!("too few rows {seen:?}"));
        }
        Ok(checked)
    }
    /// Status code of an error text for the three exports (position of the named C argument).
    fn oracle_error_code(which: usize, error: &str) -> i32 {
        match (which, error) {
            (_, "NoValue") => 2,
            (0, "InvalidInput:a") => 1 + 512,
            (0, "InvalidInput:base") | (_, "InvalidInput:a") => 1 + 256,
            _ => panic!("unknown error {error}"),
        }
    }
    #[test]
    fn oracle_three_arithmetic_exports() {
        let n = oracle_rows(str::to_string).unwrap();
        eprintln!("oracle rows for discrete_log, is_primitive, inverse_128: {n}");
    }
    #[test]
    fn oracle_replay_rejects_a_corrupted_stream() {
        // The temporary wrong expected value exists only in memory; fixture files are never changed.
        let wrong = |s: &str| match s.parse::<u128>() {
            Ok(v) => (v ^ 1).to_string(),
            Err(_) => (s != "true").to_string(),
        };
        assert!(oracle_rows(str::to_string).is_ok());
        assert!(oracle_rows(wrong).is_err());
    }
    /// The 39 exports of the header, each with the executed test that covers it.
    #[rustfmt::skip]
    const AUDIT: [(&str, &str); 39] = [
        ("nim_product", "replay_all_scoped_functions"), ("nim_square", "replay_all_scoped_functions"),
        ("nim_power", "replay_all_scoped_functions"), ("nim_inverse", "replay_all_scoped_functions"),
        ("nim_sqrt", "replay_all_scoped_functions"), ("nim_trace", "replay_all_scoped_functions"),
        ("nim_order", "replay_all_scoped_functions"), ("wythoff_pair", "replay_all_scoped_functions"),
        ("is_wythoff_p_position", "replay_all_scoped_functions"), ("wythoff_winning_move", "replay_all_scoped_functions"),
        ("birthday", "replay_all_scoped_functions"), ("nim_winning_move", "replay_all_scoped_functions"),
        ("misere_nim_is_p_position", "replay_all_scoped_functions"), ("moore_nim_is_p_position", "replay_all_scoped_functions"),
        ("subtraction_grundy", "replay_all_scoped_functions"), ("subtraction_period", "replay_all_scoped_functions"),
        ("octal_grundy", "replay_all_scoped_functions"), ("octal_period", "replay_all_scoped_functions"),
        ("blue_red_string_value", "replay_all_scoped_functions"), ("green_tree_value", "replay_all_scoped_functions"),
        ("simplest_between", "replay_all_scoped_functions"), ("sign_expansion", "replay_all_scoped_functions"),
        ("from_sign_expansion", "replay_all_scoped_functions"), ("canonical_options", "replay_all_scoped_functions"),
        ("thermograph_of_number", "replay_all_scoped_functions"),
        ("green_graph_value", "mutants_1_green_graph.rs and smoke.c"),
        ("nim_discrete_log", "oracle_three_arithmetic_exports"), ("nim_is_primitive", "oracle_three_arithmetic_exports"),
        ("nim_inverse_128", "oracle_three_arithmetic_exports"),
        ("nim_product_128", "mutants_1x_u128_of.rs"), ("nim_square_128", "mutants_1x_u128_of.rs"),
        ("nim_power_128", "mutants_1x_u128_of.rs"),
        ("staircase_nim_winning_move", "smoke.c valid_calls"), ("lasker_nim_grundy", "smoke.c valid_calls"),
        ("lasker_nim_is_p_position", "smoke.c valid_calls"), ("hex_grundy", "smoke.c valid_calls"),
        ("error_kind", "smoke.c main"), ("error_kind_name", "smoke.c main"), ("version", "smoke.c main"),
    ];
    #[test]
    fn every_header_export_has_an_executed_test() {
        let header = include_str!("../include/ricemath_cgt.h");
        let mut names: Vec<&str> = header
            .lines()
            .filter(|l| l.starts_with("int32_t rm_cgt_") || l.starts_with("const char * rm_cgt_"))
            .filter_map(|l| {
                l.split('(')
                    .next()?
                    .rsplit(' ')
                    .next()?
                    .strip_prefix("rm_cgt_")
            })
            .collect();
        names.sort_unstable();
        let mut audited: Vec<&str> = AUDIT.iter().map(|(n, _)| *n).collect();
        audited.sort_unstable();
        assert_eq!(names.len(), 39);
        assert_eq!(names, audited);
        let sources = [
            include_str!("replay.rs"),
            include_str!("smoke.c"),
            include_str!("mutants_1_green_graph.rs"),
            include_str!("mutants_10_u128_of.rs"),
            include_str!("mutants_11_u128_of.rs"),
            include_str!("mutants_13_u128_of.rs"),
        ];
        for (name, _) in AUDIT {
            let call = format!("rm_cgt_{name}(");
            assert!(
                sources.iter().any(|s| s.contains(&call)),
                "{name}: no call in a test"
            );
        }
    }
}
