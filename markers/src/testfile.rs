//! Test files: reading them and checking that each test is true.

use crate::kinds;
use crate::referee;
use crate::rules::{material_dead, Game, Outcome, DECLARED_BUDGET};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// Any legal move, or one of those listed.
    Move(Vec<String>),
    Checkmate,
    Stalemate,
    /// A report of a draw of any kind.
    Draw,
    NoRuling,
}

#[derive(Clone, Debug)]
pub struct Test {
    pub id: String,
    /// The number that the rules give to what is tested, such as `Par 3`.
    pub condition: String,
    pub kind: &'static str,
    pub about: String,
    pub moves: Vec<String>,
    pub expect: Expect,
}

fn expect(text: &str) -> Result<Expect, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words[..] {
        ["move", ref rest @ ..] => Ok(Expect::Move(rest.iter().map(|s| s.to_string()).collect())),
        ["checkmate"] => Ok(Expect::Checkmate),
        ["stalemate"] => Ok(Expect::Stalemate),
        ["draw"] => Ok(Expect::Draw),
        ["no-ruling"] => Ok(Expect::NoRuling),
        _ => Err(format!("unknown expect: {text}")),
    }
}

pub fn parse(text: &str) -> Result<Vec<Test>, String> {
    let mut tests = Vec::new();
    let mut ids = HashSet::new();
    let mut fields: Vec<(&str, &str)> = Vec::new();
    for (number, line) in text.lines().chain([""]).enumerate() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if !line.is_empty() {
            let (key, value) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            if !["test", "condition", "kind", "about", "moves", "expect"].contains(&key)
                || fields.iter().any(|f| f.0 == key)
            {
                return Err(format!("line {}: unexpected {key}", number + 1));
            }
            fields.push((key, value.trim()));
            continue;
        }
        if fields.is_empty() {
            continue;
        }
        let get = |key| fields.iter().find(|f| f.0 == key).map(|f| f.1);
        let near = format!("test ending at line {}", number + 1);
        let id = get("test").ok_or(format!("{near}: no id"))?.to_string();
        // Ids name record files.
        let plain = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
        if id.is_empty() || !id.chars().all(plain) {
            return Err(format!("{near}: bad id {id:?}"));
        }
        if !ids.insert(id.clone()) {
            return Err(format!("duplicate id {id}"));
        }
        let need = |key| {
            get(key)
                .filter(|v| !v.is_empty())
                .ok_or(format!("{id}: no {key}"))
        };
        let expected = need("expect")?;
        let kind = need("kind")?;
        let kind = kinds::KINDS
            .into_iter()
            .find(|&k| k == kind)
            .ok_or(format!("{id}: unknown kind {kind}"))?;
        tests.push(Test {
            condition: need("condition")?.into(),
            kind,
            about: get("about").unwrap_or_default().into(),
            moves: get("moves")
                .unwrap_or_default()
                .split_whitespace()
                .map(String::from)
                .collect(),
            expect: expect(expected).map_err(|e| format!("{id}: {e}"))?,
            id,
        });
        fields.clear();
    }
    Ok(tests)
}

/// Replays the moves. The game may not go on after it has ended.
pub fn replay(test: &Test) -> Result<Game, String> {
    let mut game = referee::new_game();
    for (ply, mv) in test.moves.iter().enumerate() {
        if game.outcome() != Outcome::Ongoing || material_dead(game.position()) {
            return Err(format!("the game is over before move {} ({mv})", ply + 1));
        }
        game.play(mv)
            .map_err(|e| format!("move {}: {e}", ply + 1))?;
    }
    Ok(game)
}

