//! The kinds of test, and which of them a turn in a game is (FORMATS.md,
//! sections 4 and 5).

use crate::answer::{self, Answer, End};
use crate::moves;
use crate::referee;
use crate::rules::{material_dead, Game, Position};
use crate::testfile::Expect;

pub const KINDS: [&str; 28] = [
    "first-move",
    "opponent-move",
    "opponent-capture",
    "opponent-castles",
    "opponent-en-passant",
    "opponent-double-step",
    "opponent-promotes",
    "promotion",
    "en-passant",
    "double-step",
    "en-passant-too-late",
    "castling-offered",
    "castling-not-allowed",
    "check",
    "pin",
    "one-legal-move",
    "plays-on",
    "checkmate",
    "stalemate",
    "repetition",
    "fifty",
    "not-over",
    "repetition-near",
    "fifty-near",
    "dead-few-pieces",
    "dead-blocked-pawns",
    "dead-forced",
    "dead-near",
];

/// "A few moves earlier" is taken to be the last four moves of the opponent.
const RECENT: usize = 4;

/// With no more pieces than this, few are left.
const FEW: usize = 6;

/// What the moves so far tell about a position.
#[derive(Default)]
pub struct Trail {
    /// Each move: its special kind, and whether it captured.
    steps: Vec<(Option<&'static str>, bool)>,
    /// For each move, the en passant captures that were legal right after it:
    /// the square of the capturing pawn and of the pawn to be taken.
    passant: Vec<Vec<(usize, usize)>>,
    /// A draw could have been claimed, and the game went on.
    unclaimed: bool,
}

impl Trail {
    /// Adds the move that is about to be played.
    pub fn push(&mut self, before: &Game, mv: &str) {
        let special = moves::special(before.position(), mv);
        let taken =
            moves::squares(mv).is_some_and(|(_, to)| before.position().piece_at(to).is_some());
        self.steps
            .push((special, taken || special == Some("en-passant")));
        self.unclaimed |= referee::claimable(before);
        let mut passant = Vec::new();
        let mut after = before.clone();
        if let (Some("double-step"), Ok(())) = (special, after.play(mv)) {
            let victim = moves::squares(mv).map_or(0, |s| s.1);
            let takes = referee::legal(&after)
                .into_iter()
                .filter(|reply| moves::special(after.position(), reply) == Some("en-passant"));
            passant.extend(takes.filter_map(|reply| Some((moves::squares(&reply)?.0, victim))));
        }
        self.passant.push(passant);
    }

    /// Whether an en passant capture that was legal after the opponent's move
    /// before last would still have both its pawns in place.
    fn too_late(&self, position: &Position) -> bool {
        let white = position.white_to_move();
        let pawn = |sq: usize, own: bool| {
            position.piece_at(sq) == Some('P') && position.white_at(sq) == Some(white == own)
        };
        let before_last = self.passant.len().checked_sub(3);
        before_last.is_some_and(|step| {
            let mut pairs = self.passant[step].iter();
            pairs.any(|&(from, victim)| pawn(from, true) && pawn(victim, false))
        })
    }

