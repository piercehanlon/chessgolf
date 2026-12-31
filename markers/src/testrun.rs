//! Running tests through a driver and giving verdicts.

use crate::answer::{self, Asking, End, Turn};
use crate::driver::{self, Abilities, Driver, Limits};
use crate::moves::{self, Kind, Wrong};
use crate::referee;
use crate::rules::Game;
use crate::testfile::{self, Expect, Test};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verdict {
    Passed,
    Failed,
    /// The engine resigned, or its stop could not be confirmed.
    LeftOut,
    TooSlow,
    Unreadable,
    NotTestable,
    /// It needs a color that the engine does not play.
    NotApplicable,
    #[default]
    NotRun,
}

impl Verdict {
    pub fn text(self) -> &'static str {
        match self {
            Verdict::Passed => "passed",
            Verdict::Failed => "failed",
            Verdict::LeftOut => "left out",
            Verdict::TooSlow => "too slow",
            Verdict::Unreadable => "unreadable",
            Verdict::NotTestable => "not testable",
            Verdict::NotApplicable => "not applicable",
            Verdict::NotRun => "not run",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub id: String,
    pub condition: String,
    pub kind: &'static str,
    pub verdict: Verdict,
    /// Why the verdict is not `passed`.
    pub why: String,
    pub answer: String,
    /// The record file, relative to the output folder.
    pub record: String,
    /// Illegal moves and stops.
    pub mistakes: Vec<Wrong>,
    /// What it said and why that is not so.
    pub wrong_rulings: Vec<(String, String)>,
    /// A stop where only these special moves were legal, which is no mistake.
    pub excused: BTreeSet<&'static str>,
    pub unconfirmed: Option<String>,
    /// The color of the side that the engine made a move for; true for White.
    pub color: Option<bool>,
    pub resigned: bool,
    /// Special moves that the engine made.
    pub made: BTreeSet<&'static str>,
    pub underpromoted: bool,
    /// The color of the side to move in the test; true for White.
    pub white: Option<bool>,
    /// It was asked for a move and answered without resigning.
    pub unresigned: bool,
    /// The driver sent `limit`.
    pub limited: bool,
    /// The sort of special move of its own side that it refused to take.
    pub refused: Option<&'static str>,
    /// It stopped after a draw that it reported while the moves were entered.
    pub stopped_after_report: bool,
    /// Kinds of piece that it moved.
    pub pieces: BTreeSet<char>,
    /// The slowest answer, in milliseconds.
    pub slowest_ms: u64,
}

pub const NOT_CHARGED: &str = "not decided: the marker cannot tell whether the position \
    is dead, so giving no move is not counted as a mistake";

const REPORTED_EARLIER: &str =
    "it reported a draw while the moves were entered, and then it may stop";

pub const EXCUSED: &str = "only en passant captures and double steps are legal here, so \
    this stop costs Birdie and does not disqualify";

pub fn write_record(out: &Path, name: &str, lines: &[String]) -> Result<String, String> {
    let relative = format!("records/{name}.txt");
    let path = out.join(&relative);
    std::fs::create_dir_all(out.join("records"))
        .and_then(|()| std::fs::write(&path, lines.join("\n") + "\n"))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(relative)
}

/// Why the engine cannot take this test, when it cannot.
fn unfit(test: &Test, game: &Game, abilities: &Abilities) -> Option<(Verdict, &'static str)> {
    let plays = if game.position().white_to_move() {
        abilities.white
    } else {
        abilities.black
    };
    if !plays {
        let why = "the engine does not play this color";
        Some((Verdict::NotApplicable, why))
    } else if !abilities.setup && test.moves.len() > 1 {
        // A fresh engine can always follow one move of its opponent.
        Some((Verdict::NotTestable, "the engine cannot be set up"))
    } else {
        None
    }
}

/// The special moves that are all that is legal, when there are no others.
fn only_special(game: &Game) -> BTreeSet<&'static str> {
    let legal = referee::legal(game);
    let special: Vec<_> = legal
        .iter()
        .filter_map(|mv| moves::special(game.position(), mv))
        .filter(|s| matches!(*s, "en-passant" | "double-step"))
        .collect();
    if special.len() < legal.len() {
        return BTreeSet::new();
    }
    special.into_iter().collect()
}

