SVERIF definitions of done, written from the inputs only, 2026-12-06, base 4a2d0f2f

## Input limits

Read: PLAN.md (scope, design points, later list), all 14 spec/ files (names, module, status, functions only; the formula, range_note and validation fields are used through the check column), PROVENANCE.md, `pub use` lines of src/lib.rs, `capi/include/ricemath_cgt.h` names, Go `^func [A-Z]` lines, Python `.pyi` signatures, wasm names. Not read: function bodies, tests/, tools/oracle/, binding tests. No upstream source copy is on the machine: the books and papers of PROVENANCE.md are cited `read: none`, CGSuite is GPL and not read. SKIPPED: upstream public-function lists (no network try; PROVENANCE says nothing was downloaded), so "upstream module" is taken as the scope list of PLAN.md plus the spec `functions` fields. mpmath 1.3.0 is the only route X source (Wythoff pairs). The crate has no floating point (PLAN C1), so the f32/f64 and subnormal/NaN/infinity classes do not apply to Rust; they apply only to the wasm and Python float transport (D3.9). PLAN.md says the C library, Python and wasm are "later" in one sentence and "done" in its rows table: doc finding only (owner decisions 13 and 41).

Checks: "gate" = `bash tools/gate.sh` last line GATE GREEN. "O" = fresh point from the crate oracle (tools/oracle/formulas.py) not in tests/fixtures/. "X" = mpmath route.