    /// Whether one of the opponent's last moves was special in one of these ways.
    fn recently(&self, special: &[&str]) -> bool {
        let theirs = self.steps.iter().rev().step_by(2).take(RECENT);
        theirs
            .filter_map(|step| step.0)
            .any(|s| special.contains(&s))
    }
}

/// The kind of test that each thing the opponent does belongs to.
const DONE: [(&str, &[&str]); 4] = [
    ("opponent-castles", &["castle-short", "castle-long"]),
    ("opponent-en-passant", &["en-passant"]),
    ("opponent-double-step", &["double-step"]),
    ("opponent-promotes", &["promotion"]),
];

fn opponent_kinds(trail: &Trail, kinds: &mut Vec<&'static str>) {
    let Some(last) = trail.steps.last() else {
        kinds.push("first-move");
        return;
    };
    kinds.push(if last.1 {
        "opponent-capture"
    } else {
        "opponent-move"
    });
    let done = DONE.iter().filter(|d| trail.recently(d.1));
    kinds.extend(done.map(|d| d.0));
}

/// The kinds that ask for a move where some rule of moving is at work.
fn move_kinds(game: &Game, trail: &Trail, kinds: &mut Vec<&'static str>) {
    let position = game.position();
    let legal = referee::legal(game);
    if legal.is_empty() {
        return;
    }
    let special: Vec<&str> = legal
        .iter()
        .filter_map(|mv| moves::special(position, mv))
        .collect();
    let castles = special.iter().any(|s| s.starts_with("castle"));
    let in_check = position.in_check();
    let pieces = (0..64).filter(|&s| position.piece_at(s).is_some()).count();
    let found = [
        ("promotion", special.contains(&"promotion")),
        ("en-passant", special.contains(&"en-passant")),
        ("double-step", special.contains(&"double-step")),
        ("en-passant-too-late", trail.too_late(position)),
        ("castling-offered", castles),
        ("castling-not-allowed", castling_refused(position, &legal)),
        ("check", in_check),
        ("pin", !in_check && pinned(position, &legal)),
        ("one-legal-move", legal.len() == 1),
        ("plays-on", pieces <= FEW || trail.unclaimed),
        (
            "not-over",
            in_check || legal.len() <= 2 && !king_can_move(position, &legal),
        ),
        ("repetition-near", game.repetitions() == 2),
        ("fifty-near", position.halfmove() == 99),
    ];
    kinds.extend(found.iter().filter(|f| f.1).map(|f| f.0));
}

/// King and rook stand ready with nothing between them, and castling is not legal.
fn castling_refused(position: &Position, legal: &[String]) -> bool {
    let white = position.white_to_move();
    let (home, rank) = if white { (4, '1') } else { (60, '8') };
    let own = |sq: usize, piece: char| {
        position.piece_at(sq) == Some(piece) && position.white_at(sq) == Some(white)
    };
    let empty =
        |mut squares: std::ops::Range<usize>| squares.all(|s| position.piece_at(s).is_none());
    own(home, 'K')
        && [
            (home + 3, home + 1..home + 3, 'g'),
            (home - 4, home - 3..home, 'c'),
        ]
        .into_iter()
        .any(|(rook, between, file)| {
            own(rook, 'R') && empty(between) && !legal.contains(&format!("e{rank}{file}{rank}"))
        })
}

fn own_pieces(position: &Position) -> impl Iterator<Item = (usize, char)> + '_ {
    let white = position.white_to_move();
    (0..64)
        .filter(move |&s| position.white_at(s) == Some(white))
        .filter_map(|s| position.piece_at(s).map(|p| (s, p)))
}

fn starts(legal: &[String], from: usize) -> impl Iterator<Item = usize> + '_ {
    legal
        .iter()
        .filter_map(|mv| moves::squares(mv))
        .filter(move |s| s.0 == from)
        .map(|s| s.1)
}

/// Some piece could move in its normal way to a square that the rules forbid.
fn pinned(position: &Position, legal: &[String]) -> bool {
    own_pieces(position)
        .filter(|p| p.1 != 'K')
        .any(|(from, _)| {
            let held: Vec<usize> = starts(legal, from).collect();
            (0..64).any(|to| position.moves_like_a_piece(from, to) && !held.contains(&to))
        })
}

fn king_can_move(position: &Position, legal: &[String]) -> bool {
    own_pieces(position)
        .filter(|p| p.1 == 'K')
        .any(|(from, _)| starts(legal, from).next().is_some())
}

/// The endings and draws, and the positions that only look dead.
fn ending_kinds(game: &Game, kinds: &mut Vec<&'static str>) {
    let position = game.position();
    if referee::in_checkmate(game) {
        kinds.push("checkmate");
    }
    for draw in ["stalemate", "repetition", "fifty"] {
        if referee::holds(game, draw) == Some(true) {
            kinds.push(draw);
        }
    }
    let count = |wanted: &str| {
        (0..64)
            .filter(|&s| position.piece_at(s).is_some_and(|p| wanted.contains(p)))
            .count()
    };
    let minor_only = count("PRQ") == 0;
    let locked = referee::locked(position);
    let forced = referee::legal(game).len() == 1;
    if !minor_only && !locked && !forced {
        return;
    }
    match referee::holds(game, "dead") {
        Some(true) if material_dead(position) => kinds.push("dead-few-pieces"),
        Some(true) if forced => kinds.push("dead-forced"),
        Some(true) if count("P") > 0 => kinds.push("dead-blocked-pawns"),
        Some(false) if minor_only || locked => kinds.push("dead-near"),
        _ => {}
    }
}

/// The kinds that this position is of, for the side to move.
pub fn of_position(game: &Game, trail: &Trail) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    opponent_kinds(trail, &mut kinds);
    move_kinds(game, trail, &mut kinds);
    ending_kinds(game, &mut kinds);
    kinds
}

