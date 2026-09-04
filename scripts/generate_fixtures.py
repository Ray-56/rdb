#!/usr/bin/env python3
"""Regenerate the deterministic SQLite fixtures used by rdb acceptance tests."""

from __future__ import annotations

import hashlib
import sqlite3
from pathlib import Path
from typing import Callable


ROOT = Path(__file__).resolve().parent.parent
FIXTURE_DIR = ROOT / "fixtures"


def remove_database_files(path: Path) -> None:
    for candidate in (path, Path(f"{path}-wal"), Path(f"{path}-shm"), Path(f"{path}-journal")):
        candidate.unlink(missing_ok=True)


def create_database(
    name: str,
    page_size: int,
    populate: Callable[[sqlite3.Connection], None],
) -> Path:
    path = FIXTURE_DIR / name
    remove_database_files(path)

    connection = sqlite3.connect(path)
    try:
        connection.execute(f"PRAGMA page_size = {page_size}")
        connection.execute("PRAGMA encoding = 'UTF-8'")
        connection.execute("PRAGMA auto_vacuum = NONE")
        connection.execute("PRAGMA journal_mode = DELETE")
        connection.execute("PRAGMA synchronous = OFF")
        populate(connection)
        connection.commit()
    finally:
        connection.close()

    for suffix in ("-wal", "-shm", "-journal"):
        Path(f"{path}{suffix}").unlink(missing_ok=True)

    with sqlite3.connect(f"file:{path}?mode=ro", uri=True) as check:
        actual_page_size = check.execute("PRAGMA page_size").fetchone()[0]
        integrity = check.execute("PRAGMA integrity_check").fetchone()[0]
    if actual_page_size != page_size:
        raise RuntimeError(
            f"{name}: expected page size {page_size}, got {actual_page_size}"
        )
    if integrity != "ok":
        raise RuntimeError(f"{name}: integrity check failed: {integrity}")

    return path


def populate_empty(connection: sqlite3.Connection) -> None:
    # Force SQLite to materialize page 1 while keeping sqlite_schema empty.
    connection.execute("VACUUM")


def populate_one_table(connection: sqlite3.Connection) -> None:
    connection.executescript(
        """
        CREATE TABLE users (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            country TEXT,
            age INTEGER,
            nickname TEXT,
            score REAL,
            payload BLOB
        );
        CREATE INDEX users_country_idx ON users(country);
        """
    )
    connection.executemany(
        """
        INSERT INTO users(id, name, country, age, nickname, score, payload)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        """,
        [
            (1, "Alice", "SG", 30, None, 1.5, bytes([0x0A, 0xFF])),
            (2, "Bob", "US", 41, "Bobby", 2.25, bytes([0x10, 0x20])),
            (3, "Carol", "SG", -7, "", 0.0, b""),
            (4, "Alice's friend", "SG", None, "ally", -3.5, bytes([0xAB])),
        ],
    )


def populate_catalog(connection: sqlite3.Connection) -> None:
    connection.executescript(
        """
        CREATE TABLE users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL
        );
        CREATE TABLE apples (
            id INTEGER PRIMARY KEY,
            color TEXT
        );
        CREATE INDEX users_name_idx ON users(name);
        CREATE VIEW catalog_fixture_view AS SELECT id FROM users;
        CREATE TRIGGER catalog_fixture_trigger
        AFTER INSERT ON apples BEGIN SELECT 1; END;
        """
    )


def populate_multi_page_schema(connection: sqlite3.Connection) -> None:
    for index in range(96):
        name = f"table_{index:03d}_with_a_deterministic_long_name"
        if index == 1:
            connection.execute(
                f'CREATE TABLE "{name}" '
                "(id INTEGER PRIMARY KEY AUTOINCREMENT, value TEXT)"
            )
        else:
            connection.execute(
                f'CREATE TABLE "{name}" '
                "(id INTEGER PRIMARY KEY, value TEXT, note TEXT)"
            )
    connection.execute(
        "CREATE INDEX schema_fixture_index "
        "ON table_000_with_a_deterministic_long_name(value)"
    )
    connection.execute(
        "CREATE VIEW schema_fixture_view AS "
        "SELECT id FROM table_000_with_a_deterministic_long_name"
    )
    connection.execute(
        "CREATE TRIGGER schema_fixture_trigger AFTER INSERT "
        "ON table_000_with_a_deterministic_long_name BEGIN SELECT 1; END"
    )


