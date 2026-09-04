#![cfg(feature = "stage-23")]

mod common;

use std::fs;
use std::path::Path;

fn visit_rust_files(path: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(path).expect("failed to read source directory") {
        let entry = entry.expect("failed to read source entry");
        let path = entry.path();
        if path.is_dir() {
            visit_rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

#[test]
fn stage_23_package_version_is_0_1_0() {
    let cargo_toml = fs::read_to_string(common::project_root().join("Cargo.toml"))
        .expect("failed to read Cargo.toml");
    assert!(
        cargo_toml.contains("version = \"0.1.0\""),
        "release version must be 0.1.0"
    );
}

#[test]
fn stage_23_source_has_no_forbidden_constructs() {
    let mut rust_files = Vec::new();
    visit_rust_files(&common::project_root().join("src"), &mut rust_files);
    assert!(!rust_files.is_empty(), "src/ contains no Rust files");

    let forbidden = [
        (".unwrap(", "unwrap"),
        (".expect(", "expect"),
        ("todo!(", "todo"),
        ("unimplemented!(", "unimplemented"),
        ("rusqlite", "rusqlite"),
        ("libsqlite3", "libsqlite3"),
    ];
    for file in rust_files {
        let source = fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", file.display()));
        for (needle, label) in forbidden {
            assert!(
                !source.contains(needle),
                "forbidden {label} found in {}",
                file.display()
            );
        }
        assert!(
            !source.contains("unsafe {") && !source.contains("unsafe fn"),
            "forbidden unsafe code found in {}",
            file.display()
        );
        assert!(
            !source.contains("async fn") && !source.contains("async move"),
            "forbidden async code found in {}",
            file.display()
        );
    }
}

#[test]
fn stage_23_release_documentation_covers_the_required_topics() {
    let readme = fs::read_to_string(common::project_root().join("README.md"))
        .expect("failed to read README.md")
        .to_ascii_lowercase();
    for required in [
        "architecture",
        "supported interface",
        "fixtures",
        "tests",
        "limitations",
        "stage tags",
        "sqlite and turso",
        "not a production database",
    ] {
        assert!(readme.contains(required), "README is missing {required:?}");
    }

    for document in ["docs/ARCHITECTURE.md", "docs/LIMITATIONS.md"] {
        assert!(
            common::project_root().join(document).is_file(),
            "release document is missing: {document}"
        );
    }
}
