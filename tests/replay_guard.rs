//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept test feeds the helper the fixture values themselves (no function of the crate), so
//! it proves that the fixtures are consistent with the helper, for every function of the
//! plan.

#[cfg(test)]
mod common;

use std::collections::HashMap;

use common::{Table, int, one};
use ricemath_cgt::Error;
use ricemath_cgt::nim::{nim_inverse, nim_product};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_one_bit() {
    common::replay("nim_product", |a| {
        Ok(one(nim_product(int(a[0]), int(a[1])) ^ 1))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_for_an_error_row() {
    common::replay("nim_inverse", |a| {
        Ok(one(nim_inverse(int(a[0])).unwrap_or(0)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay("nim_inverse", |a| {
        nim_inverse(int(a[0]))
            .map(one)
            .map_err(|_| Error::InvalidInput {
                name: "b",
                reason: "test",
            })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_extra_field() {
    common::replay("nim_product", |a| {
        let mut v = one(nim_product(int(a[0]), int(a[1])));
        v.push("0".to_string());
        Ok(v)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_no_value_error_for_an_invalid_input() {
    common::replay("thermograph", |_| Err(Error::NoValue { reason: "test" }));
}

/// The fixture result of each row, by (function, args).
fn oracle(t: &Table) -> HashMap<(String, String), Result<Vec<String>, String>> {
    let (f, a, e, o) = (t.col("function"), t.col("args"), t.col("error"), t.col("o"));
    t.rows
        .iter()
        .map(|r| {
            let want = if r[e] == "-" {
                Ok(r[o].split(';').map(str::to_string).collect())
            } else {
                Err(r[e].clone())
            };
            ((r[f].clone(), r[a].clone()), want)
        })
        .collect()
}

#[test]
fn replay_accepts_the_oracle() {
    let t = Table::read();
    let map = oracle(&t);
    let c = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in names {
        let r = common::replay(&function, |a| {
            let args = if a.is_empty() {
                "-".to_string()
            } else {
                a.join(";")
            };
            match &map[&(function.clone(), args)] {
                Ok(v) => Ok(v.clone()),
                Err(e) => match e.strip_prefix("InvalidInput:") {
                    Some(name) => Err(Error::InvalidInput {
                        name: Box::leak(name.to_string().into_boxed_str()),
                        reason: "fixture",
                    }),
                    None => Err(Error::NoValue { reason: "fixture" }),
                },
            }
        });
        rows += r.rows;
    }
    assert_eq!(rows, t.rows.len());
}
