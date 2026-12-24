//! User configuration: the defaults, then `config.toml`, then environment variables, then
//! command-line flags, each overriding the ones before.
//!
//! Every field has a default, so a config file only needs the settings it changes. Unknown keys are
//! errors, so a typo cannot be silently ignored, with one exception: the `[theme]` section of
//! earlier versions still loads. Its colour settings are ignored, since the terminal's own colours
//! are the theme now, and its `question` setting moved to `[display]`.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail};
use etcetera::BaseStrategy;
use figment::{
    Figment,
    providers::{Env, Serialized},
};
use serde::{Deserialize, Serialize};

use crate::{
    drill::{DrillConfig, Mode},
    generate::Settings,
    stats::Scoring,
};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub session: SessionConfig,
    pub problems: Settings,
    pub drill: DrillConfig,
    pub scoring: Scoring,
    pub display: DisplayConfig,
}

/// The config file as written, which may still hold an earlier version's `[theme]` section.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfigFile {
    session: SessionConfig,
    problems: Settings,
    drill: DrillConfig,
    scoring: Scoring,
    display: Option<DisplayConfig>,
    theme: Option<LegacyTheme>,
}

impl Default for ConfigFile {
    fn default() -> Self {
        let config = Config::default();
        Self {
            session: config.session,
            problems: config.problems,
            drill: config.drill,
            scoring: config.scoring,
            display: None,
            theme: None,
        }
    }
}

impl From<ConfigFile> for Config {
    fn from(file: ConfigFile) -> Self {
        let legacy = file
            .theme
            .and_then(|theme| theme.question)
            .map(|question| DisplayConfig { question });
        Self {
            session: file.session,
            problems: file.problems,
            drill: file.drill,
            scoring: file.scoring,
            display: file.display.or(legacy).unwrap_or_default(),
        }
    }
}

/// The `[theme]` section of versions up to 0.2, accepted so their config files still load. The
/// colour settings are ignored; `question` applies unless `[display]` is there too.
#[derive(Deserialize)]
struct LegacyTheme {
    question: Option<Question>,
    #[serde(flatten)]
    _ignored: toml::Table,
}

/// The `[display]` section: how things are drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DisplayConfig {
    pub question: Question,
}

/// How large to write the question on the practice screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Question {
    /// Large where the terminal is known to show the characters it is drawn with.
    #[default]
    Auto,
    /// The size of everything else.
    Plain,
    /// Large, whether or not the terminal is known to manage it.
    Large,
}

/// The `[session]` section: how the next session runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SessionConfig {
    /// Length of a session, in seconds.
    pub duration: u64,
    pub submit: Submit,
    pub mode: Mode,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            duration: 120,
            submit: Submit::Auto,
            mode: Mode::Jiyu,
        }
    }
}

/// How an answer is handed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Submit {
    /// As soon as what is typed is correct, without pressing Enter. A wrong answer is never final,
    /// only slow; Enter still submits one on purpose.
    #[default]
    Auto,
    /// Only on Enter, so a wrong answer counts as wrong.
    Enter,
}

impl Submit {
    pub fn name(self) -> &'static str {
        match self {
            Submit::Auto => "auto",
            Submit::Enter => "enter",
        }
    }

    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Submit::Auto => Submit::Enter,
            Submit::Enter => Submit::Auto,
        }
    }
}

impl std::str::FromStr for Submit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [Submit::Auto, Submit::Enter]
            .into_iter()
            .find(|m| m.name() == s)
            .ok_or_else(|| format!("unknown submit mode `{s}`: expected auto or enter"))
    }
}

impl SessionConfig {
    pub fn duration(&self) -> Duration {
        Duration::from_secs(self.duration)
    }
}

/// What the names of the environment variables that change settings start with. Two underscores
/// separate a section from its key: `ANZAN_SESSION__DURATION`.
const ENV_PREFIX: &str = "ANZAN_";

/// The variables that start with `ENV_PREFIX` but are not settings: the ones `config_path`,
/// `store::data_dir` and the seed read, and the ones that tell the installer what to install.
const NOT_SETTINGS: [&str; 5] = ["config", "data_dir", "seed", "version", "install_dir"];

impl Config {
    /// A commented config file holding the defaults, for `anzan config init`.
    pub const TEMPLATE: &str = include_str!("default_config.toml");

    /// The settings in effect: the file at `path` if there is one, the environment, then `flags`.
    pub fn load(path: &Path, flags: Figment) -> Result<Self> {
        let config = Self::from_file(path)?.with_env()?;
        let config: Self = Figment::from(Serialized::defaults(config))
            .merge(flags)
            .extract()
            .context("in command-line flags")?;
        config.validate().context("in command-line flags")?;
        Ok(config)
    }