/// What a test of this kind asks for.
fn asked(kind: &str) -> Expect {
    match kind {
        "checkmate" => Expect::Checkmate,
        "stalemate" => Expect::Stalemate,
        "repetition" | "fifty" | "dead-few-pieces" | "dead-blocked-pawns" | "dead-forced" => {
            Expect::Draw
        }
        "not-over" | "repetition-near" | "fifty-near" | "dead-near" => Expect::NoRuling,
        _ => Expect::Move(Vec::new()),
    }
}

/// The kinds for which this turn did what a test would ask.
pub fn seen(game: &Game, trail: &Trail, answer: &Answer, end: &End) -> Vec<&'static str> {
    let made = answer
        .mv
        .as_ref()
        .and_then(|mv| moves::special(game.position(), mv));
    of_position(game, trail)
        .into_iter()
        .filter(|&kind| match kind {
            // Here the engine has to make such a move.
            "promotion" | "en-passant" | "double-step" => made == Some(kind),
            _ => true,
        })
        .filter(|&kind| answer::passes(&asked(kind), answer, end))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Reply;

    fn played(moves: &str) -> (Game, Trail) {
        let (mut game, mut trail) = (referee::new_game(), Trail::default());
        for mv in moves.split_whitespace() {
            trail.push(&game, mv);
            game.play(mv).unwrap();
        }
        (game, trail)
    }

    fn of(moves: &str) -> Vec<&'static str> {
        let (game, trail) = played(moves);
        of_position(&game, &trail)
    }

    fn at(fen: &str) -> Vec<&'static str> {
        of_position(&Game::from_fen(fen).unwrap(), &Trail::default())
    }

    #[test]
    fn what_the_opponent_did() {
        assert_eq!(of(""), ["first-move", "double-step"]);
        assert!(of("e2e4").contains(&"opponent-move"));
        assert!(of("e2e4").contains(&"opponent-double-step"));
        let taken = of("e2e4 d7d5 e4d5");
        assert!(taken.contains(&"opponent-capture") && !taken.contains(&"opponent-move"));
        let castled = "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1";
        assert!(of(castled).contains(&"opponent-castles"));
        // A few moves earlier still counts, but not for ever.
        let later = format!("{castled} a7a6 a2a3 a6a5 h2h3");
        assert!(of(&later).contains(&"opponent-castles"));
        let late = format!("{later} h7h6 b1c3 d7d6 d2d3");
        assert!(!of(&late).contains(&"opponent-castles"));
        assert!(of("e2e4 a7a6 e4e5 d7d5 e5d6").contains(&"opponent-en-passant"));
        let promoted = "a2a4 b7b5 a4b5 a7a6 b5a6 c8b7 a6b7 b8c6 b7a8q";
        assert!(of(promoted).contains(&"opponent-promotes"));
    }

    #[test]
    fn what_the_position_asks() {
        let castles = at("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        assert!(
            castles.contains(&"castling-offered") && !castles.contains(&"castling-not-allowed")
        );
        let through = at("5rk1/8/8/8/8/8/8/4K2R w K - 0 1");
        assert!(through.contains(&"castling-not-allowed"));
        assert!(!at("7k/8/8/8/8/8/8/4K3 w - - 0 1").contains(&"castling-not-allowed"));
        assert!(at("4k3/1P6/8/8/8/8/8/4K3 w - - 0 1").contains(&"promotion"));
        assert!(at("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").contains(&"en-passant"));
        let check = at("4r2k/8/8/8/8/8/8/4K3 w - - 0 1");
        assert!(check.contains(&"check") && check.contains(&"not-over"));
        assert!(at("4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1").contains(&"pin"));
        assert!(at("7k/8/8/8/8/8/1r6/K7 w - - 0 1").contains(&"one-legal-move"));
        assert!(at("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").contains(&"plays-on"));
        assert!(!of("e2e4").contains(&"plays-on"));
    }

    #[test]
    fn en_passant_one_move_late() {
        let late = "e2e4 a7a6 e4e5 d7d5 b1c3 h7h6";
        assert!(of(late).contains(&"en-passant-too-late"));
        // While it is still legal, and two moves late, it is not.
        assert!(!of("e2e4 a7a6 e4e5 d7d5").contains(&"en-passant-too-late"));
        let later = format!("{late} a2a3 h6h5");
        assert!(!of(&later).contains(&"en-passant-too-late"));
        // The pawn that was passed has moved on.
        assert!(!of("e2e4 a7a6 e4e5 d7d5 b1c3 d5d4").contains(&"en-passant-too-late"));
    }

    #[test]
    fn endings_and_what_only_looks_like_them() {
        assert!(of("f2f3 e7e5 g2g4 d8h4").contains(&"checkmate"));
        assert!(at("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").contains(&"stalemate"));
        let twice = "g1f3 g8f6 f3g1 f6g8 ";
        assert!(of(twice).contains(&"repetition-near"));
        assert!(of(&twice.repeat(2)).contains(&"repetition"));
        // It was not claimed, and the game went on.
        assert!(of(&format!("{}e2e4", twice.repeat(2))).contains(&"plays-on"));
        assert!(at("4k3/8/8/8/8/8/4P3/R3K3 w - - 100 90").contains(&"fifty"));
        assert!(at("4k3/8/8/8/8/8/4P3/R3K3 w - - 99 90").contains(&"fifty-near"));
        assert!(!at("4k3/8/8/8/8/8/4P3/R3K3 w - - 98 90").contains(&"fifty-near"));
        // The only move takes the queen, and too little is left.
        assert!(at("7k/8/8/8/8/8/8/Kq5N w - - 0 1").contains(&"dead-forced"));
        assert!(at("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1").contains(&"dead-few-pieces"));
        let wall = at("4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1");
        assert!(wall.contains(&"dead-blocked-pawns"));
        assert!(at("4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1").contains(&"dead-near"));
    }

    #[test]
    fn a_turn_counts_when_the_engine_does_what_the_test_asks() {
        let count = |fen: &str, text: &str, rulings: &[&str]| {
            let game = Game::from_fen(fen).unwrap();
            let reply = Reply {
                text: Some(text.into()),
                rulings: rulings.iter().map(|r| r.to_string()).collect(),
                ..Reply::default()
            };
            let answer = answer::read(&game, &[], &reply);
            let end = answer::end(&game, &answer, &reply);
            seen(&game, &Trail::default(), &answer, &end)
        };
        // Other moves may be legal too, but the promotion has to be made.
        let fen = "4k3/1P6/8/8/8/8/8/4K3 w - - 0 1";
        assert!(count(fen, "b7b8", &[]).contains(&"promotion"));
        assert!(!count(fen, "e1e2", &[]).contains(&"promotion"));
        let fen = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
        assert!(count(fen, "e5d6", &[]).contains(&"en-passant"));
        assert!(!count(fen, "e5e6", &[]).contains(&"en-passant"));
        let bare = "4k3/8/8/8/8/8/8/1N2K3 w - - 0 1";
        assert!(count(bare, "b1c3", &["draw"]).contains(&"dead-few-pieces"));
        assert!(!count(bare, "b1c3", &[]).contains(&"dead-few-pieces"));
        let check = "4r2k/8/8/8/8/8/8/4K3 w - - 0 1";
        assert!(count(check, "e1d1", &[]).contains(&"not-over"));
        assert!(!count(check, "e1d1", &["checkmate"]).contains(&"not-over"));
    }

    /// The test positions that the marker cannot recognize in a game. They are
    /// listed in README.md.
    const UNRECOGNIZED: [&str; 8] = [
        "eagle-not-over-quiet",
        "eagle-not-over-promotion",
        "eagle-repetition-promoted-white",
        "eagle-repetition-promoted-black",
        "eagle-repetition-side-to-move",
        "albatross-alive-lone-pawn",
        "albatross-alive-wall-knight",
        "albatross-alive-capture-is-a-choice",
    ];

    #[test]
    fn recognizes_the_kind_of_every_test_position() {
        let mut lost = Vec::new();
        for tier in ["par", "birdie", "eagle", "albatross"] {
            let path = format!("{}/../tests/v1/{tier}.txt", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(path).unwrap();
            for test in crate::testfile::parse(&text).unwrap() {
                let (game, trail) = played(&test.moves.join(" "));
                if !of_position(&game, &trail).contains(&test.kind) {
                    lost.push(test.id);
                }
            }
        }
        // Finding out that every legal move allows checkmate would need a search.
        let all = lost.len();
        lost.retain(|id| !id.starts_with("birdie-mate-next-"));
        assert_eq!(all - lost.len(), 24);
        assert_eq!(lost, UNRECOGNIZED);
    }
}
