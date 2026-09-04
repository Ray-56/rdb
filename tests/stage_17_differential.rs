#![cfg(feature = "stage-17")]

mod common;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::time::Duration;

use common::{assert_runtime_error, fixture, rdb_with_timeout};

fn assert_corrupt_database_is_rejected(
    fixture_name: &str,
    command: &str,
    mutate: impl FnOnce(&mut Vec<u8>),
) {
    let directory = tempfile::tempdir().expect("failed to create temp directory");
    let database = directory.path().join("corrupt.db");
    common::copy_fixture(fixture_name, &database);
    let mut bytes = fs::read(&database).expect("failed to read fixture copy");
    mutate(&mut bytes);
    fs::write(&database, bytes).expect("failed to write corrupt database");

    let output = rdb_with_timeout(
        [database.as_os_str(), OsStr::new(command)],
        Duration::from_secs(3),
    );
    assert_runtime_error(&output);
}

#[test]
fn stage_17_corrupt_headers_pages_and_cell_pointers_never_panic() {
    assert_corrupt_database_is_rejected("one_table_1024.db", ".tables", |bytes| {
        bytes.truncate(99);
    });
    assert_corrupt_database_is_rejected("one_table_1024.db", ".tables", |bytes| {
        bytes[0] ^= 0xFF;
    });
    assert_corrupt_database_is_rejected("one_table_1024.db", ".tables", |bytes| {
        bytes[100] = 0xFF;
    });
    assert_corrupt_database_is_rejected("one_table_1024.db", ".tables", |bytes| {
        bytes[108..110].copy_from_slice(&u16::MAX.to_be_bytes());
    });
}

#[test]
fn stage_17_btree_cycle_is_an_error_instead_of_an_infinite_loop() {
    let source = fixture("rows_multi_page_512.db");
    let root_page = {
        let connection = rusqlite::Connection::open(&source)
            .expect("failed to open multi-page fixture with SQLite");
        connection
            .query_row(
                "SELECT rootpage FROM sqlite_schema WHERE type = 'table' AND name = 'users'",
                [],
                |row| row.get::<_, u32>(0),
            )
            .expect("failed to find users root page")
    };

    assert_corrupt_database_is_rejected(
        "rows_multi_page_512.db",
        "SELECT COUNT(*) FROM users",
        |bytes| {
            let page_offset = (root_page as usize - 1) * 512;
            assert_eq!(
                bytes[page_offset], 0x05,
                "fixture root must be table interior"
            );
            bytes[page_offset + 8..page_offset + 12].copy_from_slice(&root_page.to_be_bytes());
        },
    );
}

#[cfg(feature = "oracle-tests")]
mod oracle {
    use std::collections::BTreeMap;

    use rusqlite::types::ValueRef;
    use rusqlite::{Connection, params};

    use super::*;
    use common::{assert_success, rdb, stdout};

