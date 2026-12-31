//! Carries messages between the marker and one engine. It knows no chess.
#![forbid(unsafe_code)]

mod board;
mod config;
mod conn;
mod link;
mod notation;
mod pattern;
mod runcopy;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use config::{Config, Connection as Kind};
use conn::{Connection, Go};
use link::{Link, Stop};
use runcopy::RunCopy;

const USAGE: &str = "usage: driver <engine-file> --dir <folder> [--no-isolate]
  [--ro <folder>]... [--path <folder>]... [--setenv NAME=VALUE]... [--timeout <seconds>]
  [--memory <MB>] [--answer-limit <seconds>]";

struct Options {
    file: PathBuf,
    dir: PathBuf,
    isolate: bool,
    /// Options that go to isolate.sh unchanged.
    extra: Vec<String>,
    path: Vec<String>,
    env: Vec<(String, String)>,
    timeout: String,
    /// Replaces the memory limit of the engine file.
    memory: Option<String>,
    /// The whole time for an answer that follows a ruling.
    answer_limit: Duration,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let (mut file, mut dir) = (None, None);
    let mut found = Options {
        file: PathBuf::new(),
        dir: PathBuf::new(),
        isolate: true,
        extra: Vec::new(),
        path: Vec::new(),
        env: Vec::new(),
        timeout: "3600".into(),
        memory: None,
        answer_limit: Duration::from_secs(60),
    };
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--dir" => dir = Some(PathBuf::from(value()?)),
            "--no-isolate" => found.isolate = false,
            "--ro" => found.extra.extend(["--ro".into(), value()?]),
            "--path" => found.path.push(value()?),
            "--timeout" => found.timeout = value()?,
            "--memory" => {
                let megabytes = value()?;
                if megabytes.parse::<u64>().is_err() {
                    return Err("--memory needs a number of megabytes".into());
                }
                found.memory = Some(megabytes);
            }
            "--answer-limit" => {
                let seconds = value()?
                    .parse()
                    .map_err(|_| "--answer-limit needs seconds")?;
                found.answer_limit = Duration::from_secs(seconds);
            }
            "--setenv" => {
                let pair = value()?;
                let (k, v) = pair.split_once('=').ok_or("--setenv needs NAME=VALUE")?;
                found.env.push((k.into(), v.into()));
            }
            _ if file.is_none() && !arg.starts_with('-') => file = Some(PathBuf::from(&arg)),
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    found.file = file.ok_or("no engine file")?;
    found.dir = dir.ok_or("no --dir")?;
    Ok(found)
}

/// The folder that holds `isolate.sh`, `web/` and `families/`.
fn home() -> PathBuf {
    std::env::var_os("CHESSGOLF_DRIVERS")
        .map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
}

/// Makes the function that builds the engine's command line.
fn launcher(options: &Options, config: &Config) -> Result<conn::Launch, String> {
    let web = config.connection()? == Kind::Web;
    let mut extra = options.extra.clone();
    let mut env = options.env.clone();
    let mut path = options.path.clone();
    let words: Vec<String> = if web {
        let folder = home().join("web");
        let script = folder.join("web.mjs").display().to_string();
        extra.extend(["--ro".into(), folder.display().to_string()]);
        let no_name = (!config.names_promotions()).then(|| "promo.name=no".to_string());
        for name in ["CHESSGOLF_PLAYWRIGHT", "PLAYWRIGHT_BROWSERS_PATH"] {
            // Without them, the bridge reports that Playwright is missing.
            if let Ok(value) = std::env::var(name) {
                extra.extend(["--ro".into(), value.clone()]);
                env.push((name.into(), value));
            }
        }
        let settings = config
            .entries()
            .filter(|(k, _)| k.starts_with("web."))
            .map(|(k, v)| format!("{k}={v}"));
        // What Node prints about itself is passed on too.
        ["sh", "-c", "exec \"$@\" 2>&1", "sh", "node", &script]
            .map(String::from)
            .into_iter()
            .chain(settings)
            .chain(no_name)
            .collect()
    } else {
        let run = config.get("run").ok_or("the engine file has no run line")?;
        vec!["sh".into(), "-c".into(), format!("exec {run} 2>&1")]
    };
    let dir = std::fs::canonicalize(&options.dir)
        .map_err(|e| format!("{}: {e}", options.dir.display()))?;
    let isolate = options.isolate.then(|| home().join("isolate.sh"));
    // A browser reserves far more address space than any fixed limit allows.
    let memory = options
        .memory
        .as_deref()
        .or(config.get("memory"))
        .unwrap_or(if web { "0" } else { "1024" });
    let processes = config
        .get("processes")
        .unwrap_or(if web { "512" } else { "64" });
    let mut limits: Vec<String> = [
        "--memory",
        memory,
        "--processes",
        processes,
        "--timeout",
        &options.timeout,
    ]
    .map(String::from)
    .to_vec();
    limits.extend(extra);
    for folder in config.all("read-only") {
        limits.extend(["--ro".into(), folder.to_string()]);
    }
    if options.isolate {
        for name in config.all("tool") {
            let folder = std::env::var_os("CHESSGOLF_TOOLS")
                .map(|tools| Path::new(&tools).join(name))
                .filter(|folder| folder.is_dir())
                .ok_or(format!(
                    "no tool '{name}' in the folder that CHESSGOLF_TOOLS names"
                ))?;
            limits.extend([
                "--tool".into(),
                name.to_string(),
                folder.display().to_string(),
            ]);
        }
    }
    path.retain(|p| !p.is_empty());
    Ok(Box::new(move || {
        let folder = RunCopy::of(&dir)?;
        let command = match &isolate {
            Some(script) => command_isolated(script, folder.path(), &limits, &path, &env, &words),
            None => {
                let mut command = Command::new(&words[0]);
                command.args(&words[1..]).current_dir(folder.path());
                command.envs(env.iter().map(|(k, v)| (k, v)));
                command
            }
        };
        Ok((command, folder))
    }))
}

