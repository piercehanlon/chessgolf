//! From verdicts and games to a tier (FORMATS.md, section 5).

use crate::games::Games;
use crate::inputs::{Review, TIERS};
use crate::moves::{Kind, Wrong};
use crate::testrun::{Outcome, Verdict};
use std::collections::BTreeSet;

pub const PIECES: [(char, &str); 6] = [
    ('P', "piece-pawn"),
    ('N', "piece-knight"),
    ('B', "piece-bishop"),
    ('R', "piece-rook"),
    ('Q', "piece-queen"),
    ('K', "piece-king"),
];

/// What Birdie needs to have seen.
pub const SPECIALS: [&str; 4] = ["castle-short", "castle-long", "en-passant", "double-step"];

pub type Tests = [Vec<Outcome>; 4];

/// Why an engine is not placed, or why a tier is not proven.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    pub code: &'static str,
    pub place: String,
    pub note: String,
}

#[derive(Debug, Default)]
pub struct Tier {
    pub placed: &'static str,
    /// The proven tier, `Bogey` or nothing.
    pub tested: &'static str,
    pub reasons: Vec<Reason>,
    pub missing: Vec<&'static str>,
    pub mistakes: Vec<(String, Wrong)>,
}

fn reason(code: &'static str, place: &str, note: &str) -> Reason {
    Reason {
        code,
        place: place.into(),
        note: note.into(),
    }
}

/// The tests and games taken together.
struct Shown<'a> {
    tests: &'a Tests,
    games: &'a Games,
    review: &'a Review,
}

