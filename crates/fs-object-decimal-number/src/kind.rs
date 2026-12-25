//! `DecimalNumber`: the kind of object "decimal number".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_object::{AiCeiling, CheckToken, Kind, Marking, Sight};

use crate::{Decimal, DecimalProblem};

/// The kind of object "decimal number". Make one with `Object::<DecimalNumber>::make("12.50")`.
#[derive(Clone, Copy, Debug)]
pub struct DecimalNumber;

impl Kind for DecimalNumber {
    const NAME: &'static str = "decimal-number";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::ReadWrite;
    type Value = Decimal;
    type Problem = DecimalProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Decimal, DecimalProblem> {
        Decimal::parse(raw)
    }

    fn text(value: &Decimal) -> String {
        value.to_string()
    }
}
