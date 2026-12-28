//! `Decimal`: an exact decimal number, a 64-bit whole number and a scale (`1250` with scale 2 is `12.50`).
//!
//! Pattern: Value object – valid on construction. Text form (XML Schema `xsd:decimal`, so it fits a string in JSON-LD, never a JSON
//! number that a reader may turn into a float): optional sign, digits with an optional `.` and digits (`-12.50`, also `.5` and
//! `5.`). No exponent, no spaces. The scale as written is kept (`12.50` stays `12.50`, money). Equality and hash compare the number,
//! not the scale: `1.0 == 1.00`. The shared cases (`tests/data/cases.toml`) pin every accept and refuse.

use std::fmt;
use std::hash::{Hash, Hasher};

use crate::DecimalProblem;

/// An exact decimal number: `mantissa / 10^scale`, at most 18 places. Not secret: `Debug` shows the number.
#[derive(Clone, Copy, Debug)]
pub struct Decimal {
    pub(crate) mantissa: i64,
    pub(crate) scale: u8,
}

/// The most decimal places a `Decimal` holds.
pub(crate) const MAX_SCALE: u32 = 18;

/// The longest raw text that is looked at: a number of 19 digits, a point, a sign and spaces around it fit far below this.
const RAW_LIMIT: usize = 1024;

impl Decimal {
    /// The whole number in front of the scale (`1250` for `12.50`).
    #[must_use]
    pub fn mantissa(&self) -> i64 {
        self.mantissa
    }

    /// The number of decimal places (`2` for `12.50`).
    #[must_use]
    pub fn scale(&self) -> u8 {
        self.scale
    }

    fn normalized(&self) -> (i64, u8) {
        let (mut m, mut s) = (self.mantissa, self.scale);
        while s > 0 && m % 10 == 0 {
            m /= 10;
            s -= 1;
        }
        (m, s)
    }

    pub(crate) fn to_rust_decimal(self) -> rust_decimal::Decimal {
        rust_decimal::Decimal::new(self.mantissa, u32::from(self.scale))
    }

    /// Read a number the way the text form says: the ONE pure parse; the check of the kind calls it. It makes a VALUE for those who
    /// only need the number (a quantity reads its number part with it); an OBJECT still comes only through the contract
    /// (`Object::<DecimalNumber>::make`).
    ///
    /// # Errors
    /// `TooLong` (over 1024 bytes, before any other work), `Empty`, `BadDecimal` (not the text form), `OutOfRange` (more than 64 bit
    /// or more than 18 places; digits are never cut off).
    pub fn parse(typed: &str) -> Result<Self, DecimalProblem> {
        // bound the work first
        if typed.len() > RAW_LIMIT {
            return Err(DecimalProblem::TooLong);
        }
        let t = typed.trim();
        if t.is_empty() {
            return Err(DecimalProblem::Empty);
        }
        let body = t.strip_prefix(['-', '+']).unwrap_or(t);
        let (int, frac) = body.split_once('.').unwrap_or((body, ""));
        let digits = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
        // xsd:decimal: `([0-9]+ (\. [0-9]*)?) | (\. [0-9]+)`, so `.5` and `5.` are numbers.
        if !(digits(int) && digits(frac)) || (int.is_empty() && frac.is_empty()) {
            return Err(DecimalProblem::BadDecimal);
        }
        // `rust_decimal` wants digits on both sides of the point; the value is the same.
        let sign = if t.starts_with('-') { "-" } else { "" };
        let int = if int.is_empty() { "0" } else { int };
        let text = if frac.is_empty() {
            format!("{sign}{int}")
        } else {
            format!("{sign}{int}.{frac}")
        };
        let exact =
            rust_decimal::Decimal::from_str_exact(&text).map_err(|_| DecimalProblem::OutOfRange)?;
        if exact.scale() > MAX_SCALE {
            return Err(DecimalProblem::OutOfRange);
        }
        let mantissa = i64::try_from(exact.mantissa()).map_err(|_| DecimalProblem::OutOfRange)?;
        let scale = u8::try_from(exact.scale()).map_err(|_| DecimalProblem::OutOfRange)?;
        Ok(Self { mantissa, scale })
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.to_rust_decimal(), f)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        // Both fit `i128` after scaling to the larger scale (9.3e18 * 1e18 < 1.7e38).
        let s = self.scale.max(other.scale);
        let a = i128::from(self.mantissa) * 10i128.pow(u32::from(s - self.scale));
        let b = i128::from(other.mantissa) * 10i128.pow(u32::from(s - other.scale));
        a == b
    }
}

impl Eq for Decimal {}

impl Hash for Decimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.normalized().hash(state);
    }
}