def populate_multi_page_rows(connection: sqlite3.Connection) -> None:
    connection.execute(
        """
        CREATE TABLE users (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            country TEXT,
            marker INTEGER
        )
        """
    )
    rows = [(-10, "negative-row", "SG", -10)]
    rows.extend(
        (
            rowid,
            f"user-{rowid:04d}-" + ("x" * 48),
            "SG" if rowid % 3 == 0 else "US",
            rowid * 7,
        )
        for rowid in range(1, 421)
        if rowid % 17 != 0
    )
    connection.executemany(
        "INSERT INTO users(id, name, country, marker) VALUES (?, ?, ?, ?)", rows
    )


def populate_value_types(connection: sqlite3.Connection) -> None:
    connection.execute(
        """
        CREATE TABLE value_types (
            id INTEGER PRIMARY KEY,
            null_value,
            integer_value INTEGER,
            real_value REAL,
            text_value TEXT,
            blob_value BLOB
        )
        """
    )
    connection.execute(
        """
        INSERT INTO value_types(
            id, null_value, integer_value, real_value, text_value, blob_value
        ) VALUES (?, ?, ?, ?, ?, ?)
        """,
        (7, None, -123456789, 3.25, "Hello, 世界", bytes([0x00, 0x0A, 0xFF])),
    )


def overflow_text() -> str:
    return "rdb-overflow:" + ("0123456789abcdef" * 320)


def overflow_blob() -> bytes:
    return bytes(range(256)) * 20


def populate_overflow(connection: sqlite3.Connection) -> None:
    connection.execute(
        "CREATE TABLE documents "
        "(id INTEGER PRIMARY KEY, body TEXT NOT NULL, data BLOB NOT NULL)"
    )
    connection.execute(
        "INSERT INTO documents(id, body, data) VALUES (?, ?, ?)",
        (1, overflow_text(), overflow_blob()),
    )


def describe(path: Path) -> str:
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    with sqlite3.connect(f"file:{path}?mode=ro", uri=True) as connection:
        page_size = connection.execute("PRAGMA page_size").fetchone()[0]
        page_count = connection.execute("PRAGMA page_count").fetchone()[0]
        user_tables = connection.execute(
            """
            SELECT count(*)
            FROM sqlite_schema
            WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
            """
        ).fetchone()[0]
    return (
        f"{path.name}\tpage_size={page_size}\tpages={page_count}"
        f"\tuser_tables={user_tables}\tsha256={digest}"
    )


def main() -> None:
    FIXTURE_DIR.mkdir(parents=True, exist_ok=True)
    specifications = [
        ("empty_4096.db", 4096, populate_empty),
        ("one_table_1024.db", 1024, populate_one_table),
        ("catalog_4096.db", 4096, populate_catalog),
        ("schema_multi_page_512.db", 512, populate_multi_page_schema),
        ("rows_multi_page_512.db", 512, populate_multi_page_rows),
        ("value_types_4096.db", 4096, populate_value_types),
        ("overflow_512.db", 512, populate_overflow),
    ]
    paths = [create_database(*specification) for specification in specifications]
    descriptions = [describe(path) for path in paths]
    manifest = "# Generated by scripts/generate_fixtures.py\n" + "\n".join(descriptions) + "\n"
    (FIXTURE_DIR / "MANIFEST.txt").write_text(manifest, encoding="utf-8")
    print(manifest, end="")


if __name__ == "__main__":
    main()
