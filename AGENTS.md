# AGENTS.md

## Source of truth

Read `HANDOFF.md` before making changes. The current step and mode are defined
in `docs/PROGRESS.md`.

The product, Cargo package, binary, command examples, and user-facing Usage text
are named `rdb`. No alternate product or command name may be introduced.

## Ownership boundary

The learner owns all core implementation under `src/`.

In PREPARE mode, agents may create tests, fixtures, minimal compile-only
interfaces, configuration, and documentation, but must not implement the core
algorithm. Do not replace intentionally empty learner-owned code merely to make
acceptance tests green.

## Scope

Work on exactly one implementation step at a time. Do not implement
functionality belonging to later steps or create speculative abstractions for
future features.

## Modes

- PREPARE: create tests, fixtures, interfaces, and documentation, but do not
  implement the core algorithm.
- VERIFY: review and test the learner's implementation; do not modify core code
  unless explicitly requested.
- IMPLEMENT: implement exactly the current step, tests first.

## Required gates

Before reporting implementation completion, run:

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets`

Run `cargo test --features oracle-tests` when Stage 17 is active.

## Production restrictions

Code under `src/` must not use:

- `rusqlite` or `libsqlite3-sys`
- a complete SQL parser or SQLite file parsing library
- Turso/libSQL implementation code
- `unsafe`, `async`, `unwrap`, `expect`, `todo`, or `unimplemented`

## Architecture

- Pager does not know SQL.
- SQL modules do not read files.
- CLI does not parse pages.
- Compiler does not execute queries.
- VM does not parse SQL.
- Cursor is the boundary between VM and B-Tree.
- Shared SQL/storage values belong in `value.rs`.

## Testing

Tests are cumulative. Enable the current stage with its Cargo feature, for
example `cargo test --features stage-15`.

Never weaken or remove a previous test to make a new implementation pass.
Malformed input must return a structured error and must not panic.

## Reporting

Use the completion report format defined in `HANDOFF.md`. Always state whether
future-step functionality was introduced.
