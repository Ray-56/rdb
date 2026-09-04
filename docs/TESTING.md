# Testing guide

## Staged execution

Cargo features are cumulative. Enabling `stage-15` also enables all earlier
stage markers. External tests become active only when their capability first
exists:

| Feature | Newly active external acceptance |
|---|---|
| default / `stage-00` | Usage, exit codes, missing files, unknown commands |
| `stage-02` | SQLite header and page-size behavior |
| `stage-08` | Catalog-backed `.dbinfo` and `.tables` |
| `stage-09` | Multi-page table and schema traversal |
| `stage-13` | `COUNT(*)` |
| `stage-14` | Projection and value formatting |
| `stage-15` | Equality filtering and parser errors |
| `stage-16` | Overflow TEXT and BLOB |
| `stage-17` | Corruption safety; differential tests with `oracle-tests` |
| `stage-22` | VM-routed regressions and deterministic `EXPLAIN` |
| `stage-23` | Release metadata and source-policy audit |

Examples:

```bash
cargo test --features stage-08
cargo test --features stage-16
cargo test --features oracle-tests
```

## Test ownership

The checked-in tests own external behavior: process status, stdout, stderr,
SQLite compatibility, multi-page behavior, result formatting, corruption
safety, and deterministic EXPLAIN output.

When the learner introduces an internal API in a stage, its pure-logic unit
tests belong beside that module under `src/`. This avoids forcing an API design
before the learner reaches that step. The exhaustive required unit-test matrix
is defined in `HANDOFF.md`; adding those tests is test work, not permission for
an agent to fill in the learner-owned algorithm.

## Fixture invariants

- Fixtures are never mutated by tests.
- `scripts/generate_fixtures.py` deletes and recreates every database.
- Journal mode is `DELETE`; sidecar files are removed.
- SQL, page sizes, rowids, row order, and values are deterministic.

## Red tests in PREPARE mode

A newly prepared stage is intentionally red until its implementation exists.
A useful failure must identify an observable mismatch; it must not fail because
the test harness or fixture is broken.
