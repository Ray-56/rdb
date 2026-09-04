#![allow(dead_code)]

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use wait_timeout::ChildExt;

pub const USAGE: &str = "usage: rdb <database-file> <command-or-sql>\n";

pub fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn fixture(name: &str) -> PathBuf {
    let path = project_root().join("fixtures").join(name);
    assert!(path.is_file(), "fixture does not exist: {}", path.display());
    path
}

pub fn rdb<I, S>(arguments: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    Command::new(env!("CARGO_BIN_EXE_rdb"))
        .args(arguments)
        .output()
        .expect("failed to execute the rdb binary")
}

pub fn rdb_with_timeout<I, S>(arguments: I, timeout: Duration) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut child = Command::new(env!("CARGO_BIN_EXE_rdb"))
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to execute the rdb binary");

    if child
        .wait_timeout(timeout)
        .expect("failed while waiting for rdb")
        .is_none()
    {
        child.kill().expect("failed to kill a hung rdb process");
        let output = child
            .wait_with_output()
            .expect("failed to collect output from hung rdb process");
        panic!(
            "rdb did not terminate within {timeout:?}; stdout={:?}; stderr={:?}",
            stdout(&output),
            stderr(&output)
        );
    }

    child
        .wait_with_output()
        .expect("failed to collect output from rdb")
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout was not valid UTF-8")
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr was not valid UTF-8")
}

pub fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "expected success; status={:?}; stdout={:?}; stderr={:?}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
    assert_eq!(stderr(output), "", "successful command wrote to stderr");
}

pub fn assert_runtime_error(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(1),
        "runtime errors must exit 1; stdout={:?}; stderr={:?}",
        stdout(output),
        stderr(output)
    );
    assert_eq!(stdout(output), "", "runtime error wrote to stdout");
    let error = stderr(output);
    assert!(
        error.starts_with("error: "),
        "runtime error did not use the error prefix: {error:?}"
    );
    assert_no_panic_text(&error);
}

pub fn assert_no_panic_text(text: &str) {
    let lower = text.to_ascii_lowercase();
    assert!(!lower.contains("panicked"), "process panicked: {text}");
    assert!(
        !lower.contains("backtrace"),
        "process leaked a backtrace: {text}"
    );
}

pub fn copy_fixture(name: &str, destination: &Path) {
    fs::copy(fixture(name), destination).unwrap_or_else(|error| {
        panic!(
            "failed to copy fixture {name} to {}: {error}",
            destination.display()
        )
    });
}

pub fn expected_schema_table_names() -> Vec<String> {
    (0..96)
        .map(|index| format!("table_{index:03}_with_a_deterministic_long_name"))
        .collect()
}

pub fn expected_multi_page_row_count() -> usize {
    1 + (1..=420).filter(|rowid| rowid % 17 != 0).count()
}

pub fn expected_overflow_text() -> String {
    format!("rdb-overflow:{}", "0123456789abcdef".repeat(320))
}

pub fn expected_overflow_blob_hex() -> String {
    let bytes: Vec<u8> = (0_u8..=255).cycle().take(256 * 20).collect();
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}
