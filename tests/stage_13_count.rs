#![cfg(feature = "stage-13")]

mod common;

use std::ffi::OsStr;

use common::{
    assert_runtime_error, assert_success, expected_multi_page_row_count, fixture, rdb, stderr,
    stdout,
};

#[test]
fn stage_13_counts_a_single_page_table() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT COUNT(*) FROM users"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "4\n");
}

#[test]
fn stage_13_table_lookup_and_keywords_are_ascii_case_insensitive() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("select count(*) from USERS;"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "4\n");
}

#[test]
fn stage_13_counts_only_leaf_rows_across_a_multi_page_table() {
    let database = fixture("rows_multi_page_512.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT COUNT(*) FROM users"),
    ]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        format!("{}\n", expected_multi_page_row_count())
    );
}

#[test]
fn stage_13_missing_table_is_a_structured_error() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT COUNT(*) FROM missing"),
    ]);

    assert_runtime_error(&output);
    assert_eq!(stderr(&output), "error: table not found: missing\n");
}

#[test]
fn stage_13_count_column_is_not_silently_accepted() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT COUNT(id) FROM users"),
    ]);

    assert_runtime_error(&output);
    let message = stderr(&output).to_ascii_lowercase();
    assert!(message.contains("count") || message.contains("syntax"));
}