impl Shown<'_> {
    fn all(&self) -> impl Iterator<Item = &Outcome> {
        self.tests.iter().flatten()
    }

    /// The color with which the engine only ever resigned, when it plays the
    /// other: true for White.
    fn resigned_color(&self) -> Option<bool> {
        [true, false].into_iter().find(|&white| {
            let side = usize::from(!white);
            let of_color = || self.all().filter(move |t| t.white == Some(white));
            let gave_up = of_color().any(|t| t.resigned) || self.games.resigned_as[side];
            let went_on = of_color().any(|t| t.unresigned) || self.games.held_as[side];
            gave_up && !went_on && !self.moved_with(white) && self.moved_with(!white)
        })
    }

    /// The verdict as the tiers take it: the tests of a color that the engine
    /// only resigns with do not apply.
    fn verdict(&self, test: &Outcome) -> Verdict {
        let resigned = self.resigned_color();
        if resigned.is_some() && test.white == resigned {
            Verdict::NotApplicable
        } else {
            test.verdict
        }
    }

    fn piece(&self, piece: char) -> bool {
        self.games.pieces.contains(&piece) || self.all().any(|t| t.pieces.contains(&piece))
    }

    fn special(&self, special: &str) -> bool {
        self.games.seen.contains(special) || self.all().any(|t| t.made.contains(special))
    }

    /// Whether a stop was excused where only this special move was legal.
    fn excused(&self, special: &str) -> bool {
        self.all().any(|t| t.excused.contains(special))
    }

    fn moved_with(&self, white: bool) -> bool {
        self.games.colors[usize::from(!white)] || self.all().any(|t| t.color == Some(white))
    }

    /// Every game was played and every test run.
    fn complete(&self) -> bool {
        self.games.wanted > 0
            && self.games.played == self.games.wanted
            && self.all().all(|t| t.verdict != Verdict::NotRun)
    }

    /// Illegal moves and stops, and resigning without ever making a move.
    fn mistakes(&self) -> Vec<(String, Wrong)> {
        let of_tests = self
            .all()
            .flat_map(|t| t.mistakes.iter().map(|w| (t.id.clone(), w.clone())));
        let mut found: Vec<_> = of_tests.chain(self.games.mistakes.clone()).collect();
        let moved = self.moved_with(true) || self.moved_with(false);
        let resigned = self.all().find(|t| t.resigned).map(|t| t.id.clone());
        let resigned = resigned.or_else(|| self.games.resigned.clone());
        let unread = [Verdict::Unreadable, Verdict::TooSlow, Verdict::NotRun];
        let games = self.games;
        let explained = self
            .all()
            .any(|t| unread.contains(&t.verdict) || t.unconfirmed.is_some() || t.limited)
            || !games.slow.is_empty()
            || !games.unreadable.is_empty()
            || !games.unconfirmed.is_empty()
            || games.limited
            || games.played < games.wanted;
        if let Some(place) = resigned.filter(|_| !moved && !explained && found.is_empty()) {
            let never = Wrong {
                mv: String::new(),
                kind: Kind::NeverMoved,
                why: "it resigns and never made a move".into(),
                after: Default::default(),
            };
            found.push((place, never));
        }
        found
    }

    fn source(&self, level: usize) -> impl Iterator<Item = Reason> + '_ {
        let unmet = self
            .review
            .unmet()
            .into_iter()
            .filter(move |c| c.0 == level);
        unmet.map(|c| reason("source", c.1, "the source shows that this is not met"))
    }

    fn unseen_pieces(&self) -> impl Iterator<Item = Reason> + '_ {
        let unseen = PIECES.iter().filter(|p| !self.piece(p.0));
        unseen.map(|p| reason("piece-unseen", p.1, "it was never seen moving"))
    }

    /// Why the engine is in no tier at all, though it is no Bogey.
    fn unplaced(&self) -> Vec<Reason> {
        let slow = "no answer within the time";
        let unread = "nobody can read its answer";
        let mut found: Vec<Reason> = self
            .tests
            .iter()
            .enumerate()
            .flat_map(|(level, file)| file.iter().map(move |t| (level, t)))
            .filter_map(|(level, t)| match self.verdict(t) {
                Verdict::TooSlow if level == 0 => Some(reason("too-slow", &t.id, slow)),
                Verdict::Unreadable => Some(reason("unreadable", &t.id, unread)),
                _ => None,
            })
            .collect();
        let games = self.games;
        found.extend(games.slow.iter().map(|g| reason("too-slow", g, slow)));
        let unreadable = games.unreadable.iter();
        found.extend(unreadable.map(|g| reason("unreadable", g, unread)));
        found.extend(self.source(0));
        // Without the games, an unseen piece says nothing about the engine.
        if self.complete() {
            found.extend(self.unseen_pieces());
        }
        found
    }

    /// Whether a game showed what a test of this kind asks, or the kind cannot
    /// come up in one.
    fn in_games(&self, kind: &str) -> bool {
        let never = kind == "opponent-en-passant" && !self.special("double-step");
        never || self.games.kinds.contains(kind)
    }

    /// At least one passed test of every kind, or what stands in for it.
    fn kinds(&self, level: usize) -> Vec<Reason> {
        let tests = &self.tests[level];
        let tier = TIERS[level];
        if tests.is_empty() {
            return vec![reason("kind-not-passed", tier, "there are no tests")];
        }
        let shown = |kind: &str| {
            let of_kind = || tests.iter().filter(move |t| t.kind == kind);
            let cannot_be_run = of_kind().any(|t| self.verdict(t) == Verdict::NotTestable);
            let passed = of_kind().any(|t| self.verdict(t) == Verdict::Passed);
            let replaced = cannot_be_run && self.in_games(kind);
            // At Par, what cannot apply or was excused does not count against it.
            let spared = level == 0
                && (of_kind().all(|t| self.verdict(t) == Verdict::NotApplicable)
                    || of_kind().any(|t| !t.excused.is_empty()));
            // Every test that cannot be run needs its kind from a game.
            let gap = cannot_be_run && !self.in_games(kind);
            !gap && (passed || replaced || spared)
        };
        let mut kinds: Vec<&str> = Vec::new();
        for test in tests {
            if !kinds.contains(&test.kind) {
                kinds.push(test.kind);
            }
        }
        kinds
            .into_iter()
            .filter(|kind| !shown(kind))
            .map(|kind| reason("kind-not-passed", tier, kind))
            .collect()
    }

    /// The tests of a tier that stand against it.
    fn failures(&self, level: usize) -> impl Iterator<Item = Reason> + '_ {
        self.tests[level].iter().filter_map(move |t| {
            let code = match self.verdict(t) {
                // An excused stop does not stand against Par.
                Verdict::Failed if level > 0 || t.excused.is_empty() => "test-failed",
                Verdict::TooSlow => "too-slow",
                Verdict::Unreadable => "unreadable",
                Verdict::NotRun => "not-run",
                _ => return None,
            };
            Some(reason(code, &t.id, &t.why))
        })
    }

    fn missed(&self, dead: bool) -> impl Iterator<Item = Reason> + '_ {
        let missed = self
            .games
            .missed
            .iter()
            .filter(move |m| (m.1 == "dead") == dead);
        missed.map(|m| reason("missed-report", &m.0, m.1))
    }

    fn wrong_rulings(&self) -> impl Iterator<Item = Reason> + '_ {
        let of_tests = self
            .all()
            .flat_map(|t| t.wrong_rulings.iter().map(|w| (&t.id, &w.0)));
        let of_games = self.games.wrong_rulings.iter().map(|w| (&w.0, &w.1));
        of_tests
            .chain(of_games)
            .map(|(place, said)| reason("wrong-ruling", place, said))
    }

    /// What a tier needs beyond its tests and its source.
    fn needs(&self, level: usize) -> Vec<Reason> {
        let mut found = Vec::new();
        match level {
            0 => {
                found.extend(self.unseen_pieces());
                let games = self.games;
                if games.wanted == 0 || games.played < games.wanted {
                    found.push(reason("not-run", "games", "not every game was played"));
                }
            }
            1 => {
                if !(self.moved_with(true) && self.moved_with(false)) {
                    let note = "it has not moved with both colors";
                    found.push(reason("one-color", "", note));
                }
                for special in SPECIALS {
                    if self.excused(special) {
                        let note = "it stopped where only this was legal";
                        found.push(reason("not-seen", special, note));
                    } else if !self.special(special) {
                        found.push(reason("not-seen", special, "it was never seen"));
                    }
                }
            }
            2 => found.extend(self.wrong_rulings().chain(self.missed(false))),
            _ => found.extend(self.missed(true)),
        }
        found
    }

    /// Why a tier is not proven; nothing when it is.
    fn unmet(&self, level: usize) -> Vec<Reason> {
        let mut found: Vec<Reason> = self.failures(level).collect();
        found.extend(self.kinds(level));
        found.extend(self.source(level));
        found.extend(self.needs(level));
        found
    }

    fn missing(&self) -> Vec<&'static str> {
        let specials = SPECIALS
            .into_iter()
            .filter(|s| !self.special(s) || self.excused(s));
        let pieces = PIECES.iter().filter(|p| !self.piece(p.0)).map(|p| p.1);
        specials.chain(pieces).collect()
    }

    fn tier(&self) -> Tier {
        let mut tier = Tier {
            missing: self.missing(),
            mistakes: self.mistakes(),
            ..Tier::default()
        };
        if !tier.mistakes.is_empty() {
            (tier.placed, tier.tested) = ("bogey", "Bogey");
            return tier;
        }
        tier.reasons = self.unplaced();
        if !tier.reasons.is_empty() {
            tier.placed = "not placed";
            return tier;
        }
        for (level, name) in TIERS.into_iter().enumerate() {
            tier.reasons = self.unmet(level);
            if !tier.reasons.is_empty() {
                break;
            }
            tier.tested = name;
        }
        // An engine that cannot be set up rests Par on what its games never showed.
        let en_passant =
            |t: &Outcome| t.kind == "opponent-en-passant" && t.verdict != Verdict::Passed;
        if self.games.no_setup
            && !tier.tested.is_empty()
            && !self.special("double-step")
            && self.tests[0].iter().any(en_passant)
        {
            let games = self.games.played;
            let note = format!("Par rests on no double step seen in {games} games");
            tier.reasons.push(reason("not-seen", "double-step", &note));
        }
        tier.placed = match tier.tested {
            "" if !self.complete() => "incomplete",
            "" => "claim",
            _ => "proven",
        };
        tier
    }
}

