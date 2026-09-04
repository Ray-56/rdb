# Limitations

## Current repository state

The repository is in Step 00 PREPARE mode. Core implementation under `src/` is
intentionally empty, so the acceptance suite is expected to be red.

## Final course scope

Even after Step 23, `rdb` remains:

- read-only;
- single-process and synchronous;
- without transactions, rollback journals, WAL, MVCC, or file locking;
- without page caching, dirty pages, freelist handling, or B-Tree writes;
- without index-based query execution;
- unable to read UTF-16 databases or `WITHOUT ROWID` tables;
- without full SQLite type-affinity conversion;
- limited to the SQL grammar documented in `HANDOFF.md`;
- a learning project, not a production database.

Unsupported SQL includes writes, joins, ordering, grouping, limits, aliases,
subqueries, compound queries, and window functions.
