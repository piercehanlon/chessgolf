//! The scorecard, `results/<name>.json` (FORMATS.md, section 6).

use crate::games::Games;
use crate::inputs::{Engine, Review, TIERS};
use crate::json::{self, Value};
use crate::moves::Wrong;
use crate::testrun::{Outcome, Verdict};
use crate::tier::{Tests, Tier};
use std::collections::BTreeSet;

const RULES_VERSION: &str = "1.1";
const TESTS_VERSION: &str = "1";

pub fn test_value(test: &Outcome, tier: &str) -> Value {
    object(&[
        ("id", &test.id),
        ("tier", tier),
        ("condition", &test.condition),
        ("kind", test.kind),
        ("verdict", test.verdict.text()),
        ("why", &test.why),
        ("answer", &test.answer),
        ("record", &test.record),
    ])
}

/// An object whose values are all texts.
fn object(fields: &[(&str, &str)]) -> Value {
    let fields = fields
        .iter()
        .map(|&(key, value)| (key.to_string(), json::str(value)));
    Value::Obj(fields.collect())
}

fn list<T>(items: impl IntoIterator<Item = T>, value: impl Fn(T) -> Value) -> Value {
    Value::Arr(items.into_iter().map(value).collect())
}

fn texts<'a>(items: impl IntoIterator<Item = &'a str>) -> Value {
    list(items, json::str)
}

fn engine_value(engine: &Engine) -> Value {
    use json::{num, obj, str};
    let files = list(&engine.files, |f| {
        obj([
            ("file", str(&f.file)),
            ("size", num(f.size)),
            ("sha256", str(&f.sha256)),
        ])
    });
    let mut value = obj([
        ("name", str(&engine.name)),
        ("sha256", str(&engine.sha256)),
        ("size", num(engine.size)),
        ("language", str(&engine.language)),
        ("files", files),
        ("settings", Value::Arr(engine.settings.clone())),
        ("build", Value::Arr(engine.build.clone())),
        (
            "words",
            list(&engine.words, |(kind, text)| {
                object(&[("kind", kind), ("text", text)])
            }),
        ),
    ]);
    // Only what the build record holds, so older records give the same card.
    if let Value::Obj(fields) = &mut value {
        let file = engine.engine_file_sha256.iter();
        fields.extend(file.map(|sum| ("engine_file_sha256".into(), str(sum))));
        let family = engine.family.iter();
        fields.extend(
            family.map(|(name, sum)| ("family".into(), object(&[("name", name), ("sha256", sum)]))),
        );
    }
    value
}

fn games_value(tests: &Tests, games: &Games) -> Value {
    use json::{num, obj};
    let of_tests = || tests.iter().flatten();
    let mut seen: BTreeSet<&str> = games.seen.iter().map(String::as_str).collect();
    seen.extend(of_tests().flat_map(|t| &t.made));
    let slowest = of_tests().map(|t| t.slowest_ms).max().unwrap_or(0);
    let count = |n: usize| num(n as u64);
    obj([
        ("first", count(games.first)),
        ("max", count(games.most)),
        ("played", count(games.played)),
        ("plain", count(games.plain)),
        ("random", count(games.random)),
        ("clean", count(games.clean)),
        ("unconfirmed", count(games.unconfirmed.len())),
        ("seen", texts(seen)),
        ("kinds", texts(games.kinds.iter().copied())),
        ("slowest_ms", num(games.slowest_ms.max(slowest))),
    ])
}

fn mistake_value((place, wrong): &(String, Wrong)) -> Value {
    let entry = object(&[
        ("where", place),
        ("move", &wrong.mv),
        ("kind", wrong.kind.text()),
        ("why", &wrong.why),
    ]);
    let Value::Obj(mut entry) = entry else {
        unreachable!("an object");
    };
    if !wrong.after.is_empty() {
        entry.push(("after".into(), texts(wrong.after.iter().copied())));
    }
    Value::Obj(entry)
}

