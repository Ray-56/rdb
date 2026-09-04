# rdb

`rdb` is a learning-oriented, read-only SQLite 3 file reader written in pure
Rust. It grows one concept at a time from safe byte parsing to a small,
Turso-inspired register virtual machine. It is not a production database.

The learner writes all core implementation. The repository already contains
the external acceptance suite, deterministic SQLite fixtures, quality gates,
and the staged course contract.

## Milestones

- Step 15: read real SQLite files and execute the supported read-only SQL.
- Step 22: compile that SQL into bytecode and execute it with a mini VDBE.
- Step 23: complete the `0.1.0` release audit.

## Supported interface at the final milestone

```console
rdb sample.db .dbinfo
rdb sample.db .tables
rdb sample.db "SELECT COUNT(*) FROM users"
rdb sample.db "SELECT id, name FROM users"
rdb sample.db "SELECT id, name FROM users WHERE country = 'SG'"
rdb sample.db "EXPLAIN SELECT id, name FROM users"
```

The SQL subset is deliberately small: `COUNT(*)`, `*` or named-column
projection, one table, and an optional equality predicate against an integer,
text, or `NULL` literal.

## Architecture target

```text
CLI -> Lexer -> Parser -> Compiler -> VM -> Catalog -> B-Tree Cursor
    -> Record Decoder -> Pager -> SQLite file
```

See [HANDOFF.md](HANDOFF.md) for the staged specification and
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for module boundaries.

## Fixtures

Regenerate every committed database fixture deterministically with:

```bash
python3 scripts/generate_fixtures.py
```

The generator uses only Python's standard-library `sqlite3` module, fixes page
sizes and data, disables WAL, and removes SQLite sidecar files.

## Tests

The default test run exercises the current Step 00 contract. Later acceptance
files are feature-gated and cumulative:

```bash
cargo test --all-targets
cargo test --features stage-15
cargo test --features stage-22
cargo test --features oracle-tests
```

Run the full non-runtime validation with:

```bash
scripts/verify.sh
```

In PREPARE mode, current-stage acceptance failures are intentional: they are
the red tests the learner's implementation must turn green.

## Deliberate limitations

The course does not implement writes, transactions, WAL, locking, index-based
execution, UTF-16 databases, `WITHOUT ROWID`, complete type affinity, or the
full SQL standard. See [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

## Stage tags

Recommended milestones are `mvp-readonly` after Step 15,
`readonly-hardened` after Step 17, `mini-vdbe` after Step 22, and `v0.1.0`
after Step 23. Tags are created only after their acceptance gates pass.

## Relationship to SQLite and Turso

`rdb` consumes the documented SQLite database file format and borrows the
high-level compiler/VDBE learning model associated with SQLite and Turso. It
does not embed, wrap, or copy either database engine.