    /// Reads the config at `path`, or returns the defaults if there is no file there.
    fn from_file(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).with_context(|| format!("in {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    /// The config in a file holding `text`. Not figment's own TOML layer: that reads an older TOML
    /// than this crate accepts, and its errors do not say which line is wrong.
    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str::<ConfigFile>(text)?.into();
        config.validate()?;
        Ok(config)
    }

    fn with_env(self) -> Result<Self> {
        let env = Env::prefixed(ENV_PREFIX).split("__").ignore(&NOT_SETTINGS);
        let config: Self = Figment::from(Serialized::defaults(self))
            .merge(env.clone())
            .extract()
            .map_err(|err| {
                let culprit = env
                    .iter()
                    .map(|(key, _)| key.into_string())
                    .find(|key| key.split('.').zip(&err.path).all(|(a, b)| a == b));
                match culprit {
                    Some(key) => anyhow!("in {}: {}", variable(&key), err.kind),
                    None => err.into(),
                }
            })?;
        config.validate().with_context(|| {
            let variables: Vec<_> = env.iter().map(|(key, _)| variable(key.as_str())).collect();
            format!("in the environment ({})", variables.join(", "))
        })?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if self.session.duration == 0 {
            bail!("`session.duration` must be at least 1 second");
        }
        self.problems.validate().map_err(anyhow::Error::msg)?;
        self.drill.validate().map_err(anyhow::Error::msg)?;
        if self.session.mode == Mode::Custom && self.drill.custom().is_none() {
            bail!("the custom mode needs `source` or `focus` set in the [drill] section");
        }
        self.scoring.validate().map_err(anyhow::Error::msg)
    }
}

/// The environment variable that sets `key`, such as `session.duration`.
fn variable(key: &str) -> String {
    format!(
        "{ENV_PREFIX}{}",
        key.replace('.', "__").to_ascii_uppercase()
    )
}

/// `$ANZAN_CONFIG` if set, otherwise `$XDG_CONFIG_HOME/anzan/config.toml`. XDG paths are used on
/// macOS too, as most command-line tools do.
pub fn config_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("ANZAN_CONFIG") {
        return Ok(path.into());
    }
    let dirs = etcetera::choose_base_strategy().context("finding the home directory")?;
    Ok(dirs.config_dir().join("anzan").join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generate::Range, problem::Kind};

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(Config::parse("").unwrap(), Config::default());
    }

    #[test]
    fn partial_override_keeps_other_defaults() {
        let config = Config::parse(
            "
            [session]
            duration = 60

            [problems]
            kinds = ['add', 'sub']

            [problems.add_sub]
            lhs = [10, 99]
            ",
        )
        .unwrap();
        let defaults = Config::default();
        assert_eq!(config.session.duration, 60);
        assert_eq!(config.problems.kinds, [Kind::Add, Kind::Sub]);
        assert_eq!(config.problems.add_sub.lhs, Range::new(10, 99));
        assert_eq!(config.problems.add_sub.rhs, defaults.problems.add_sub.rhs);
        assert_eq!(config.problems.mul_div, defaults.problems.mul_div);
    }

    #[test]
    fn rejects_typos() {
        let err = Config::parse("[session]\nduraton = 60").unwrap_err();
        assert!(err.to_string().contains("duraton"), "{err}");
    }

    #[test]
    fn rejects_empty_ranges() {
        let err = Config::parse("[problems.add_sub]\nlhs = [100, 2]").unwrap_err();
        assert!(err.to_string().contains("empty"), "{err}");
    }

    #[test]
    fn rejects_impossible_settings() {
        assert!(Config::parse("[problems]\nkinds = []").is_err());
        assert!(Config::parse("[session]\nduration = 0").is_err());
    }

    #[test]
    fn missing_file_gives_defaults() {
        let config = Config::from_file(Path::new("/nonexistent/anzan/config.toml")).unwrap();
        assert_eq!(config, Config::default());
    }

    #[test]
    fn template_holds_the_defaults() {
        assert_eq!(Config::parse(Config::TEMPLATE).unwrap(), Config::default());
    }

    #[test]
    fn an_old_theme_section_still_loads() {
        let config = Config::parse(
            r#"
            [theme]
            name = "auto"
            light = "catppuccin-latte"
            dark = "dracula"
            "#,
        )
        .unwrap();
        assert_eq!(config, Config::default(), "the colour settings are ignored");
        let config = Config::parse("[theme]\nname = \"dracula\"\nquestion = \"large\"").unwrap();
        assert_eq!(
            config.display.question,
            Question::Large,
            "question moved to [display]"
        );
        let config =
            Config::parse("[theme]\nquestion = \"large\"\n[display]\nquestion = \"plain\"")
                .unwrap();
        assert_eq!(config.display.question, Question::Plain, "[display] wins");
        assert!(Config::parse("[display]\nname = \"dracula\"").is_err());
    }

    #[test]
    fn round_trips_through_toml() {
        let text = toml::to_string(&Config::default()).unwrap();
        assert_eq!(Config::parse(&text).unwrap(), Config::default());
    }
}
