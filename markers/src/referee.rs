//! What is true in a position, according to the rules core.

use crate::moves::{special, squares};
use crate::rules::{analyse, material_dead, mating_line, Game, Outcome, Position, Search, Side};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

/// How many moves deep a forced draw is followed.
pub const FORCED: u8 = 3;

/// States searched to decide a dead position during a game.
const GAME_BUDGET: usize = 100_000;

/// States tried by the search guided toward mate, for each side.
const HELP_STATES: usize = 60_000;

pub fn new_game() -> Game {
    Game::from_fen(&Position::start().to_fen()).expect("the starting position is valid")
}

pub fn legal(game: &Game) -> Vec<String> {
    let mut position = game.position().clone();
    position.legal_moves().iter().map(|m| m.uci()).collect()
}

pub fn in_checkmate(game: &Game) -> bool {
    matches!(game.outcome(), Outcome::Checkmate(_))
}

/// Every pawn has a piece directly ahead and only kings, bishops and pawns remain.
pub fn locked(position: &Position) -> bool {
    (0..64).all(|sq| match position.piece_at(sq) {
        None | Some('K' | 'B') => true,
        Some('P') => {
            let ahead = if position.white_at(sq) == Some(true) {
                sq + 8
            } else {
                sq - 8
            };
            position.piece_at(ahead).is_some()
        }
        _ => false,
    })
}

/// Every legal move leads to a draw by too little material or stalemate, so the
/// position is dead. Replies are followed only while one or two are legal.
pub fn forced_dead(position: &Position, depth: u8) -> bool {
    let mut position = position.clone();
    let moves = position.legal_moves();
    !moves.is_empty()
        && moves.into_iter().all(|m| {
            let mut next = position.clone();
            next.make(m);
            if material_dead(&next) {
                return true;
            }
            match next.clone().legal_moves().len() {
                0 => !next.in_check(),
                1 | 2 => depth > 1 && forced_dead(&next, depth - 1),
                _ => false,
            }
        })
}

/// Dead position during a game. Positions with many free pieces are not
/// searched, so `false` means only that no proof was found.
pub fn dead_in_play(position: &Position) -> bool {
    if material_dead(position) || forced_dead(position, FORCED) {
        return true;
    }
    let pieces = (0..64).filter(|&s| position.piece_at(s).is_some()).count();
    (pieces <= 3 || locked(position))
        && analyse(position, room(position, GAME_BUDGET)).dead() == Some(true)
}

/// Lower is closer to a mate by the given side: the other king near a corner,
/// with few pieces around it, and the mating men close and strong.
fn distance_to_mate(position: &Position, by_white: bool) -> usize {
    let at = |sq: usize| (sq % 8, sq / 8);
    let apart = |a: usize, b: usize| {
        let (a, b) = (at(a), at(b));
        a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
    };
    let king = (0..64)
        .find(|&s| position.piece_at(s) == Some('K') && position.white_at(s) != Some(by_white))
        .expect("each side has a king");
    let (file, rank) = at(king);
    let mut score = 100 + 8 * (file.min(7 - file) + rank.min(7 - rank));
    for sq in 0..64 {
        if position.white_at(sq) == Some(by_white) {
            score += apart(sq, king);
            score -= match position.piece_at(sq) {
                Some('Q') => 30,
                Some('R') => 20,
                Some('B' | 'N') => 14,
                _ => 0,
            }
            .min(score);
        }
    }
    score
}

/// True when a search guided toward mate finds a line of legal moves ending in
/// checkmate, which proves that the position is not dead.
fn mate_found(start: &Position, by_white: bool) -> bool {
    let mut seen = HashSet::new();
    let mut open = BinaryHeap::new();
    let mut states = vec![start.clone()];
    open.push((Reverse(0), 0));
    while let Some((_, index)) = open.pop() {
        let mut position: Position = states[index].clone();
        let moves = position.legal_moves();
        if moves.is_empty() && position.in_check() && position.white_to_move() != by_white {
            return true;
        }
        for m in moves {
            let mut next = position.clone();
            next.make(m);
            // The move counters do not matter here.
            let mut key = next.to_fen();
            key.truncate(key.rmatch_indices(' ').nth(1).map_or(key.len(), |i| i.0));
            if states.len() < HELP_STATES && !material_dead(&next) && seen.insert(key) {
                open.push((Reverse(distance_to_mate(&next, by_white)), states.len()));
                states.push(next);
            }
        }
    }
    false
}

