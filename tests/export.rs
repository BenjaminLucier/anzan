//! `anzan export -o`, run as a program on a history of its own.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

const ROW: &str = r#"{"ts":"2026-11-13T10:00:00Z","session":"s","kind":"add","lhs":47,"rhs":38,"question":"47 + 38","answer":"85","given":"85","correct":true,"ms":2140,"edits":1}
"#;

fn export(data: &Path, output: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anzan"))
        .env("ANZAN_DATA_DIR", data)
        .env("ANZAN_CONFIG", data.join("config.toml"))
        .args(["export", "-o"])
        .arg(output)
        .output()
        .unwrap()
}

#[test]
fn writes_the_file_and_replaces_an_earlier_export() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("attempts.jsonl"), ROW).unwrap();
    let output = dir.path().join("attempts.csv");
    for _ in 0..2 {
        assert!(export(dir.path(), &output).status.success());
        assert_eq!(fs::read_to_string(&output).unwrap().lines().count(), 2);
    }
}

#[test]
fn refuses_to_write_over_the_history() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["attempts.jsonl", "sessions.jsonl"] {
        let history = dir.path().join(name);
        fs::write(&history, ROW).unwrap();
        let out = export(dir.path(), &history);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert_eq!(fs::read_to_string(&history).unwrap(), ROW);
    }
}

#[test]
fn a_failed_export_leaves_the_earlier_one() {
    let dir = tempfile::tempdir().unwrap();
    // A folder where the history should be cannot be read as a file.
    fs::create_dir(dir.path().join("attempts.jsonl")).unwrap();
    let output = dir.path().join("attempts.csv");
    fs::write(&output, "an earlier export").unwrap();
    let out = export(dir.path(), &output);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(fs::read_to_string(&output).unwrap(), "an earlier export");
}
