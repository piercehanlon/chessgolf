//! One whole game with every move checked.

use crate::answer::{self, Asking, End, Turn};
use crate::driver::{self, Abilities, Driver, Limits};
use crate::kinds::{self, Trail};
use crate::moves::{self, Wrong};
use crate::referee;
use crate::rules::{Game, Outcome, Side};
use crate::runner;
use crate::testrun;
use std::collections::BTreeSet;

/// A game with the plain player stops after 60 moves by each side.
const PLAIN_PLIES: usize = 120;

/// No game under the 75-move rule comes near this with these players.
const PLY_LIMIT: usize = 2000;

/// A small seeded generator for the built-in players.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed)
    }

    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `count`, which is not zero.
    pub fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }
}

/// A driver command, `random:<seed>`, `eager:<seed>` or `plain:<seed>`. The
/// eager player is a random one that prefers the moves that Par tests ask about.
/// Only `check` uses the pawn-running player.
#[derive(Clone, Debug)]
pub enum Spec {
    Command(String),
    Random(u64),
    Eager(u64),
    Plain(u64),
    /// `waits`: its pawns also wait on their fifth rank to capture en passant.
    Pawns {
        seed: u64,
        waits: bool,
    },
}

impl Spec {
    pub fn parse(text: &str) -> Result<Spec, String> {
        let seeded = |prefix, player: fn(u64) -> Spec| {
            let seed = text.strip_prefix(prefix)?;
            let bad = |_| format!("bad seed: {seed}");
            Some(seed.parse().map(player).map_err(bad))
        };
        seeded("random:", Spec::Random)
            .or_else(|| seeded("eager:", Spec::Eager))
            .or_else(|| seeded("plain:", Spec::Plain))
            .unwrap_or_else(|| Ok(Spec::Command(text.into())))
    }
}

/// What one side did in a game.
#[derive(Debug, Default)]
pub struct Conduct {
    pub made: BTreeSet<&'static str>,
    pub underpromoted: bool,
    /// The driver sent `limit`.
    pub limited: bool,
    pub accepted: BTreeSet<&'static str>,
    /// Kinds of piece that it moved.
    pub pieces: BTreeSet<char>,
    /// Whether it made a move, and whether it resigned.
    pub moved: bool,
    pub resigned: bool,
    /// The illegal move that it made, or its stop.
    pub mistake: Option<Wrong>,
    /// What it said and why that is not so.
    pub wrong_rulings: Vec<(String, String)>,
    /// The reports that were due and did not come.
    pub missed: Vec<&'static str>,
    pub slow: bool,
    pub unreadable: bool,
    /// A stop that could not be confirmed, and why.
    pub unconfirmed: Option<String>,
    /// The kinds of test that its turns were.
    pub kinds: BTreeSet<&'static str>,
    /// The endings and draws that it reported truly, as `reports-...`.
    pub reports: BTreeSet<&'static str>,
    /// The slowest answer, in milliseconds.
    pub slowest_ms: u64,
    pub record: Vec<String>,
}

#[derive(Debug)]
pub struct Played {
    /// `1-0`, `0-1`, `1/2-1/2`, or `*` when the game could not be played.
    pub result: &'static str,
    pub reason: String,
    /// The game was played: it has a result, or the plain player stopped it.
    pub finished: bool,
    pub moves: Vec<String>,
    pub white: Conduct,
    pub black: Conduct,
}

enum Player {
    Engine(Box<Driver>),
    Random(Random),
    Eager(Random),
    Plain(Random),
    Pawns(Random, bool),
}

fn seat(spec: &Spec, white: bool, limits: Limits, conduct: &mut Conduct) -> Result<Player, String> {
    match spec {
        Spec::Random(seed) => Ok(Player::Random(Random::new(*seed))),
        Spec::Eager(seed) => Ok(Player::Eager(Random::new(*seed))),
        Spec::Plain(seed) => Ok(Player::Plain(Random::new(*seed))),
        Spec::Pawns { seed, waits } => Ok(Player::Pawns(Random::new(*seed), *waits)),
        Spec::Command(command) => match driver::open(command, limits) {
            Ok((
                driver,
                Abilities {
                    white: w, black: b, ..
                },
            )) if (white && w) || (!white && b) => Ok(Player::Engine(Box::new(driver))),
            Ok((mut driver, _)) => {
                conduct.record = std::mem::take(&mut driver.record);
                Err("the engine cannot play this color".into())
            }
            Err(failed) => {
                conduct.record = failed.record;
                Err(failed.why)
            }
        },
    }
}

