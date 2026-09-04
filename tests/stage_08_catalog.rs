#![cfg(feature = "stage-08")]

mod common;

use std::ffi::OsStr;

use common::{assert_success, fixture, rdb, stdout};

#[test]
fn stage_08_empty_database_reports_zero_tables() {
    let database = fixture("empty_4096.db");
    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        "database page size: 4096\nnumber of tables: 0\n"
    );
}

#[test]
fn stage_08_empty_database_tables_command_prints_one_empty_line() {
    let database = fixture("empty_4096.db");
    let output = rdb([database.as_os_str(), OsStr::new(".tables")]);

    assert_success(&output);
    assert_eq!(stdout(&output), "\n");
}

#[test]
fn stage_08_filters_internal_objects_from_a_single_page_catalog() {
    let database = fixture("catalog_4096.db");

    let info = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);
    assert_success(&info);
    assert_eq!(
        stdout(&info),
        "database page size: 4096\nnumber of tables: 2\n"
    );

    let tables = rdb([database.as_os_str(), OsStr::new(".tables")]);
    assert_success(&tables);
    assert_eq!(stdout(&tables), "apples users\n");
    assert!(!stdout(&tables).contains("sqlite_sequence"));
    assert!(!stdout(&tables).contains("users_name_idx"));
    assert!(!stdout(&tables).contains("catalog_fixture_view"));
    assert!(!stdout(&tables).contains("catalog_fixture_trigger"));
}
