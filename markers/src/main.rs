//! The Chess Golf marker: tests engines through drivers. See README.md.

#![forbid(unsafe_code)]

mod answer;
mod check;
mod driver;
#[cfg(test)]
mod fake;
mod games;
mod inputs;
mod json;
mod kinds;
mod moves;
mod play;
mod referee;
mod rules;
mod runner;
mod scorecard;
mod testfile;
mod testrun;
mod tier;

use driver::Limits;
use inputs::{Build, Counted};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  marker validate --tests <file>
  marker test  --driver <cmd> --tests <file> --out <dir>
  marker play  --white <player> --black <player> [--out <dir>]
      where <player> is <cmd>, random:<seed> or plain:<seed>
  marker check --driver <cmd> --tests-dir <dir> --games <n> --out <dir>
      [--seed <n>] [--review <file>] [--engine <file.engine>] [--name <name>]
      [--sha256 <sum>] [--size <bytes>] [--language <name>] [--claimed <tier>]
      [--driver-version <text>] [--jobs <n>] [--max-games <n>]
      [--build <file>] [--stop-early yes|no]
  test, play and check also take --movetime and --start-timeout in ms, and
  --answer-limit in seconds (default 60). The last is only for trying out the
  marker: a result made with another value does not count.";

/// `--name value` pairs; each must be taken by the command.
struct Options(Vec<(String, String)>);

impl Options {
    fn read(args: &[String]) -> Result<Options, String> {
        let mut options = Vec::new();
        for pair in args.chunks(2) {
            match pair {
                [name, value] if name.starts_with("--") => {
                    options.push((name[2..].to_string(), value.clone()));
                }
                _ => return Err(format!("unexpected {}", pair[0])),
            }
        }
        Ok(Options(options))
    }

    fn take(&mut self, name: &str) -> Option<String> {
        let at = self.0.iter().position(|o| o.0 == name)?;
        Some(self.0.remove(at).1)
    }

    fn need(&mut self, name: &str) -> Result<String, String> {
        self.take(name).ok_or(format!("--{name} is needed"))
    }

    fn number(&mut self, name: &str, default: u64) -> Result<u64, String> {
        match self.take(name) {
            None => Ok(default),
            Some(text) => text
                .parse()
                .ok()
                .filter(|&n| n <= 1_000_000_000_000)
                .ok_or(format!("bad --{name}: {text}")),
        }
    }

    fn limits(&mut self) -> Result<Limits, String> {
        let d = Limits::default();
        let seconds = self.number("answer-limit", d.fixed / 1000)?;
        if seconds == 0 || seconds > 3600 {
            return Err(format!("bad --answer-limit: {seconds}"));
        }
        let limits = Limits {
            movetime: self.number("movetime", d.movetime)?,
            start: self.number("start-timeout", d.start)?,
            fixed: seconds * 1000,
        };
        if limits.changed_answer_limit().is_some() {
            eprintln!(
                "marker: warning: the answer limit is {seconds} s and not 60: \
                 this result does not count"
            );
        }
        Ok(limits)
    }

    fn done(&self) -> Result<(), String> {
        match self.0.first() {
            Some(option) => Err(format!("unknown option --{}", option.0)),
            None => Ok(()),
        }
    }
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// A key of an engine file.
fn setting(text: &str, key: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim().to_string())
}

fn validate(mut options: Options) -> Result<bool, String> {
    let path = options.need("tests")?;
    options.done()?;
    let tests = testfile::parse(&read(&path)?)?;
    let (mut wrong, mut open) = (0, 0);
    for test in &tests {
        match testfile::check(test) {
            Ok(true) => {}
            Ok(false) => {
                open += 1;
                println!("warning: {}: cannot decide whether this is true", test.id);
            }
            Err(why) => {
                wrong += 1;
                println!("{}: {why}", test.id);
            }
        }
    }
    println!("{} tests, {wrong} wrong, {open} not decided", tests.len());
    Ok(wrong == 0)
}

fn test(mut options: Options) -> Result<bool, String> {
    let command = options.need("driver")?;
    let path = options.need("tests")?;
    let out = options.need("out")?;
    let limits = options.limits()?;
    options.done()?;
    let tests = testfile::parse(&read(&path)?)?;
    for test in &tests {
        testfile::replay(test).map_err(|e| format!("{}: {e}", test.id))?;
    }
    let out = Path::new(&out);
    let tier = tier_of_file(&path);
    let mut results = Vec::new();
    let mut all = true;
    for test in &tests {
        let outcome = testrun::run(&command, test, limits, out)?;
        all &= outcome.verdict == testrun::Verdict::Passed;
        println!(
            "{}: {} ({}) {}",
            test.id,
            outcome.verdict.text(),
            outcome.answer,
            test.about
        );
        results.push(scorecard::test_value(&outcome, tier));
    }
    let path = out.join("tests.json");
    std::fs::create_dir_all(out)
        .and_then(|()| std::fs::write(&path, json::Value::Arr(results).to_text()))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(all)
}

