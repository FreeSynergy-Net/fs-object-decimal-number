//! Rows of the exact arithmetic of `Decimal`.

use fs_object_decimal_number::{ArithmeticProblem, Decimal};

fn d(text: &str) -> Decimal {
    Decimal::parse(text).expect("a decimal")
}

#[test]
fn sums_and_differences_are_exact() {
    assert_eq!(d("0.1").checked_add(&d("0.2")).unwrap().to_string(), "0.3");
    assert_eq!(d("1").checked_sub(&d("0.25")).unwrap().to_string(), "0.75");
    assert_eq!(
        d("12.50").checked_add(&d("0.50")).unwrap().to_string(),
        "13.00"
    );
}

#[test]
fn a_result_that_does_not_fit_is_refused_never_cut() {
    let top = Decimal::from_i64(i64::MAX);
    assert_eq!(top.checked_add(&d("1")), Err(ArithmeticProblem::OutOfRange));
    assert_eq!(top.checked_mul(&d("2")), Err(ArithmeticProblem::OutOfRange));
    assert_eq!(
        d("0.000000000000000001").checked_mul(&d("0.1")),
        Err(ArithmeticProblem::OutOfRange)
    );
}

#[test]
fn half_halves_in_decimals() {
    assert_eq!(d("5").half().unwrap().to_string(), "2.5");
    assert_eq!(d("0.5").half().unwrap().to_string(), "0.25");
    assert_eq!(d("-3").half().unwrap().to_string(), "-1.5");
}

#[test]
fn scaled_is_exact_or_refused() {
    assert_eq!(d("10").scaled(&d("3"), &d("4")).unwrap().to_string(), "7.5");
    assert_eq!(
        d("1").scaled(&d("1"), &d("3")),
        Err(ArithmeticProblem::NotExact)
    );
    assert_eq!(
        d("1").scaled(&d("1"), &d("0")),
        Err(ArithmeticProblem::DivideByZero)
    );
}

#[test]
fn order_follows_the_number_not_the_scale() {
    assert_eq!(d("1.0"), d("1.00"));
    assert!(d("1.10").cmp(&d("1.1")).is_eq());
    assert!(d("-2") < d("-1.5"));
    assert!(d("0.30") > d("0.299999999999999999"));
    assert!(d("0").is_zero() && d("-0.0").is_zero() && !d("0.1").is_zero());
    assert!(d("-0.1").is_negative() && !d("0.1").is_negative());
    assert_eq!(d("-4.5").abs().unwrap().to_string(), "4.5");
}

#[test]
fn the_float_edge_is_checked() {
    assert_eq!(Decimal::from_f64(0.1).unwrap().to_string(), "0.1");
    assert_eq!(Decimal::from_f64(-0.0).unwrap().to_string(), "0");
    assert_eq!(
        Decimal::from_f64(f64::NAN),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(
        Decimal::from_f64(f64::INFINITY),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(Decimal::from_f64(1e30), Err(ArithmeticProblem::OutOfRange));
    assert!(Decimal::from_i64(i64::MAX).to_f64().unwrap() > 9.0e18);
    assert!((d("12.5").to_f64().unwrap() - 12.5).abs() < f64::EPSILON);
}

#[test]
fn an_exact_result_that_fits_without_its_trailing_zeros_is_kept() {
    // the written scale is kept when it fits, and dropped (exactly) only when it would be refused
    assert_eq!(
        d("1.0000000000")
            .checked_mul(&d("1.000000000"))
            .unwrap()
            .to_string(),
        "1"
    );
    assert_eq!(
        d("9.000000000000000000")
            .checked_add(&Decimal::from_i64(1))
            .unwrap()
            .to_string(),
        "10"
    );
    assert_eq!(d("1.000000000000000000").half().unwrap().to_string(), "0.5");
    assert_eq!(
        d("0.1000000000")
            .checked_mul(&d("0.1000000000"))
            .unwrap()
            .to_string(),
        "0.01"
    );
}

#[test]
fn a_result_that_needs_more_than_it_holds_is_refused_never_rounded() {
    // 18 + 18 = 36 places, none of them zero
    let tiny = d("0.123456789012345678");
    assert_eq!(tiny.checked_mul(&tiny), Err(ArithmeticProblem::OutOfRange));
    // 20 places, not representable
    assert_eq!(
        d("0.123456789012345679").half(),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(
        tiny.scaled(&tiny, &d("1")),
        Err(ArithmeticProblem::OutOfRange)
    );
}

#[test]
fn a_sum_or_difference_is_never_rounded() {
    // exact 1e36 + 1 at scale 18 does not fit: refused, not rounded to 1e18
    let big = d("1000000000000000000");
    let one_unit = d("0.000000000000000001");
    assert_eq!(
        big.checked_add(&one_unit),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(
        big.checked_sub(&one_unit),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(
        one_unit.checked_sub(&big),
        Err(ArithmeticProblem::OutOfRange)
    );
    assert_eq!(
        d("0.5").checked_add(&d("0.50")).unwrap().to_string(),
        "1.00"
    );
    assert_eq!(
        d("9223372036854775807").checked_sub(&d("0.5")),
        Err(ArithmeticProblem::OutOfRange)
    );
}

#[test]
fn scaled_checks_its_quotient_in_integers() {
    assert_eq!(d("1").scaled(&d("2"), &d("8")).unwrap().to_string(), "0.25");
    assert_eq!(
        d("7").scaled(&d("1"), &d("3")),
        Err(ArithmeticProblem::NotExact)
    );
    assert_eq!(
        d("1000000000000000")
            .scaled(&d("1"), &d("1000000000000000"))
            .unwrap()
            .to_string(),
        "1"
    );
}
