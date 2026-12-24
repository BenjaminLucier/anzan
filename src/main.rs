use std::{
    fs,
    io::{self, IsTerminal as _, Write as _},
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use anzan::{
    app::App,
    cli::{Cli, Command, ConfigCommand, Table},
    config::{self, Config, Question},
    export,
    history::History,
    store::{self, Store},
    theme::{self, INFO, WARN},
    ui::{self, QuestionSize},
};
use clap::Parser;
use figment::Figment;
use jiff::Timestamp;
use rand::{SeedableRng, rngs::StdRng};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run_command(cli) {
        Ok(()) => ExitCode::SUCCESS,
        // A closed pipe, as in `anzan export | head`, is not an error.
        Err(err) if is_broken_pipe(&err) => ExitCode::SUCCESS,
        Err(err) => {
            anstream::eprintln!("{} {err:#}", theme::paint(theme::BAD, "error:"));
            ExitCode::FAILURE
        }
    }
}

fn run_command(cli: Cli) -> Result<()> {
    let config_path = config::config_path()?;
    match cli.command {
        Some(Command::Config(command)) => run_config(&command, &config_path),
        Some(Command::Export { table, output }) => run_export(table, output.as_deref()),
        None => {
            let config = Config::load(&config_path, cli.session.layer())?;
            practice(config, &config_path, cli.session.is_set())
        }
    }
}

/// Whether `err` comes from writing to a pipe whose reader has gone.
fn is_broken_pipe(err: &anyhow::Error) -> bool {
    err.chain().any(|cause| {
        let io = cause.downcast_ref::<io::Error>().or_else(|| {
            match cause.downcast_ref::<csv::Error>().map(csv::Error::kind) {
                Some(csv::ErrorKind::Io(io)) => Some(io),
                _ => None,
            }
        });
        io.is_some_and(|io| io.kind() == io::ErrorKind::BrokenPipe)
    })
}

/// Random unless `$ANZAN_SEED` is set, in which case the same seed asks the same questions in the
/// same order (given the same settings and history). Used to record the README's demo, and handy
/// for reproducing a bug.
fn rng() -> Result<StdRng> {
    match std::env::var("ANZAN_SEED") {
        Ok(seed) => {
            let seed = seed
                .trim()
                .parse()
                .with_context(|| format!("ANZAN_SEED must be a whole number, not {seed:?}"))?;
            Ok(StdRng::seed_from_u64(seed))
        }
        Err(_) => Ok(rand::make_rng()),
    }
}

/// Opens the menu, or goes straight into a session if `start` is set.
fn practice(config: Config, config_path: &Path, start: bool) -> Result<()> {
    let data_dir = store::data_dir()?;
    let store = Store::new(data_dir.clone());
    let now = Instant::now();
    let history = History::load(&store)?;
    let config_note = if config_path.exists() {
        String::new()
    } else {
        " (none yet: anzan config init)".to_owned()
    };
    let paths = vec![
        ("config", format!("{}{config_note}", tilde(config_path))),
        ("history", tilde(&data_dir)),
    ];
    let question = config.display.question;
    let mut app = App::new(config, rng()?, now, Timestamp::now())
        .with_history(history)
        .with_paths(paths);
    if start {
        app = app.start_now(now);
    }
    let size = question_size(question);
    check_terminal()?;
    ratatui::run(|terminal| run(terminal, app, &store, size))
}

/// Fails where there is no terminal to draw on or to read keys from, which `ratatui::run` would
/// panic on. Standard input may be redirected: keys then come from the controlling terminal.
fn check_terminal() -> Result<()> {
    if !io::stdout().is_terminal() {
        bail!("practising needs a terminal, and standard output is not one");
    }
    event::poll(Duration::ZERO).context("practising needs a terminal to read keys from")?;
    Ok(())
}

