//! The public pure parse and the check of the kind are ONE parser: for every shared case (`tests/data/cases.toml`) `Decimal::parse`
//! and `Object::<DecimalNumber>::make` agree on good and bad numbers, and on the canonical text of the good ones.
//!
//! Pattern: Agreement test (two public ways in, one answer).
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_objects::Object;
use fs_object_decimal_number::{Decimal, DecimalNumber};

/// A fixed id (version 7): the contract takes the id from the caller.
fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn inputs() -> Vec<String> {
    let text = include_str!("data/cases.toml");
    let table: toml::Table = text.parse().unwrap();
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_table().unwrap()["input"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn parse_and_the_kind_check_agree_on_every_shared_case() {
    let cases = inputs();
    assert_ne!(cases.len(), 0, "the shared cases are read");
    for input in cases {
        let value = Decimal::parse(&input);
        let object = Object::<DecimalNumber>::make(id(), &input);
        assert_eq!(value.is_ok(), object.is_ok(), "{input:?}");
        if let (Ok(value), Ok(made)) = (value, object) {
            assert_eq!(value.to_string(), made.object.text(), "{input:?}");
        }
    }
}

#[test]
fn a_number_over_the_bound_is_no_decimal() {
    assert!(Decimal::parse(&"1".repeat(2000)).is_err());
}