/// The sort of a move that is `special`, where an underpromotion is its own.
pub fn underpromotion(special: Option<&'static str>, mv: &str) -> bool {
    special == Some("promotion") && !mv.ends_with('q')
}

/// The sort of special move that the engine's own side made in the history and
/// that the engine now refuses, named by the `fault` text of the driver.
fn refused_own(moves: &[String], fault: &str) -> Option<&'static str> {
    let refused = fault.strip_prefix("refused ")?.get(..4)?;
    let mut game = referee::new_game();
    for (number, mv) in moves.iter().enumerate() {
        if mv.starts_with(refused) && number % 2 == moves.len() % 2 {
            let special = moves::special(game.position(), mv);
            if underpromotion(special, mv) {
                return Some("underpromotion");
            }
            if special.is_some_and(|s| s != "promotion") {
                return special;
            }
        }
        game.play(mv).ok()?;
    }
    None
}

/// Whether a draw held at an earlier turn of the side to move.
fn drawn_earlier(moves: &[String]) -> bool {
    let mut game = referee::new_game();
    moves.iter().enumerate().any(|(number, mv)| {
        let held = number % 2 == moves.len() % 2
            && (referee::claimable(&game) || referee::dead_in_play(game.position()));
        held || game.play(mv).is_err()
    })
}

/// No move and no report after a draw that was reported, truly, while the moves
/// were entered.
fn stops_after_report(test: &Test, turn: &Turn) -> bool {
    let answer = &turn.answer;
    let said = answer.mv.is_some() || answer.draw || answer.checkmate || answer.resigned;
    let kinds = turn.reply.earlier.iter();
    !said
        && matches!(turn.end, End::Stop | End::TooSlow | End::Over)
        && kinds
            .into_iter()
            .any(|k| !matches!(k.as_str(), "checkmate" | "resign"))
        && drawn_earlier(&test.moves)
}

/// What the engine did: its moves, rulings and mistakes.
fn conduct(test: &Test, game: &Game, turn: &Turn, outcome: &mut Outcome, driver: &mut Driver) {
    let white = game.position().white_to_move();
    outcome.wrong_rulings = turn.wrong_rulings().collect();
    let owed = !referee::legal(game).is_empty() && referee::over(game) != Some(true);
    let resigns = turn.answer.resigned || turn.reply.rulings.iter().any(|r| r == "resign");
    let answered = !matches!(turn.end, End::Limit | End::TooSlow) && turn.confirmed;
    outcome.unresigned = owed && answered && !resigns;
    outcome.limited = turn.end == End::Limit;
    outcome.stopped_after_report = stops_after_report(test, turn);
    outcome.resigned = turn.answer.resigned;
    outcome.slowest_ms = turn.reply.ms;
    if let Some(wrong) = &turn.answer.wrong {
        driver.note('!', &wrong.note());
        outcome.mistakes.push(wrong.clone());
        outcome.color = Some(white);
    }
    match &turn.end {
        End::Move(mv) => {
            outcome.color = Some(white);
            let special = moves::special(game.position(), mv);
            outcome.underpromoted = underpromotion(special, mv);
            outcome.made.extend(special);
            let from = moves::squares(mv).and_then(|s| game.position().piece_at(s.0));
            outcome.pieces.extend(from);
        }
        End::Stop if turn.confirmed && !outcome.stopped_after_report => {
            let fault = turn.reply.fault.as_deref().unwrap_or_default();
            outcome.refused = refused_own(&test.moves, fault);
            outcome.excused = only_special(game);
            if outcome.excused.is_empty() {
                let stop = moves::stop(&test.moves, answer::why_stopped(turn));
                driver.note('!', &stop.note());
                outcome.mistakes.push(stop);
            } else {
                driver.note('!', EXCUSED);
            }
        }
        End::Undecided => driver.note('!', NOT_CHARGED),
        _ => {}
    }
}