/// The tier that a test file belongs to by its name, or nothing.
fn tier_of_file(path: &str) -> &'static str {
    let stem = Path::new(path).file_stem().and_then(|s| s.to_str());
    let stem = stem.unwrap_or_default().trim_end_matches("-new");
    let tier = inputs::TIERS
        .into_iter()
        .find(|t| t.eq_ignore_ascii_case(stem));
    tier.unwrap_or_default()
}

fn play_game(mut options: Options) -> Result<bool, String> {
    let white = play::Spec::parse(&options.need("white")?)?;
    let black = play::Spec::parse(&options.need("black")?)?;
    let out = options.take("out");
    let limits = options.limits()?;
    options.done()?;
    let game = play::play(&white, &black, limits);
    println!("moves {}", game.moves.join(" "));
    println!("result {} ({})", game.result, game.reason);
    for (color, side) in [("white", &game.white), ("black", &game.black)] {
        let list = |set: &std::collections::BTreeSet<&str>| {
            set.iter().copied().collect::<Vec<_>>().join(" ")
        };
        println!("{color} made: {}", list(&side.made));
        println!("{color} accepted: {}", list(&side.accepted));
        for (said, why) in &side.wrong_rulings {
            println!("{color} gave a wrong ruling, {said}: {why}");
        }
        for due in &side.missed {
            println!("{color} did not report: {due}");
        }
        println!("{color} reported: {}", list(&side.reports));
        if let Some(out) = &out {
            testrun::write_record(Path::new(out), color, &side.record)?;
        }
    }
    Ok(game.finished)
}

/// The build record must be of this engine: `name` and `sha256` are what the
/// engine file or the options say, when they say it.
fn agrees(build: &Build, name: Option<&str>, sha256: Option<&str>) -> Result<(), String> {
    for (what, given, built) in [
        ("name", name, &build.name),
        ("sha256", sha256, &build.sha256),
    ] {
        if given.is_some_and(|g| g != built) {
            return Err(format!("the build record has another {what}: {built}"));
        }
    }
    Ok(())
}

/// An engine file that names another family than the one it was built with is
/// not the file of this build.
fn same_family(build: &Build, engine_file: &str) -> Result<(), String> {
    if build.engine_file_sha256.is_none() || engine_file.is_empty() {
        return Ok(());
    }
    let built = build.family.as_ref().map(|f| f.0.as_str());
    if setting(engine_file, "family").as_deref() != built {
        let built = built.unwrap_or("none");
        return Err(format!("the build record has another family: {built}"));
    }
    Ok(())
}

fn warnings(build: &Build) -> Vec<String> {
    let warning =
        |file| format!("warning: the kept file {file} is neither counted nor built (from extra)");
    build.extra.iter().map(warning).collect()
}

/// The size and files of the engine. A size that is given as well must agree
/// with the build.
fn sizes(size: Option<u64>, build: Option<Build>) -> Result<(u64, Vec<Counted>), String> {
    match (size, build) {
        (Some(size), Some(build)) if size != build.size => Err(format!(
            "--size {size} differs from the build: {}",
            build.size
        )),
        (_, Some(build)) => Ok((build.size, build.files)),
        (size, None) => Ok((size.unwrap_or(0), Vec::new())),
    }
}

