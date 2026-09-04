#![cfg(feature = "stage-02")]

mod common;

use std::ffi::OsStr;
use std::fs;

use common::{assert_runtime_error, assert_success, fixture, rdb, stderr, stdout};

#[test]
fn stage_02_reads_512_1024_and_4096_byte_page_sizes() {
    for (fixture_name, expected) in [
        ("schema_multi_page_512.db", 512),
        ("one_table_1024.db", 1024),
        ("empty_4096.db", 4096),
    ] {
        let database = fixture(fixture_name);
        let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

        assert_success(&output);
        assert!(
            stdout(&output).starts_with(&format!("database page size: {expected}\n")),
            "unexpected .dbinfo output for {fixture_name}: {:?}",
            stdout(&output)
        );
    }
}

#[test]
fn stage_02_rejects_a_truncated_header_without_panicking() {
    let directory = tempfile::tempdir().expect("failed to create temp directory");
    let database = directory.path().join("truncated.db");
    fs::write(&database, b"SQLite format 3\0").expect("failed to write truncated database");

    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_runtime_error(&output);
    assert!(stderr(&output).to_ascii_lowercase().contains("header"));
}

#[test]
fn stage_02_rejects_an_invalid_magic_header() {
    let directory = tempfile::tempdir().expect("failed to create temp directory");
    let database = directory.path().join("bad-magic.db");
    common::copy_fixture("empty_4096.db", &database);
    let mut bytes = fs::read(&database).expect("failed to read fixture copy");
    bytes[0] = b'X';
    fs::write(&database, bytes).expect("failed to write fixture copy");

    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_runtime_error(&output);
    assert!(stderr(&output).contains("invalid SQLite database header"));
}

#[test]
fn stage_02_rejects_an_invalid_page_size() {
    let directory = tempfile::tempdir().expect("failed to create temp directory");
    let database = directory.path().join("bad-page-size.db");
    common::copy_fixture("empty_4096.db", &database);
    let mut bytes = fs::read(&database).expect("failed to read fixture copy");
    bytes[16..18].copy_from_slice(&1000_u16.to_be_bytes());
    fs::write(&database, bytes).expect("failed to write fixture copy");

    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_runtime_error(&output);
    assert!(stderr(&output).to_ascii_lowercase().contains("page size"));
}

#[test]
fn stage_02_reports_utf16_as_unsupported() {
    let directory = tempfile::tempdir().expect("failed to create temp directory");
    let database = directory.path().join("utf16.db");
    common::copy_fixture("empty_4096.db", &database);
    let mut bytes = fs::read(&database).expect("failed to read fixture copy");
    bytes[56..60].copy_from_slice(&2_u32.to_be_bytes());
    fs::write(&database, bytes).expect("failed to write fixture copy");

    let output = rdb([database.as_os_str(), OsStr::new(".dbinfo")]);

    assert_runtime_error(&output);
    assert!(stderr(&output).contains("UTF-16LE"));
}
