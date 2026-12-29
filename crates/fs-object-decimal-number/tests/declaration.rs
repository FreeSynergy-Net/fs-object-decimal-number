//! The golden declaration row of the kind: a weakening (a lower marking, a wider sight, a higher ceiling) turns this red and forces the
//! `VERSION` step of the kind in the same head. The kind is plain vocabulary (`Open`), so its value shows in `Debug`.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_decimal_number::DecimalNumber;

/// A fixed id (version 7): the contract takes the id from the caller.
fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_decimal_number_kind() {
    assert_eq!(
        declaration_of::<DecimalNumber>(),
        Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::ReadWrite)
    );
    assert_eq!(DecimalNumber::VERSION, 1);
    assert_eq!(DecimalNumber::NAME, "decimal-number");
}

/// An open kind is not masked: the number shows in `Debug` (the value type has the plain derived `Debug`).
#[test]
fn an_open_number_is_shown_in_debug() {
    let made = Object::<DecimalNumber>::make(id(), "12.50").expect("a number");
    let value = made.object.value();
    assert_eq!(format!("{value:?}"), "Decimal { mantissa: 1250, scale: 2 }");
}
