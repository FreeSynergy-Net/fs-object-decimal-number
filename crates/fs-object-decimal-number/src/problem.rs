//! `DecimalProblem`: why typed text is not a decimal number.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants (the shared cases name them).
//! No `Deserialize`: it is not a stored form.

/// Why typed text is not a decimal number; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DecimalProblem {
    /// Nothing typed.
    Empty,
    /// Not the text form: optional sign, digits, an optional `.` and digits; no exponent, no spaces.
    BadDecimal,
    /// More than 64 bit, or more than 18 places (digits are never cut off).
    OutOfRange,
    /// The text is longer than 1024 bytes.
    TooLong,
}

impl DecimalProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::BadDecimal => "BadDecimal",
            Self::OutOfRange => "OutOfRange",
            Self::TooLong => "TooLong",
        }
    }
}

impl std::fmt::Display for DecimalProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for DecimalProblem {}
