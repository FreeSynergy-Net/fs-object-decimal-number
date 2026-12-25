# Open work – fs-object-decimal-number

- [ ] 25.12. The wasm32 check; the line for this crate in the wasm crate list of the release tool; the per-crate CI run at the land head (the `Cargo.lock` is made against the index and tracked, no patch).
- [ ] 25.12. Doors row: a kind crate depends only on `fs-object` (and `fs-kernel-decision` if it ever needs it), never on another kernel crate, also not as a dev-dependency (this crate keeps it).
- [ ] 25.12. ONE SOURCE OF TRUTH: the checker for the decimal number exists twice for now, in `fs-kernel-types` (`Decimal`) and in this crate (the cases in `tests/data/cases.toml` equal the kernel's `check-cases` file `decimal`). The kernel copy is deleted in the ONE types wave (its consumers import this kind). Until then the two are not both registered for the same kind.
- [ ] 25.12. The weakest honest declaration is chosen: marking `Open`, sight `Everyone`, AI ceiling `ReadWrite` (a plain number is public vocabulary; the field and the person narrow or widen). To be confirmed by the advisor with the first release.
- [ ] 25.12. Release 0.1.0 after the rows; the repo name is new (`fs-object-decimal-number`): the org repo and the allowed-sources line are made by their owners.
- [ ] 25.12. The land row compares `tests/data/cases.toml` with the kernel's `check-cases` file `decimal` on the MAIN of fs-kernel-types at that time (not a scratch copy).
- [ ] 25.12. Advisor card: the refusal word `TooLong` is new for this kind (the kernel type had no raw-input bound); confirm the word, and whether the kernel case file should name it.
- [ ] 25.12. Card for the owner of `fs-object`: `Object::make` applies no size bound before `Kind::check`; one contract-wide bound would cover every kind (these kinds bound their own input first).
- [ ] 25.12. The extra cases live in `tests/data/extra-cases.toml`, NOT in the byte-copied `tests/data/cases.toml` (the land row compares that file with the kernel's `check-cases` file on its main, so it must stay a byte copy). They run through the same checker (unit rows, `src/oracle_tests.rs`, with the code word) and through `Object::make` (oracle rows, `tests/oracle.rs`). Ask the owner of the kernel case file whether it should name `TooLong`; then the extra file folds into the shared one.
- [ ] 25.12. Lock against the index after fs-object 0.8.0 is indexed (the `Cargo.lock` is not changed in the 0.8.0 move).
