//! The pawn-running opponent of some added games: a small search that looks a
//! few moves ahead, so that its pawns get through.

use crate::moves;
use crate::play::Random;
use crate::rules::{Game, Position};

/// Half-moves searched in full; after them only captures and promotions.
const DEPTH: u32 = 3;
/// Positions looked at for one move, at most. A count, not a time, so that the
/// move is the same on every machine.
const NODES: u32 = 200_000;
const MATE: i32 = 1_000_000;
/// With this score the game is clearly won without a checkmate at once.
const WINNING: i32 = 300;
/// A pawn's bonus by its rank, counted from its own side.
const ADVANCE: [i32; 8] = [0, 0, 5, 15, 40, 90, 200, 0];
/// For a pawn on its fifth rank while it waits to capture en passant.
const WAITING: i32 = 30;

struct Search {
    /// The runner's color; true for White.
    white: bool,
    waits: bool,
    nodes: u32,
    buffer: Vec<crate::rules::Move>,
}

/// A legal move, the position after it, and the worth of what it takes.
type Child = (crate::rules::Move, Position, i32);

fn worth(piece: char) -> i32 {
    match piece {
        'P' => 100,
        'N' | 'B' => 300,
        'R' => 500,
        'Q' => 900,
        _ => 0,
    }
}

/// No enemy pawn stands in front of this pawn on its file or a neighboring one.
fn passed(position: &Position, pawn: usize, white: bool) -> bool {
    !(0..64).any(|s| {
        let ahead = if white {
            s / 8 > pawn / 8
        } else {
            s / 8 < pawn / 8
        };
        ahead
            && (s % 8).abs_diff(pawn % 8) <= 1
            && position.piece_at(s) == Some('P')
            && position.white_at(s) != Some(white)
    })
}

impl Search {
    /// Material and the runner's pawns, for the side to move.
    fn score(&self, position: &Position) -> i32 {
        let mut score = 0;
        for square in 0..64 {
            let Some(piece) = position.piece_at(square) else {
                continue;
            };
            if position.white_at(square) != Some(self.white) {
                score -= worth(piece);
                continue;
            }
            score += worth(piece);
            if piece != 'P' {
                continue;
            }
            let rank = if self.white {
                square / 8
            } else {
                7 - square / 8
            };
            score += ADVANCE[rank];
            if passed(position, square, self.white) {
                score += 20 + ADVANCE[rank] / 2;
            }
            if self.waits && rank == 4 {
                score += WAITING;
            }
        }
        if position.white_to_move() == self.white {
            score
        } else {
            -score
        }
    }

    /// The legal moves, the captures of the most valuable first.
    fn children(&mut self, position: &Position) -> Vec<Child> {
        let mut children = Vec::new();
        position.for_each_legal(&mut self.buffer, |after, mv| {
            let from = mv.origin();
            let taken = match position.piece_at(mv.target()) {
                Some(piece) => worth(piece),
                // En passant.
                None if position.piece_at(from) == Some('P') && from % 8 != mv.target() % 8 => 100,
                None => 0,
            };
            children.push((mv, after.clone(), taken));
        });
        children.sort_by_key(|c| -c.2);
        self.nodes += children.len() as u32;
        children
    }

    /// Negamax with alpha-beta. At no depth left, the side to move may stand.
    fn value(&mut self, position: &Position, depth: u32, mut alpha: i32, beta: i32) -> i32 {
        let check = position.in_check();
        let mut best = -MATE - 1;
        if depth == 0 {
            best = self.score(position);
            if (!check && best >= beta) || self.nodes >= NODES {
                return best;
            }
            alpha = alpha.max(best);
        }
        let children = self.children(position);
        if children.is_empty() {
            // An earlier checkmate counts for more.
            return if check { -MATE - depth as i32 } else { 0 };
        }
        for (mv, after, taken) in children {
            if depth == 0 && taken == 0 && mv.promotion().is_none() {
                continue;
            }
            let value = -self.value(&after, depth.saturating_sub(1), -beta, -alpha);
            best = best.max(value);
            alpha = alpha.max(value);
            if alpha >= beta || self.nodes >= NODES {
                break;
            }
        }
        best
    }
}

