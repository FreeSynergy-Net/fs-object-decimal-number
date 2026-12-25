# fs-object-decimal-number

The decimal number as a value kind of the object contract (`fs-object`): an exact number of a 64-bit whole number and up to 18 places, in the text form of `xsd:decimal` (`-12.50`, `.5`, `5.`; no exponent, no spaces; the scale as written is kept). The crate brings the kind `DecimalNumber`, its value type `Decimal` and its refusal `DecimalProblem`. An object is made only through the contract: `Object::<DecimalNumber>::make(...)`.

The kind declares: marking `Open`, sight owner only, AI ceiling read and write. A decimal number is plain vocabulary, so the lowest marking `Open` is the honest one. The sight `Owner` is the starting value of every kind (the contract has no wider sight than named roles, and no role name is meant here); the field or the person widens it. The AI ceiling `ReadWrite` is the weakest the contract offers. A weakening is a breaking change of the kind (the golden row in `tests/declaration.rs`).

The crate depends on `fs-object` only among the FreeSynergy crates (third party: `rust_decimal` (writes the number exactly; the check is ours)). It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
