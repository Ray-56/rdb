#![cfg(feature = "stage-22")]

mod common;

use std::ffi::OsStr;

use common::{assert_runtime_error, assert_success, fixture, rdb, stderr, stdout};

#[derive(Debug)]
struct ExplainRow {
    address: usize,
    opcode: String,
    p1: String,
    p2: String,
    p3: String,
    p4: String,
}

fn explain(sql: &str) -> Vec<ExplainRow> {
    let database = fixture("one_table_1024.db");
    let output = rdb([database.as_os_str(), OsStr::new(sql)]);
    assert_success(&output);

    stdout(&output)
        .lines()
        .map(|line| {
            let fields = line.split('|').collect::<Vec<_>>();
            assert_eq!(
                fields.len(),
                6,
                "EXPLAIN row must have addr|opcode|p1|p2|p3|p4: {line:?}"
            );
            ExplainRow {
                address: fields[0]
                    .parse()
                    .unwrap_or_else(|error| panic!("invalid EXPLAIN address {line:?}: {error}")),
                opcode: fields[1].to_owned(),
                p1: fields[2].to_owned(),
                p2: fields[3].to_owned(),
                p3: fields[4].to_owned(),
                p4: fields[5].to_owned(),
            }
        })
        .collect()
}

#[test]
fn stage_22_explain_addresses_are_contiguous_and_operands_are_stable() {
    let sql = "EXPLAIN SELECT id, name FROM users WHERE country = 'SG'";
    let first_output = {
        let database = fixture("one_table_1024.db");
        rdb([database.as_os_str(), OsStr::new(sql)])
    };
    let second_output = {
        let database = fixture("one_table_1024.db");
        rdb([database.as_os_str(), OsStr::new(sql)])
    };
    assert_success(&first_output);
    assert_success(&second_output);
    assert_eq!(stdout(&first_output), stdout(&second_output));

    let rows = explain(sql);
    assert!(!rows.is_empty(), "EXPLAIN returned no instructions");
    for (expected_address, row) in rows.iter().enumerate() {
        assert_eq!(row.address, expected_address);
        assert!(!row.opcode.is_empty());
        for operand in [&row.p1, &row.p2, &row.p3] {
            assert!(
                operand.is_empty() || operand.parse::<i64>().is_ok(),
                "numeric EXPLAIN operand was unstable: {row:?}"
            );
        }
        assert!(!row.p4.contains('\n'));
    }
    assert_eq!(rows.last().map(|row| row.opcode.as_str()), Some("Halt"));
}

#[test]
fn stage_22_where_literal_is_initialized_once_outside_the_scan_loop() {
    let rows = explain("EXPLAIN SELECT id FROM users WHERE country = 'SG'");
    let string_addresses = rows
        .iter()
        .filter(|row| row.opcode == "String")
        .map(|row| row.address)
        .collect::<Vec<_>>();
    assert_eq!(
        string_addresses.len(),
        1,
        "literal must be initialized once"
    );

    let column_address = rows
        .iter()
        .find(|row| row.opcode == "Column")
        .map(|row| row.address)
        .expect("WHERE program did not contain Column");
    assert!(string_addresses[0] < column_address);

    let next = rows
        .iter()
        .find(|row| row.opcode == "Next")
        .expect("WHERE program did not contain Next");
    let loop_target = next
        .p2
        .parse::<usize>()
        .expect("Next p2 was not a jump address");
    assert!(loop_target > string_addresses[0]);
}

#[test]
fn stage_22_explain_displays_program_instead_of_executing_it() {
    let rows = explain("EXPLAIN SELECT COUNT(*) FROM users");
    assert!(rows.len() > 1);
    assert!(rows.iter().any(|row| row.opcode == "ResultRow"));
    assert!(rows.iter().any(|row| row.opcode == "Halt"));
}

#[test]
fn stage_22_explain_resolves_catalog_errors() {
    let database = fixture("one_table_1024.db");
    let output = rdb([
        database.as_os_str(),
        OsStr::new("EXPLAIN SELECT id FROM missing"),
    ]);

    assert_runtime_error(&output);
    assert_eq!(stderr(&output), "error: table not found: missing\n");
}