| Id | Statement | Input | Check by SVERIF-2 |
|---|---|---|---|
| D1.1 | `nim_product`, `nim_square`, `nim_power`, `nim_inverse` exist for `u64` and are re-exported at the crate root | PLAN scope bullet 1; spec/nim.yaml functions; src/lib.rs:57 | `grep -n 'pub use nim::' src/lib.rs`; signatures equal spec `signatures` |
| D1.2 | `nim_sqrt`, `nim_trace`, `nim_order` exist and are re-exported | PLAN scope bullet 1 (nimfield); src/lib.rs:58 | grep as D1.1 |
| D1.3 | `nim_winning_move`, `misere_nim_is_p_position`, `moore_nim_is_p_position` exist and are re-exported | PLAN scope bullet 2; src/lib.rs:59 | grep as D1.1 |
| D1.4 | `subtraction_grundy`, `subtraction_period` exist and are re-exported | PLAN scope bullet 3; src/lib.rs:61 | grep as D1.1 |
| D1.5 | `octal_grundy`, `octal_period` exist and are re-exported | PLAN scope bullet 4; src/lib.rs:60 | grep as D1.1 |
| D1.6 | `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`, `canonical_options` exist and are re-exported | PLAN scope bullet 5; src/lib.rs:62-64 | grep as D1.1 |
| D1.7 | `blue_red_string_value`, `green_tree_value` exist and are re-exported | PLAN scope bullet 6; src/lib.rs:56 | grep as D1.1 |
| D1.8 | `wythoff_pair`, `is_wythoff_p_position`, `wythoff_winning_move` exist and are re-exported | PLAN scope bullet 7; src/lib.rs:66 | grep as D1.1 |
| D1.9 | `Thermograph`, `MAX_POINTS` (= 32), `thermograph_of_number`, `thermograph` exist and are re-exported | PLAN scope bullet 8, C6; src/lib.rs:65 | grep; `MAX_POINTS == 32` |
| D1.10 | `Dyadic` has `new, from_int, numerator, exponent, is_integer, floor, checked_add/sub/neg/half, try_add/sub/neg/half`, `Display`, `FromStr`, `Copy`, `Ord`, `Hash` | PLAN C3 | `cargo doc` item list; a compile probe using each trait |
| D1.11 | `Error` is `#[non_exhaustive]` with exactly `InvalidInput{name,reason}` and `NoValue{reason}`, has `Display` and `core::error::Error` | PLAN C2; src/error.rs | read the enum; compile probe |
| D1.12 | Functions of the 5 extra specs (nim128: 4, nim_log: 2, nim_variants: 3, hex_games: 1, green_graph: 1) exist in their modules (`nimfield`, `nimpos`, `octal`, `hackenbush`) | spec/nim128, nim_log, nim_variants, hex_games, green_graph `functions` | `grep -n 'pub fn' src/<module>.rs` per name |
| D1.13 | Finding to report, not to pass or fail: hex games, Green graphs, nim logarithm, nimbers above 2^64 are named "later, not in 0.1" in PLAN.md but are implemented; each is in a spec and in neither the scope list nor re-exported at the root | PLAN "Later, not in 0.1"; spec files above | list as doc finding; check that PLAN or the README states their status |
| D1.14 | Items of the PLAN "Later" list are absent or clearly marked: general short games, loopy games, misere quotients, first digit 4 | PLAN "Later, not in 0.1" | `grep -rn` for a public item of that name; absent or documented |
| D1.15 | No `todo!`, `unimplemented!`, `unreachable!` used as a stub and no stub error text in src/ | task D1 | `grep -rnE 'todo!\|unimplemented!' src/ capi/src wasm/src` returns nothing |
| D1.16 | No spec has `status: planned` | spec/*.yaml status | `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.17 | The crate has no dependency, `no_std` with default feature `std`, no unsafe, `publish = false`, licence `MIT OR Apache-2.0` | PLAN owner rules | read Cargo.toml; `grep -rn unsafe src/` empty |
| D1.18 | Source docs mention no CGSuite code; no code from the GPL list is present | PROVENANCE.md | grep -ri cgsuite src/: names only |
| D2.1 | `nim_product(a,b)` equals the oracle nim product for fresh pairs, including pairs with a,b >= 2^32 | spec/nim.yaml formula; PLAN C4 | O: 200 fresh points, exact equality |
| D2.2 | `nim_square(a) == nim_product(a,a)` | spec/nim.yaml | O fresh points; property |
| D2.3 | `nim_power(a,e)` equals the oracle for fresh a, e up to 2^64-1 | spec/nim.yaml | O, exact |
| D2.4 | `nim_inverse(a)` equals the oracle, and `nim_product(a, nim_inverse(a)) == 1` for a != 0 | spec/nim.yaml; PLAN C4 | O fresh points and round trip |
| D2.5 | `nim_sqrt`, `nim_trace`, `nim_order` equal the oracle for fresh a | spec/nimfield.yaml | O exact |
| D2.6 | `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128` equal the oracle for fresh 128-bit points | spec/nim128.yaml | O exact |
| D2.7 | `nim_discrete_log(base,a)` equals the oracle and `nim_power(base, log) == a`; `nim_is_primitive` equals the oracle | spec/nim_log.yaml | O fresh points |
| D2.8 | `nim_winning_move` returns a move to nim-sum 0 and equals the oracle move under C7 (first heap that works) | spec/nimpos.yaml; PLAN C7 | O fresh heap lists, 3 to 8 heaps |
| D2.9 | `misere_nim_is_p_position` and `moore_nim_is_p_position(k)` equal the oracle (Bouton, Moore) | spec/nimpos.yaml; PROVENANCE | O fresh lists, k = 1..4 |
| D2.10 | `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position` equal the oracle | spec/nim_variants.yaml | O fresh points |
| D2.11 | `subtraction_grundy` equals the mex recurrence and `subtraction_period` returns the smallest period then smallest start (C7) for fresh subtraction sets | spec/subtraction.yaml; PLAN C7 | O fresh sets of 2 to 6 elements; recompute from the definition |
| D2.12 | `octal_grundy` equals the oracle for fresh octal codes (up to 32 digits), `octal_period` returns a period proven by the octal periodicity theorem (Guy and Smith) | spec/octal.yaml; PLAN scope bullet 4 | O fresh codes; compare with the values and check the certificate bound |
| D2.13 | `hex_grundy` equals the oracle for fresh hexadecimal codes | spec/hex_games.yaml | O fresh codes |
| D2.14 | `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`, `canonical_options` equal the oracle for fresh dyadics | spec/surreal.yaml; Conway ONAG | O fresh dyadic points |
| D2.15 | `blue_red_string_value` equals the oracle for fresh strings | spec/hackenbush.yaml | O fresh strings |
| D2.16 | `green_tree_value` equals the nimber of the Green tree by the colon principle; `green_graph_value` equals the oracle on fresh graphs including cycles | spec/hackenbush.yaml, green_graph.yaml | O fresh trees and graphs |
| D2.17 | `wythoff_pair(k)` equals `(floor(k phi), floor(k phi^2))` from mpmath at 60 digits | spec/wythoff.yaml; PROVENANCE mpmath row | X fresh k, including k > 10^6; exact |
| D2.18 | `is_wythoff_p_position` and `wythoff_winning_move` equal the oracle (most tokens kept, then the larger first heap, C7) | spec/wythoff.yaml; PLAN C7 | O fresh positions |
| D2.19 | `thermograph_of_number` and `thermograph` equal the oracle (mast, temperature, wall points) for fresh games | spec/thermograph.yaml; PLAN C6 | O fresh option sets; exact points |
| D2.20 | Every fixture comparison is exact (integer or dyadic equality), never a tolerance | PLAN C1, "Fixture format: exact values" | read the fixture replay helper and its call sites |
| D3.1 | Each function returns `InvalidInput` with the argument name when its spec `range_note` rule fails, checked in argument order | PLAN C2; spec range_note fields | one call per range_note; the name equals the argument name |
| D3.2 | `nim_inverse(0)` is `InvalidInput a`; `nim_power(0,0) == 1` | spec/nim.yaml range_note | direct calls |
| D3.3 | Nim functions accept 0, 1, 2^32-1, 2^32 and `u64::MAX` and give oracle values | spec/nim.yaml | O at those points |
| D3.4 | `out` slices too short give `InvalidInput "out"` for each function with an `out` parameter (octal_grundy, octal_period, hex_grundy, sign_expansion, subtraction_grundy, canonical_options if any) | PLAN C5 | one short-slice call per function; exact-length slice passes, length-1 less fails |
| D3.5 | Empty heap list, empty subtraction set, empty option list in `thermograph` give `InvalidInput` naming the argument (`left`, `right`) | spec/thermograph.yaml range_note | direct calls |
| D3.6 | `thermograph` gives `NoValue` for a game whose scaffolds do not meet at t = -1 (`{-5 | 5}`) and when a wall needs more than 32 points | PLAN adjustment 3, C6; spec/thermograph.yaml | direct call; a 33-point wall built from fresh options |
| D3.7 | `Dyadic` results outside `m/2^k`, `k <= 62`, i64 give `NoValue`; `Dyadic::new` rejects exp > 62 | PLAN adjustment 2, C3 | calls at i64::MAX, i64::MIN, exp 62 and 63; `try_*` vs `checked_*` agree |
| D3.8 | Each variant of `Error` is reachable from a public call | task D3 | one witness call per variant (`InvalidInput`, `NoValue`) |
| D3.9 | Float-carrying bindings reject NaN, infinity, negative, fractional and unsafe floating values for unsigned integer arguments, and never round silently: wasm uses `CgtError` status 100 (`bad_call`) for conversion failures; Python ctypes uses `ValueError`. Exact `BigInt` and Python `int` values above 2^53 remain valid within the integer range | PLAN C1; wasm `call(function, &[f64])` | calls with NaN, inf, -1, 0.5, 2^53+1, f64::MAX |
| D3.10 | Octal edges: code `0.0`, code of 32 digits, 33 digits (error), digit above 7 (error), first digit 4 (error, PLAN adjustment 5), n = 0 | PLAN adjustment 5; spec/octal.yaml | direct calls |
| D3.11 | Subtraction edges: element 0, duplicate elements, sets over 64 values window limit, n = 0 | PLAN C5; spec/subtraction.yaml | direct calls |
| D3.12 | Green tree edges: 256 edges accepted, 257 refused; parent index out of range refused; single vertex = 0 | PLAN C5 | direct calls |
| D3.13 | Wythoff edges: k = 0 gives `(0,0)`, (0,0) is P, k largest that fits u64 gives a pair or `None`, no overflow panic | spec/wythoff.yaml | direct calls; `wythoff_pair` returns `None` where the pair leaves u64 |
| D3.14 | Surreal edges: `birthday(0) == 0`, `simplest_between` with `lo >= hi` is an error, `None` ends mean unbounded, birthday of numbers near 2^62 | spec/surreal.yaml | direct calls |
| D3.15 | No public function panics for any input: a fuzz of 10^5 random calls per function returns `Ok` or `Err` | PLAN C2, no_std; task D3 | property fuzz with the oracle's random generator |
| D4.1 | Nim field laws: product commutative, associative, distributive over xor, `a*1 == a`, `a*0 == 0` | Lenstra; PLAN scope | property on 10^3 fresh triples |
| D4.2 | Nim product of Fermat 2-powers: `2^(2^n) * 2^(2^n) == 3 * 2^(2^n - 1)` as nimbers, n = 0..5 | Conway ONAG, nim multiplication | direct, from the definition |
| D4.3 | `nim_power(a, 2^64-1) == 1` for a != 0 (field of order 2^64) and `nim_order(a)` divides `2^64-1` | spec/nimfield.yaml; PLAN C4 | property on fresh a |
| D4.4 | `nim_sqrt(nim_square(a)) == a`; `nim_trace(a) in {0,1}`; trace is xor-linear | spec/nimfield.yaml | property |
| D4.5 | Sprague-Grundy: `nim_winning_move` leaves nim-sum 0; a P-position has no winning move | spec/nimpos.yaml; Bouton | property on fresh heaps |
| D4.6 | Misere nim equals normal nim unless all heaps are <= 1 | Bouton | property |
| D4.7 | Moore `Nim_1` equals ordinary nim | Moore | property |
| D4.8 | Grundy values are mex of followers; the subtraction sequence is eventually periodic with the returned (preperiod, period) | spec/subtraction.yaml | recompute 3 periods past the preperiod |
| D4.9 | Octal game `0.77` and `0.137` etc. known classics agree with Winning Ways tables (values are from the oracle, not typed here) | Guy and Smith | compare to oracle output |
| D4.10 | Surreal: `from_sign_expansion(sign_expansion(x)) == x` and `sign_expansion` length equals `birthday(x)` | spec/surreal.yaml | round trip on fresh dyadics |
| D4.11 | `simplest_between(l, r)` lies strictly between l and r and has the smallest birthday of any such dyadic | Conway ONAG, simplicity rule | property with brute force over a bounded range |
| D4.12 | `canonical_options(x)` gives options L < x < R whose simplest number between is x | spec/surreal.yaml | round trip |
| D4.13 | `Dyadic` order equals rational order; `Display` then `FromStr` round trip; always lowest terms | PLAN C3 | property on fresh values |
| D4.14 | Hackenbush: Blue-Red string value is additive over independent strings and negated by swapping colours; a Green tree of a single stalk of n edges has value n | Winning Ways | property |
| D4.15 | Wythoff pairs: `a_k` is the mex of earlier values, `b_k - a_k == k`, pairs partition the positive integers, and `wythoff_winning_move` ends in a P-position | spec/wythoff.yaml; Wythoff | property on k up to 10^4 |
| D4.16 | Thermograph of a number x: mast x, temperature `-1/2^k`; for a hot game the mast lies between the left and right scaffold and the temperature is the smallest t >= -1 with LS <= RS | PLAN adjustment 3, C6 | property on fresh games; compare pointwise route |
| D4.17 | Thermograph of `{a | b}` with integers `a < b` has mast the simplest number between, so it equals `thermograph_of_number` of that number | Conway ONAG; PLAN C6 | property |
| D4.18 | Every function is deterministic: two calls with the same input give the same result and ties follow C7 | PLAN C7 | repeat call; compare |
| D5.1 | C library (capi/): 39 `cgt_*` functions: nim_product, nim_square, nim_power, nim_inverse, nim_sqrt, nim_trace, nim_order, nim_discrete_log, nim_is_primitive, the four `_128` functions, blue_red_string_value, green_tree_value, green_graph_value, nim_winning_move, misere_nim_is_p_position, moore_nim_is_p_position, staircase_nim_winning_move, lasker_nim_grundy, lasker_nim_is_p_position, octal_grundy, octal_period, hex_grundy, subtraction_grundy, subtraction_period, birthday, simplest_between, sign_expansion, from_sign_expansion, canonical_options, wythoff_pair, is_wythoff_p_position, wythoff_winning_move, thermograph_of_number (thermograph is not in C, PLAN later list), plus helpers `cgt_error_kind`, `cgt_error_kind_name`, `cgt_version` | capi/include/ricemath_cgt.h; PLAN later list | extract names with `grep -o 'cgt_[a-z_0-9]*('`; compare with the spec `functions` of all 14 files; each spec function except `thermograph` has a C name |
| D5.2 | C error mapping: `RM_CGT_*` codes include InvalidInput, NoValue and `RM_CGT_UNKNOWN_ERROR` (5, for a future variant); `cgt_error_kind_name` returns a name for each | capi header lines 20-35 | call each code; `#[non_exhaustive]` maps to unknown |
| D5.3 | C functions never write past `out` and report the needed length | PLAN C5; header docs | call with short buffer under a sanitiser; same results as Rust |
| D5.4 | Go pure (go/): Dyadic type and functions of nim.go (4), nimfield.go (9), nimpos.go (6), octal.go (3), subtraction.go (2), surreal.go (5), hackenbush.go (3), wythoff.go (3), thermograph.go (2), plus errors.go | `grep -n '^func [A-Z]' go/*.go` | count per file; each spec function has a Go name; errors.go has both variants |
| D5.5 | Go cgo (go/cgo/cgtcgo.go) exposes 25 exported functions and maps each C error code to the same Go error type as the pure Go package | `grep -n '^func [A-Z]' go/cgo/cgtcgo.go` | list names; a call returning each code |
| D5.6 | wasm (wasm/): one `call(function, args, out)` entry, exported `rm_cgt_wasm_*` functions and a JS wrapper in wasm/js/ covering the same functions as the C list; a fault maps to the same two error kinds | wasm/src; wasm/js | list exported ids against the C list; one error call per kind |
| D5.7 | Python ctypes (python/ricemath_cgt/): the `.pyi` names 40 functions, each with a runtime function in `_functions.py`; `_errors.py` maps the C codes to exception classes | `python/ricemath_cgt/__init__.pyi` lines 89-128 | compare the `.pyi` names, `__all__` and the C names; one call per error code |
| D5.8 | Each binding replays tests/fixtures/exact.tsv and agrees exactly with Rust (no tolerance; route tolerance is zero) | PLAN fixture format; AGENTS fixture rule | run each binding replay on fresh O points not in exact.tsv; equality |
| D5.9 | Each binding rejects a wrong result in its replay helper (the helper can fail) | tests/replay_guard.rs exists in Rust | mutate one expected value in a temporary copy; the replay fails; restore |
| D5.10 | A binding absent from the base (pyo3, SIMD) or a function owned by an open binding row is reported "not on base", not as a finding | task D5 | list surfaces present; skip absent ones |
| D5.11 | The `thermograph` gap in C, Go cgo, wasm and Python is documented (PLAN later list says it needs a public constructor); if a binding exposes `thermograph_of_number` only, that is stated in its docs | PLAN later list; `.pyi` line 121 | read docs/c-api.md, docs/wasm.md, docs/python.md |
| D6.1 | Every public item in src/ has a doc comment with units, valid range, citation, and which number type it uses | owner decision D45; task D6 | `cargo doc` with `#![warn(missing_docs)]`; read the 4 sections per item |
| D6.2 | Because the crate is integer only, the f32 rule reads "not applicable, no float" in the crate docs and is not misstated | PLAN C1; D45 | read crate doc in src/lib.rs |
| D6.3 | Each public function has at least one doc example that compiles and passes | task D6 | `cargo test --doc` |
| D6.4 | Each doc citation names a source of PROVENANCE.md and no locator (page, theorem, chapter) that was not read; spec `citations` use `read: none` where unread | AGENTS.md citation rule; PROVENANCE | read spec `citations`; compare |
| D6.5 | README table, CHANGELOG and PLAN status agree with the real function count and the implemented specs | PLAN rows table | count and compare |
| D6.6 | Docs name no build machine, no development branch, no absolute path | task limits | `grep -rnE '/home/\|/data/' docs README.md src` empty |
| D7.1 | Fixtures in tests/fixtures/exact.tsv and tests/data/*.tsv come from tools/oracle generators; MANIFEST sha256 values match | PLAN fixture rule; tests/fixtures/MANIFEST | `python3 tools/check_fixtures.py`; regenerate to a temporary folder and diff |
| D7.2 | No test computes its expected value with the function under test | task D7 | read three tests per module (assertion source) |
| D7.3 | No test tolerance is wider than the spec allows; for this exact crate every tolerance is zero | spec validation fields; PLAN C1 | `grep -rn 'abs_diff\|epsilon\|tol' tests/ capi/tests go python wasm/tests` and compare with spec |
| D7.4 | No test is `#[ignore]`d, skipped or commented out without a written reason | task D7 | `grep -rn 'ignore\|skip\|t.Skip' tests capi go python wasm` |
| D7.5 | The test suite fails when a function is mutated (mutation bar of the plan) | PLAN rows (mutants tests); task context | run `cargo mutants` on a module or read the saved result; surviving mutants listed |
| D7.6 | `bash tools/gate.sh` ends in GATE GREEN with no step skipped | AGENTS.md; task | run the gate with run-local TMPDIR and XDG_CACHE_HOME |