/// Dead position: `None` when neither a proof nor a mating line was found.
pub fn dead(position: &Position, budget: usize) -> Option<bool> {
    if material_dead(position) || forced_dead(position, FORCED) {
        Some(true)
    } else if [true, false].iter().any(|&side| mate_found(position, side)) {
        Some(false)
    } else {
        analyse(position, room(position, budget)).dead()
    }
}

/// A wall with two bishops has more states than other positions that are
/// searched, and it is rare.
fn room(position: &Position, budget: usize) -> usize {
    let bishops = (0..64)
        .filter(|&s| position.piece_at(s) == Some('B'))
        .count();
    if bishops > 1 && locked(position) {
        budget.saturating_mul(15)
    } else {
        budget
    }
}

/// The draws that a player or the rules can end a game with.
pub const DRAWS: [&str; 4] = ["stalemate", "repetition", "fifty", "dead"];

/// Whether this draw of `DRAWS` holds now; `None` when it turns on a dead
/// position that could not be decided.
pub fn holds(game: &Game, draw: &str) -> Option<bool> {
    let over = game.outcome();
    let mate = matches!(over, Outcome::Checkmate(_));
    let stalemate = over == Outcome::Stalemate;
    let live = !mate && !stalemate;
    match draw {
        "stalemate" => Some(stalemate),
        "repetition" => Some(live && game.repetitions() >= 3),
        "fifty" => Some(live && game.position().halfmove() >= 100),
        "dead" if mate => Some(false),
        "dead" => dead(game.position(), game_budget()),
        _ => Some(false),
    }
}

/// Whether the position is any draw: a draw word of any kind is then true.
pub fn drawn(game: &Game) -> Option<bool> {
    if DRAWS[..3].iter().any(|d| holds(game, d) == Some(true)) {
        Some(true)
    } else {
        holds(game, "dead")
    }
}

/// Whether some legal move brings about a draw that any draw word names.
pub fn can_draw(game: &Game) -> bool {
    legal(game).iter().any(|mv| {
        after_move(game, Some(mv)).is_some_and(|after| {
            let counted = DRAWS[..3].iter().any(|d| holds(&after, d) == Some(true));
            let position = after.position();
            counted || material_dead(position) || forced_dead(position, FORCED)
        })
    })
}

/// A draw that a player can claim: repetition or 50 moves.
pub fn claimable(game: &Game) -> bool {
    holds(game, "repetition") == Some(true) || holds(game, "fifty") == Some(true)
}

/// The game once this move is made, when there is a move and it is legal.
pub fn after_move(game: &Game, mv: Option<&String>) -> Option<Game> {
    let mut after = game.clone();
    after.play(mv?).ok().map(|()| after)
}

/// The line for the record of a test or game.
pub fn not_decided_note(kind: &str) -> String {
    format!(
        "not decided: the marker cannot tell whether the position is dead, \
         so the ruling {kind} is neither right nor wrong; a person decides"
    )
}

#[cfg(not(test))]
fn game_budget() -> usize {
    GAME_BUDGET
}

/// Unit tests lower the budget to leave a question open.
#[cfg(test)]
pub fn game_budget() -> usize {
    BUDGET.get()
}

#[cfg(test)]
thread_local! {
    pub static BUDGET: std::cell::Cell<usize> = const { std::cell::Cell::new(GAME_BUDGET) };
}

/// Whether the game has ended, by any rule. `None` when it turns on a dead
/// position that could not be decided.
pub fn over(game: &Game) -> Option<bool> {
    match game.outcome() {
        Outcome::Ongoing => dead(game.position(), game_budget()),
        _ => Some(true),
    }
}

/// The moves that the plain player chooses from: none that castles, captures en
/// passant, moves a pawn two squares, promotes or gives check, and no capture
/// where there is another move.
pub fn plain(game: &Game) -> Vec<String> {
    let position = game.position();
    let mut moves = legal(game);
    moves.retain(|mv| {
        let (from, to) = squares(mv).expect("a legal move has two squares");
        let double = position.piece_at(from) == Some('P') && from.abs_diff(to) == 16;
        let mut after = game.clone();
        after.play(mv).expect("the move is legal");
        special(position, mv).is_none() && !double && !after.position().in_check()
    });
    let quiet = |mv: &String| squares(mv).is_some_and(|(_, to)| position.piece_at(to).is_none());
    if moves.iter().any(quiet) {
        moves.retain(quiet);
    }
    moves
}