/// What the tier rests on, taken from the tests and then the games.
fn tier_value(tier: &Tier, claimed: &str, tests: &Tests, games: &Games) -> Value {
    use json::{obj, str};
    let of_tests = || tests.iter().flatten();
    let reasons = list(&tier.reasons, |r| {
        object(&[("code", r.code), ("where", &r.place), ("note", &r.note)])
    });
    let wrong = of_tests()
        .flat_map(|t| t.wrong_rulings.iter().map(|w| (&t.id, &w.0, &w.1)))
        .chain(games.wrong_rulings.iter().map(|w| (&w.0, &w.1, &w.2)));
    let slow = of_tests()
        .filter(|t| t.verdict == Verdict::TooSlow)
        .map(|t| &t.id)
        .chain(&games.slow);
    let unconfirmed = of_tests()
        .filter_map(|t| t.unconfirmed.as_ref().map(|why| (&t.id, why)))
        .chain(games.unconfirmed.iter().map(|u| (&u.0, &u.1)));
    obj([
        ("placed", str(tier.placed)),
        ("tested", str(tier.tested)),
        ("claimed", str(claimed)),
        ("reasons", reasons),
        ("missing", texts(tier.missing.iter().copied())),
        ("mistakes", list(&tier.mistakes, mistake_value)),
        (
            "wrong_rulings",
            list(wrong, |(place, said, why)| {
                object(&[("where", place), ("said", said), ("why", why)])
            }),
        ),
        (
            "missed_reports",
            list(&games.missed, |(place, due)| {
                object(&[("where", place), ("due", due)])
            }),
        ),
        ("slow", list(slow, |place| object(&[("where", place)]))),
        (
            "unconfirmed",
            list(unconfirmed, |(place, why)| {
                object(&[("where", place), ("why", why)])
            }),
        ),
    ])
}

