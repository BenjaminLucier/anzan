//! Loading the config, run as a program: which files load and what they set, which are refused and
//! what the refusal says.

use std::{
    fs,
    process::{Command, Output, Stdio},
};

/// Runs `anzan` with these arguments and environment variables on a config file holding `file`, or
/// on none.
fn anzan(file: Option<&str>, vars: &[(&str, &str)], args: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    if let Some(text) = file {
        fs::write(&path, text).unwrap();
    }
    Command::new(env!("CARGO_BIN_EXE_anzan"))
        .env("ANZAN_DATA_DIR", dir.path())
        .env("ANZAN_CONFIG", path)
        .envs(vars.iter().copied())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// What `anzan config show` prints.
fn show(file: Option<&str>, vars: &[(&str, &str)]) -> String {
    let out = anzan(file, vars, &["config", "show"]);
    assert!(out.status.success(), "{file:?} {vars:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The error these arguments end with, having printed nothing else.
fn refusal(file: Option<&str>, vars: &[(&str, &str)], args: &[&str]) -> String {
    let out = anzan(file, vars, args);
    assert_eq!(out.status.code(), Some(1), "{file:?} {vars:?}: {out:?}");
    assert_eq!(out.stdout, b"", "{file:?} {vars:?}");
    String::from_utf8(out.stderr).unwrap()
}

/// The lines of `config show` that a config changes, beside the defaults.
fn changed(file: Option<&str>, vars: &[(&str, &str)]) -> Vec<String> {
    let defaults = show(None, &[]);
    show(file, vars)
        .lines()
        .filter(|line| !defaults.lines().any(|default| default == *line))
        .map(str::to_owned)
        .collect()
}

#[test]
fn files_that_change_nothing() {
    let defaults = show(None, &[]);
    let template = include_str!("../src/default_config.toml");
    for file in [
        "",
        "[session]",
        template,
        &defaults,
        "[theme]\nname = \"dracula\"\nsince = 1979-05-27\nmore = { a = [1, 2.5] }",
    ] {
        assert_eq!(show(Some(file), &[]), defaults, "{file}");
    }
}

#[test]
fn files_that_change_settings() {
    for (file, want) in [
        ("[session]\nduration = 60", &["duration = 60"][..]),
        ("session.duration = 0x3c", &["duration = 60"]),
        ("\u{feff}[session]\r\nduration = 60\r\n", &["duration = 60"]),
        (
            "[session]\nduration = 18446744073709551615",
            &["duration = 18446744073709551615"],
        ),
        // TOML 1.1: line breaks and a trailing comma in an inline table, and `\x` escapes.
        (
            "session = {\n  duration = 60,\n  mode = \"\\x6fni\",\n}",
            &["duration = 60", "mode = \"oni\""],
        ),
        (
            "[session]\nsubmit = { enter = {} }",
            &["submit = \"enter\""],
        ),
        ("[scoring]\nwrong = 1", &["wrong = 1.0"]),
        (
            "[drill]\nsource = \"replay\"\nfocus = -2",
            &["source = \"replay\"", "focus = -2.0"],
        ),
        (
            "[theme]\nname = \"auto\"\nquestion = \"large\"",
            &["question = \"large\""],
        ),
        (
            "[theme]\nquestion = \"large\"\n[display]\nquestion = \"plain\"",
            &["question = \"plain\""],
        ),
        ("[theme]\nquestion = \"large\"\n[display]", &[]),
    ] {
        assert_eq!(changed(Some(file), &[]), want, "{file}");
    }
}

#[test]
fn refused_files_name_the_file_the_line_and_the_key() {
    for (file, line, want) in [
        ("[session]\nduraton = 60", 2, "unknown field `duraton`"),
        ("\n[sesion]", 2, "unknown field `sesion`"),
        ("[session]\nduration = -1", 2, "expected u64"),
        ("[session]\nduration = 60.0", 2, "expected u64"),
        ("[session]\nduration = \"60\"", 2, "expected u64"),
        ("[session]\nduration = 1979-05-27", 2, "expected u64"),
        ("[session]\nmode = \"huge\"", 2, "unknown variant `huge`"),
        ("[session]\nmode = 1", 2, "wanted string"),
        ("[problems]\nkinds = [\"add\", 1]", 2, "wanted string"),
        ("[problems.add_sub]\nlhs = [100, 2]", 2, "is empty"),
        (
            "[session]\nduration = 60\nduration = 70",
            3,
            "duplicate key",
        ),
        ("[session]\n[session]", 2, "duplicate key"),
        ("[theme]\nquestion = 1", 2, "wanted string"),
        (
            "[display]\nname = \"dracula\"",
            2,
            "unknown field `name`, expected `question`",
        ),
        ("x = [", 1, "unclosed array"),
    ] {
        let err = refusal(Some(file), &[], &["config", "show"]);
        assert!(err.starts_with("error: in "), "{err}");
        let place = format!("config.toml: TOML parse error at line {line}, column ");
        assert!(err.contains(&place) && err.contains(want), "{file}\n{err}");
        let source = file.lines().nth(line - 1).unwrap();
        assert!(err.contains(&format!("{line} | {source}\n")), "{err}");
    }
}

#[test]
fn refused_settings_name_the_file_and_the_key() {
    for (file, want) in [
        ("[session]\nduration = 0", "`session.duration` must be"),
        ("[session]\nmode = \"custom\"", "`source` or `focus`"),
        ("[drill]\nfocus = 11", "`drill.focus` must be"),
        ("[scoring]\nskip = inf", "`scoring` values must be"),
        ("[scoring]\nskip = nan", "`scoring` values must be"),
    ] {
        // A flag for the same setting does not excuse the file.
        for args in [
            &["config", "show"][..],
            &["--duration", "60", "--mode", "oni"],
        ] {
            let err = refusal(Some(file), &[], args);
            assert!(err.starts_with("error: in "), "{err}");
            assert!(err.contains(&format!("config.toml: {want}")), "{err}");
        }
    }
}

#[test]
fn flags_are_checked_after_the_file() {
    let err = refusal(None, &[], &["--duration", "0"]);
    assert_eq!(
        err,
        "error: in command-line flags: `session.duration` must be at least 1 second\n"
    );
    let err = refusal(
        Some("[drill]\nfocus = 1"),
        &[],
        &["--mode", "custom", "--duration", "9"],
    );
    assert!(err.contains("terminal"), "{err}");
}

#[test]
fn a_config_that_cannot_be_read_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let err = refusal(None, &[("ANZAN_CONFIG", path)], &["config", "show"]);
    assert!(
        err.starts_with(&format!("error: reading {path}: ")),
        "{err}"
    );
}

#[test]
fn a_broken_config_can_still_be_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "x = [").unwrap();
    let vars = [("ANZAN_CONFIG", path.to_str().unwrap())];
    let out = anzan(None, &vars, &["config", "path"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim_end(), vars[0].1);
    assert!(
        anzan(None, &vars, &["config", "init", "--force"])
            .status
            .success()
    );
    assert_eq!(show(None, &vars), show(None, &[]));
}
