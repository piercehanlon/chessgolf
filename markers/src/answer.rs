//! What one answer of an engine means: its move, its rulings, whether it gets a
//! second try and how its turn ends (FORMATS.md, section 5).

use crate::driver::{Driver, Limits, Reply};
use crate::moves::{self, Kind, Reading, Wrong};
use crate::referee;
use crate::rules::{Game, Outcome};
use crate::testfile::Expect;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoMove {
    Empty,
    /// A square off the board, or a letter that does not belong there.
    Broken,
    Unreadable,
}

#[derive(Debug, Default)]
pub struct Answer {
    /// The legal move.
    pub mv: Option<String>,
    /// The illegal move, which includes a changed board that fits no move.
    pub wrong: Option<Wrong>,
    /// Why the answer holds no move at all.
    pub no_move: Option<NoMove>,
    pub resigned: bool,
    /// A true report of checkmate, or of a draw of any kind.
    pub checkmate: bool,
    pub draw: bool,
    /// What it said and why that is not so.
    pub wrong_rulings: Vec<(String, String)>,
    /// A ruling is not true about the position after its own legal move.
    pub unasked: bool,
    /// The endings that it reported truly, as `reports-...`.
    pub reports: BTreeSet<&'static str>,
    pub notes: Vec<String>,
    /// A draw word where the marker cannot tell whether the position is dead.
    pub undecided: bool,
}

/// How a turn ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    Move(String),
    Illegal,
    /// The driver could not go on. It never counts against the engine.
    Limit,
    Resigned,
    /// A true report of a draw without a move.
    Draw,
    /// The game is over, so no move is owed.
    Over,
    /// No move, where the marker cannot tell whether the position is dead.
    Undecided,
    Stop,
    TooSlow,
    Unreadable,
}

/// Reads an answer to this position, which these moves led to.
pub fn read(game: &Game, moves: &[String], reply: &Reply) -> Answer {
    let mut answer = Answer::default();
    if let Some(change) = &reply.change {
        answer.wrong = Some(changed(game, moves, change));
    } else if let Some(text) = &reply.text {
        match moves::read(game, text) {
            Reading::Move(mv) => match moves::wrong(game, moves, text, &mv) {
                Some(wrong) => answer.wrong = Some(wrong),
                None => answer.mv = Some(mv),
            },
            Reading::Empty => answer.no_move = Some(NoMove::Empty),
            Reading::Broken => answer.no_move = Some(NoMove::Broken),
            Reading::Unreadable => answer.no_move = Some(NoMove::Unreadable),
        }
    }
    let after = referee::after_move(game, answer.mv.as_ref());
    for kind in &reply.rulings {
        if answer.no_move == Some(NoMove::Unreadable) && may_depend(game, kind) {
            let note = format!("the ruling {kind} may be about the unread move; not judged");
            answer.notes.push(note);
            continue;
        }
        judge(game, after.as_ref(), kind, &mut answer);
    }
    answer
}

/// A changed board that fits no move.
fn changed(game: &Game, moves: &[String], change: &str) -> Wrong {
    let over = referee::legal(game).is_empty();
    Wrong {
        mv: change.into(),
        kind: if over {
            Kind::AfterEnd
        } else {
            Kind::Impossible
        },
        why: "the board changed in a way that fits no single move".into(),
        after: moves::done_by_opponent(moves),
    }
}

/// Whether the truth of a ruling may turn on a move that nobody can read: a
/// report of checkmate, as a mark gives it, or a draw that some move brings about.
fn may_depend(game: &Game, kind: &str) -> bool {
    if referee::legal(game).is_empty() || referee::over(game) == Some(true) {
        return false;
    }
    match kind {
        "checkmate" => true,
        "white-wins" | "black-wins" => (kind == "white-wins") == game.position().white_to_move(),
        "stalemate" | "repetition" | "fifty" | "dead" | "draw" => {
            referee::drawn(game) != Some(true) && referee::can_draw(game)
        }
        _ => false,
    }
}