fn command_isolated(
    script: &Path,
    dir: &Path,
    limits: &[String],
    path: &[String],
    env: &[(String, String)],
    words: &[String],
) -> Command {
    let mut command = Command::new("bash");
    command.arg(script).arg("--dir").arg(dir).args(limits);
    for folder in path {
        command.args(["--path", folder]);
    }
    for (name, value) in env {
        command.args(["--setenv", name, value]);
    }
    command.arg("--").args(words);
    command
}

fn connection(options: &Options, config: &Config) -> Result<Box<dyn Connection>, String> {
    let kind = config.connection()?;
    if kind == Kind::Emulator {
        return Err("the emulator connection is not available in this version".into());
    }
    let launch = launcher(options, config)?;
    Ok(match kind {
        Kind::Uci => {
            let send = config.all("uci.send").map(str::to_string).collect();
            let uci = conn::uci::Uci::new(launch, send, config.names_promotions(), true);
            let uci = uci.go_line(config.get("uci.go"));
            Box::new(uci.turned(config.get("uci.turned")))
        }
        // The bridge itself leaves out the name of the new piece.
        Kind::Web => Box::new(conn::uci::Uci::new(launch, Vec::new(), true, false)),
        Kind::Xboard => Box::new(conn::xboard::Xboard::new(launch, config)),
        _ => Box::new(conn::text::Text::new(launch, config)?),
    })
}

/// The moves of `position startpos [moves ...]`.
fn moves(line: &str) -> Result<Vec<String>, Stop> {
    let bad = || Stop::Limit(format!("cannot use this position: {line}"));
    let mut words = line.split_whitespace().skip(1);
    if words.next() != Some("startpos") || words.next().is_some_and(|w| w != "moves") {
        return Err(bad());
    }
    words
        .map(|w| pattern::two_squares(w).filter(|m| m == w).ok_or_else(bad))
        .collect()
}

/// The six fields of `position fen <FEN>`.
fn fen(line: &str) -> Result<String, Stop> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words[..] {
        [_, "fen", placement, side @ ("w" | "b"), castling, passed, half, full] => {
            Ok([placement, side, castling, passed, half, full].join(" "))
        }
        _ => Err(Stop::Limit(format!("cannot use this position: {line}"))),
    }
}

/// The state that outlasts one command.
struct Driver {
    engine: Box<dyn Connection>,
    started: bool,
    /// Set after a turn was given up, until the next new game.
    broken: Option<Broken>,
    answer_limit: Duration,
}

struct Broken {
    /// The engine stopped, as against a change or a limit of the driver.
    fault: bool,
    /// The line has already gone out for the `go` that is still to come.
    told: bool,
}

impl Driver {
    fn started(&mut self, link: &mut Link) -> Result<(), Stop> {
        if !self.started {
            if let Err(stop) = self.engine.start(link) {
                if matches!(stop, Stop::Quit) {
                    link::stopped(&Stop::Fault(
                        "told to stop before the engine had started".into(),
                    ));
                }
                return Err(stop);
            }
            self.started = true;
        }
        Ok(())
    }

