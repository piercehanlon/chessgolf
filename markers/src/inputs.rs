//! What the marker is told about an engine: the build record, the engine file
//! and the review.

use crate::json::{self, Value};

pub const TIERS: [&str; 4] = ["Par", "Birdie", "Eagle", "Albatross"];

/// Facts about the engine that the marker is told and does not measure.
#[derive(Clone, Debug, Default)]
pub struct Engine {
    pub name: String,
    pub sha256: String,
    /// The checksum of the engine file that it was built with.
    pub engine_file_sha256: Option<String>,
    /// The name and checksum of its family file, if it names one.
    pub family: Option<(String, String)>,
    pub size: u64,
    /// The counted files.
    pub files: Vec<Counted>,
    /// The counted settings and the build commands, as the build record has them.
    pub settings: Vec<Value>,
    pub build: Vec<Value>,
    /// The texts that are read as rulings, by their kind.
    pub words: Vec<(String, String)>,
    /// What to note about the build in the records.
    pub warnings: Vec<String>,
    pub language: String,
    pub claimed: String,
    pub driver_version: Option<String>,
}

/// One counted file of the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    pub file: String,
    pub size: u64,
    pub sha256: String,
}

/// What the marker takes from the record that the build writes.
#[derive(Debug, Default)]
pub struct Build {
    pub name: String,
    /// The checksum of the saved file that was built.
    pub sha256: String,
    pub size: u64,
    pub files: Vec<Counted>,
    pub settings: Vec<Value>,
    pub build: Vec<Value>,
    /// Kept files that are neither counted nor built.
    pub extra: Vec<String>,
    /// Records from before these were added have neither.
    pub engine_file_sha256: Option<String>,
    pub family: Option<(String, String)>,
}

/// What the review holds about one engine.
#[derive(Clone, Debug, Default)]
pub struct Review {
    /// The `rules` entries, as they are.
    pub rules: Vec<Value>,
    /// The `conditions` entries, as they are.
    pub conditions: Vec<Value>,
}

impl Review {
    /// The conditions that the source proves to be missing, each with its tier
    /// as a number from 0.
    pub fn unmet(&self) -> Vec<(usize, &str)> {
        self.conditions
            .iter()
            .filter(|c| c.get("met") == Some(&Value::Bool(false)))
            .filter_map(|c| filled(c, "condition"))
            .filter_map(|name| level(name).map(|level| (level, name)))
            .collect()
    }
}

/// The tier of a condition such as `Birdie 2`.
fn level(condition: &str) -> Option<usize> {
    let first = condition.split_whitespace().next()?;
    TIERS.iter().position(|&t| t == first)
}

pub fn read_build(text: &str) -> Result<Build, String> {
    let record = Value::parse(text)?;
    let number = |v: &Value, key: &str| match v.get(key) {
        Some(Value::Num(n)) => n
            .parse::<u64>()
            .map_err(|_| format!("bad {key} in the build record")),
        _ => Err(format!("the build record lacks a {key}")),
    };
    let text_of = |v: &Value, key: &str| match v.get(key) {
        Some(Value::Str(s)) => Ok(s.clone()),
        _ => Err(format!("the build record lacks a {key}")),
    };
    let list = |key: &str| match record.get(key) {
        Some(Value::Arr(items)) => Ok(items),
        _ => Err(format!("the build record lacks the list {key}")),
    };
    if number(&record, "format")? != 1 {
        return Err("the build record is not of format 1".into());
    }
    let files = list("files")?
        .iter()
        .map(|f| {
            Ok(Counted {
                file: text_of(f, "file")?,
                size: number(f, "size")?,
                sha256: text_of(f, "sha256")?,
            })
        })
        .collect::<Result<_, String>>()?;
    let engine_file_sha256 = match record.get("engine_file_sha256") {
        None => None,
        Some(_) => Some(text_of(&record, "engine_file_sha256")?),
    };
    let family = match record.get("family") {
        None => None,
        Some(family) => Some((text_of(family, "name")?, text_of(family, "sha256")?)),
    };
    let mut extra = Vec::new();
    for kept in list("keep")? {
        if text_of(kept, "from")? == "extra" {
            extra.push(text_of(kept, "file")?);
        }
    }
    Ok(Build {
        name: text_of(&record, "name")?,
        sha256: text_of(&record, "sha256")?,
        size: number(&record, "size")?,
        files,
        settings: list("settings")?.clone(),
        build: list("build")?.clone(),
        extra,
        engine_file_sha256,
        family,
    })
}

