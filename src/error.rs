//! The error type of every function, and the shared error helpers.
//!
//! Design point C2 (`PLAN.md`). The helpers are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: for example the nimber 0 where an inverse is asked for, a
    /// subtraction set that is not strictly increasing, an octal code that cannot be read, or
    /// an output slice that is too short.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not exist or does not fit its type: for
    /// example a dyadic rational with a denominator above `2^62`, or a Wythoff pair above
    /// `u64::MAX`.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// The error [`Error::NoValue`] of a result that does not fit its type.
pub(crate) fn overflow() -> Error {
    no_value("the result or an intermediate value does not fit its type")
}

#[cfg(test)]
mod tests {
    use super::{Error, invalid, no_value, overflow};

    #[test]
    fn helpers() {
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
        assert!(matches!(overflow(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "a",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input a: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