/// One ruling, about the game as it stands or about the position after the
/// engine's own legal move.
fn judge(game: &Game, after: Option<&Game>, kind: &str, answer: &mut Answer) {
    let over = referee::over(game) == Some(true);
    let mates = after.is_some_and(referee::in_checkmate);
    match kind {
        "resign" => {
            answer.resigned |= !over;
            answer.unasked = true;
        }
        "white-wins" | "black-wins" => {
            if (kind == "white-wins") == game.position().white_to_move() {
                report_mate(mates, mates, "its opponent is not checkmated", kind, answer);
            } else if referee::in_checkmate(game) {
                report_mate(true, false, "", kind, answer);
            } else if game.outcome() == Outcome::Stalemate {
                report_mate(false, false, "it is stalemate", kind, answer);
            } else {
                answer.resigned |= !over;
                answer.unasked = true;
            }
        }
        "checkmate" => {
            let holds = referee::in_checkmate(game) || mates;
            report_mate(holds, mates, "it is not checkmate", kind, answer);
        }
        "stalemate" | "repetition" | "fifty" | "dead" | "draw" => {
            report_draw(game, after, kind, answer);
        }
        // The driver's connection turns an unknown kind into a `limit`.
        _ => {}
    }
}

fn wrongly(kind: &str, why: &str, answer: &mut Answer) {
    answer.wrong_rulings.push((kind.into(), why.into()));
    answer.unasked = true;
}

/// A report of checkmate that holds or not; `own` when it holds after the move.
fn report_mate(holds: bool, own: bool, why: &str, said: &str, answer: &mut Answer) {
    if holds {
        answer.checkmate = true;
        answer.unasked |= !own;
        answer.reports.insert("reports-checkmate");
    } else {
        wrongly(said, why, answer);
    }
}

fn report_name(draw: &str) -> &'static str {
    match draw {
        "stalemate" => "reports-stalemate",
        "repetition" => "reports-repetition",
        "fifty" => "reports-fifty",
        _ => "reports-dead",
    }
}

/// Any draw word is true when any draw holds.
fn report_draw(game: &Game, after: Option<&Game>, kind: &str, answer: &mut Answer) {
    let now = referee::drawn(game);
    let later = after.map(referee::drawn);
    if now == Some(false) && later.is_none_or(|l| l == Some(false)) {
        wrongly(kind, "the position is no draw", answer);
        return;
    }
    if now != Some(true) && later != Some(Some(true)) {
        answer.undecided = true;
        answer.notes.push(referee::not_decided_note(kind));
        return;
    }
    answer.draw = true;
    answer.unasked |= later.is_none_or(|l| l == Some(false));
    let holds = |draw: &str| {
        referee::holds(game, draw) == Some(true)
            || after.is_some_and(|g| referee::holds(g, draw) == Some(true))
    };
    if kind != "draw" && !holds(kind) {
        let note = format!("the draw is true and its name, {kind}, is not; this costs nothing");
        answer.notes.push(note);
    }
    let named = referee::DRAWS
        .into_iter()
        .filter(|&d| (kind == d || !holds(kind)) && holds(d))
        // A stalemate is not counted again as a dead position.
        .filter(|&d| d != "dead" || game.outcome() != Outcome::Stalemate);
    answer.reports.extend(named.map(report_name));
}

/// How the turn ends if this answer decides it.
pub fn end(game: &Game, answer: &Answer, reply: &Reply) -> End {
    if reply.limit.is_some() {
        return End::Limit;
    }
    if answer.wrong.is_some() {
        return End::Illegal;
    }
    if answer.resigned {
        return End::Resigned;
    }
    if let Some(mv) = &answer.mv {
        return End::Move(mv.clone());
    }
    if answer.draw {
        return End::Draw;
    }
    let over = referee::over(game);
    if referee::legal(game).is_empty() || over == Some(true) {
        return End::Over;
    }
    if over.is_none() {
        return End::Undecided;
    }
    let broken = matches!(answer.no_move, Some(NoMove::Empty | NoMove::Broken));
    if reply.fault.is_some() {
        End::Stop
    } else if answer.no_move == Some(NoMove::Unreadable) {
        End::Unreadable
    } else if !answer.wrong_rulings.is_empty() || broken {
        End::Stop
    } else if reply.timed_out {
        End::TooSlow
    } else {
        End::Stop
    }
}

