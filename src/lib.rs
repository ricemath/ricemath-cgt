//! Combinatorial game theory with exact results: nimber arithmetic, positions of nim and
//! its variants, Grundy values of subtraction and octal games, Wythoff's game, Hackenbush,
//! surreal numbers with a finite birthday (dyadic rationals) and thermographs.
//!
//! Every result is exact: integers, nimbers (`u64`), booleans and [`Dyadic`] rationals
//! `m / 2^k`. A result that does not fit its type is [`Error::NoValue`], never a wrong
//! value. There is no floating point in the crate.
//!
//! Every function of the modules [`nim`], [`nimfield`], [`nimpos`], [`subtraction`],
//! [`octal`], [`surreal`], [`hackenbush`], [`wythoff`] and [`mod@thermograph`] is also
//! available at the crate root, for example `ricemath_cgt::nim_product`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! dependency.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_cgt::{Dyadic, nim_inverse, nim_product};
//! assert_eq!(nim_product(2, 3), 1); // the field of 4 nimbers
//! assert_eq!(nim_inverse(2), Ok(3));
//! let x: Dyadic = "3/4".parse().unwrap();
//! assert_eq!(x.checked_half().unwrap().to_string(), "3/8");
//! // One function of each function module, through the root path.
//! assert_eq!(ricemath_cgt::nim_sqrt(1), 1);
//! assert_eq!(ricemath_cgt::nim_winning_move(&[1, 2]), Some((1, 1)));
//! let mut g = [0_u32; 4];
//! ricemath_cgt::subtraction_grundy(&[1, 2], &mut g).unwrap();
//! assert_eq!(g, [0, 1, 2, 0]);
//! let mut o = [0_u32; 3];
//! assert!(ricemath_cgt::octal_grundy("0.77", &mut o).is_ok());
//! assert_eq!(ricemath_cgt::birthday(Dyadic::from_int(2)), 2);
//! assert_eq!(ricemath_cgt::blue_red_string_value(&[true, true]), Ok(Dyadic::from_int(2)));
//! assert!(ricemath_cgt::is_wythoff_p_position(1, 2));
//! let t = ricemath_cgt::thermograph_of_number(Dyadic::ZERO).unwrap();
//! assert_eq!(t.mast(), Dyadic::ZERO);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod dyadic;
mod error;
mod number;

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
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions of every function module.
pub use hackenbush::{blue_red_string_value, green_tree_value};
pub use nim::{nim_inverse, nim_power, nim_product, nim_square};
pub use nimfield::{nim_order, nim_sqrt, nim_trace};
pub use nimpos::{misere_nim_is_p_position, moore_nim_is_p_position, nim_winning_move};
pub use octal::{octal_grundy, octal_period};
pub use subtraction::{subtraction_grundy, subtraction_period};
pub use surreal::{
    birthday, canonical_options, from_sign_expansion, sign_expansion, simplest_between,
};
pub use thermograph::{MAX_POINTS, Thermograph, thermograph, thermograph_of_number};
pub use wythoff::{is_wythoff_p_position, wythoff_pair, wythoff_winning_move};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION, "0.1.2");
    }
}
