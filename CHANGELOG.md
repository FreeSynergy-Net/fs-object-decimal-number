# Changelog

Version = tag.

## 0.1.0

The first release; it is not tagged yet.

- Added (AI-written, Claude Sonnet 5.5): exact arithmetic on `Decimal`: `from_i64`, `is_zero`, `is_negative`, `abs`, `checked_add`, `checked_sub`, `checked_mul`, `half`, `scaled` (value times numerator over denominator, exact or refused), a total order that follows the number and not the scale (like `Eq`), and the checked float edge `to_f64` / `from_f64` (never a silent zero, never NaN or infinity). Sums, differences, products and halves are exact in 128 bit (no writer in between that could round), the quotient of `scaled` is checked in integers; a result is kept as written when it fits and loses only exact trailing zeros when it would not, else it is refused. The refusal is the new word type `ArithmeticProblem` (`OutOfRange`, `NotExact`, `DivideByZero`); digits are never cut off. First user: the geometry kind crate.

- Changed (AI-written, Claude Sonnet 5.5): kernel contract 0.8.0: `Declared` split (the kind declares name, version, marking, sight and AI ceiling in `impl Declared`, check and text stay in `impl Kind`); sight `Everyone` (was `Owner`). `Declared::VERSION` stays 1 (untagged). The golden declaration row follows.
- Added (AI-written, Claude Sonnet 5.5): the value kind `DecimalNumber` of the object contract (`fs-object` 0.8.0): the check of the decimal number (an exact number of a 64-bit whole number and up to 18 places, in the text form of `xsd:decimal` (`-12.50`, `.5`, `5.`; no exponent, no spaces; the scale as written is kept)), the value type `Decimal` and the refusal `DecimalProblem`. Declared: marking `Open`, sight everyone, AI ceiling read and write; the golden declaration row pins it.
- The shared accept and refuse cases are kept as data (`tests/data/cases.toml`, the file `decimal` of the kernel's `check-cases`, a byte copy), so the crate has no kernel dependency.
- The value type shows its number in `Debug` (an open kind has no mask). The checker (`parse`) is crate-private, so the only public way in is the contract (`Object::<DecimalNumber>::make`); a text over 1024 bytes is refused as `TooLong` before any work.
- The new refusal word `TooLong` (a text over 1024 bytes) is not in the kernel's case file: the kernel type had no bound; the shared cases do not name it.

### The refusal word `TooLong`

- New refusal word `TooLong` of the kind `DecimalNumber`: the raw text is bounded to 1024 bytes (counted before trimming, checked before any other work); a longer text is refused as `TooLong`.
- The refusing cases are the data file `tests/data/extra-cases.toml` (an over-long text, and spaces in front that push a text over the bound), run through the checker and through the contract. The shared `tests/data/cases.toml` is not changed.
- Declaration unchanged by the owner's ruling: marking `Open`, AI ceiling read and write, sight everyone.