/// The texts of the `say`, `score` and `sign` lines of an engine file, each with
/// the kind of ruling that it stands for.
pub fn words(engine_file: &str) -> Vec<(String, String)> {
    engine_file
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .filter_map(|(key, text)| {
            let (group, kind) = key.trim().split_once('.')?;
            let ruling = matches!(group, "say" | "score" | "sign") && kind != "none";
            ruling.then(|| (kind.to_string(), text.trim().to_string()))
        })
        .collect()
}

/// The words a review may answer with.
const ANSWERS: [&str; 5] = ["yes", "no", "partly", "search", "unknown"];

/// A `reviews/<name>.json` file about this engine. The name and the hash are
/// compared when they are known.
pub fn read_review(text: &str, name: Option<&str>, sha256: Option<&str>) -> Result<Review, String> {
    let review = Value::parse(text)?;
    if review.get("format") != Some(&json::num(1)) {
        return Err("the review is not format 1".into());
    }
    let engine = review.get("engine").ok_or("the review names no engine")?;
    for (key, ours) in [("name", name), ("sha256", sha256)] {
        let theirs = filled(engine, key).ok_or(format!("the review has no engine {key}"))?;
        if ours.is_some_and(|ours| ours != theirs) {
            return Err(format!("the review's {key} differs from the engine's"));
        }
    }
    let Some(Value::Arr(rules)) = review.get("rules") else {
        return Err("the review has no list of rules".into());
    };
    rules.iter().try_for_each(check_rule)?;
    let conditions = match review.get("conditions") {
        None => Vec::new(),
        Some(Value::Arr(conditions)) => conditions.clone(),
        Some(_) => return Err("the conditions of the review are no list".into()),
    };
    for entry in &conditions {
        let named = filled(entry, "condition").and_then(level);
        if named.is_none() || !matches!(entry.get("met"), Some(Value::Bool(_))) {
            return Err("a review condition needs its number and `met`".into());
        }
    }
    Ok(Review {
        rules: rules.clone(),
        conditions,
    })
}

fn check_rule(entry: &Value) -> Result<(), String> {
    let rule = filled(entry, "rule").ok_or("a review entry names no rule")?;
    let answered = |part: &Value| filled(part, "answer").is_some_and(|a| ANSWERS.contains(&a));
    match entry.get("author") {
        Some(Value::Null) => {}
        Some(author) if answered(author) => {
            if filled(author, "quote").is_none() || filled(author, "where").is_none() {
                return Err(format!(
                    "review {rule}: the author needs a quote and a place"
                ));
            }
        }
        _ => return Err(format!("review {rule}: bad author entry")),
    }
    if !entry.get("source").is_some_and(answered) {
        return Err(format!("review {rule}: bad source entry"));
    }
    Ok(())
}