/// The runner's move: a promotion to any piece, else an en passant capture, else
/// the best move of the search. While it has a pawn, it does not give checkmate at
/// once if another move leaves it clearly winning.
pub fn pawn_move(game: &Game, random: &mut Random, waits: bool) -> String {
    let position = game.position();
    let mut search = Search {
        white: position.white_to_move(),
        waits,
        nodes: 0,
        buffer: Vec::new(),
    };
    let mut children = search.children(position);
    for wanted in ["promotion", "en-passant"] {
        let mut found: Vec<String> = children.iter().map(|c| c.0.uci()).collect();
        found.retain(|mv| moves::special(position, mv) == Some(wanted));
        if !found.is_empty() {
            return found.swap_remove(random.below(found.len()));
        }
    }
    // Equal moves are taken in a random order; captures stay ahead.
    for i in (1..children.len()).rev() {
        children.swap(i, random.below(i + 1));
    }
    children.sort_by_key(|c| -c.2);
    // Without a pawn there is nothing left to promote.
    let pawns = (0..64)
        .any(|s| position.piece_at(s) == Some('P') && position.white_at(s) == Some(search.white));
    let mut mate = None;
    let mut best: Option<(i32, i32, crate::rules::Move)> = None;
    for (mv, after, _) in children {
        let noise = random.below(21) as i32;
        if pawns && after.in_check() && search.children(&after).is_empty() {
            mate.get_or_insert(mv);
            continue;
        }
        if best.is_some() && search.nodes >= NODES {
            continue;
        }
        // Only a move that beats the best one so far needs its exact value.
        let floor = best.map_or(-MATE - 10, |b| b.0 - noise);
        let value = -search.value(&after, DEPTH - 1, -MATE - 10, -floor);
        // A value found after the limit is not complete.
        if value > floor && (best.is_none() || search.nodes < NODES) {
            best = Some((value + noise, value, mv));
        }
    }
    let chosen = match (mate, best) {
        (Some(mate), Some(best)) if best.1 < WINNING => mate,
        (_, Some(best)) => best.2,
        (mate, None) => mate.expect("the game is not over"),
    };
    chosen.uci()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn chosen(fen: &str, waits: bool) -> BTreeSet<String> {
        let game = Game::from_fen(fen).unwrap();
        (0..40)
            .map(|seed| pawn_move(&game, &mut Random::new(seed), waits))
            .collect()
    }

    fn only(fen: &str, wanted: &str) {
        assert_eq!(chosen(fen, false), BTreeSet::from([wanted.into()]), "{fen}");
    }

    #[test]
    fn it_promotes_to_any_piece_and_captures_en_passant() {
        let new: Vec<_> = chosen("7k/1P6/8/8/8/8/8/4K3 w - - 0 1", false)
            .into_iter()
            .collect();
        assert_eq!(new, ["b7b8b", "b7b8n", "b7b8q", "b7b8r"]);
        only("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6");
    }

    #[test]
    fn it_wins_material_and_gets_its_pawns_through() {
        only("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1", "d1d5");
        // Black runs too.
        only("4k3/8/8/8/8/p7/8/6K1 b - - 0 1", "a3a2");
        // A capture that opens the way, three half-moves deep.
        only("6k1/8/1n6/P7/8/8/8/1R4K1 w - - 0 1", "a5b6");
        // Its moves are the same each time.
        let fen = "r3k3/pppp4/8/8/8/8/PPPP4/R3K3 w - - 0 1";
        assert_eq!(chosen(fen, true), chosen(fen, true));
    }

    #[test]
    fn it_leaves_the_checkmate_while_it_wins_anyway() {
        // Ra8 would end the game.
        let winning = chosen("6k1/5ppp/8/8/8/8/P7/R5K1 w - - 0 1", false);
        assert!(!winning.contains("a1a8"), "{winning:?}");
        // Without a pawn it gives checkmate.
        let bare = chosen("6k1/5ppp/8/8/8/8/8/RQ4K1 w - - 0 1", false);
        assert!(
            bare.iter().any(|mv| mv == "a1a8" || mv == "b1b8"),
            "{bare:?}"
        );
        // Here nothing else wins.
        only("6k1/5ppp/8/8/8/8/1q6/R5K1 w - - 0 1", "a1a8");
    }
}
