//! What the whole games showed about the engine, taken together.

use crate::moves::Wrong;
use crate::play::Conduct;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct Games {
    pub wanted: usize,
    pub played: usize,
    /// How many of the played games were plain ones and random ones.
    pub plain: usize,
    pub random: usize,
    /// Games without a mistake of the engine.
    pub clean: usize,
    pub seen: BTreeSet<String>,
    pub kinds: BTreeSet<&'static str>,
    pub pieces: BTreeSet<char>,
    /// Whether the engine made a move as White and as Black.
    pub colors: [bool; 2],
    /// The first game in which the engine resigned.
    pub resigned: Option<String>,
    /// Each entry below starts with the id of its game.
    pub mistakes: Vec<(String, Wrong)>,
    pub wrong_rulings: Vec<(String, String, String)>,
    pub missed: Vec<(String, &'static str)>,
    pub slow: Vec<String>,
    pub unreadable: Vec<String>,
    pub unconfirmed: Vec<(String, String)>,
    /// The slowest answer, in milliseconds.
    pub slowest_ms: u64,
    /// A driver's `limit` ended a game.
    pub limited: bool,
    /// The games of the first set, and the most that may be played.
    pub first: usize,
    pub most: usize,
    /// The engine cannot be set up.
    pub no_setup: bool,
    pub underpromoted: bool,
    /// Whether it resigned, and whether it answered a game without resigning,
    /// as White and as Black.
    pub resigned_as: [bool; 2],
    pub held_as: [bool; 2],
}

/// Records and results are numbered from 1.
pub fn id(number: usize) -> String {
    format!("game-{:03}", number + 1)
}

impl Games {
    pub fn add(&mut self, conduct: &Conduct, white: bool, plain: bool, number: usize) {
        let game = id(number);
        self.played += 1;
        self.plain += usize::from(plain);
        self.random += usize::from(!plain);
        self.clean += usize::from(conduct.mistake.is_none());
        self.colors[usize::from(!white)] |= conduct.moved;
        self.limited |= conduct.limited;
        self.underpromoted |= conduct.underpromoted;
        self.resigned_as[usize::from(!white)] |= conduct.resigned;
        let held = !(conduct.resigned || conduct.limited || conduct.slow);
        self.held_as[usize::from(!white)] |= held;
        self.seen.extend(conduct.made.iter().map(|s| s.to_string()));
        self.seen
            .extend(conduct.accepted.iter().map(|s| format!("accepted-{s}")));
        self.seen
            .extend(conduct.reports.iter().map(|s| s.to_string()));
        self.kinds.extend(&conduct.kinds);
        self.pieces.extend(&conduct.pieces);
        if conduct.resigned {
            self.resigned.get_or_insert_with(|| game.clone());
        }
        let wrong = conduct.mistake.clone();
        self.mistakes.extend(wrong.map(|w| (game.clone(), w)));
        let said = conduct.wrong_rulings.iter().cloned();
        self.wrong_rulings
            .extend(said.map(|(said, why)| (game.clone(), said, why)));
        let missed = conduct.missed.iter().map(|&due| (game.clone(), due));
        self.missed.extend(missed);
        self.slow.extend(conduct.slow.then(|| game.clone()));
        self.unreadable
            .extend(conduct.unreadable.then(|| game.clone()));
        let unconfirmed = conduct.unconfirmed.clone();
        self.unconfirmed
            .extend(unconfirmed.map(|why| (game.clone(), why)));
        self.slowest_ms = self.slowest_ms.max(conduct.slowest_ms);
    }
}
