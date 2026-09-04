mod common;

use common::{USAGE, fixture, rdb, stderr, stdout};

#[test]
fn stage_00_no_arguments_prints_usage_to_stderr() {
    let output = rdb::<[&str; 0], _>([]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), USAGE);
}

#[test]
fn stage_00_database_without_command_is_a_usage_error() {
    let database = fixture("empty_4096.db");
    let output = rdb([database.as_os_str()]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), USAGE);
}

#[test]
fn stage_00_extra_argument_is_a_usage_error() {
    let database = fixture("empty_4096.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new(".dbinfo"),
        OsStr::new("extra"),
    ]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), USAGE);
}

#[test]
fn stage_00_empty_command_is_a_usage_error() {
    let database = fixture("empty_4096.db");
    let output = rdb([database.as_os_str(), OsStr::new("")]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), USAGE);
}

#[test]
fn stage_00_missing_file_is_a_runtime_error_without_a_panic() {
    let missing = common::project_root().join("fixtures/does-not-exist.db");
    let output = rdb([missing.as_os_str(), OsStr::new(".dbinfo")]);

    common::assert_runtime_error(&output);
    assert!(stderr(&output).contains("file not found"));
    assert!(stderr(&output).contains("does-not-exist.db"));
}

#[test]
fn stage_00_unknown_dot_command_has_a_stable_error() {
    let database = fixture("empty_4096.db");
    let output = rdb([database.as_os_str(), OsStr::new(".unknown")]);

    common::assert_runtime_error(&output);
    assert_eq!(stderr(&output), "error: unknown command: .unknown\n");
}

use std::ffi::OsStr;
