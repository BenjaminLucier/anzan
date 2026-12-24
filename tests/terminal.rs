//! Practising without a terminal, as in a script or a pipeline.

use std::process::{Command, Stdio};

#[test]
fn without_a_terminal_it_says_so_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_anzan"))
        .env("ANZAN_DATA_DIR", dir.path())
        .env("ANZAN_CONFIG", dir.path().join("config.toml"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(stderr.starts_with("error: "), "{stderr}");
    assert!(stderr.contains("terminal"), "{stderr}");
    assert_eq!(out.stdout, b"");
}
