//! Pattern: Value kind of the object contract – the decimal number as a kind of object (`DecimalNumber`), with its value type
//! [`Decimal`] and its refusal [`DecimalProblem`].
//!
//! The kind declares what the contract enforces: a decimal number is plain vocabulary (the text form of `xsd:decimal`), so it is
//! `Open` (no mask), with the owner-only sight every kind starts from and the widest ceiling for an AI seat. A stricter use is
//! the field's business (a composite slot is never weaker than its leaf kind, and the person's choice widens a sight), never a
//! change of this kind. A weakening is a breaking change of the kind: the golden row in `tests/declaration.rs` turns red and
//! forces the `VERSION` step in the same head.
//!
//! The crate depends on `fs-core-objects` only among the FreeSynergy crates: no other kernel crate.

mod arithmetic;
mod arithmetic_problem;
mod decimal;
mod kind;
mod problem;

#[cfg(test)]
mod oracle_tests;

pub use arithmetic_problem::ArithmeticProblem;
pub use decimal::Decimal;
pub use kind::DecimalNumber;
pub use problem::DecimalProblem;