/// A string field that says something.
fn filled<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    match value.get(key) {
        Some(Value::Str(text)) if !text.trim().is_empty() => Some(text),
        _ => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn the_build_record_gives_size_files_settings_and_commands() {
        let record = r#"{"format":1,"name":"e","source":"u","sha256":"cd",
            "files":[{"file":"a.c","size":12,"sha256":"ab"}],
            "settings":[{"text":"-DX","size":3}],"size":15,
            "build":["cc a.c"],"compiler":"cc 1","keep":[
            {"file":"e","sha256":"ef","from":"build"},
            {"file":"book","sha256":"01","from":"extra"}]}"#;
        let build = read_build(record).unwrap();
        assert_eq!((build.name.as_str(), build.sha256.as_str()), ("e", "cd"));
        assert_eq!((build.size, build.files.len()), (15, 1));
        assert_eq!(build.extra, ["book"]);
        assert_eq!(build.settings.len(), 1);
        assert_eq!(build.build, [json::str("cc a.c")]);
        // Each key that is read must be there, and be of its kind.
        for (from, to) in [
            (r#""format":1"#, r#""format":2"#),
            (r#""name":"e","#, ""),
            (r#""sha256":"cd","#, ""),
            (r#""size":12,"sha256""#, r#""sha256""#),
            (r#""size":15"#, r#""size":"15""#),
            (r#""file":"a.c""#, r#""name":"a.c""#),
            (r#""settings""#, r#""setting""#),
            (r#""build":["#, r#""made":["#),
            (r#""keep""#, r#""kept""#),
            (r#","from":"build""#, ""),
        ] {
            assert!(record.contains(from), "{from}");
            assert!(read_build(&record.replacen(from, to, 1)).is_err(), "{from}");
        }
    }

    #[test]
    fn the_build_record_names_the_engine_file_and_its_family() {
        let record = r#"{"format":1,"name":"e","sha256":"cd","size":0,"files":[],
            "settings":[],"build":[],"keep":[]"#;
        let old = read_build(&format!("{record}}}")).unwrap();
        assert_eq!((old.engine_file_sha256, old.family), (None, None));
        let new = format!(
            r#"{record},"engine_file_sha256":"ef",
            "family":{{"name":"c","sha256":"01"}}}}"#
        );
        let new = read_build(&new).unwrap();
        assert_eq!(new.engine_file_sha256.as_deref(), Some("ef"));
        assert_eq!(new.family, Some(("c".into(), "01".into())));
        for bad in [
            r#""family":{"name":"c"}"#,
            r#""family":"c""#,
            r#""engine_file_sha256":1"#,
        ] {
            assert!(read_build(&format!("{record},{bad}}}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_words_come_from_the_engine_file() {
        let file = "name = x\n# say.draw = no\nsay.draw = draw *\nscore.checkmate = mate 0\n\
                    sign.resign = a1a1\nsign.none = 0\nmark.mate = no\n";
        let words = words(file);
        let kinds: Vec<&str> = words.iter().map(|w| w.0.as_str()).collect();
        assert_eq!(kinds, ["draw", "checkmate", "resign"]);
        assert_eq!(words[0].1, "draw *");
    }

    /// A review file that answers one rule with `answer`, for engine `e`.
    pub fn reviewed(answer: &str) -> String {
        format!(
            r#"{{"format":1,"engine":{{"name":"e","sha256":"ab"}},"rules":[
                {{"rule":"castling",
                  "author":{{"answer":"{answer}","quote":"q","where":"README.md:1"}},
                  "source":{{"answer":"{answer}","where":"main.c:2"}}}},
                {{"rule":"repetition","author":null,"source":{{"answer":"{answer}"}}}}],
                "conditions":[{{"condition":"Birdie 2","met":false,"where":"a.c:1"}},
                  {{"condition":"Par 2","met":true}}],
                "faults":[]}}"#
        )
    }

    #[test]
    fn a_review_is_about_this_engine_and_says_where() {
        let text = reviewed("partly");
        let read = |text: &str| read_review(text, Some("e"), Some("ab"));
        let review = read(&text).unwrap();
        assert_eq!((review.rules.len(), review.conditions.len()), (2, 2));
        assert_eq!(review.unmet(), [(1, "Birdie 2")]);
        for answer in ANSWERS {
            assert!(read(&reviewed(answer)).is_ok(), "{answer}");
        }
        assert!(read(&reviewed("maybe")).is_err());
        assert!(read_review(&text, Some("other"), Some("ab")).is_err());
        assert!(read_review(&text, Some("e"), Some("cd")).is_err());
        for (old, new) in [
            (r#""format":1"#, r#""format":2"#),
            (r#""quote":"q""#, r#""quote":"""#),
            (r#""quote":"q","#, ""),
            (r#","where":"README.md:1""#, ""),
            (r#""author":null,"#, ""),
            (r#""source":{"answer":"partly"}"#, r#""source":null"#),
            (r#""rules""#, r#""review""#),
            (r#""Birdie 2""#, r#""2""#),
            (r#""met":false,"#, ""),
        ] {
            assert!(text.contains(old), "{old}");
            assert!(read(&text.replace(old, new)).is_err(), "{old} -> {new}");
        }
        assert!(read("[]").is_err());
    }
}
