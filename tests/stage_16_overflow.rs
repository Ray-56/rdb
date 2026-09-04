#![cfg(feature = "stage-16")]

mod common;

use std::ffi::OsStr;

use common::{
    assert_success, expected_overflow_blob_hex, expected_overflow_text, fixture, rdb, stdout,
};

#[test]
fn stage_16_reassembles_text_across_multiple_overflow_pages() {
    let database = fixture("overflow_512.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT body FROM documents WHERE id = 1"),
    ]);

    assert_success(&output);
    assert_eq!(stdout(&output), format!("{}\n", expected_overflow_text()));
}

#[test]
fn stage_16_reassembles_and_formats_a_large_blob() {
    let database = fixture("overflow_512.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("SELECT data FROM documents WHERE id = 1"),
    ]);

    assert_success(&output);
    assert_eq!(
        stdout(&output),
        format!("{}\n", expected_overflow_blob_hex())
    );
}