/// Redraws after every key, and on each whole second while the clock runs. Saves whatever the app
/// records as soon as it is recorded, and deletes the history when the app says to.
fn run(
    terminal: &mut DefaultTerminal,
    mut app: App,
    store: &Store,
    size: QuestionSize,
) -> Result<()> {
    while !app.quit {
        app.tick(Instant::now());
        save(&mut app, store)?;
        terminal.draw(|frame| ui::render_at(&app, frame, size))?;
        let ready = match app.until_next_tick() {
            Some(timeout) => event::poll(timeout)?,
            None => true,
        };
        if ready && let Event::Key(key) = event::read()? {
            let now = Instant::now();
            app.sync_clock(now, Timestamp::now());
            app.handle_key(key, now);
        }
    }
    save(&mut app, store)
}

/// How to write the question in this terminal. A large question is drawn out of octants, which a
/// terminal shows only if its font has them or it draws block characters itself, as Ghostty and
/// Kitty do.
fn question_size(wanted: Question) -> QuestionSize {
    let draws_octants = || {
        let is = |name: &str, value: &str| std::env::var(name).is_ok_and(|v| v.contains(value));
        is("TERM_PROGRAM", "ghostty") || is("TERM", "ghostty") || is("TERM", "kitty")
    };
    match wanted {
        #[expect(
            clippy::match_same_arms,
            reason = "one arm per choice reads as the table it is"
        )]
        Question::Plain => QuestionSize::Plain,
        Question::Large => QuestionSize::Large,
        Question::Auto if draws_octants() => QuestionSize::Large,
        Question::Auto => QuestionSize::Plain,
    }
}

fn save(app: &mut App, store: &Store) -> Result<()> {
    app.drain_changes()
        .try_for_each(|change| store.apply(&change))
}

/// `path` with the home directory written as `~`, to keep it short.
fn tilde(path: &Path) -> String {
    match etcetera::home_dir()
        .ok()
        .and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned))
    {
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => path.display().to_string(),
    }
}

fn run_config(command: &ConfigCommand, path: &Path) -> Result<()> {
    let mut out = anstream::stdout().lock();
    match command {
        ConfigCommand::Path => writeln!(out, "{}", path.display())?,
        ConfigCommand::Init { force } => {
            if path.exists() && !*force {
                bail!(
                    "{} already exists; pass --force to overwrite it",
                    path.display()
                );
            }
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
            }
            fs::write(path, Config::TEMPLATE)
                .with_context(|| format!("writing {}", path.display()))?;
            anstream::eprintln!("wrote {}", theme::paint(INFO, path.display()));
        }
        ConfigCommand::Show => {
            let config = Config::load(path, Figment::new())?;
            write!(out, "{}", toml::to_string(&config)?)?;
        }
    }
    Ok(())
}

fn run_export(table: Table, output: Option<&Path>) -> Result<()> {
    let store = Store::new(store::data_dir()?);
    if let Some(path) = output
        && [store.attempts_path(), store.sessions_path()]
            .iter()
            .any(|history| is_same_file(history, path))
    {
        bail!(
            "{} is the practice history itself; export to another file",
            path.display()
        );
    }
    let skipped = match table {
        Table::Attempts => {
            let loaded = store.attempts()?;
            export::attempts(&loaded.rows, open_output(output)?)?;
            loaded.skipped
        }
        Table::Sessions => {
            let loaded = store.sessions()?;
            export::sessions(&loaded.rows, open_output(output)?)?;
            loaded.skipped
        }
    };
    if skipped > 0 {
        anstream::eprintln!(
            "{} skipped {skipped} damaged lines",
            theme::paint(WARN, "warning:")
        );
    }
    Ok(())
}

/// The file at `path`, emptied, or standard output. Open it only once there is something to write.
fn open_output(path: Option<&Path>) -> Result<Box<dyn io::Write>> {
    Ok(match path {
        Some(path) => Box::new(
            fs::File::create(path).with_context(|| format!("creating {}", path.display()))?,
        ),
        None => Box::new(io::stdout().lock()),
    })
}

/// Whether both paths lead to one file that exists.
fn is_same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}