/// Takes back what a test showed where the games and the other tests show that
/// it cannot be run for this engine.
pub fn settle(tests: &mut Tests, games: &Games) {
    let review = &Review::default();
    let shown = Shown {
        tests,
        games,
        review,
    };
    let double = shown.special("double-step");
    let underpromoted = games.underpromoted || shown.all().any(|t| t.underpromoted);
    let seen: Vec<&str> = SPECIALS
        .into_iter()
        .filter(|s| shown.special(s))
        .chain(underpromoted.then_some("underpromotion"))
        .collect();
    for (level, file) in tests.iter_mut().enumerate() {
        for test in file {
            let open = !matches!(test.verdict, Verdict::Passed | Verdict::NotRun);
            if level == 0 && test.kind == "opponent-en-passant" && !double && open {
                test.verdict = Verdict::NotApplicable;
                test.why = "no test or game showed the engine making a double step, \
                    so its pawn cannot be taken en passant"
                    .into();
                test.mistakes.clear();
            } else if let Some(sort) = test.refused.filter(|s| !seen.contains(s)) {
                test.verdict = Verdict::NotTestable;
                // It was never in the position, so its stop there excuses nothing.
                test.excused.clear();
                test.why = format!(
                    "it refused a move of its own side ({sort}), which it was never seen to make"
                );
                test.mistakes.clear();
            }
        }
    }
}