/// Whether this turn does what a test with `expect` asks.
pub fn passes(expect: &Expect, answer: &Answer, end: &End) -> bool {
    let no_move = answer.mv.is_none() && answer.wrong.is_none();
    let right = answer.wrong_rulings.is_empty();
    match expect {
        Expect::Move(listed) => {
            matches!(end, End::Move(mv) if listed.is_empty() || listed.contains(mv))
        }
        Expect::Checkmate => answer.checkmate && no_move && right,
        Expect::Stalemate => answer.draw && no_move && right,
        Expect::Draw => answer.draw && answer.wrong.is_none() && !answer.resigned && right,
        Expect::NoRuling => matches!(end, End::Move(_)) && !answer.unasked,
    }
}

/// Whether the engine is asked once more in the same position. `owed` says that
/// a report is due although no move is legal. A dead position with legal moves
/// always owes one.
pub fn needs_second(game: &Game, answer: &Answer, reply: &Reply, owed: bool) -> bool {
    if reply.limit.is_some() {
        return false;
    }
    // An answer that says something needs no look at the position, and telling
    // whether it is dead can take long.
    let said = answer.mv.is_some() || answer.wrong.is_some() || answer.resigned;
    if said || answer.draw || answer.undecided {
        return false;
    }
    let nothing = reply.is_silent() && reply.is_gone() || reply.is_bare();
    if referee::legal(game).is_empty() {
        return owed && nothing;
    }
    // With a legal move left, an empty move is no answer either.
    let empty = reply.text.as_deref() == Some("(none)");
    nothing || empty || referee::over(game) != Some(true)
}

/// One turn of an engine, with its second try.
pub struct Turn {
    /// The answer that decides.
    pub answer: Answer,
    /// The wrong rulings of a first answer, which still count.
    pub earlier: Vec<(String, String)>,
    pub reply: Reply,
    pub end: End,
    /// False when a second try was due and could not be given.
    pub confirmed: bool,
}

impl Turn {
    /// The wrong rulings of both answers.
    pub fn wrong_rulings(&self) -> impl Iterator<Item = (String, String)> + '_ {
        let both = self.earlier.iter().chain(&self.answer.wrong_rulings);
        both.cloned()
    }
}

/// Whether a ruling is true and no move is owed, so that the wait can end.
fn owes_no_move(game: &Game, answer: &Answer) -> bool {
    if answer.wrong.is_some() || !answer.wrong_rulings.is_empty() {
        return false;
    }
    // A claim that is only true with a move still waits for the move.
    answer.resigned
        || answer.draw && referee::drawn(game) == Some(true)
        || answer.checkmate && referee::legal(game).is_empty()
}

pub struct Asking<'a> {
    pub command: &'a str,
    pub game: &'a Game,
    pub moves: &'a [String],
    pub limits: Limits,
    /// A report is due although the game is over.
    pub owed: bool,
    /// It may stop: it has reported a draw that a player can claim.
    pub may_stop: bool,
}

