//! The oracle: the shared accept/refuse cases (`tests/data/cases.toml`, the file `decimal` of the kernel's `check-cases`, kept here as data so that
//! the kind crate has no kernel dependency) through the object contract, the only public way in: the canonical text of every accepted case, a refusal for
//! every refused case. (The refusal code words are checked by the unit rows of the crate.)

use fs_core_objects::{MakeError, Object};
use fs_object_decimal_number::DecimalNumber;

/// A fixed id (version 7): the contract takes the id from the caller.
fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

struct Case {
    input: String,
    accept: bool,
    canonical: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("data/cases.toml");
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
            }
        })
        .collect()
}

#[test]
fn the_contract_makes_an_object_of_every_accepted_case_and_refuses_the_rest() {
    for c in cases() {
        match (Object::<DecimalNumber>::make(id(), &c.input), c.accept) {
            (Ok(made), true) => {
                assert_eq!(
                    Some(made.object.text().as_str()),
                    c.canonical.as_deref(),
                    "{:?}",
                    c.input
                );
            }
            (Err(_), false) => {}
            (Ok(_), false) => panic!(
                "the contract made an object of a refused case: {:?}",
                c.input
            ),
            (Err(e), true) => panic!("the contract refused an accepted case {:?}: {e:?}", c.input),
        }
    }
}

#[test]
fn the_stored_form_round_trips() {
    for c in cases().into_iter().filter(|c| c.accept) {
        let once = Object::<DecimalNumber>::make(id(), &c.input)
            .unwrap()
            .object;
        let again = Object::<DecimalNumber>::make(id(), &once.text())
            .unwrap()
            .object;
        assert_eq!(once.text(), again.text(), "{:?}", c.input);
        assert_eq!(once.value(), again.value(), "{:?}", c.input);
    }
}

#[test]
fn a_megabyte_of_input_is_refused_by_the_contract() {
    let huge = "9".repeat(1_000_000);
    assert!(Object::<DecimalNumber>::make(id(), &huge).is_err());
}

/// The extra cases (`tests/data/extra-cases.toml`) through the contract: every one is refused as a problem of the check.
#[test]
fn the_contract_refuses_every_extra_case() {
    let table: toml::Table = include_str!("data/extra-cases.toml").parse().unwrap();
    let all = table["case"].as_array().unwrap();
    assert!(all.len() >= 2, "the extra cases are whole: {}", all.len());
    for c in all {
        let c = c.as_table().unwrap();
        let input = c["input"].as_str().unwrap();
        match Object::<DecimalNumber>::make(id(), input) {
            Ok(_) => panic!(
                "the contract made an object of a refused case: {:?}",
                c["note"]
            ),
            Err(MakeError::Problem(refusal)) => {
                let problem = refusal.problem().expect("an open kind shows its problem");
                assert_eq!(Some(problem.word()), c["reason"].as_str());
            }
            Err(other) => panic!("not a problem of the check: {other:?}"),
        }
    }
}
