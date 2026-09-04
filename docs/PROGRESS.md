# Progress

Current step: 00
Mode: PREPARE
Status: tests ready (red until learner implementation)

## Completed

- Standardized the project contract, package, binary, and CLI name as `rdb`.
- Added deterministic fixtures and cumulative external acceptance tests.
- Added documentation, CI, formatting, lint, and static-audit configuration.

## Current acceptance

- [x] Stage 00 integration tests prepared
- [x] Later-stage black-box tests prepared behind Cargo features
- [x] Fixtures generated reproducibly
- [x] `cargo fmt --all -- --check`
- [x] `cargo clippy --all-targets --all-features -- -D warnings`
- [x] `cargo test --all-targets --all-features --no-run`
- [ ] `cargo test --all-targets` (6 expected Step 00 failures: the learner-owned
  CLI currently exits 0 without output)

## Known limitations

- All learner-owned algorithms are intentionally unimplemented.
- Pure-function unit tests will be added beside each learner-chosen public API
  during that stage; the prepared suite currently fixes the external contract.

## Next step

Implement Step 00: CLI argument parsing and error behavior in `src/` without
starting Step 01.
