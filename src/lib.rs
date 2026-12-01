//! Combinatorial game theory with exact results: nimber arithmetic, positions of nim and
//! its variants, Grundy values of subtraction and octal games, Wythoff's game, Hackenbush,
//! surreal numbers with a finite birthday (dyadic rationals) and thermographs.
//!
//! Every result is exact: integers, nimbers (`u64`), booleans and [`Dyadic`] rationals
//! `m / 2^k`. A result that does not fit its type is [`Error::NoValue`], never a wrong
//! value. There is no floating point in the crate.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the type [`Dyadic`] and the module [`nim`] (the nim product, square, power and
//! inverse) are written. Each other module holds the description of the functions that a
//! row writes; functions are called by their module path, for example
//! `ricemath_cgt::nim::nim_product`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! dependency.
//!
//! ```
//! use ricemath_cgt::{Dyadic, nim_inverse, nim_product};
//! assert_eq!(nim_product(2, 3), 1); // the field of 4 nimbers
//! assert_eq!(nim_inverse(2), Ok(3));
//! let x: Dyadic = "3/4".parse().unwrap();
//! assert_eq!(x.checked_half().unwrap().to_string(), "3/8");
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod dyadic;
mod error;

pub mod hackenbush;
pub mod nim;
pub mod nimfield;
pub mod nimpos;
pub mod octal;
pub mod subtraction;
pub mod surreal;
pub mod thermograph;
pub mod wythoff;

pub use dyadic::Dyadic;
pub use error::Error;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use nim::{nim_inverse, nim_power, nim_product, nim_square};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.contains('.'));
    }
}
