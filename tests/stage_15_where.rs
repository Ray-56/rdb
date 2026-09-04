#![cfg(feature = "stage-15")]

mod common;

use std::ffi::OsStr;

use common::{assert_runtime_error, assert_success, fixture, rdb, stderr, stdout};

#[test]
fn stage_15_filters_text_using_a_non_projected_column() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id, name FROM users WHERE country = 'SG'"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "1|Alice\n3|Carol\n4|Alice's friend\n");
}

#[test]
fn stage_15_filters_negative_integer_and_rowid_alias() {
    let database = fixture("rows_multi_page_512.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("select name from USERS where ID = -10;"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "negative-row\n");
}

#[test]
fn stage_15_doubled_quote_in_string_literal_is_unescaped() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id FROM users WHERE name = 'Alice''s friend'"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "4\n");
}

#[test]
fn stage_15_null_equals_null_matches_no_rows() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id FROM users WHERE age = NULL"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "");
}

#[test]
fn stage_15_text_comparison_is_case_sensitive() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id FROM users WHERE country = 'sg'"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "");
}

#[test]
fn stage_15_missing_filter_column_has_the_contract_error() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id FROM users WHERE missing = 1"),
    ]);

    assert_runtime_error(&output);
    assert_eq!(stderr(&output), "error: column not found: missing\n");
}

#[test]
fn stage_15_unsupported_operators_and_boolean_connectives_are_errors() {
    let database = fixture("one_table_1024.db");

    for sql in [
        "SELECT id FROM users WHERE id > 1",
        "SELECT id FROM users WHERE id = 1 AND country = 'SG'",
    ] {
        let output = rdb([database.as_os_str(), OsStr::new(sql)]);
        assert_runtime_error(&output);
        let message = stderr(&output).to_ascii_lowercase();
        assert!(
            message.contains("unsupported") || message.contains("syntax"),
            "unsupported syntax was not explained: {message:?}"
        );
    }
}
