//! Exact arithmetic on `Decimal`, and the checked edge to a floating point number.
//!
//! Pattern: Value object operations – every result is exact or a refusal, never a rounded number; a result that does not fit a
//! 64-bit whole number with at most 18 places is `OutOfRange`, a quotient that is no finite decimal is `NotExact`.

use std::cmp::Ordering;

use crate::{ArithmeticProblem, Decimal};

impl Decimal {
    /// A whole number as a decimal (scale 0).
    #[must_use]
    pub fn from_i64(whole: i64) -> Self {
        Self {
            mantissa: whole,
            scale: 0,
        }
    }

    /// Whether the number is zero (at any scale).
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.mantissa == 0
    }

    /// Whether the number is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.mantissa < 0
    }

    /// The number without its sign.
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`] for the one number whose positive form has no 64-bit mantissa.
    pub fn abs(&self) -> Result<Self, ArithmeticProblem> {
        let mantissa = self
            .mantissa
            .checked_abs()
            .ok_or(ArithmeticProblem::OutOfRange)?;
        Ok(Self {
            mantissa,
            scale: self.scale,
        })
    }

    /// `self + other`, exact.
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn checked_add(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        Self::back(self.to_rust_decimal().checked_add(other.to_rust_decimal()))
    }

    /// `self - other`, exact.
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn checked_sub(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        Self::back(self.to_rust_decimal().checked_sub(other.to_rust_decimal()))
    }

    /// `self * other`, exact.
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn checked_mul(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        Self::back(self.to_rust_decimal().checked_mul(other.to_rust_decimal()))
    }

    /// Half of the number, exact (a decimal halves in decimals).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn half(&self) -> Result<Self, ArithmeticProblem> {
        Self::back(
            self.to_rust_decimal()
                .checked_mul(rust_decimal::Decimal::new(5, 1)),
        )
    }

    /// `self * numerator / denominator`, exact; the result has no trailing zeros (it has no written scale to keep).
    ///
    /// # Errors
    /// [`ArithmeticProblem::DivideByZero`], [`ArithmeticProblem::NotExact`] when the quotient is no finite decimal (it would have to
    /// be rounded), [`ArithmeticProblem::OutOfRange`].
    pub fn scaled(&self, numerator: &Self, denominator: &Self) -> Result<Self, ArithmeticProblem> {
        if denominator.is_zero() {
            return Err(ArithmeticProblem::DivideByZero);
        }
        let divisor = denominator.to_rust_decimal();
        let product = self
            .to_rust_decimal()
            .checked_mul(numerator.to_rust_decimal())
            .ok_or(ArithmeticProblem::OutOfRange)?;
        let quotient = product
            .checked_div(divisor)
            .ok_or(ArithmeticProblem::OutOfRange)?;
        if quotient.checked_mul(divisor) != Some(product) {
            return Err(ArithmeticProblem::NotExact);
        }
        // the quotient has no written scale to keep: its shortest exact form
        Self::back(Some(quotient.normalize()))
    }

    /// The number as a floating point number, for an engine that works in floats.
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`] when the float is not finite (never a silent zero).
    pub fn to_f64(&self) -> Result<f64, ArithmeticProblem> {
        self.to_string()
            .parse::<f64>()
            .ok()
            .filter(|f| f.is_finite())
            .ok_or(ArithmeticProblem::OutOfRange)
    }

    /// A floating point number of an engine as the decimal of its shortest exact text (never an exponent).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`] for NaN, infinity, and a number with more than 18 places or more than 64 bit.
    pub fn from_f64(number: f64) -> Result<Self, ArithmeticProblem> {
        if !number.is_finite() {
            return Err(ArithmeticProblem::OutOfRange);
        }
        // `-0` has the text "-0": the decimal of it is zero.
        if number == 0.0 {
            return Ok(Self::from_i64(0));
        }
        let text = format!("{number}");
        Self::parse(&text).map_err(|_| ArithmeticProblem::OutOfRange)
    }

    fn back(value: Option<rust_decimal::Decimal>) -> Result<Self, ArithmeticProblem> {
        let exact = value.ok_or(ArithmeticProblem::OutOfRange)?;
        if exact.scale() > 18 {
            return Err(ArithmeticProblem::OutOfRange);
        }
        Ok(Self {
            mantissa: i64::try_from(exact.mantissa()).map_err(|_| ArithmeticProblem::OutOfRange)?,
            scale: u8::try_from(exact.scale()).map_err(|_| ArithmeticProblem::OutOfRange)?,
        })
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        // Both fit `i128` after scaling to the larger scale (9.3e18 * 1e18 < 1.7e38): the same rule as `Eq`.
        let s = self.scale.max(other.scale);
        let a = i128::from(self.mantissa) * 10i128.pow(u32::from(s - self.scale));
        let b = i128::from(other.mantissa) * 10i128.pow(u32::from(s - other.scale));
        a.cmp(&b)
    }
}
