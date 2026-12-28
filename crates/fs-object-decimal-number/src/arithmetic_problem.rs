//! `ArithmeticProblem`: why a calculation on decimal numbers has no exact result.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants.

/// Why a calculation has no exact result.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ArithmeticProblem {
    /// The result does not fit a 64-bit whole number with at most 18 places (digits are never cut off).
    OutOfRange,
    /// The quotient is not a finite decimal: it would have to be rounded.
    NotExact,
    /// The divisor is zero.
    DivideByZero,
}

impl ArithmeticProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::OutOfRange => "OutOfRange",
            Self::NotExact => "NotExact",
            Self::DivideByZero => "DivideByZero",
        }
    }
}

impl std::fmt::Display for ArithmeticProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for ArithmeticProblem {}