    #[derive(Clone, Copy)]
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0
        }

        fn below(&mut self, upper: u64) -> u64 {
            self.next() % upper
        }
    }

    fn render_value(value: ValueRef<'_>) -> String {
        match value {
            ValueRef::Null => String::new(),
            ValueRef::Integer(value) => value.to_string(),
            ValueRef::Real(value) => value.to_string(),
            ValueRef::Text(value) => {
                String::from_utf8(value.to_vec()).expect("Oracle returned invalid UTF-8")
            }
            ValueRef::Blob(value) => value.iter().map(|byte| format!("{byte:02X}")).collect(),
        }
    }

    fn query_rows(connection: &Connection, sql: &str) -> Vec<String> {
        let mut statement = connection
            .prepare(sql)
            .unwrap_or_else(|error| panic!("failed to prepare Oracle SQL {sql:?}: {error}"));
        let column_count = statement.column_count();
        let mut rows = statement
            .query([])
            .unwrap_or_else(|error| panic!("failed to query Oracle SQL {sql:?}: {error}"));
        let mut rendered = Vec::new();
        while let Some(row) = rows
            .next()
            .unwrap_or_else(|error| panic!("failed to read Oracle row for {sql:?}: {error}"))
        {
            let columns = (0..column_count)
                .map(|index| {
                    render_value(row.get_ref(index).unwrap_or_else(|error| {
                        panic!("failed to read Oracle column {index} for {sql:?}: {error}")
                    }))
                })
                .collect::<Vec<_>>();
            rendered.push(columns.join("|"));
        }
        rendered
    }

    fn rdb_rows(database: &Path, sql: &str) -> Vec<String> {
        let output = rdb([database.as_os_str(), OsStr::new(sql)]);
        assert_success(&output);
        stdout(&output)
            .lines()
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>()
    }

    fn assert_query_matches_oracle(database: &Path, expected: &[String], sql: &str) {
        let mut actual = rdb_rows(database, sql);
        let mut expected = expected.to_vec();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "differential mismatch for SQL: {sql}");
    }

    fn create_random_database(
        path: &Path,
        seed: u64,
        page_size: usize,
    ) -> (Connection, String, String, String) {
        let mut random = Lcg(seed);
        let table = format!("t_{:x}", random.next());
        let value_column = format!("value_{:x}", random.next());
        let filter_column = format!("filter_{:x}", random.next());
        let connection = Connection::open(path).expect("failed to create Oracle database");
        connection
            .execute_batch(&format!(
                "PRAGMA page_size = {page_size};\
                 PRAGMA journal_mode = DELETE;\
                 CREATE TABLE {table} (\
                     id INTEGER PRIMARY KEY,\
                     {value_column} TEXT,\
                     {filter_column} INTEGER,\
                     score REAL,\
                     payload BLOB\
                 );\
                 CREATE INDEX {table}_filter_idx ON {table}({filter_column});"
            ))
            .expect("failed to create randomized schema");

        let row_count = 40 + random.below(40) as i64;
        for index in 0..row_count {
            let rowid = index * 5 - row_count * 2;
            let text = if index % 9 == 0 {
                format!("seed-{seed}-Alice's-{index}")
            } else {
                format!("seed-{seed}-value-{index}-世界")
            };
            let filter = (random.below(7) as i64) - 3;
            let score = index as f64 + 0.25;
            let payload = vec![index as u8, (index * 3) as u8, 0xFF];
            connection
                .execute(
                    &format!(
                        "INSERT INTO {table}(id, {value_column}, {filter_column}, score, payload) \
                         VALUES (?1, ?2, ?3, ?4, ?5)"
                    ),
                    params![rowid, text, filter, score, payload],
                )
                .expect("failed to insert randomized row");
        }
        (connection, table, value_column, filter_column)
    }

    #[test]
    fn stage_17_fixed_seed_queries_match_sqlite() {
        let cases = [
            (0x5EED_u64, 512_usize),
            (0xC0FFEE_u64, 1024_usize),
            (0xDEADBEEF_u64, 4096_usize),
        ];

        for (seed, page_size) in cases {
            let directory = tempfile::tempdir().expect("failed to create temp directory");
            let database = directory.path().join(format!("seed-{seed:x}.db"));
            let (connection, table, value_column, filter_column) =
                create_random_database(&database, seed, page_size);

            let sql_queries = [
                format!("SELECT COUNT(*) FROM {table}"),
                format!("SELECT {value_column} FROM {table}"),
                format!("SELECT id, {value_column}, score, payload FROM {table}"),
                format!("SELECT id, {value_column} FROM {table} WHERE {filter_column} = 2"),
            ];
            let expected = sql_queries
                .iter()
                .map(|sql| (sql.clone(), query_rows(&connection, sql)))
                .collect::<BTreeMap<_, _>>();
            drop(connection);

            for sql in sql_queries {
                assert_query_matches_oracle(&database, &expected[&sql], &sql);
            }
        }
    }
}