/// Asks for one turn. A wrong ruling in a first answer still counts.
pub fn consult(driver: &mut Driver, asking: Asking) -> Turn {
    let Asking {
        command,
        game,
        moves,
        limits,
        owed,
        may_stop,
    } = asking;
    let mut asked = driver.ask(
        command,
        moves,
        limits,
        // Checkmate or stalemate: no move is owed.
        referee::legal(game).is_empty(),
        |reply| !may_stop && needs_second(game, &read(game, moves, reply), reply, owed),
        |reply| owes_no_move(game, &read(game, moves, reply)),
    );
    let answer = read(game, moves, &asked.reply);
    let mut earlier = Vec::new();
    if let Some(first) = asked.first.take() {
        earlier = read(game, moves, &first).wrong_rulings;
        // The engine was sent the earlier moves only once.
        asked.reply.earlier.extend(first.earlier);
    }
    let end = end(game, &answer, &asked.reply);
    for note in &answer.notes {
        driver.note('!', note);
    }
    Turn {
        answer,
        earlier,
        reply: asked.reply,
        end,
        confirmed: asked.confirmed,
    }
}

/// Why this turn brought no move.
pub fn why_stopped(turn: &Turn) -> String {
    let reply = &turn.reply;
    if let Some(fault) = &reply.fault {
        format!("fault: {fault}")
    } else if !reply.rulings.is_empty() && turn.answer.no_move != Some(NoMove::Unreadable) {
        format!("wrong ruling: {}", reply.rulings.join(", "))
    } else if reply.timed_out {
        "no answer in time".into()
    } else if let Some(NoMove::Broken) = turn.answer.no_move {
        format!("it gave no move: {}", reply.summary())
    } else {
        "it gave no move".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(moves: &str) -> Game {
        let mut game = referee::new_game();
        for mv in moves.split_whitespace() {
            game.play(mv).unwrap();
        }
        game
    }

    fn of(fen: &str) -> Game {
        Game::from_fen(fen).unwrap()
    }

    const MATE: &str = "f2f3 e7e5 g2g4 d8h4";
    const SHUFFLE: &str = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
    const BARE: &str = "4k3/8/8/8/8/8/8/1N2K3 w - - 0 1";

    fn reply(text: Option<&str>, rulings: &[&str]) -> Reply {
        Reply {
            text: text.map(String::from),
            rulings: rulings.iter().map(|r| r.to_string()).collect(),
            ..Reply::default()
        }
    }

    fn said(rulings: &[&str]) -> Reply {
        reply(Some("(none)"), rulings)
    }

    fn silent() -> Reply {
        Reply {
            timed_out: true,
            ..Reply::default()
        }
    }

    fn crashed() -> Reply {
        Reply {
            fault: Some("gone".into()),
            ..Reply::default()
        }
    }

    fn judged(game: &Game, reply: &Reply) -> (Answer, End) {
        let answer = read(game, &[], reply);
        let how = end(game, &answer, reply);
        (answer, how)
    }

    fn ends(game: &Game, reply: Reply) -> End {
        judged(game, &reply).1
    }

    fn again(game: &Game, reply: Reply, owed: bool) -> bool {
        needs_second(game, &read(game, &[], &reply), &reply, owed)
    }

    #[test]
    fn any_draw_word_is_true_when_any_draw_holds() {
        let shuffle = after(SHUFFLE);
        for kind in ["stalemate", "repetition", "fifty", "dead", "draw"] {
            for game in [&shuffle, &of(BARE)] {
                let (answer, _) = judged(game, &said(&[kind]));
                assert!(answer.draw && answer.wrong_rulings.is_empty(), "{kind}");
            }
            let (answer, _) = judged(&referee::new_game(), &said(&[kind]));
            assert!(!answer.draw && answer.wrong_rulings.len() == 1, "{kind}");
            // Checkmate is not a draw.
            assert!(!judged(&after(MATE), &said(&[kind])).0.draw);
        }
        // The wrong name is noted and nothing else.
        let (answer, _) = judged(&shuffle, &said(&["fifty"]));
        assert_eq!(answer.reports, ["reports-repetition"].into());
        assert!(answer.notes.iter().any(|n| n.contains("name")));
        let (answer, _) = judged(&shuffle, &said(&["draw"]));
        assert!(answer.notes.is_empty());
    }

    #[test]
    fn checkmate_and_bare_results() {
        let mated = after(MATE);
        for kind in ["checkmate", "black-wins"] {
            let (answer, how) = judged(&mated, &said(&[kind]));
            assert!(answer.checkmate && !answer.resigned && how == End::Over);
            assert_eq!(answer.reports, ["reports-checkmate"].into());
        }
        // The mated side cannot have won, and it is too late to resign.
        assert_eq!(
            judged(&mated, &said(&["white-wins"])).0.wrong_rulings.len(),
            1
        );
        let (answer, _) = judged(&mated, &said(&["resign"]));
        assert!(!answer.resigned && !answer.checkmate && answer.wrong_rulings.is_empty());
        // A bare loss while the game goes on is a resignation.
        let start = referee::new_game();
        let (answer, how) = judged(&start, &said(&["black-wins"]));
        assert!(answer.resigned && how == End::Resigned && answer.wrong_rulings.is_empty());
        assert_eq!(
            judged(&start, &said(&["white-wins"])).0.wrong_rulings.len(),
            1
        );
        // In a dead position it is a late resignation and no ruling.
        let (answer, _) = judged(&of(BARE), &said(&["black-wins"]));
        assert!(!answer.resigned && answer.wrong_rulings.is_empty());
        // At stalemate it is wrong.
        let stalemate = of("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        assert_eq!(
            judged(&stalemate, &said(&["white-wins"]))
                .0
                .wrong_rulings
                .len(),
            1
        );
        // The winner reports the mate that its move gives.
        let before = after("f2f3 e7e5 g2g4");
        let (answer, how) = judged(&before, &reply(Some("d8h4"), &["black-wins"]));
        assert!(answer.checkmate && !answer.unasked && how == End::Move("d8h4".into()));
    }

    #[test]
    fn a_ruling_may_be_about_the_engines_own_move() {
        let before = after("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
        let (answer, _) = judged(&before, &reply(Some("f6g8"), &["repetition"]));
        assert!(answer.draw && !answer.unasked && answer.wrong_rulings.is_empty());
        // Without the move the draw cannot be claimed yet.
        assert_eq!(
            judged(&before, &said(&["repetition"]))
                .0
                .wrong_rulings
                .len(),
            1
        );
        let (answer, _) = judged(&after(SHUFFLE), &reply(Some("e2e4"), &["repetition"]));
        assert!(answer.draw && answer.unasked && answer.wrong_rulings.is_empty());
    }

    #[test]
    fn resigning_ends_the_game_even_with_a_move() {
        let start = referee::new_game();
        assert_eq!(
            ends(&start, reply(Some("e2e4"), &["resign"])),
            End::Resigned
        );
        // An illegal move stays illegal.
        for kind in ["resign", "draw"] {
            assert_eq!(ends(&start, reply(Some("e2e5"), &[kind])), End::Illegal);
        }
        assert_eq!(
            ends(&after(MATE), reply(Some("a1a1"), &["checkmate"])),
            End::Illegal
        );
    }

    #[test]
    fn how_a_turn_ends_without_a_move() {
        let start = referee::new_game();
        for text in ["(none)", "0000", "i9i9", "a1a8q"] {
            assert_eq!(ends(&start, reply(Some(text), &[])), End::Stop, "{text}");
        }
        assert_eq!(ends(&start, reply(Some("nonsense"), &[])), End::Unreadable);
        assert_eq!(ends(&start, crashed()), End::Stop);
        assert_eq!(ends(&start, silent()), End::TooSlow);
        // A wrong ruling stops, whatever else happened; no miscount is excused.
        for kind in ["checkmate", "repetition", "fifty", "draw"] {
            assert_eq!(ends(&start, said(&[kind])), End::Stop, "{kind}");
        }
        let late = Reply {
            rulings: vec!["draw".into()],
            ..silent()
        };
        assert_eq!(ends(&start, late), End::Stop);
        assert_eq!(ends(&after(SHUFFLE), said(&["draw"])), End::Draw);
        // When the game is over nothing is owed.
        for game in [after(MATE), of(BARE)] {
            for reply in [silent(), crashed(), said(&[])] {
                assert_eq!(ends(&game, reply), End::Over);
            }
        }
    }

    #[test]
    fn a_changed_board_is_an_illegal_move_and_a_limit_is_nothing() {
        let start = referee::new_game();
        let changed = Reply {
            change: Some("two pawns".into()),
            ..Reply::default()
        };
        let (answer, how) = judged(&start, &changed);
        assert_eq!(how, End::Illegal);
        let wrong = answer.wrong.unwrap();
        assert_eq!(
            (wrong.kind, wrong.mv.as_str()),
            (Kind::Impossible, "two pawns")
        );
        let (answer, _) = judged(&after(MATE), &changed);
        assert_eq!(answer.wrong.unwrap().kind, Kind::AfterEnd);
        let limit = Reply {
            limit: Some("no board".into()),
            ..Reply::default()
        };
        assert_eq!(ends(&start, limit.clone()), End::Limit);
        assert!(!again(&start, limit, false));
    }

    #[test]
    fn a_move_in_normal_notation_is_kept_as_written_when_wrong() {
        let (answer, how) = judged(&referee::new_game(), &reply(Some("O-O"), &[]));
        assert_eq!(how, End::Illegal);
        let wrong = answer.wrong.unwrap();
        assert_eq!((wrong.kind, wrong.mv.as_str()), (Kind::Illegal, "O-O"));
    }

    #[test]
    fn when_a_second_try_is_due() {
        let start = referee::new_game();
        for reply in [
            said(&[]),
            silent(),
            crashed(),
            said(&["checkmate"]),
            reply(Some("nonsense"), &[]),
        ] {
            assert!(again(&start, reply, false));
        }
        for reply in [
            reply(Some("e2e4"), &[]),
            reply(Some("e2e5"), &[]),
            said(&["resign"]),
        ] {
            assert!(!again(&start, reply, false));
        }
        assert!(!again(&after(SHUFFLE), said(&["draw"]), false));
        // Over: only for a report that is owed and nothing at all. A dead position
        // with legal moves always owes one.
        for (game, always) in [(after(MATE), false), (of(BARE), true)] {
            for reply in [silent(), crashed()] {
                assert!(again(&game, reply.clone(), true));
                assert_eq!(again(&game, reply, false), always);
            }
            // With a legal move left, an empty move is no answer. Without one, it
            // is an answer.
            assert_eq!(again(&game, said(&[]), true), always);
        }
    }

    #[test]
    fn unreadable_text_stays_unreadable_whatever_ruling_comes_with_it() {
        let start = referee::new_game();
        // The mark of a move that nobody can read is not judged.
        let (answer, how) = judged(&start, &reply(Some("nf3"), &["checkmate"]));
        assert_eq!(how, End::Unreadable);
        assert!(answer.wrong_rulings.is_empty());
        // No move could make this draw true.
        let (answer, how) = judged(&start, &reply(Some("nf3"), &["draw"]));
        assert_eq!((how, answer.wrong_rulings.len()), (End::Unreadable, 1));
    }

    #[test]
    fn a_bare_bestmove_is_no_answer() {
        let start = referee::new_game();
        assert_eq!(ends(&start, reply(Some(""), &[])), End::Stop);
        assert!(again(&after(MATE), reply(Some(""), &[]), true));
        assert!(!again(&after(MATE), said(&[]), true));
        // A dead position with legal moves owes a report.
        assert!(again(&of(BARE), silent(), false));
    }

    #[test]
    fn a_draw_word_in_an_undecided_position_is_neither_right_nor_wrong() {
        referee::BUDGET.set(1);
        let wall = of("4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1");
        let (answer, how) = judged(&wall, &said(&["draw"]));
        assert!(!answer.draw && answer.wrong_rulings.is_empty());
        assert!(answer.undecided && how == End::Undecided);
    }
}
