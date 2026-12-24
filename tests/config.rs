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
        ("[session]\nmode = \"custom\"", "the custom mode needs"),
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

#[test]
fn environment_variables_change_settings_over_the_file() {
    let file = Some("[session]\nduration = 60\nmode = \"oni\"\n[theme]\nquestion = \"large\"");
    for (name, value, want) in [
        ("ANZAN_SESSION__DURATION", "90", "duration = 90"),
        (
            "ANZAN_SESSION__DURATION",
            "18446744073709551615",
            "duration = 18446744073709551615",
        ),
        ("ANZAN_SESSION__SUBMIT", "enter", "submit = \"enter\""),
        ("ANZAN_SESSION", "{submit=enter}", "submit = \"enter\""),
        (
            "ANZAN_PROBLEMS__KINDS",
            "[add,bps]",
            "kinds = [\"add\", \"bps\"]",
        ),
        (
            "ANZAN_PROBLEMS__PERCENT__CHANGES",
            "[-30, 40]",
            "changes = [-30, 40]",
        ),
        ("ANZAN_SCORING__WRONG", "1", "wrong = 1.0"),
        ("ANZAN_SCORING__BY_SUBMIT", "false", "by_submit = false"),
        ("ANZAN_DRILL__FOCUS", "-2.5", "focus = -2.5"),
        ("ANZAN_DISPLAY__QUESTION", "plain", "question = \"plain\""),
    ] {
        let lines = changed(file, &[(name, value)]);
        assert!(
            lines.contains(&want.to_owned()),
            "{name}={value}: {lines:?}"
        );
        assert!(lines.contains(&"mode = \"oni\"".to_owned()), "{lines:?}");
    }
}

#[test]
fn a_refused_environment_variable_is_named() {
    for (name, value, want) in [
        (
            "ANZAN_SESSION__DURATON",
            "60",
            "unknown field: found `duraton`",
        ),
        (
            "ANZAN_SESION__DURATION",
            "60",
            "unknown field: found `sesion`",
        ),
        (
            "ANZAN_SESSION_DURATION",
            "60",
            "unknown field: found `session_duration`",
        ),
        (
            "ANZAN_THEME__QUESTION",
            "large",
            "unknown field: found `theme`",
        ),
        ("ANZAN_SESSION__DURATION", "", "expected u64"),
        ("ANZAN_SESSION__DURATION", "1m", "expected u64"),
        ("ANZAN_SESSION__DURATION", "-1", "expected u64"),
        ("ANZAN_SESSION__DURATION", "60.0", "expected u64"),
        ("ANZAN_SESSION", "60", "expected struct SessionConfig"),
        (
            "ANZAN_SESSION__MODE",
            "huge",
            "unknown variant: found `huge`",
        ),
        ("ANZAN_SESSION__MODE", "1", "expected enum Mode"),
        ("ANZAN_SESSION", "{mode=1}", "expected enum Mode"),
        ("ANZAN_PROBLEMS__KINDS", "add,sub", "expected a sequence"),
        ("ANZAN_PROBLEMS__KINDS", "[add,1]", "expected enum Kind"),
        (
            "ANZAN_PROBLEMS__KINDS",
            "[add,pow]",
            "unknown variant: found `pow`",
        ),
        ("ANZAN_PROBLEMS__ADD_SUB__LHS", "[9,2]", "is empty"),
        ("ANZAN_SESSION__DURATION", "0", "`session.duration` must be"),
        ("ANZAN_SCORING__SKIP", "-1", "`scoring` values must be"),
    ] {
        // Another variable, which is right, does not take the blame.
        let vars = [("ANZAN_DISPLAY__QUESTION", "plain"), (name, value)];
        let err = refusal(None, &vars, &["config", "show"]);
        assert!(
            err.contains(name) && err.contains(want),
            "{name}={value}: {err}"
        );
    }
}

#[test]
fn variables_that_are_not_settings_are_left_alone() {
    let vars = [
        ("ANZAN_SEED", "1"),
        ("ANZAN_VERSION", "0.3.1"),
        ("ANZAN_INSTALL_DIR", "/nowhere"),
    ];
    assert_eq!(show(None, &vars), show(None, &[]));
}

#[test]
fn flags_win_over_the_environment() {
    let vars = [("ANZAN_SESSION__DURATION", "60")];
    let err = refusal(None, &vars, &["--duration", "0"]);
    assert!(err.starts_with("error: in command-line flags: "), "{err}");
    let err = refusal(None, &vars, &["--submit", "enter"]);
    assert!(err.contains("terminal"), "{err}");
}