    /// Each turn ends with one line, and the driver itself stays ready.
    fn after_a_stop(broken: &mut Broken, word: &str) {
        match word {
            "isready" => link::line("readyok"),
            "go" if !std::mem::take(&mut broken.told) => {
                let why = "the engine cannot go on with this game".into();
                link::stopped(&if broken.fault {
                    Stop::Fault(why)
                } else {
                    Stop::Limit(why)
                });
            }
            _ => {}
        }
    }

    fn handle(&mut self, link: &mut Link, config: &Config, line: &str) -> Result<(), Stop> {
        let word = line.split_whitespace().next().unwrap_or("");
        if let Some(broken) = &mut self.broken {
            if matches!(word, "isready" | "position" | "go") {
                Driver::after_a_stop(broken, word);
                return Ok(());
            }
        }
        match word {
            "uci" => {
                self.started(link)?;
                // The driver says who it is: the marker records its version.
                link::line(concat!(
                    "id name chessgolf-driver ",
                    env!("CARGO_PKG_VERSION")
                ));
                for (key, default) in [("color", "both"), ("setup", "no"), ("clock", "no")] {
                    let value = config.get(key).unwrap_or(default);
                    link::line(&format!("info string can {key} {value}"));
                }
                if config.needs_fen() {
                    link::line("info string needs fen");
                }
                link::line("uciok");
            }
            "isready" => {
                self.started(link)?;
                self.engine.ready(link)?;
                link::line("readyok");
            }
            "ucinewgame" => {
                // After a turn was given up, the engine starts again.
                if self.broken.take().is_some() {
                    link.kill();
                    self.started = false;
                }
                link.ruled = false;
                link.forget_refusal();
                if self.started {
                    self.engine.new_game(link)?;
                } else {
                    self.started(link)?;
                }
            }
            "position" => {
                // Either the position itself or the moves that led to it.
                let (moves, fen) = if config.needs_fen() {
                    (Vec::new(), Some(fen(line)?))
                } else {
                    (moves(line)?, None)
                };
                self.started(link)?;
                link.ruled = false;
                link.score = None;
                link.unnamed = None;
                match fen {
                    Some(fen) => self.engine.position_fen(link, &fen)?,
                    None => self.engine.position(link, line, moves)?,
                }
            }
            "go" => {
                self.started(link)?;
                link.score = None;
                let result = self.engine.go(link, &Go::parse(line, self.answer_limit));
                let waiting = matches!(result, Ok(conn::Out::Expired | conn::Out::Halted));
                if waiting && link.running() && !self.engine.give_up(link)? {
                    // It may still be thinking, so it starts afresh.
                    link.kill();
                    self.started = false;
                }
                conn::report(link, result)?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn run() -> Result<(), String> {
    let options = options(std::env::args().skip(1))?;
    let text = std::fs::read_to_string(&options.file)
        .map_err(|e| format!("{}: {e}", options.file.display()))?;
    let config = Config::load(&text, &home().join("families"))?;
    let engine = connection(&options, &config)?;
    let wrapped = config.connection()? == Kind::Web;
    let mut link = Link::new(&config, wrapped);
    let mut driver = Driver {
        engine,
        started: false,
        broken: None,
        answer_limit: options.answer_limit,
    };
    loop {
        let mut at_position = false;
        let result = link.command().and_then(|line| {
            link.new_turn();
            link.in_turn = line.starts_with("go") || line.starts_with("position");
            at_position = line.starts_with("position");
            link.going = line.starts_with("go");
            let done = driver.handle(&mut link, &config, &line);
            if link.going {
                (link.going, link.halted) = (false, false);
            }
            done
        });
        link.in_turn = false;
        match result {
            Ok(()) => {}
            Err(Stop::Quit) => break,
            Err(Stop::NewGame) => {
                // The turn was given up, so the engine starts again.
                link.kill();
                driver.started = false;
            }
            Err(stop) => {
                link::stopped(&stop);
                let fault = matches!(stop, Stop::Fault(_));
                driver.broken = Some(Broken {
                    fault,
                    told: at_position,
                });
                // An engine that faulted may still have more to print.
                if !fault {
                    link.kill();
                }
                if !link.running() {
                    driver.started = false;
                }
            }
        }
    }
    let goodbye = driver.engine.goodbye();
    link.close(goodbye.as_deref());
    Ok(())
}

fn main() {
    if let Err(reason) = run() {
        link::stopped(&Stop::Limit(reason.clone()));
        eprintln!("{reason}\n{USAGE}");
        std::process::exit(2);
    }
}