fn check_engine(mut options: Options) -> Result<bool, String> {
    let command = options.need("driver")?;
    let tests = options.need("tests-dir")?;
    let games = options.need("games")?;
    let games: usize = games.parse().map_err(|_| format!("bad --games: {games}"))?;
    let max_games = options.number("max-games", 60)?;
    if games as u64 > max_games / 2 {
        return Err(format!(
            "--games {games} needs --max-games of at least twice that"
        ));
    }
    let out = options.need("out")?;
    let seed = options.number("seed", 1)?;
    let jobs = options.number("jobs", 1)?;
    if !(1..=256).contains(&jobs) {
        return Err(format!("bad --jobs: {jobs}"));
    }
    let file = match options.take("engine") {
        Some(path) => read(&path)?,
        None => String::new(),
    };
    let or_file = |value: Option<String>, key| value.or_else(|| setting(&file, key));
    let size = match options.take("size") {
        Some(text) => Some(text.parse().map_err(|_| format!("bad --size: {text}"))?),
        None => None,
    };
    let build = match options.take("build") {
        Some(path) => Some(inputs::read_build(&read(&path)?)?),
        None => None,
    };
    let name = or_file(options.take("name"), "name");
    let sha256 = or_file(options.take("sha256"), "sha256");
    if let Some(build) = &build {
        agrees(build, name.as_deref(), sha256.as_deref())?;
        same_family(build, &file)?;
    }
    let mut engine = inputs::Engine {
        name: name.clone().unwrap_or_else(|| "engine".into()),
        sha256: sha256.clone().unwrap_or_default(),
        engine_file_sha256: None,
        family: None,
        size: 0,
        files: Vec::new(),
        settings: Vec::new(),
        build: Vec::new(),
        words: inputs::words(&file),
        warnings: Vec::new(),
        language: options.take("language").unwrap_or_default(),
        claimed: options.take("claimed").unwrap_or_default(),
        driver_version: options.take("driver-version"),
    };
    if let Some(build) = &build {
        engine.warnings = warnings(build);
        for warning in &engine.warnings {
            eprintln!("marker: {warning}");
        }
    }
    if let Some(build) = &build {
        engine.settings = build.settings.clone();
        engine.build = build.build.clone();
        engine.engine_file_sha256 = build.engine_file_sha256.clone();
        engine.family = build.family.clone();
    }
    (engine.size, engine.files) = sizes(size, build)?;
    // The name becomes a file name.
    if engine.name.is_empty() || engine.name.starts_with('.') || engine.name.contains('/') {
        return Err(format!("bad engine name: {}", engine.name));
    }
    let review = match options.take("review") {
        Some(path) => inputs::read_review(&read(&path)?, name.as_deref(), sha256.as_deref())?,
        None => inputs::Review::default(),
    };
    let stop_early = match options.take("stop-early").as_deref() {
        None | Some("no") => false,
        Some("yes") => true,
        Some(other) => return Err(format!("bad --stop-early: {other}")),
    };
    let limits = options.limits()?;
    options.done()?;
    let placing = check::check(check::Request {
        command: &command,
        tests: Path::new(&tests),
        games,
        max_games: max_games as usize,
        jobs: jobs as usize,
        seed,
        stop_early,
        out: Path::new(&out),
        review,
        engine,
        limits,
    })?;
    let tested = match placing.tested {
        "" => "none",
        tier => tier,
    };
    println!("placed: {}, tested tier: {tested}", placing.placed);
    Ok(true)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = Options::read(rest).and_then(|options| match command.as_str() {
        "validate" => validate(options),
        "test" => test(options),
        "play" => play_game(options),
        "check" => check_engine(options),
        _ => Err(format!("unknown command {command}\n{USAGE}")),
    });
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("marker: {why}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_record_must_be_of_the_family_that_the_engine_file_names() {
        let record = Build {
            engine_file_sha256: Some("ef".into()),
            family: Some(("c".into(), "01".into())),
            ..build()
        };
        assert!(same_family(&record, "name = e\nfamily = c\n").is_ok());
        for file in ["name = e\n", "family = rust\n"] {
            assert!(same_family(&record, file).is_err(), "{file}");
        }
        // A record from before the key existed says nothing about it.
        assert!(same_family(&build(), "family = c\n").is_ok());
        assert!(same_family(&record, "").is_ok());
    }

    fn build() -> Build {
        Build {
            name: "e".into(),
            sha256: "cd".into(),
            size: 12,
            files: vec![Counted {
                file: "a.c".into(),
                size: 12,
                sha256: "ab".into(),
            }],
            settings: Vec::new(),
            build: Vec::new(),
            extra: vec!["book".into()],
            engine_file_sha256: None,
            family: None,
        }
    }

    #[test]
    fn a_given_size_must_agree_with_the_build() {
        assert_eq!(sizes(None, Some(build())).unwrap().0, 12);
        assert_eq!(sizes(Some(12), Some(build())).unwrap().1.len(), 1);
        assert!(sizes(Some(11), Some(build())).is_err());
        assert_eq!(sizes(Some(7), None), Ok((7, Vec::new())));
        assert_eq!(sizes(None, None), Ok((0, Vec::new())));
    }

    #[test]
    fn the_build_record_must_be_of_this_engine() {
        assert_eq!(agrees(&build(), Some("e"), Some("cd")), Ok(()));
        assert_eq!(agrees(&build(), None, None), Ok(()));
        assert!(agrees(&build(), Some("f"), Some("cd")).is_err());
        assert!(agrees(&build(), Some("e"), Some("ab")).is_err());
        let warned = warnings(&build());
        assert!(warned.len() == 1 && warned[0].contains("book"));
    }

    #[test]
    fn the_answer_limit_is_given_in_seconds() {
        let limits = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            Options::read(&args).unwrap().limits()
        };
        assert_eq!(limits(&[]).unwrap().fixed, 60_000);
        assert_eq!(limits(&["--answer-limit", "6"]).unwrap().fixed, 6000);
        assert!(limits(&["--answer-limit", "0"]).is_err());
    }

    #[test]
    fn a_test_file_names_its_tier() {
        for (path, tier) in [
            ("v1/par.txt", "Par"),
            ("albatross-new.txt", "Albatross"),
            ("other.txt", ""),
        ] {
            assert_eq!(tier_of_file(path), tier);
        }
    }
}