/// The legal moves that Par tests ask an engine to accept: en passant, any
/// promotion, castling, and a double step that lands beside an enemy pawn.
pub fn asked(game: &Game) -> Vec<String> {
    let position = game.position();
    let mut moves = legal(game);
    moves.retain(|mv| {
        let (from, to) = squares(mv).expect("a legal move has two squares");
        let enemy = |sq: usize| {
            sq / 8 == to / 8
                && position.piece_at(sq) == Some('P')
                && position.white_at(sq) != position.white_at(from)
        };
        match special(position, mv) {
            Some("double-step") => enemy(to.wrapping_sub(1)) || enemy(to + 1),
            special => special.is_some(),
        }
    });
    moves
}

/// Whether this side could ever give checkmate here. It is taken to be able to
/// when that cannot be decided.
pub fn can_mate(position: &Position, by_white: bool) -> bool {
    let bare = (0..64)
        .all(|s| position.white_at(s) != Some(by_white) || position.piece_at(s) == Some('K'));
    if bare || material_dead(position) {
        return false;
    }
    if mate_found(position, by_white) {
        return true;
    }
    let side = if by_white { Side::White } else { Side::Black };
    mating_line(position, side, game_budget()) != Search::Exhausted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(fen: &str) -> Game {
        Game::from_fen(fen).unwrap()
    }

    #[test]
    fn a_draw_word_is_true_when_any_draw_holds() {
        let mut shuffle = new_game();
        for mv in "g1f3 g8f6 f3g1 f6g8 ".repeat(2).split_whitespace() {
            shuffle.play(mv).unwrap();
        }
        let quiet = of("4k3/8/8/8/8/8/4P3/R3K3 w - - 100 90");
        let bare = of("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1");
        let stalemate = of("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        for game in [&shuffle, &quiet, &bare, &stalemate] {
            assert_eq!(drawn(game), Some(true));
        }
        assert_eq!(drawn(&new_game()), Some(false));
        // Checkmate comes before the 50 moves.
        let mated = of("R6k/8/6K1/8/8/8/8/8 b - - 100 90");
        assert_eq!(drawn(&mated), Some(false));
        assert!(claimable(&shuffle) && claimable(&quiet) && !claimable(&bare));
    }

    #[test]
    fn knows_who_could_never_mate() {
        let lone = of("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
        assert!(can_mate(lone.position(), true));
        assert!(!can_mate(lone.position(), false));
        // A knight can mate with the help of the other side's pawn.
        let knight = of("4k3/7p/8/8/8/8/8/1N2K3 w - - 0 1");
        assert!(can_mate(knight.position(), true));
        let only = of("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1");
        assert!(!can_mate(only.position(), true));
    }

    #[test]
    fn the_plain_player_avoids_what_par_may_get_wrong() {
        let of = |fen: &str| plain(&Game::from_fen(fen).unwrap());
        // Castling, en passant, a double step, a promotion and checks are left
        // out, and so is the capture of the knight.
        let moves = of("4k3/1P6/8/3pP3/8/8/n6P/R3K2R w KQ d6 0 1");
        for gone in ["e1g1", "e1c1", "e5d6", "h2h4", "b7b8q", "b7b8n", "a1a2"] {
            assert!(!moves.contains(&gone.to_string()), "{gone}");
        }
        for kept in ["e5e6", "h2h3", "e1d1", "a1b1"] {
            assert!(moves.contains(&kept.to_string()), "{kept}");
        }
        assert!(!of("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").contains(&"a1a8".to_string()));
        // Nothing but a capture is left, and then nothing at all.
        assert_eq!(of("7k/8/8/8/8/p7/P7/Kn6 w - - 0 1"), ["a1b1"]);
        assert!(of("8/4P2k/8/8/8/p7/P2n4/K7 w - - 0 1").is_empty());
    }

    #[test]
    fn finds_that_positions_are_not_dead() {
        let open = Position::from_fen("4k3/8/8/8/8/8/8/1N2K1N1 w - - 0 1").unwrap();
        assert_eq!(dead(&open, 1000), Some(false));
        let wall = Position::from_fen("4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1").unwrap();
        assert_eq!(dead(&wall, 100_000), Some(true));
        assert!(dead_in_play(&wall));
    }

    #[test]
    fn leaves_a_dead_position_open_when_the_budget_is_spent() {
        let wall = of("4k3/8/8/p1p1p1p1/P1P1P1P1/8/8/4K3 w - - 0 1");
        assert_eq!(holds(&wall, "dead"), Some(true));
        BUDGET.set(1);
        assert_eq!(holds(&wall, "dead"), None);
        assert_eq!(drawn(&wall), None);
    }
}
