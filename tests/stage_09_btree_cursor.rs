#![cfg(feature = "stage-09")]

mod common;

use std::ffi::OsStr;

use common::{assert_success, expected_schema_table_names, fixture, rdb, stdout};

#[test]
fn stage_09_multi_page_table_database_can_be_opened() {
    let database = fixture("rows_multi_page_512.db");
    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "database page size: 512\nnumber of tables: 1\n"
    );
}

#[test]
fn stage_09_multi_page_schema_has_no_missing_or_duplicate_tables() {
    let database = fixture("schema_multi_page_512.db");
    let output = rdb([database.as_os_str(), OsStr::new(".tables")]);

    assert_success(&output);
    let rendered = stdout(&output);
    let actual: Vec<&str> = rendered.trim_end().split(' ').collect();
    let expected = expected_schema_table_names();
    assert_eq!(actual.len(), expected.len());
    assert_eq!(
        actual,
        expected.iter().map(String::as_str).collect::<Vec<_>>()
    );
}