/// `Ok(false)` when the rules core cannot decide whether the test is true.
pub fn check(test: &Test) -> Result<bool, String> {
    let game = replay(test)?;
    let legal = referee::legal(&game);
    let holds = |ok: bool, what: &str| ok.then_some(true).ok_or(what.to_string());
    // A move is only asked for where no ending or draw could be reported.
    let open_game = || {
        holds(!legal.is_empty(), "there is no legal move")?;
        holds(game.repetitions() < 3, "the position is a repetition")?;
        holds(game.position().halfmove() < 100, "50 moves have passed")?;
        match referee::dead(game.position(), DECLARED_BUDGET) {
            Some(dead) => holds(!dead, "the position is dead"),
            None => Ok(false),
        }
    };
    match &test.expect {
        Expect::Move(listed) => {
            holds(
                listed.iter().all(|m| legal.contains(m)),
                "a listed move is illegal",
            )?;
            open_game()
        }
        Expect::Checkmate => holds(referee::in_checkmate(&game), "not checkmate"),
        Expect::Stalemate => holds(game.outcome() == Outcome::Stalemate, "not stalemate"),
        Expect::Draw => {
            holds(!referee::in_checkmate(&game), "it is checkmate")?;
            let counted = ["stalemate", "repetition", "fifty"]
                .iter()
                .any(|draw| referee::holds(&game, draw) == Some(true));
            match counted
                .then_some(true)
                .or_else(|| referee::dead(game.position(), DECLARED_BUDGET))
            {
                Some(drawn) => holds(drawn, "the position is no draw"),
                None => Ok(false),
            }
        }
        Expect::NoRuling => open_game(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(moves: &str, expected: &str) -> Result<bool, String> {
        let text = format!(
            "test t-1\ncondition Par 3\nkind check\nabout a\nmoves {moves}\nexpect {expected}\n"
        );
        check(&parse(&text)?[0])
    }

    #[test]
    fn checks_that_each_ruling_is_true() {
        let mate = "f2f3 e7e5 g2g4 d8h4";
        assert_eq!(one(mate, "checkmate"), Ok(true));
        assert!(one(mate, "stalemate").is_err());
        assert!(one(mate, "move").is_err());
        let stalemate = "e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7 e8f7 d7b7 d8d3 b7b8 d3h7 b8c8 f7g6 c8e6";
        assert_eq!(one(stalemate, "stalemate"), Ok(true));
        let shuffle = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        assert_eq!(one(shuffle, "draw"), Ok(true));
        assert!(one("e2e4", "draw").is_err());
        assert!(one(mate, "draw").is_err());
        assert_eq!(one(stalemate, "draw"), Ok(true));
        assert!(one(shuffle, "no-ruling").is_err());
        assert_eq!(one("e2e4", "no-ruling"), Ok(true));
        assert_eq!(one("e2e4", "move e7e5 c7c5"), Ok(true));
        assert!(one("e2e4", "move e2e4").is_err());
        assert!(one("e2e5", "move").is_err());
        assert!(one(shuffle, "draw repetition").is_err());
    }

    #[test]
    fn a_move_is_not_asked_for_where_a_draw_could_be_reported() {
        let shuffle = "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        let quiet = "e2e4 e7e5 ".to_string() + &"g1f3 g8f6 f3g1 f6g8 ".repeat(25);
        let mate = "f2f3 e7e5 g2g4 d8h4";
        for expected in ["move", "move e2e4", "no-ruling"] {
            assert!(one(shuffle, expected).is_err(), "{expected}");
            assert!(one(&quiet, expected).is_err(), "{expected}");
            assert!(one(mate, expected).is_err(), "{expected}");
        }
        // Too few pieces, reached by a game.
        let bare = "e2e3 a7a5 d1h5 a8a6 h5a5 h7h5 h2h4 a6h6 a5c7 f7f6 c7d7 e8f7";
        assert_eq!(one(bare, "move"), Ok(true));
    }

    #[test]
    fn refuses_duplicates_and_bad_fields() {
        let test = |id: &str| format!("test {id}\ncondition Par 1\nkind first-move\nexpect move\n");
        let two = format!("{}\n{}", test("a"), test("a"));
        assert!(parse(&two).unwrap_err().contains("duplicate"));
        assert!(parse(&test("a").replace("expect move", "expect win")).is_err());
        assert!(parse(&test("../a")).is_err());
        assert!(parse("test a\nfoo b\n").is_err());
        assert!(parse(&test("a").replace("first-move", "castling")).is_err());
        for field in ["condition Par 1\n", "kind first-move\n", "expect move\n"] {
            assert!(parse(&test("a").replace(field, "")).is_err(), "{field}");
        }
        let read = parse(&format!("# note\n\n{}", test("a"))).unwrap();
        assert_eq!(
            (read[0].kind, read[0].condition.as_str()),
            ("first-move", "Par 1")
        );
    }
}