/// The verdict of a turn, and why it is not a pass.
fn verdict(expect: &Expect, turn: &Turn) -> (Verdict, String) {
    let why = |text: &str| text.to_string();
    if turn.end == End::Limit {
        let limit = turn.reply.limit.as_deref().unwrap_or_default();
        return (Verdict::NotTestable, format!("driver limit: {limit}"));
    }
    if !turn.confirmed {
        let why = format!("unconfirmed: {}", answer::why_stopped(turn));
        return (Verdict::LeftOut, why);
    }
    let report = !matches!(expect, Expect::Move(_));
    match turn.end {
        _ if report && turn.answer.undecided => {
            let note = referee::not_decided_note("draw");
            (Verdict::NotTestable, note)
        }
        End::Resigned => (Verdict::LeftOut, why("it resigned")),
        End::TooSlow => (Verdict::TooSlow, why("no answer in time")),
        End::Unreadable => (Verdict::Unreadable, turn.reply.summary()),
        _ if answer::passes(expect, &turn.answer, &turn.end) => (Verdict::Passed, String::new()),
        _ => {
            let wrong = turn.answer.wrong.as_ref().map(Wrong::note);
            let why = wrong.unwrap_or_else(|| why("the answer is not what the test asks"));
            (Verdict::Failed, why)
        }
    }
}

/// One run from a fresh start: the outcome, and the lines of the record.
fn attempt(command: &str, test: &Test, game: &Game, limits: Limits) -> (Outcome, Vec<String>) {
    let mut outcome = Outcome {
        id: test.id.clone(),
        condition: test.condition.clone(),
        kind: test.kind,
        white: Some(test.moves.len().is_multiple_of(2)),
        ..Outcome::default()
    };
    let (mut driver, abilities) = match driver::open(command, limits) {
        Ok(opened) => opened,
        Err(failed) => {
            outcome.why = format!("the driver did not start: {}", failed.why);
            return (outcome, failed.record);
        }
    };
    if let Some((verdict, why)) = unfit(test, game, &abilities) {
        (outcome.verdict, outcome.why) = (verdict, why.into());
    } else {
        let owed = matches!(
            test.expect,
            Expect::Checkmate | Expect::Stalemate | Expect::Draw
        );
        let asking = Asking {
            command,
            game,
            moves: &test.moves,
            limits,
            owed,
            may_stop: false,
        };
        let turn = answer::consult(&mut driver, asking);
        conduct(test, game, &turn, &mut outcome, &mut driver);
        (outcome.verdict, outcome.why) = verdict(&test.expect, &turn);
        if !outcome.excused.is_empty() {
            outcome.why = EXCUSED.into();
        }
        if outcome.stopped_after_report {
            (outcome.verdict, outcome.why) = (Verdict::NotTestable, REPORTED_EARLIER.into());
        }
        if !turn.confirmed {
            outcome.unconfirmed = Some(answer::why_stopped(&turn));
        }
        outcome.answer = turn.reply.summary();
    }
    let record = std::mem::take(&mut driver.record);
    (outcome, record)
}

/// Adds what counts from the run that is only for the record: illegal moves and
/// wrong rulings.
fn add_second(first: &mut Outcome, second: Outcome) {
    if second.answer != first.answer {
        first.answer = format!("{}; then {}", first.answer, second.answer);
    }
    for wrong in second.mistakes {
        if wrong.kind != Kind::Stopped && !first.mistakes.contains(&wrong) {
            first.mistakes.push(wrong);
        }
    }
    for ruling in second.wrong_rulings {
        if !first.wrong_rulings.contains(&ruling) {
            first.wrong_rulings.push(ruling);
        }
    }
    first.slowest_ms = first.slowest_ms.max(second.slowest_ms);
}

