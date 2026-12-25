//! Unit rows (the checker is crate-private): the oracle: the shared accept/refuse cases (`tests/data/cases.toml`, the file `decimal` of the kernel's `check-cases`, kept here as data so that
//! the kind crate has no kernel dependency) through this crate: the canonical text and the refusal code word of every case.
//! (The same rows through the object contract are in `tests/oracle.rs`.)
//!
//! Pattern: Oracle test (shared accept/refuse cases as data).

use crate::{Decimal, DecimalProblem};

struct Case {
    input: String,
    accept: bool,
    canonical: Option<String>,
    reason: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("../tests/data/cases.toml");
    let table: toml::Table = text.parse().unwrap();
    let get = |t: &toml::Table, k: &str| t.get(k).and_then(|v| v.as_str()).map(str::to_owned);
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let c = c.as_table().unwrap();
            Case {
                input: get(c, "input").unwrap(),
                accept: get(c, "verdict").unwrap() == "accept",
                canonical: get(c, "canonical"),
                reason: get(c, "reason"),
            }
        })
        .collect()
}

#[test]
fn the_kind_answers_every_shared_case() {
    let all = cases();
    assert!(all.len() >= 24, "the cases are whole: {}", all.len());
    for c in all {
        match Decimal::parse(&c.input) {
            Ok(v) => {
                assert!(c.accept, "accepted but the case refuses: {:?}", c.input);
                assert_eq!(
                    Some(v.to_string().as_str()),
                    c.canonical.as_deref(),
                    "{:?}",
                    c.input
                );
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "refused ({p}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(Some(p.word()), c.reason.as_deref(), "{:?}", c.input);
            }
        }
    }
}

#[test]
fn the_stored_form_round_trips() {
    for c in cases().into_iter().filter(|c| c.accept) {
        let once = Decimal::parse(&c.input).unwrap();
        let again = Decimal::parse(&once.to_string()).unwrap();
        assert_eq!(once, again, "{:?}", c.input);
        assert_eq!(once.to_string(), again.to_string(), "{:?}", c.input);
        assert_eq!(
            (once.mantissa(), once.scale()),
            (again.mantissa(), again.scale())
        );
    }
}

#[test]
fn the_scale_is_kept_but_the_number_is_compared() {
    let a = Decimal::parse("1.0").unwrap();
    let b = Decimal::parse("1.00").unwrap();
    assert_eq!(a, b);
    assert_eq!((a.scale(), b.scale()), (1, 2));
}

#[test]
fn a_megabyte_of_input_is_refused_at_once_as_too_long() {
    let huge = "9".repeat(1_000_000);
    let began = std::time::Instant::now();
    assert_eq!(Decimal::parse(&huge).unwrap_err(), DecimalProblem::TooLong);
    assert!(
        began.elapsed() < std::time::Duration::from_millis(200),
        "the bound comes before any work"
    );
    let spaced = format!("{}1", " ".repeat(1_000_000));
    assert_eq!(
        Decimal::parse(&spaced).unwrap_err(),
        DecimalProblem::TooLong
    );
}

/// The extra cases (`tests/data/extra-cases.toml`, the refusals of this crate that the shared kernel file does not name) through the
/// same checker: every one is refused with the code word it names.
#[test]
fn the_extra_cases_answer() {
    let table: toml::Table = include_str!("../tests/data/extra-cases.toml")
        .parse()
        .unwrap();
    let all = table["case"].as_array().unwrap();
    assert!(all.len() >= 2, "the extra cases are whole: {}", all.len());
    for c in all {
        let c = c.as_table().unwrap();
        let input = c["input"].as_str().unwrap();
        assert_eq!(c["verdict"].as_str(), Some("refuse"));
        let p = Decimal::parse(input).unwrap_err();
        assert_eq!(Some(p.word()), c["reason"].as_str(), "{:?}", c["note"]);
    }
}
