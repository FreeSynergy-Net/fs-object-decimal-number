//! Exact arithmetic on `Decimal`, and the checked edge to a floating point number.
//!
//! Pattern: Value object operations – every result is exact or a refusal, never a rounded number; a result that does not fit a
//! 64-bit whole number with at most 18 places is `OutOfRange`, a quotient that is no finite decimal is `NotExact`.

use std::cmp::Ordering;

use crate::decimal::MAX_SCALE;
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

    /// `self + other`, exact (both mantissas aligned to the larger scale in 128 bit; nothing is rounded).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn checked_add(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        let (a, b, scale) = Self::aligned(self, other);
        Self::from_parts(a + b, scale)
    }

    /// `self - other`, exact (as [`Decimal::checked_add`]).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn checked_sub(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        let (a, b, scale) = Self::aligned(self, other);
        Self::from_parts(a - b, scale)
    }

    /// Both mantissas at the larger scale (each fits 128 bit: 9.3e18 * 1e18 < 1.7e38; their sum too).
    fn aligned(a: &Self, b: &Self) -> (i128, i128, u32) {
        let scale = a.scale.max(b.scale);
        let lift = |d: &Self| i128::from(d.mantissa) * 10i128.pow(u32::from(scale - d.scale));
        (lift(a), lift(b), u32::from(scale))
    }

    /// A number from its exact mantissa and scale: as written when it fits, else without trailing zeros (exact), else refused.
    fn from_parts(mut mantissa: i128, mut scale: u32) -> Result<Self, ArithmeticProblem> {
        let fit = |m: i128, s: u32| {
            Some(Self {
                mantissa: i64::try_from(m).ok().filter(|_| s <= MAX_SCALE)?,
                scale: u8::try_from(s).ok()?,
            })
        };
        if let Some(found) = fit(mantissa, scale) {
            return Ok(found);
        }
        while scale > 0 && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        fit(mantissa, scale).ok_or(ArithmeticProblem::OutOfRange)
    }

    /// `self * other`, exact (the product of the two mantissas in 128 bit, trailing zeros stripped only as far as needed).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`] when the exact product needs more than 64 bit or more than 18 places.
    pub fn checked_mul(&self, other: &Self) -> Result<Self, ArithmeticProblem> {
        Self::from_parts(
            i128::from(self.mantissa) * i128::from(other.mantissa),
            u32::from(self.scale) + u32::from(other.scale),
        )
    }

    /// Half of the number, exact (a decimal halves in decimals).
    ///
    /// # Errors
    /// [`ArithmeticProblem::OutOfRange`].
    pub fn half(&self) -> Result<Self, ArithmeticProblem> {
        Self::from_parts(i128::from(self.mantissa) * 5, u32::from(self.scale) + 1)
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
        let product = i128::from(self.mantissa) * i128::from(numerator.mantissa);
        let product_scale = u32::from(self.scale) + u32::from(numerator.scale);
        let writer = |m: i128, s: u32| rust_decimal::Decimal::try_from_i128_with_scale(m, s).ok();
        let (p, d) = (
            Self::strip(product, product_scale, 28),
            denominator.to_rust_decimal(),
        );
        let (p_m, p_s) = p.ok_or(ArithmeticProblem::OutOfRange)?;
        let quotient = writer(p_m, p_s)
            .ok_or(ArithmeticProblem::OutOfRange)?
            .checked_div(d)
            .ok_or(ArithmeticProblem::OutOfRange)?;
        // exact check in integers: quotient * denominator == product (the writer rounds beyond 28 places)
        let (q_m, q_s) = (quotient.mantissa(), quotient.scale());
        let back = q_m
            .checked_mul(i128::from(denominator.mantissa))
            .ok_or(ArithmeticProblem::OutOfRange)?;
        let back_scale = q_s + u32::from(denominator.scale);
        let lift = |m: i128, from: u32, to: u32| m.checked_mul(10i128.checked_pow(to - from)?);
        let top = back_scale.max(p_s);
        let same = lift(back, back_scale, top).is_some_and(|l| Some(l) == lift(p_m, p_s, top));
        if !same {
            return Err(ArithmeticProblem::NotExact);
        }
        // the quotient has no written scale to keep: its shortest exact form
        let (m, s) = Self::trim(q_m, q_s);
        Self::from_parts(m, s)
    }

    /// The mantissa and scale without any trailing zero.
    fn trim(mut mantissa: i128, mut scale: u32) -> (i128, u32) {
        while scale > 0 && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        (mantissa, scale)
    }

    /// The mantissa and scale without trailing zeros only as far as the scale must come down to `limit`; `None` when it cannot.
    fn strip(mut mantissa: i128, mut scale: u32, limit: u32) -> Option<(i128, u32)> {
        while scale > limit && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        (scale <= limit).then_some((mantissa, scale))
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

    /// A floating point number of an engine as the decimal (use it only at the float edge of an engine, never for stored numbers) of its shortest exact text (never an exponent).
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