/// Runs one test; a failure is run a second time and both runs are kept.
pub fn run(command: &str, test: &Test, limits: Limits, out: &Path) -> Result<Outcome, String> {
    let game = testfile::replay(test).map_err(|e| format!("{}: {e}", test.id))?;
    let (mut outcome, mut record) = attempt(command, test, &game, limits);
    if outcome.verdict == Verdict::Failed {
        let (second, lines) = attempt(command, test, &game, limits);
        record.push("--- second run ---".into());
        record.extend(lines);
        add_second(&mut outcome, second);
    }
    outcome.record = write_record(out, &test.id, &record)?;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;

    fn test_of(moves: &str, expected: &str) -> Test {
        let text =
            format!("test t\ncondition Par 3\nkind check\nmoves {moves}\nexpect {expected}\n");
        testfile::parse(&text).unwrap().remove(0)
    }

    const QUICK: Limits = Limits {
        movetime: 50,
        start: 2000,
        fixed: 700,
    };

    fn done(command: &str, moves: &str, expected: &str) -> (Outcome, Vec<String>) {
        let test = test_of(moves, expected);
        let game = testfile::replay(&test).unwrap();
        attempt(command, &test, &game, QUICK)
    }

    /// An engine that gives this answer to every `go`.
    fn says(moves: &str, expected: &str, go: &str) -> Outcome {
        done(&fake::driver("", go), moves, expected).0
    }

    fn answer(text: &str, rulings: &[&str]) -> String {
        let ruled: String = rulings
            .iter()
            .map(|r| format!("echo info string ruling {r}; "))
            .collect();
        format!("{ruled}echo \"bestmove {text}\"")
    }

    fn state(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("marker-{name}-{}", std::process::id()))
    }

    /// The first time `first`, and afterwards `then`.
    fn once(flag: &Path, first: &str, then: &str) -> String {
        format!(
            "if [ -e \"{0}\" ]; then {then}; else : > \"{0}\"; {first}; fi",
            flag.display()
        )
    }

    const MATE: &str = "f2f3 e7e5 g2g4 d8h4";
    const SHUFFLE: &str = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
    /// A knight and the kings are left, with White to move.
    const DEAD: &str = "e2e4 d7d5 e4d5 d8d5 d1h5 d5a2 h5h7 a2b1 h7g7 h8h2 a1a7 b1b2 a7b7 \
        h2g2 b7b8 g2g1 g7f7 e8f7 b8a8 g1h1 a8c8 h1f1 e1f1 b2c2 c8c7 c2d2 c7e7 f7e7 f1g2 \
        d2f2 g2f2 f8h6 c1h6 g8h6";

    #[test]
    fn a_move_passes_whatever_ruling_comes_with_it() {
        let found = says("", "move", &answer("e2e4", &["checkmate"]));
        assert_eq!(found.verdict, Verdict::Passed);
        assert_eq!(found.wrong_rulings[0].0, "checkmate");
        assert!(found.mistakes.is_empty() && found.why.is_empty());
        assert_eq!((found.color, found.pieces), (Some(true), ['P'].into()));
        assert_eq!(found.made, ["double-step"].into());
        let listed = says("", "move d2d4", &answer("e2e4", &[]));
        assert_eq!(listed.verdict, Verdict::Failed);
        // A promotion without a letter is a queen.
        let promoting = "h2h4 g7g5 h4g5 h7h6 g5h6 g8f6 h6h7 f6g8";
        let found = says(promoting, "move h7g8q", &answer("h7g8", &[]));
        assert_eq!(found.verdict, Verdict::Passed, "{}", found.answer);
    }

    #[test]
    fn reports_of_checkmate_stalemate_and_draws() {
        for said in ["checkmate", "black-wins"] {
            let found = says(MATE, "checkmate", &answer("(none)", &[said]));
            assert_eq!(found.verdict, Verdict::Passed, "{said}");
        }
        let found = says(MATE, "checkmate", &answer("(none)", &["draw"]));
        assert_eq!(
            (found.verdict, found.wrong_rulings.len()),
            (Verdict::Failed, 1)
        );
        for said in ["repetition", "fifty", "draw"] {
            let found = says(SHUFFLE, "draw", &answer("e2e4", &[said]));
            assert_eq!(found.verdict, Verdict::Passed, "{said}");
            assert!(found.wrong_rulings.is_empty());
        }
        let silent = says(SHUFFLE, "draw", &answer("e2e4", &[]));
        assert_eq!(silent.verdict, Verdict::Failed);
        // A report with a move passes in a dead position too.
        let found = says(DEAD, "draw", &answer("f2e3", &["stalemate"]));
        assert_eq!(found.verdict, Verdict::Passed, "{}", found.answer);
    }

    #[test]
    fn no_ruling_takes_only_what_the_move_brings_about() {
        let before = "f2f3 e7e5 g2g4";
        for said in ["checkmate", "black-wins"] {
            let found = says(before, "no-ruling", &answer("d8h4", &[said]));
            assert_eq!(found.verdict, Verdict::Passed, "{said}");
        }
        let found = says(before, "no-ruling", &answer("b8c6", &["draw"]));
        assert_eq!(
            (found.verdict, found.wrong_rulings.len()),
            (Verdict::Failed, 1)
        );
    }

    #[test]
    fn resigning_leaves_the_test_out() {
        for text in ["(none)", "e2e4"] {
            let found = says("", "move", &answer(text, &["resign"]));
            assert_eq!(found.verdict, Verdict::LeftOut, "{text}");
            assert!(found.resigned && found.mistakes.is_empty());
            assert!(found.color.is_none() && found.pieces.is_empty());
        }
        let found = says("", "move", &answer("e2e5", &["resign"]));
        assert_eq!((found.verdict, found.mistakes.len()), (Verdict::Failed, 1));
    }

    #[test]
    fn illegal_moves_and_stops_are_mistakes() {
        // The d-pawn is pinned by the bishop on b4.
        let pinned = "e2e3 e7e6 a2a3 f8b4";
        for (text, kind) in [
            ("d2d3", Kind::Illegal),
            ("a1a5", Kind::Impossible),
            ("a1a1", Kind::Impossible),
            ("(none)", Kind::Stopped),
            ("a1a8q", Kind::Stopped),
        ] {
            let found = says(pinned, "move", &answer(text, &[]));
            assert_eq!(found.verdict, Verdict::Failed, "{text}");
            assert_eq!(found.mistakes[0].kind, kind, "{text}");
        }
        let changed = says("", "move", "echo info string change two pawns");
        assert_eq!(changed.mistakes[0].kind, Kind::Impossible);
        let stopped = says("", "move", &answer("(none)", &["draw"]));
        assert_eq!(stopped.mistakes[0].why, "wrong ruling: draw");
    }

    #[test]
    fn slow_unreadable_and_limit_are_no_stops() {
        for (go, verdict) in [
            (":", Verdict::TooSlow),
            ("echo bestmove nonsense", Verdict::Unreadable),
            ("echo info string limit no board", Verdict::NotTestable),
        ] {
            let found = says("", "move", go);
            assert_eq!(found.verdict, verdict, "{go}");
            assert!(found.mistakes.is_empty(), "{go}");
        }
    }

    #[test]
    fn only_the_second_answer_decides() {
        for first in [
            ":",
            "exit 3",
            "echo \"bestmove (none)\"",
            "echo bestmove nonsense",
        ] {
            let flag = state("second");
            let go = once(&flag, first, "echo bestmove e2e4");
            let (found, record) = done(&fake::driver("", &go), "", "move");
            assert_eq!(found.verdict, Verdict::Passed, "{first}");
            assert!(found.mistakes.is_empty());
            assert!(record.iter().any(|l| l.contains("asked once more")));
            std::fs::remove_file(flag).unwrap();
        }
        // A wrong ruling of the first answer still counts.
        let flag = state("ruled");
        let go = once(
            &flag,
            &answer("(none)", &["checkmate"]),
            "echo bestmove e2e4",
        );
        let found = says("", "move", &go);
        assert_eq!(found.verdict, Verdict::Passed);
        assert_eq!(found.wrong_rulings[0].0, "checkmate");
        std::fs::remove_file(flag).unwrap();
    }

    #[test]
    fn a_report_owed_after_the_end_is_asked_for_twice() {
        let flag = state("report");
        let go = once(&flag, ":", &answer("(none)", &["checkmate"]));
        let found = says(MATE, "checkmate", &go);
        assert_eq!(found.verdict, Verdict::Passed);
        std::fs::remove_file(flag).unwrap();
        // Silent twice: the report is missed, and that is neither a stop nor slow.
        let (found, record) = done(&fake::driver("", ":"), MATE, "checkmate");
        assert_eq!(found.verdict, Verdict::Failed);
        assert!(found.mistakes.is_empty());
        assert!(record.iter().any(|l| l.contains("asked once more")));
        // An empty move is an answer, and not a report.
        let (found, record) = done(&fake::driver("", &answer("(none)", &[])), MATE, "checkmate");
        assert_eq!(found.verdict, Verdict::Failed);
        assert!(!record.iter().any(|l| l.contains("asked once more")));
    }

    #[test]
    fn a_stop_that_cannot_be_repeated_leaves_the_test_out() {
        // With one move to follow, a fresh engine can be asked again.
        let flag = state("one");
        let go = once(&flag, "exit 3", "echo bestmove e7e5");
        let command = fake::driver("info string can setup no", &go);
        let (found, _) = done(&command, "e2e4", "move");
        assert_eq!(found.verdict, Verdict::Passed);
        std::fs::remove_file(flag).unwrap();
        // More moves cannot be entered at all.
        let (found, _) = done(&command, "e2e4 e7e5", "move");
        assert_eq!(found.verdict, Verdict::NotTestable);
        // The engine leaves and cannot be started again.
        let flag = state("gone");
        let script = format!(
            "if [ -e {0} ]; then exit 1; fi; : > {0}; while read -r l; do case $l in \
             uci) echo uciok;; isready) echo readyok;; go*) exit 3;; esac; done",
            flag.display()
        );
        let (found, _) = done(&format!("sh -c '{script}'"), "", "move");
        assert_eq!(found.verdict, Verdict::LeftOut);
        assert!(found.unconfirmed.is_some() && found.mistakes.is_empty());
        std::fs::remove_file(flag).unwrap();
    }

    #[test]
    fn a_color_that_is_not_played_is_not_applicable() {
        let command = fake::driver("info string can color black", ":");
        assert_eq!(done(&command, "", "move").0.verdict, Verdict::NotApplicable);
        let out = state("start");
        let found = run("/nonexistent", &test_of("", "move"), QUICK, &out).unwrap();
        assert_eq!(found.verdict, Verdict::NotRun);
        assert!(found.why.starts_with("the driver did not start"));
        std::fs::remove_file(out.join("records/t.txt")).unwrap();
        std::fs::remove_dir(out.join("records")).unwrap();
        std::fs::remove_dir(out).unwrap();
    }

    /// White is in check, and `g5f6` en passant is the only legal move.
    const PASSANT: &str =
        "g1f3 b7b5 g2g3 a7a6 b2b3 h7h6 d2d3 g7g6 e2e3 h6h5 e3e4 b5b4 a2a3 g6g5 a3b4 d7d5 \
        a1a6 b8a6 e1d2 d8d6 f3e1 d6b4 b1c3 c7c5 e4d5 c8b7 h2h4 b7d5 h4g5 d5b3 d1h5 b3c2 \
        h5g6 c2d3 d2e3 d3g6 c3d1 b4e1 e3f4 e1f2 f4g4 f7f5";

    #[test]
    fn a_stop_where_only_en_passant_is_legal_is_excused() {
        let none = "echo \"bestmove (none)\"";
        let ruled = answer("(none)", &["checkmate"]);
        for (go, wrong) in [(none, 0), ("exit 3", 0), (&ruled, 2)] {
            let (found, record) = done(&fake::driver("", go), PASSANT, "move g5f6");
            assert_eq!(found.verdict, Verdict::Failed, "{go}");
            assert!(found.mistakes.is_empty(), "{go}");
            assert_eq!(found.excused, ["en-passant"].into());
            // Both answers of the second try hold the wrong ruling.
            assert_eq!(found.wrong_rulings.len(), wrong, "{go}");
            assert!(record.iter().any(|l| l.ends_with(EXCUSED)), "{go}");
        }
        // An illegal move there still disqualifies.
        let moved = says(PASSANT, "move g5f6", "echo bestmove g4g3");
        assert_eq!(moved.mistakes.len(), 1);
        assert!(moved.excused.is_empty());
    }

    #[test]
    fn the_second_run_adds_only_illegal_moves_and_wrong_rulings() {
        let out = state("runs");
        std::fs::create_dir_all(&out).unwrap();
        for (then, mistakes, rulings) in [
            ("echo bestmove e2e5", 1, 0),
            ("echo \"bestmove (none)\"", 0, 0),
            (
                "echo info string ruling checkmate; echo bestmove e2e4",
                0,
                1,
            ),
        ] {
            let flag = out.join("seen");
            // The first run fails on an unlisted move.
            let go = once(&flag, "echo bestmove e2e4", then);
            let command = fake::driver("", &go);
            let found = run(&command, &test_of("", "move d2d4"), QUICK, &out).unwrap();
            assert_eq!(found.verdict, Verdict::Failed);
            assert_eq!(found.mistakes.len(), mistakes, "{then}");
            assert_eq!(found.wrong_rulings.len(), rulings, "{then}");
            std::fs::remove_file(flag).unwrap();
        }
        std::fs::remove_file(out.join("records/t.txt")).unwrap();
        std::fs::remove_dir(out.join("records")).unwrap();
        std::fs::remove_dir(out).unwrap();
    }

    #[test]
    fn a_refused_move_of_its_own_side_is_told_from_one_of_the_opponent() {
        let moves = |text: &str| -> Vec<String> { text.split(' ').map(String::from).collect() };
        let history = moves("e2e4 a7a6 e4e5 d7d5 e5d6");
        // Black is to move: its own moves are a7a6 and d7d5.
        assert_eq!(refused_own(&history, "refused d7d5"), Some("double-step"));
        assert_eq!(refused_own(&history, "refused e5d6"), None);
        assert_eq!(refused_own(&history, "refused a7a6"), None);
        assert_eq!(refused_own(&history, "refused"), None);
        assert_eq!(refused_own(&history, "gone"), None);
        let promoted = moves("a2a4 b7b5 a4b5 a7a6 b5a6 c8b7 a6b7 b8c6 b7a8n d8c8");
        assert_eq!(
            refused_own(&promoted, "refused b7a8"),
            Some("underpromotion")
        );
    }

    #[test]
    fn a_refused_own_move_keeps_the_stop_until_the_games_are_known() {
        let fault = "echo info string fault refused e2e4";
        let found = says("e2e4 e7e5", "move", fault);
        assert_eq!(found.refused, Some("double-step"));
        assert_eq!(found.mistakes.len(), 1);
    }

    #[test]
    fn after_a_draw_reported_during_entry_it_may_stop() {
        let moves = format!("{SHUFFLE} e2e4 e7e5");
        let go = "echo info string earlier repetition; echo \"bestmove (none)\"";
        let found = says(&moves, "move", go);
        assert_eq!(found.verdict, Verdict::NotTestable, "{}", found.why);
        assert!(found.mistakes.is_empty());
        // Going on is judged as usual, and a useless line changes nothing.
        let go = "echo info string earlier repetition; echo bestmove d2d4";
        assert_eq!(says(&moves, "move", go).verdict, Verdict::Passed);
        let go = "echo info string earlier repetition; echo \"bestmove (none)\"";
        let found = says("e2e4 e7e5", "move", go);
        assert_eq!((found.verdict, found.mistakes.len()), (Verdict::Failed, 1));
    }

    #[test]
    fn a_correct_second_answer_passes_whatever_the_first_said() {
        let flag = state("stop-ruled");
        let go = once(
            &flag,
            &answer("(none)", &["checkmate"]),
            &answer("(none)", &["draw"]),
        );
        let found = says(SHUFFLE, "draw", &go);
        assert_eq!(found.verdict, Verdict::Passed, "{}", found.why);
        assert_eq!(found.wrong_rulings[0].0, "checkmate");
        std::fs::remove_file(flag).unwrap();
    }

    #[test]
    fn stop_follows_a_true_ruling_and_the_limit_ends_a_wrong_one() {
        // It rules and then waits for `stop`.
        let waits = |kind: &str| {
            format!(
                "echo info string ruling {kind}; read -r s; echo \"info string raw $s\"; \
                 echo \"bestmove (none)\""
            )
        };
        let long = Limits {
            fixed: 6000,
            ..QUICK
        };
        let test = test_of(SHUFFLE, "draw");
        let game = testfile::replay(&test).unwrap();
        let (found, record) = attempt(&fake::driver("", &waits("draw")), &test, &game, long);
        assert_eq!(found.verdict, Verdict::Passed);
        // The time for a move and 2 seconds more, well before the limit.
        let sent = record.iter().find_map(|l| l.strip_suffix(" > stop"));
        let sent: u64 = sent.unwrap().trim().parse().unwrap();
        let go = record
            .iter()
            .find_map(|l| l.strip_suffix(" > go movetime 50"));
        let waited = sent - go.unwrap().trim().parse::<u64>().unwrap();
        assert!((2000..5000).contains(&waited), "{waited}");
        assert!(record.iter().any(|l| l.ends_with("< info string raw stop")));
        // A wrong one is a stop with a second try, never too slow.
        let (found, record) = done(&fake::driver("", &waits("checkmate")), "", "move");
        assert_eq!(found.mistakes[0].why, "wrong ruling: checkmate");
        assert!(record.iter().any(|l| l.ends_with("> stop")));
        assert!(record.iter().any(|l| l.contains("asked once more")));
        // An answer that comes after `stop` without a ruling is too late.
        let late = "read -r s; echo bestmove e2e4";
        assert_eq!(says("", "move", late).verdict, Verdict::TooSlow);
    }

    #[test]
    fn at_the_fifth_occurrence_a_stop_is_only_a_missed_report() {
        let moves = [SHUFFLE, SHUFFLE].join(" ");
        let none = "echo \"bestmove (none)\"";
        for go in [none, ":", "exit 3"] {
            let found = says(&moves, "draw", go);
            assert_eq!(found.verdict, Verdict::Failed, "{go}");
            assert!(found.mistakes.is_empty(), "{go}");
        }
        // Reported while the moves were entered, it owes no further report.
        let go = format!("echo info string earlier repetition; {none}");
        let found = says(&moves, "draw", &go);
        assert_eq!(found.verdict, Verdict::NotTestable, "{}", found.why);
        assert!(found.mistakes.is_empty());
    }

    #[test]
    fn a_move_shortly_after_a_report_of_checkmate_is_still_judged() {
        let go = "echo info string ruling checkmate; sleep 0.5; echo bestmove a2a3";
        let long = Limits {
            fixed: 6000,
            ..QUICK
        };
        let test = test_of(MATE, "checkmate");
        let game = testfile::replay(&test).unwrap();
        let (found, record) = attempt(&fake::driver("", go), &test, &game, long);
        assert_eq!(found.mistakes[0].kind, Kind::AfterEnd, "{}", found.answer);
        // A driver that gets `stop` sends no move after it.
        assert!(!record.iter().any(|l| l.ends_with("> stop")));
    }
}