pub fn card(
    engine: &Engine,
    driver_version: &str,
    review: &Review,
    tests: &Tests,
    games: &Games,
    tier: &Tier,
    answer_limit: Option<u64>,
) -> Value {
    use json::{num, obj};
    let results = tests
        .iter()
        .zip(TIERS)
        .flat_map(|(file, tier)| file.iter().map(move |t| test_value(t, tier)));
    let mut versions = object(&[
        ("rules", RULES_VERSION),
        ("tests", TESTS_VERSION),
        ("marker", env!("CARGO_PKG_VERSION")),
        ("driver", driver_version),
    ]);
    if let (Value::Obj(fields), Some(seconds)) = (&mut versions, answer_limit) {
        fields.push(("answer_limit".into(), num(seconds)));
    }
    obj([
        ("format", num(1)),
        ("engine", engine_value(engine)),
        ("versions", versions),
        ("review", Value::Arr(review.rules.clone())),
        ("conditions", Value::Arr(review.conditions.clone())),
        ("tests", Value::Arr(results.collect())),
        ("games", games_value(tests, games)),
        ("tier", tier_value(tier, &engine.claimed, tests, games)),
        ("strength", Value::Null),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inputs;
    use crate::moves::{Kind, Wrong};
    use crate::testrun::Verdict;
    use crate::tier::tests::{clean, passed};
    use crate::tier::{decide, Tests};

    fn scored(engine: &Engine, review: &Review, tests: &Tests, games: &Games) -> Value {
        let tier = decide(tests, games, review);
        card(engine, "d", review, tests, games, &tier, None)
    }

    fn flat(value: &Value) -> String {
        value.to_text().replace(['\n', ' '], "")
    }

    fn keys(value: &Value) -> Vec<&str> {
        match value {
            Value::Obj(fields) => fields.iter().map(|f| f.0.as_str()).collect(),
            _ => panic!("not an object"),
        }
    }

    #[test]
    fn the_scorecard_has_the_keys_of_the_format() {
        let engine = Engine {
            name: "e\"\\".into(),
            words: vec![("draw".into(), "draw *".into())],
            settings: vec![json::str("s")],
            build: vec![json::str("cc a.c")],
            ..Engine::default()
        };
        let review = inputs::read_review(&inputs::tests::reviewed("yes"), None, None).unwrap();
        let card = scored(&engine, &review, &passed(), &clean());
        assert_eq!(Value::parse(&card.to_text()).unwrap(), card);
        assert_eq!(
            keys(&card),
            [
                "format",
                "engine",
                "versions",
                "review",
                "conditions",
                "tests",
                "games",
                "tier",
                "strength"
            ]
        );
        let part = |key| card.get(key).unwrap();
        assert_eq!(
            keys(part("engine")),
            ["name", "sha256", "size", "language", "files", "settings", "build", "words"]
        );
        assert_eq!(
            flat(part("engine").get("words").unwrap()),
            r#"[{"kind":"draw","text":"draw*"}]"#
        );
        assert_eq!(part("versions").get("rules"), Some(&json::str("1.1")));
        assert_eq!(part("review"), &Value::Arr(review.rules.clone()));
        assert_eq!(part("conditions"), &Value::Arr(review.conditions.clone()));
        assert_eq!(part("strength"), &Value::Null);
        assert_eq!(
            keys(part("games")),
            [
                "first",
                "max",
                "played",
                "plain",
                "random",
                "clean",
                "unconfirmed",
                "seen",
                "kinds",
                "slowest_ms"
            ]
        );
        assert_eq!(
            keys(part("tier")),
            [
                "placed",
                "tested",
                "claimed",
                "reasons",
                "missing",
                "mistakes",
                "wrong_rulings",
                "missed_reports",
                "slow",
                "unconfirmed"
            ]
        );
        let Value::Arr(tests) = part("tests") else {
            panic!("not a list");
        };
        assert_eq!(
            keys(&tests[0]),
            [
                "id",
                "tier",
                "condition",
                "kind",
                "verdict",
                "why",
                "answer",
                "record"
            ]
        );
        assert_eq!(tests[1].get("tier"), Some(&json::str("Birdie")));
    }

    #[test]
    fn the_scorecard_records_the_engine_file_and_its_family() {
        let engine = |value: &Engine| {
            let card = scored(value, &Review::default(), &passed(), &clean());
            card.get("engine").unwrap().clone()
        };
        let without = Engine {
            engine_file_sha256: Some("ef".into()),
            ..Engine::default()
        };
        let part = engine(&without);
        assert_eq!(part.get("engine_file_sha256"), Some(&json::str("ef")));
        assert_eq!(part.get("family"), None);
        let with = Engine {
            family: Some(("c".into(), "01".into())),
            ..without
        };
        assert_eq!(
            flat(engine(&with).get("family").unwrap()),
            r#"{"name":"c","sha256":"01"}"#
        );
    }

    #[test]
    fn the_scorecard_says_what_happened_and_where() {
        let mut tests = passed();
        tests[0][0].verdict = Verdict::TooSlow;
        tests[0][0].slowest_ms = 1500;
        tests[0][0].made.insert("castle-long");
        tests[1][0].wrong_rulings = vec![("draw".into(), "no".into())];
        tests[2][0].unconfirmed = Some("fault".into());
        let mut games = clean();
        games.seen.clear();
        games.slowest_ms = 20;
        games.missed = vec![("game-002".into(), "dead")];
        games.slow = vec!["game-001".into()];
        games.unconfirmed = vec![("game-002".into(), "gone".into())];
        games.wrong_rulings = vec![("game-001".into(), "fifty".into(), "no".into())];
        let card = scored(&Engine::default(), &Review::default(), &tests, &games);
        let tier = card.get("tier").unwrap();
        let get = |key| flat(tier.get(key).unwrap());
        assert_eq!(
            get("slow"),
            r#"[{"where":"t-first-move"},{"where":"game-001"}]"#
        );
        assert_eq!(
            get("missed_reports"),
            r#"[{"where":"game-002","due":"dead"}]"#
        );
        assert_eq!(
            get("unconfirmed"),
            r#"[{"where":"t-checkmate","why":"fault"},{"where":"game-002","why":"gone"}]"#
        );
        assert_eq!(
            get("wrong_rulings"),
            r#"[{"where":"t-en-passant","said":"draw","why":"no"},{"where":"game-001","said":"fifty","why":"no"}]"#
        );
        assert!(get("reasons").starts_with(r#"[{"code":"too-slow","where":"t-first-move""#));
        let games = card.get("games").unwrap();
        assert_eq!(games.get("unconfirmed"), Some(&json::num(1)));
        assert_eq!(games.get("slowest_ms"), Some(&json::num(1500)));
        assert_eq!(flat(games.get("seen").unwrap()), r#"["castle-long"]"#);
    }

    #[test]
    fn another_answer_limit_is_named_in_the_versions() {
        let limit = |limit| {
            let (tests, games, review) = (passed(), clean(), Review::default());
            let tier = decide(&tests, &games, &review);
            let card = card(
                &Engine::default(),
                "d",
                &review,
                &tests,
                &games,
                &tier,
                limit,
            );
            card.get("versions").unwrap().get("answer_limit").cloned()
        };
        assert_eq!(limit(None), None);
        assert_eq!(limit(Some(6)), Some(json::num(6)));
    }

    #[test]
    fn the_scorecard_lists_the_mistakes() {
        let mut games = clean();
        let wrong = |after: &[&'static str]| Wrong {
            mv: "e8d8".into(),
            kind: Kind::Impossible,
            why: "w".into(),
            after: after.iter().copied().collect(),
        };
        games.mistakes = vec![
            ("game-001".into(), wrong(&[])),
            ("game-002".into(), wrong(&["castling"])),
        ];
        let card = scored(&Engine::default(), &Review::default(), &passed(), &games);
        let tier = card.get("tier").unwrap();
        let entry = r#""move":"e8d8","kind":"impossible","why":"w""#;
        let want = format!(
            r#"[{{"where":"game-001",{entry}}},{{"where":"game-002",{entry},"after":["castling"]}}]"#
        );
        assert_eq!(flat(tier.get("mistakes").unwrap()), want);
        assert_eq!(tier.get("placed"), Some(&json::str("bogey")));
        assert_eq!(flat(tier.get("reasons").unwrap()), "[]");
    }
}
