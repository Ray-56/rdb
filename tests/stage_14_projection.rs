#![cfg(feature = "stage-14")]

mod common;

use std::ffi::OsStr;

use common::{assert_runtime_error, assert_success, fixture, rdb, stderr, stdout};

#[test]
fn stage_14_projects_columns_in_query_order_and_uses_rowid_alias() {
    let database = fixture("one_table_1024.db");

    let id_then_name = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id, name FROM users"),
    ]);
    assert_success(&id_then_name);
    assert_eq!(
        stdout(&id_then_name),
        "1|Alice\n2|Bob\n3|Carol\n4|Alice's friend\n"
    );

    let name_then_id = rdb([
        database.as_os_str(),
        OsStr::new("SELECT name, id FROM users"),
    ]);
    assert_success(&name_then_id);
    assert_eq!(
        stdout(&name_then_id),
        "Alice|1\nBob|2\nCarol|3\nAlice's friend|4\n"
    );
}

#[test]
fn stage_14_star_uses_schema_order_and_formats_all_value_types() {
    let database = fixture("one_table_1024.db");
    let output = rdb([database.as_os_str(), OsStr::new("SELECT * FROM users")]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        concat!(
            "1|Alice|SG|30||1.5|0AFF\n",
            "2|Bob|US|41|Bobby|2.25|1020\n",
            "3|Carol|SG|-7||0|\n",
            "4|Alice's friend|SG||ally|-3.5|AB\n"
        )
    );
}

#[test]
fn stage_14_null_real_utf8_text_and_blob_have_stable_formatting() {
    let database = fixture("value_types_4096.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new(
            "SELECT id, null_value, integer_value, real_value, text_value, blob_value \
             FROM value_types",
        ),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), "7||-123456789|3.25|Hello, 世界|000AFF\n");
}

#[test]
fn stage_14_duplicate_projection_columns_are_not_deduplicated() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT id, id, NAME FROM users"),
    ]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "1|1|Alice\n2|2|Bob\n3|3|Carol\n4|4|Alice's friend\n"
    );
}

#[test]
fn stage_14_missing_projection_column_is_a_structured_error() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT nickname_that_does_not_exist FROM users"),
    ]);

    assert_runtime_error(&output);
    assert_eq!(
        stderr(&output),
        "error: column not found: nickname_that_does_not_exist\n"
    );
}