/// Whether a Par or Birdie test that cannot be run still needs a game to show
/// its kind.
pub fn wants_games(tests: &Tests, games: &Games) -> bool {
    !wanted_kinds(tests, games).is_empty()
}

/// Those kinds.
pub fn wanted_kinds(tests: &Tests, games: &Games) -> BTreeSet<&'static str> {
    let review = &Review::default();
    let shown = Shown {
        tests,
        games,
        review,
    };
    let lacking = |t: &Outcome| t.verdict == Verdict::NotTestable && !shown.in_games(t.kind);
    let wanted = tests[..2].iter().flatten().filter(|t| lacking(t));
    wanted.map(|t| t.kind).collect()
}

/// Whether a test or a game has shown all six pieces, castling on both sides and
/// a double step, so that no more games are needed for them.
pub fn all_seen(tests: &Tests, games: &Games) -> bool {
    let review = &Review::default();
    let shown = Shown {
        tests,
        games,
        review,
    };
    let moves = ["castle-short", "castle-long", "double-step"];
    PIECES.iter().all(|p| shown.piece(p.0)) && moves.into_iter().all(|m| shown.special(m))
}

pub fn decide(tests: &Tests, games: &Games, review: &Review) -> Tier {
    Shown {
        tests,
        games,
        review,
    }
    .tier()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::json;
    use crate::play::Conduct;

    pub fn outcome(kind: &'static str, verdict: Verdict) -> Outcome {
        Outcome {
            id: format!("t-{kind}"),
            kind,
            verdict,
            ..Outcome::default()
        }
    }

    pub fn passed() -> Tests {
        ["first-move", "en-passant", "checkmate", "dead-few-pieces"]
            .map(|kind| vec![outcome(kind, Verdict::Passed)])
    }

    /// Two games that showed all that a tier needs.
    pub fn clean() -> Games {
        Games {
            wanted: 2,
            played: 2,
            plain: 1,
            random: 1,
            clean: 2,
            colors: [true; 2],
            pieces: "PNBRQK".chars().collect(),
            seen: SPECIALS.map(String::from).into(),
            ..Games::default()
        }
    }

    fn of(tests: &Tests, games: &Games) -> Tier {
        decide(tests, games, &Review::default())
    }

    fn placed(tests: &Tests, games: &Games) -> (&'static str, &'static str) {
        let tier = of(tests, games);
        (tier.placed, tier.tested)
    }

    fn codes(tier: &Tier) -> Vec<&'static str> {
        tier.reasons.iter().map(|r| r.code).collect()
    }

    fn wrong(kind: Kind) -> Wrong {
        Wrong {
            mv: "e8d8".into(),
            kind,
            why: "the king takes its own queen".into(),
            after: Default::default(),
        }
    }

    #[test]
    fn tiers_are_cumulative() {
        assert_eq!(placed(&passed(), &clean()), ("proven", "Albatross"));
        assert!(of(&passed(), &clean()).reasons.is_empty());
        for (level, below) in [(1, "Par"), (2, "Birdie"), (3, "Eagle")] {
            for (verdict, code) in [
                (Verdict::Failed, "test-failed"),
                (Verdict::TooSlow, "too-slow"),
                (Verdict::NotRun, "not-run"),
                (Verdict::NotTestable, "kind-not-passed"),
            ] {
                let mut tests = passed();
                tests[level].push(outcome("check", verdict));
                let tier = of(&tests, &clean());
                assert_eq!((tier.placed, tier.tested), ("proven", below), "{code}");
                assert!(codes(&tier).contains(&code), "{code}");
            }
        }
        // A tier without tests is not proven.
        let mut tests = passed();
        tests[2].clear();
        assert_eq!(placed(&tests, &clean()), ("proven", "Birdie"));
    }

    #[test]
    fn every_kind_needs_a_pass() {
        let mut tests = passed();
        tests[1].push(outcome("pin", Verdict::LeftOut));
        let tier = of(&tests, &clean());
        assert_eq!((tier.placed, tier.tested), ("proven", "Par"));
        assert_eq!(codes(&tier), ["kind-not-passed"]);
        assert_eq!(tier.reasons[0].note, "pin");
        // One passed test of the kind is enough, however many were left out.
        tests[1].push(outcome("pin", Verdict::Passed));
        for _ in 0..20 {
            tests[1].push(outcome("pin", Verdict::LeftOut));
        }
        assert_eq!(placed(&tests, &clean()), ("proven", "Albatross"));
        // A game does not stand in for a test that was left out.
        let mut tests = passed();
        tests[1].push(outcome("pin", Verdict::LeftOut));
        let mut games = clean();
        games.kinds.insert("pin");
        assert_eq!(placed(&tests, &games), ("proven", "Par"));
    }

    #[test]
    fn a_game_stands_in_for_a_test_that_cannot_be_run() {
        let mut tests = passed();
        for file in &mut tests {
            file.push(outcome("pin", Verdict::NotTestable));
        }
        let tier = of(&tests, &clean());
        assert_eq!((tier.placed, tier.tested), ("claim", ""));
        assert_eq!(tier.reasons[0].note, "pin");
        let mut games = clean();
        games.kinds.insert("pin");
        assert_eq!(placed(&tests, &games), ("proven", "Albatross"));
    }

    #[test]
    fn at_par_a_test_that_cannot_apply_does_not_count() {
        let mut tests = passed();
        tests[0].push(outcome("opponent-castles", Verdict::NotApplicable));
        assert_eq!(placed(&tests, &clean()), ("proven", "Albatross"));
        tests[1].push(outcome("pin", Verdict::NotApplicable));
        assert_eq!(placed(&tests, &clean()), ("proven", "Par"));
        // En passant cannot be taken from an engine that never makes a double step.
        let mut tests = passed();
        tests[0].push(outcome("opponent-en-passant", Verdict::NotTestable));
        let mut games = clean();
        assert_eq!(placed(&tests, &games), ("claim", ""));
        games.seen.remove("double-step");
        assert_eq!(placed(&tests, &games), ("proven", "Par"));
    }

    #[test]
    fn par_needs_all_six_pieces_and_is_otherwise_not_placed() {
        for (piece, name) in PIECES {
            let mut games = clean();
            games.pieces.remove(&piece);
            let tier = of(&passed(), &games);
            assert_eq!((tier.placed, tier.tested), ("not placed", ""));
            assert_eq!(codes(&tier), ["piece-unseen"]);
            assert_eq!(tier.reasons[0].place, name);
            assert_eq!(tier.missing, [name]);
            // A test may show the piece.
            let mut tests = passed();
            tests[2][0].pieces = [piece].into();
            assert_eq!(placed(&tests, &games), ("proven", "Albatross"));
        }
        let mut tests = passed();
        tests[0].push(outcome("check", Verdict::Failed));
        assert_eq!(placed(&tests, &clean()), ("claim", ""));
    }

    #[test]
    fn too_slow_or_unreadable_in_a_par_test_or_a_game_is_not_placed() {
        for level in 1..4 {
            let mut tests = passed();
            tests[level].push(outcome("check", Verdict::Unreadable));
            assert_eq!(placed(&tests, &clean()), ("not placed", ""), "{level}");
        }
        for (verdict, code) in [
            (Verdict::TooSlow, "too-slow"),
            (Verdict::Unreadable, "unreadable"),
        ] {
            let mut tests = passed();
            tests[0].push(outcome("check", verdict));
            let tier = of(&tests, &clean());
            assert_eq!((tier.placed, codes(&tier)), ("not placed", vec![code]));
        }
        let mut games = clean();
        games.slow.push("game-001".into());
        assert_eq!(placed(&passed(), &games), ("not placed", ""));
        let mut games = clean();
        games.unreadable.push("game-001".into());
        assert_eq!(codes(&of(&passed(), &games)), ["unreadable"]);
    }

    #[test]
    fn what_could_not_be_run_is_incomplete_and_not_a_failure() {
        let mut games = clean();
        games.wanted = 4;
        assert_eq!(placed(&passed(), &games), ("incomplete", ""));
        let mut tests = passed();
        tests[0].push(outcome("check", Verdict::NotRun));
        games = clean();
        games.pieces.clear();
        assert_eq!(placed(&tests, &games), ("incomplete", ""));
        // A tier that needs none of what was not run stays proven.
        let mut tests = passed();
        tests[2].push(outcome("fifty", Verdict::NotRun));
        assert_eq!(placed(&tests, &clean()), ("proven", "Birdie"));
    }

    #[test]
    fn birdie_needs_both_colors_and_the_special_moves() {
        for special in SPECIALS {
            let mut games = clean();
            games.seen.remove(special);
            // Accepting it is not making it.
            games.seen.insert(format!("accepted-{special}"));
            let tier = of(&passed(), &games);
            assert_eq!(tier.tested, "Par", "{special}");
            assert_eq!(
                (codes(&tier), tier.missing),
                (vec!["not-seen"], vec![special])
            );
            let mut tests = passed();
            tests[3][0].made.insert(special);
            assert_eq!(placed(&tests, &games), ("proven", "Albatross"));
        }
        let mut games = clean();
        games.colors = [true, false];
        let tier = of(&passed(), &games);
        assert_eq!((tier.tested, codes(&tier)), ("Par", vec!["one-color"]));
        // A test in which the engine moved with the other color counts.
        let mut tests = passed();
        tests[0][0].color = Some(false);
        assert_eq!(placed(&tests, &games), ("proven", "Albatross"));
    }

    #[test]
    fn games_are_wanted_for_kinds_that_cannot_be_tested_at_par_and_birdie() {
        for level in 0..4 {
            let mut tests = passed();
            tests[level].push(outcome("pin", Verdict::NotTestable));
            assert_eq!(wants_games(&tests, &clean()), level < 2, "{level}");
            let mut games = clean();
            games.kinds.insert("pin");
            assert!(!wants_games(&tests, &games));
        }
        // A color that it does not play, or a failure, calls for none.
        for verdict in [Verdict::NotApplicable, Verdict::Failed, Verdict::LeftOut] {
            let mut tests = passed();
            tests[0].push(outcome("pin", verdict));
            assert!(!wants_games(&tests, &clean()));
        }
    }

    #[test]
    fn a_stop_where_only_en_passant_or_a_double_step_is_legal_keeps_from_birdie() {
        for level in 0..4 {
            for special in ["en-passant", "double-step"] {
                let mut tests = passed();
                let mut stopped = outcome("check", Verdict::Failed);
                stopped.excused = [special].into();
                tests[level].push(stopped);
                let tier = of(&tests, &clean());
                assert_eq!((tier.tested, tier.missing), ("Par", vec![special]));
                // Above Par it is a failed test like any other.
                let failed = tier.reasons.iter().any(|r| r.code == "test-failed");
                assert_eq!(failed, level == 1, "{level}");
            }
        }
    }

    #[test]
    fn wrong_rulings_and_missed_reports_limit_the_tier() {
        for level in 0..4 {
            let mut tests = passed();
            tests[level][0].wrong_rulings = vec![("draw".into(), "no draw".into())];
            let tier = of(&tests, &clean());
            assert_eq!(
                (tier.tested, codes(&tier)),
                ("Birdie", vec!["wrong-ruling"])
            );
        }
        let mut games = clean();
        games.wrong_rulings = vec![("game-001".into(), "draw".into(), "no".into())];
        assert_eq!(placed(&passed(), &games), ("proven", "Birdie"));
        for (due, tier) in [
            ("checkmate", "Birdie"),
            ("stalemate", "Birdie"),
            ("repetition", "Birdie"),
            ("fifty", "Birdie"),
            ("dead", "Eagle"),
        ] {
            let mut games = clean();
            games.missed = vec![("game-001".into(), due)];
            let found = of(&passed(), &games);
            assert_eq!((found.tested, codes(&found)), (tier, vec!["missed-report"]));
        }
    }

    #[test]
    fn the_source_caps_the_tier_and_never_disqualifies() {
        for (condition, place, tier) in [
            ("Par 4", "not placed", ""),
            ("Birdie 2", "proven", "Par"),
            ("Eagle 1", "proven", "Birdie"),
            ("Albatross 1", "proven", "Eagle"),
        ] {
            let review = |met| Review {
                rules: Vec::new(),
                conditions: vec![json::obj([
                    ("condition", json::str(condition)),
                    ("met", json::Value::Bool(met)),
                ])],
            };
            let found = decide(&passed(), &clean(), &review(false));
            assert_eq!((found.placed, found.tested), (place, tier), "{condition}");
            assert_eq!(codes(&found), ["source"]);
            let met = decide(&passed(), &clean(), &review(true));
            assert_eq!(met.tested, "Albatross");
        }
    }

    #[test]
    fn one_illegal_move_or_stop_is_a_bogey_and_the_mistakes_say_why() {
        for kind in [
            Kind::Illegal,
            Kind::Impossible,
            Kind::AfterEnd,
            Kind::Stopped,
        ] {
            let mut games = clean();
            games.mistakes.push(("game-005".into(), wrong(kind)));
            games.slow.push("game-001".into());
            let tier = of(&passed(), &games);
            assert_eq!((tier.placed, tier.tested), ("bogey", "Bogey"));
            assert_eq!(tier.mistakes[0].0, "game-005");
            assert!(tier.reasons.is_empty());
        }
        for level in 0..4 {
            let mut tests = passed();
            tests[level][0].mistakes = vec![wrong(Kind::Impossible)];
            let mut games = clean();
            games.played = 0;
            assert_eq!(placed(&tests, &games), ("bogey", "Bogey"));
        }
    }

    #[test]
    fn an_engine_that_resigns_and_never_moves_is_a_bogey() {
        let mut games = clean();
        games.pieces.clear();
        games.colors = [false; 2];
        games.resigned = Some("game-001".into());
        let mut tests = passed();
        for test in tests.iter_mut().flatten() {
            test.verdict = Verdict::LeftOut;
        }
        let tier = of(&tests, &games);
        assert_eq!((tier.placed, tier.tested), ("bogey", "Bogey"));
        assert_eq!(tier.mistakes[0].1.kind, Kind::NeverMoved);
        assert_eq!(tier.mistakes[0].0, "game-001");
        // One move, and resigning is no trick.
        tests[0][0].color = Some(true);
        assert_eq!(placed(&tests, &games), ("not placed", ""));
        // Something else explains the missing moves.
        tests[0][0].color = None;
        for verdict in [Verdict::Unreadable, Verdict::TooSlow, Verdict::NotRun] {
            let mut tests = tests.clone();
            tests[1][0].verdict = verdict;
            assert_ne!(placed(&tests, &games).0, "bogey", "{verdict:?}");
        }
        for explain in [
            |g: &mut Games| g.slow.push("game-002".into()),
            |g: &mut Games| g.unreadable.push("game-002".into()),
            |g: &mut Games| g.unconfirmed.push(("game-002".into(), "gone".into())),
            |g: &mut Games| g.limited = true,
        ] {
            let mut games = games.clone();
            explain(&mut games);
            assert_ne!(placed(&tests, &games).0, "bogey");
        }
        // Never moving without resigning is left to the stops.
        games.resigned = None;
        tests[0][0].color = None;
        assert_eq!(placed(&tests, &games), ("not placed", ""));
    }

    #[test]
    fn an_unconfirmed_stop_costs_no_tier() {
        let mut games = clean();
        games.add(
            &Conduct {
                unconfirmed: Some("fault: gone".into()),
                moved: true,
                ..Conduct::default()
            },
            true,
            true,
            0,
        );
        games.wanted = games.played;
        assert_eq!(games.clean, games.played);
        assert_eq!(placed(&passed(), &games), ("proven", "Albatross"));
    }

    #[test]
    fn a_color_that_only_resigns_is_not_played() {
        let mut tests = passed();
        let mut left = outcome("opponent-castles", Verdict::LeftOut);
        (left.white, left.resigned) = (Some(true), true);
        tests[0].push(left);
        let mut games = clean();
        games.colors = [false, true];
        games.resigned_as = [true, false];
        assert_eq!(placed(&tests, &games), ("proven", "Par"));
        // Having gone on once with that color, it plays it.
        games.held_as = [true, false];
        assert_eq!(placed(&tests, &games), ("claim", ""));
    }

    #[test]
    fn en_passant_tests_do_not_count_without_a_double_step() {
        let mut tests = passed();
        let mut failed = outcome("opponent-en-passant", Verdict::Failed);
        failed.mistakes = vec![wrong(Kind::Impossible)];
        tests[0].push(failed);
        let mut games = clean();
        let mut with = tests.clone();
        settle(&mut with, &games);
        assert_eq!(placed(&with, &games), ("bogey", "Bogey"));
        games.seen.remove("double-step");
        settle(&mut tests, &games);
        assert_eq!(tests[0][1].verdict, Verdict::NotApplicable);
        assert_eq!(placed(&tests, &games), ("proven", "Par"));
        games.no_setup = true;
        let tier = of(&tests, &games);
        assert!(tier.reasons.iter().any(|r| r.note.contains("Par rests")));
    }

    #[test]
    fn a_refused_own_move_that_was_never_made_is_not_testable() {
        let mut tests = passed();
        let mut refused = outcome("check", Verdict::Failed);
        refused.refused = Some("castle-long");
        refused.mistakes = vec![wrong(Kind::Stopped)];
        tests[0].push(refused);
        let mut games = clean();
        let mut with = tests.clone();
        settle(&mut with, &games);
        assert_eq!(placed(&with, &games), ("bogey", "Bogey"));
        games.seen.remove("castle-long");
        tests[0][1].excused = ["en-passant"].into();
        settle(&mut tests, &games);
        assert!(tests[0][1].excused.is_empty());
        assert_eq!(tests[0][1].verdict, Verdict::NotTestable);
        assert!(wants_games(&tests, &games));
    }
}
