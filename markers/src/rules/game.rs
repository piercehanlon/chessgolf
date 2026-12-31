//! Game state and draw rules: position identity (FIDE 9.2), checkmate,
//! stalemate, repetition (9.2, 9.6.1), move counts (9.3, 9.6.2) and claims.
//!
//! `outcome` does not evaluate dead positions; `outcome_with_dead` does, within
//! a state budget, and says when the dead-position question stayed open.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    White,
    Black,
}

/// The state of a game after the last move. Checkmate and stalemate are
/// decided first; only then do the automatic draws apply (9.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ongoing,
    Checkmate(Side),
    Stalemate,
    FivefoldRepetition,
    SeventyFiveMoves,
}

/// The outcome together with the answer to the dead-position question. It is a
/// separate type so that `Outcome` stays exactly what `outcome` has always returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ruling {
    /// The position is not dead, or checkmate or stalemate made the question
    /// moot; the other rules decide.
    Outcome(Outcome),
    /// Neither side can ever give mate (5.2.2).
    DeadPosition,
    /// The budget left the question open; the other rules give this outcome
    /// but the position may be dead.
    Undecided(Outcome),
}

impl Position {
    /// Article 9.2 identity: see [`Key`](mate::Key).
    fn identity(&self) -> mate::Key {
        self.clone().key()
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    positions: Vec<Position>,
    identities: Vec<mate::Key>,
}

impl Game {
    pub fn from_fen(fen: &str) -> Result<Game, String> {
        let start = Position::from_fen(fen)?;
        Ok(Game {
            identities: vec![start.identity()],
            positions: vec![start],
        })
    }

    pub fn position(&self) -> &Position {
        self.positions.last().expect("history is never empty")
    }

    /// Plays a legal move in coordinate notation; an illegal move changes nothing.
    pub fn play(&mut self, text: &str) -> Result<(), String> {
        let mut next = self.position().clone();
        let m = next.parse_move(text)?;
        next.make(m);
        self.identities.push(next.identity());
        self.positions.push(next);
        Ok(())
    }

    /// How often the current position has occurred, not necessarily in a row.
    pub fn repetitions(&self) -> usize {
        let now = self.identities.last().expect("history is never empty");
        self.identities.iter().filter(|id| *id == now).count()
    }

    pub fn outcome(&self) -> Outcome {
        let mut pos = self.position().clone();
        if pos.legal_moves().is_empty() {
            return if !pos.in_check() {
                Outcome::Stalemate
            } else if pos.white_to_move {
                Outcome::Checkmate(Side::Black)
            } else {
                Outcome::Checkmate(Side::White)
            };
        }
        if self.repetitions() >= 5 {
            Outcome::FivefoldRepetition
        } else if pos.halfmove >= 150 {
            Outcome::SeventyFiveMoves
        } else {
            Outcome::Ongoing
        }
    }

    /// The outcome including dead positions. Checkmate and stalemate come first,
    /// then a dead position, then fivefold repetition and the seventy-five-move
    /// rule: Article 5.2.2 ends the game the moment the position arises. A
    /// position can be dead and also a fivefold or seventy-five-move draw; the
    /// game is drawn either way. When the budget leaves the question open the
    /// result is `Undecided`, never a quiet `Ongoing`.
    pub fn outcome_with_dead(&self, budget: usize) -> Ruling {
        let outcome = self.outcome();
        if matches!(outcome, Outcome::Checkmate(_) | Outcome::Stalemate) {
            return Ruling::Outcome(outcome);
        }
        match mate::analyse(self.position(), budget).dead() {
            Some(true) => Ruling::DeadPosition,
            Some(false) => Ruling::Outcome(outcome),
            None => Ruling::Undecided(outcome),
        }
    }

    /// Claim of threefold repetition on the current position (9.2.2).
    pub fn repetition_claim(&self) -> bool {
        self.outcome() == Outcome::Ongoing && self.repetitions() >= 3
    }

    /// Claim of the 50-move rule on the current position (9.3.2).
    pub fn fifty_move_claim(&self) -> bool {
        self.outcome() == Outcome::Ongoing && self.position().halfmove >= 100
    }

    /// Claim of threefold repetition with a declared, unplayed move (9.2.1).
    pub fn repetition_claim_with(&self, intended: &str) -> bool {
        self.after(intended).is_some_and(|g| g.repetitions() >= 3)
    }

    /// Claim of the 50-move rule with a declared, unplayed move (9.3.1).
    pub fn fifty_move_claim_with(&self, intended: &str) -> bool {
        self.after(intended)
            .is_some_and(|g| g.position().halfmove >= 100)
    }

    /// The game after the intended move, when a claim can be judged: the game
    /// is on and the move is legal. The Articles do not exclude a declared move
    /// that would mate, so the reference follows their letter and does not either.
    fn after(&self, intended: &str) -> Option<Game> {
        let mut next = self.clone();
        (self.outcome() == Outcome::Ongoing && next.play(intended).is_ok()).then_some(next)
    }
}