/// The result when the rules end the game in this position.
fn ended(game: &Game) -> Option<(&'static str, &'static str)> {
    match game.outcome() {
        Outcome::Checkmate(Side::White) => Some(("1-0", "checkmate")),
        Outcome::Checkmate(Side::Black) => Some(("0-1", "checkmate")),
        Outcome::Stalemate => Some(("1/2-1/2", "stalemate")),
        Outcome::FivefoldRepetition => Some(("1/2-1/2", "fivefold repetition")),
        Outcome::SeventyFiveMoves => Some(("1/2-1/2", "75 moves")),
        Outcome::Ongoing => {
            referee::dead_in_play(game.position()).then_some(("1/2-1/2", "dead position"))
        }
    }
}

/// The result when the side `side` loses in this position: a draw if the other
/// side could never give checkmate.
fn loss(game: &Game, side: usize) -> (&'static str, &'static str) {
    let winner_white = side == 1;
    if !referee::can_mate(game.position(), winner_white) {
        ("1/2-1/2", ", and the opponent could never give checkmate")
    } else if winner_white {
        ("1-0", "")
    } else {
        ("0-1", "")
    }
}

/// How a game ends.
type Ending = (&'static str, String);

fn lost(game: &Game, side: usize, why: String) -> Ending {
    let (result, note) = loss(game, side);
    (result, why + note)
}

fn drawn(why: &str) -> Ending {
    ("1/2-1/2", why.into())
}

/// What every answer adds, whenever it comes.
fn hear(turn: &Turn, conduct: &mut Conduct) {
    conduct.slowest_ms = conduct.slowest_ms.max(turn.reply.ms);
    conduct.wrong_rulings.extend(turn.wrong_rulings());
    conduct.reports.extend(&turn.answer.reports);
}

/// One side of a game in progress.
#[derive(Default)]
struct Sitting {
    conduct: Conduct,
    /// It has reported a draw that a player could claim, so it may stop.
    claimed: bool,
}

/// A draw that could be claimed and that went unreported.
fn unclaimed(game: &Game) -> impl Iterator<Item = &'static str> + '_ {
    ["repetition", "fifty"]
        .into_iter()
        .filter(|draw| referee::holds(game, draw) == Some(true))
}

impl Sitting {
    /// Judges the answer to a turn. `Ok` carries the move, `Err` the end.
    fn turn(
        &mut self,
        game: &Game,
        moves: &[String],
        trail: &Trail,
        turn: Turn,
    ) -> Result<String, Ending> {
        let side = moves.len() % 2;
        let conduct = &mut self.conduct;
        hear(&turn, conduct);
        conduct.resigned |= turn.answer.resigned;
        let after = referee::after_move(game, turn.answer.mv.as_ref());
        let claimable = referee::claimable(game) || after.as_ref().is_some_and(referee::claimable);
        let claimed_now = turn.answer.draw && claimable;
        if matches!(turn.end, End::Move(_) | End::Draw) {
            conduct
                .kinds
                .extend(kinds::seen(game, trail, &turn.answer, &turn.end));
        }
        let why = answer::why_stopped(&turn);
        let silent = matches!(turn.end, End::Stop | End::TooSlow | End::Unreadable);
        match turn.end {
            End::Move(mv) => {
                if !turn.answer.draw {
                    conduct.missed.extend(unclaimed(game));
                }
                self.claimed |= claimed_now;
                Ok(mv)
            }
            End::Illegal => {
                let wrong = turn.answer.wrong.expect("an illegal end has its move");
                let why = format!("{} move {}", wrong.kind.text(), wrong.mv);
                conduct.moved = true;
                conduct.mistake = Some(wrong);
                Err(lost(game, side, why))
            }
            End::Limit => {
                conduct.limited = true;
                let limit = turn.reply.limit.unwrap_or_default();
                Err(("*", format!("driver limit: {limit}")))
            }
            End::Resigned => Err(lost(game, side, "resigned".into())),
            End::Draw => Err(drawn("draw claimed")),
            End::Over => {
                // The position is dead, so a report was due and none came.
                if !self.claimed && turn.confirmed {
                    conduct.missed.push("dead");
                    conduct.missed.extend(unclaimed(game));
                }
                Err(drawn("dead position"))
            }
            End::Undecided => Err(lost(game, side, "no move in an undecided position".into())),
            _ if silent && self.claimed => Err(drawn("stopped after claiming a draw")),
            _ if !turn.confirmed => {
                conduct.unconfirmed = Some(why.clone());
                Err(lost(game, side, format!("unconfirmed: {why}")))
            }
            End::TooSlow => {
                conduct.slow = true;
                Err(lost(game, side, "out of time".into()))
            }
            End::Unreadable => {
                conduct.unreadable = true;
                Err(lost(game, side, "unreadable".into()))
            }
            End::Stop => {
                conduct.mistake = Some(moves::stop(moves, why.clone()));
                Err(lost(game, side, format!("stopped: {why}")))
            }
        }
    }

    /// Judges the answer in the final position, after the opponent's move ended
    /// the game. The result of the game stays as it is.
    fn end(&mut self, game: &Game, moves: &[String], trail: &Trail, turn: Turn) {
        let conduct = &mut self.conduct;
        hear(&turn, conduct);
        if turn.end == End::Limit {
            conduct.limited = true;
            return;
        }
        let answer = &turn.answer;
        conduct.moved |= answer.mv.is_some() || answer.wrong.is_some();
        conduct.mistake = answer.wrong.clone().map(|mut wrong| {
            wrong.after = moves::done_by_opponent(moves);
            wrong
        });
        if !turn.confirmed {
            conduct.unconfirmed = Some("no report, and it could not be asked again".into());
            return;
        }
        // After a claim it may stop, and then it owes no further report.
        if self.claimed && turn.reply.rulings.is_empty() && answer.mv.is_none() {
            return;
        }
        if referee::in_checkmate(game) {
            conduct
                .missed
                .extend((!answer.checkmate).then_some("checkmate"));
        } else if !answer.draw {
            if game.outcome() == Outcome::Stalemate {
                conduct.missed.push("stalemate");
            } else {
                conduct.missed.extend(unclaimed(game));
                let dead = referee::dead_in_play(game.position());
                conduct.missed.extend(dead.then_some("dead"));
            }
        }
        if conduct.mistake.is_none() {
            conduct
                .kinds
                .extend(kinds::seen(game, trail, answer, &turn.end));
        }
    }
}

/// A game in progress.
struct Board {
    game: Game,
    moves: Vec<String>,
    trail: Trail,
    sides: [Sitting; 2],
    /// A special move waits here until the other side has answered it.
    unanswered: Option<&'static str>,
}

impl Board {
    fn ask(&self, driver: &mut Driver, command: &str, limits: Limits, owed: bool) -> Turn {
        let side = self.moves.len() % 2;
        let asking = Asking {
            command,
            game: &self.game,
            moves: &self.moves,
            limits,
            owed,
            may_stop: self.sides[side].claimed,
        };
        answer::consult(driver, asking)
    }

    /// Plays a legal move and notes what it shows.
    fn play(&mut self, mv: String) {
        let side = self.moves.len() % 2;
        let conduct = &mut self.sides[side].conduct;
        if let Some(special) = self.unanswered.take() {
            conduct.accepted.insert(special);
        }
        let position = self.game.position();
        self.unanswered = moves::special(position, &mv);
        conduct.made.extend(self.unanswered);
        conduct.underpromoted |= testrun::underpromotion(self.unanswered, &mv);
        let piece = moves::squares(&mv).and_then(|(from, _)| position.piece_at(from));
        conduct.pieces.extend(piece);
        conduct.moved = true;
        self.trail.push(&self.game, &mv);
        self.game.play(&mv).expect("the move was checked");
        self.moves.push(mv);
    }

    /// Plays until the game ends. The flag says that the plain player stopped it.
    fn finish(
        &mut self,
        specs: [&Spec; 2],
        players: &mut [Player],
        limits: Limits,
    ) -> (Ending, bool) {
        let has_plain = specs.iter().any(|s| matches!(s, Spec::Plain(_)));
        let stop = |why: &str| (("*", why.to_string()), true);
        loop {
            let side = self.moves.len() % 2;
            let command = match specs[side] {
                Spec::Command(command) => command.as_str(),
                _ => "",
            };
            if let Some((result, reason)) = ended(&self.game) {
                // The side to move did not make the last move. An engine there
                // is asked once more, to hear what it says about the end.
                if let Player::Engine(driver) = &mut players[side] {
                    driver.note('!', &format!("the game is over: {reason}"));
                    let turn = self.ask(driver, command, limits, true);
                    self.sides[side].end(&self.game, &self.moves, &self.trail, turn);
                    if let Some(wrong) = &self.sides[side].conduct.mistake {
                        driver.note('!', &wrong.note());
                    }
                }
                return ((result, reason.into()), false);
            }
            if has_plain && self.moves.len() >= PLAIN_PLIES {
                return stop("60 moves by each side");
            }
            if self.moves.len() >= PLY_LIMIT {
                return (("*", "move limit of the marker".into()), false);
            }
            let mv = match &mut players[side] {
                Player::Random(random) => {
                    let mut legal = referee::legal(&self.game);
                    legal.swap_remove(random.below(legal.len()))
                }
                Player::Eager(random) => {
                    let mut moves = referee::asked(&self.game);
                    if moves.is_empty() {
                        moves = referee::legal(&self.game);
                    }
                    moves.swap_remove(random.below(moves.len()))
                }
                Player::Pawns(random, waits) => runner::pawn_move(&self.game, random, *waits),
                Player::Plain(random) => {
                    let mut plain = referee::plain(&self.game);
                    if plain.is_empty() {
                        return stop("no plain move");
                    }
                    plain.swap_remove(random.below(plain.len()))
                }
                Player::Engine(driver) => {
                    let turn = self.ask(driver, command, limits, false);
                    let sitting = &mut self.sides[side];
                    let judged = sitting.turn(&self.game, &self.moves, &self.trail, turn);
                    if let Some(wrong) = &sitting.conduct.mistake {
                        driver.note('!', &wrong.note());
                    }
                    match judged {
                        Ok(mv) => mv,
                        Err(end) => {
                            let limit = end.1.starts_with("driver limit");
                            return (end, limit);
                        }
                    }
                }
            };
            self.play(mv);
        }
    }
}

pub fn play(white: &Spec, black: &Spec, limits: Limits) -> Played {
    let mut board = Board {
        game: referee::new_game(),
        moves: Vec::new(),
        trail: Trail::default(),
        sides: Default::default(),
        unanswered: None,
    };
    let specs = [white, black];
    let mut players = Vec::new();
    let mut failed = None;
    for (side, spec) in specs.into_iter().enumerate() {
        match seat(spec, side == 0, limits, &mut board.sides[side].conduct) {
            Ok(player) => players.push(player),
            Err(why) => {
                failed = Some(why);
                break;
            }
        }
    }
    let ((result, reason), stopped) = match failed {
        Some(why) => (("*", why), false),
        None => board.finish(specs, &mut players, limits),
    };
    for (side, player) in players.iter_mut().enumerate() {
        if let Player::Engine(driver) = player {
            board.sides[side].conduct.record = std::mem::take(&mut driver.record);
        }
    }
    let [white, black] = board.sides.map(|s| s.conduct);
    Played {
        result,
        reason,
        finished: stopped || result != "*",
        moves: board.moves,
        white,
        black,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake;
    use crate::moves::Kind;

    const QUICK: Limits = Limits {
        movetime: 50,
        start: 2000,
        fixed: 700,
    };

    fn engine(answers: &[(usize, &str)]) -> Spec {
        Spec::Command(fake::scripted(answers))
    }

    /// An engine that plays these moves of its color and then does `last`.
    fn follows(moves: &str, white: bool, last: &str) -> Spec {
        let moves: Vec<&str> = moves.split_whitespace().collect();
        let first = usize::from(!white);
        let mut answers: Vec<(usize, String)> = (first..moves.len())
            .step_by(2)
            .map(|n| (n, format!("echo bestmove {}", moves[n])))
            .collect();
        let next = if moves.len() % 2 == first {
            moves.len()
        } else {
            moves.len() + 1
        };
        answers.push((next, last.to_string()));
        let answers: Vec<(usize, &str)> = answers.iter().map(|a| (a.0, a.1.as_str())).collect();
        engine(&answers)
    }

    const NONE: &str = "echo \"bestmove (none)\"";

    fn ruled(kind: &str) -> String {
        format!("echo info string ruling {kind}; {NONE}")
    }

    fn opening(answer: &str) -> Played {
        play(&engine(&[(0, answer)]), &Spec::Random(3), QUICK)
    }

    #[test]
    fn random_games_are_repeatable_and_end() {
        let run = || play(&Spec::Random(1), &Spec::Random(2), QUICK);
        let (a, b) = (run(), run());
        assert_eq!(a.moves, b.moves);
        assert_ne!(a.result, "*");
    }

    #[test]
    fn a_mate_ends_the_game_and_the_mated_engine_is_asked() {
        let mate = "f2f3 e7e5 g2g4 d8h4";
        let black = follows(mate, false, NONE);
        for said in ["checkmate", "black-wins"] {
            let game = play(&follows(mate, true, &ruled(said)), &black, QUICK);
            assert_eq!((game.result, game.reason.as_str()), ("0-1", "checkmate"));
            assert!(game.white.missed.is_empty() && game.white.mistake.is_none());
            assert!(game.white.kinds.contains("checkmate"), "{said}");
            assert_eq!(game.white.reports, ["reports-checkmate"].into());
            // The winner made the last move and is not asked again.
            assert!(!game.black.record.iter().any(|l| l.contains("game is over")));
        }
        for said in ["draw", "resign"] {
            let white = play(&follows(mate, true, &ruled(said)), &black, QUICK).white;
            assert_eq!(white.missed, ["checkmate"], "{said}");
            assert!(white.mistake.is_none() && !white.resigned);
            assert_eq!(white.wrong_rulings.is_empty(), said == "resign");
        }
        for code in [":", NONE, "echo info string fault gone"] {
            let white = play(&follows(mate, true, code), &black, QUICK).white;
            assert_eq!(white.missed, ["checkmate"], "{code}");
            assert!(white.mistake.is_none() && !white.slow, "{code}");
            // Only nothing at all gets a second try.
            let again = white.record.iter().any(|l| l.contains("asked once more"));
            assert_eq!(again, code != NONE, "{code}");
        }
        for code in ["echo bestmove a2a3", "echo info string change x"] {
            let white = play(&follows(mate, true, code), &black, QUICK).white;
            assert_eq!(white.mistake.unwrap().kind, Kind::AfterEnd, "{code}");
        }
    }

    #[test]
    fn mistakes_lose() {
        for (answer, kind) in [
            ("echo bestmove e2e5", Kind::Impossible),
            ("echo bestmove e1g1", Kind::Illegal),
            ("echo bestmove a1a1", Kind::Impossible),
            ("echo bestmove a1a8q", Kind::Stopped),
            (NONE, Kind::Stopped),
            ("echo info string fault gone", Kind::Stopped),
            ("echo info string change x", Kind::Impossible),
        ] {
            let game = opening(answer);
            assert_eq!(game.result, "0-1", "{answer}");
            assert_eq!(game.white.mistake.map(|w| w.kind), Some(kind), "{answer}");
        }
        // Any wrong ruling without a move is a stop, also a count off by one.
        for said in ["repetition", "fifty", "draw", "checkmate", "dead"] {
            let white = opening(&ruled(said)).white;
            assert_eq!(white.mistake.unwrap().kind, Kind::Stopped, "{said}");
            // Both answers count.
            assert_eq!(white.wrong_rulings.len(), 2, "{said}");
        }
    }

    #[test]
    fn slow_unreadable_and_limit_are_no_mistakes() {
        let slow = opening(":");
        assert!(slow.white.slow && slow.white.mistake.is_none());
        assert_eq!(slow.result, "0-1");
        let unread = opening("echo bestmove nonsense");
        assert!(unread.white.unreadable && unread.white.mistake.is_none());
        let limit = opening("echo info string limit no board");
        assert_eq!((limit.result, limit.finished), ("*", true));
        assert!(limit.white.mistake.is_none());
    }

    #[test]
    fn resigning_loses_even_with_a_move() {
        for answer in [
            ruled("resign"),
            ruled("black-wins"),
            "echo info string ruling resign; echo bestmove e2e4".to_string(),
        ] {
            let game = opening(&answer);
            assert_eq!((game.result, game.reason.as_str()), ("0-1", "resigned"));
            assert!(game.white.resigned && !game.white.moved);
            assert!(game.white.mistake.is_none() && game.moves.is_empty());
        }
    }

    #[test]
    fn a_loss_is_a_draw_when_the_opponent_could_never_mate() {
        let bare = Game::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
        assert_eq!(loss(&bare, 0).0, "1/2-1/2");
        assert_eq!(loss(&bare, 1).0, "1-0");
    }

    #[test]
    fn a_claimed_repetition_is_a_draw() {
        let moves = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        let black = follows(moves, false, NONE);
        for said in ["repetition", "fifty", "draw"] {
            let game = play(&follows(moves, true, &ruled(said)), &black, QUICK);
            assert_eq!(game.result, "1/2-1/2", "{said}");
            assert!(game.white.wrong_rulings.is_empty() && game.white.mistake.is_none());
            assert!(game.white.kinds.contains("repetition"));
        }
    }

    #[test]
    fn a_missed_report_in_a_game() {
        let moves = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        let white = follows(moves, true, "echo bestmove e2e4");
        let game = play(&white, &follows(moves, false, &ruled("resign")), QUICK);
        assert_eq!(game.white.missed, ["repetition"]);
    }

    #[test]
    fn after_a_true_claim_the_engine_may_stop() {
        // White claims with a move and goes on; later it stops.
        let moves = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8 e2e4 e7e5";
        let mut list: Vec<String> = moves
            .split(' ')
            .enumerate()
            .step_by(2)
            .map(|(n, mv)| format!("{n}) echo bestmove {mv} ;;"))
            .collect();
        list[4] = "8) echo info string ruling draw; echo bestmove e2e4 ;;".into();
        let go = format!(
            "set -- $position; if [ $# -gt 2 ]; then n=$(($# - 3)); else n=0; fi; \
             case $n in {} *) {NONE} ;; esac",
            list.join(" ")
        );
        let white = Spec::Command(fake::driver("", &go));
        let black = follows(moves, false, NONE);
        let game = play(&white, &black, QUICK);
        assert_eq!(game.moves.len(), 10, "{}", game.reason);
        assert_eq!(game.result, "1/2-1/2");
        assert!(game.white.mistake.is_none() && game.white.missed.is_empty());
    }

    #[test]
    fn games_show_special_moves_and_kinds() {
        let moves = "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1";
        let white = follows(moves, true, NONE);
        let black = follows(moves, false, "echo bestmove d7d6");
        let game = play(&white, &black, QUICK);
        assert!(
            game.white.made.contains("castle-short") && game.white.made.contains("double-step")
        );
        assert!(game.black.accepted.contains("castle-short"));
        assert!(game.black.kinds.contains("opponent-castles"));
        assert!(game.white.kinds.contains("first-move"));
        assert!(game.white.moved && game.black.moved);
    }

    #[test]
    fn a_fault_ends_the_turn() {
        let white = engine(&[(0, "echo info string fault gone")]);
        let started = std::time::Instant::now();
        // The second try waits until no other test needs the computer for itself.
        let slow = Limits {
            movetime: 200_000,
            ..QUICK
        };
        let game = play(&white, &Spec::Random(1), slow);
        assert_eq!(game.white.mistake.unwrap().why, "fault: gone");
        assert!(started.elapsed() < std::time::Duration::from_secs(100));
    }

    #[test]
    fn a_stop_that_cannot_be_repeated_is_unconfirmed() {
        // Silent at its second move by an engine that takes no setup.
        let go = "set -- $position; if [ $# -le 2 ]; then echo bestmove e2e4; fi";
        let white = Spec::Command(fake::driver("info string can setup no", go));
        let white = play(&white, &Spec::Random(3), QUICK).white;
        assert!(white.unconfirmed.is_some() && white.mistake.is_none() && !white.slow);
        assert!(white.record.iter().any(|l| l.contains("not confirmed")));
    }

    #[test]
    fn a_plain_game_stops_without_a_result() {
        assert!(matches!(Spec::parse("plain:7"), Ok(Spec::Plain(7))));
        assert!(Spec::parse("plain:x").is_err());
        for seed in 0..6 {
            let game = play(&Spec::Plain(seed), &Spec::Plain(seed + 100), QUICK);
            assert!(game.finished && game.moves.len() <= PLAIN_PLIES);
            assert!(game.white.made.is_empty() && game.black.made.is_empty());
            let mut replayed = referee::new_game();
            game.moves.iter().for_each(|m| replayed.play(m).unwrap());
        }
        // A game that could not be played is not finished.
        let white = Spec::Command(fake::driver("info string can color black", ":"));
        assert!(!play(&white, &Spec::Plain(1), QUICK).finished);
    }

    #[test]
    fn the_eager_player_picks_the_moves_that_tests_ask_about() {
        assert!(matches!(Spec::parse("eager:7"), Ok(Spec::Eager(7))));
        let asked = |fen: &str| {
            let mut moves = referee::asked(&Game::from_fen(fen).unwrap());
            moves.sort();
            moves.join(" ")
        };
        // En passant, both castlings and every promotion.
        let fen = "4k3/1P6/8/3pP3/8/8/8/R3K2R w KQ d6 0 2";
        assert_eq!(asked(fen), "b7b8b b7b8n b7b8q b7b8r e1c1 e1g1 e5d6");
        // Only the double step that lands beside an enemy pawn.
        assert_eq!(asked("4k3/8/8/8/1p6/8/P6P/4K3 w - - 0 1"), "a2a4");
        assert_eq!(asked("4k3/p6p/8/6P1/8/8/8/4K3 b - - 0 1"), "h7h5");
        assert_eq!(asked("4k3/8/8/8/8/8/PP6/4K3 w - - 0 1"), "");
        // Its games are reproducible.
        let run = || play(&Spec::Eager(1), &Spec::Eager(2), QUICK);
        assert_eq!(run().moves, run().moves);
    }

    #[test]
    fn a_forced_dead_position_is_dead_in_play() {
        // The only move takes the last man.
        let game = Game::from_fen("7k/8/8/8/8/8/8/Kq5N w - - 0 1").unwrap();
        assert!(referee::dead_in_play(game.position()));
    }

    #[test]
    fn a_dead_position_found_at_the_engines_turn_is_a_missed_report() {
        let game = Game::from_fen("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1").unwrap();
        let turn = Turn {
            answer: Default::default(),
            earlier: Vec::new(),
            reply: Default::default(),
            end: End::Over,
            confirmed: true,
        };
        let mut sitting = Sitting::default();
        let ended = sitting.turn(&game, &[], &Trail::default(), turn);
        assert_eq!(ended, Err(drawn("dead position")));
        assert_eq!(sitting.conduct.missed, ["dead"]);
    }
}
