//! Engine files: one `key = value` per line, `#` starts a comment line. An
//! engine file may name a family file, which holds what its engines share.

use std::path::Path;

pub struct Config {
    entries: Vec<(String, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Connection {
    Uci,
    Xboard,
    Text,
    Web,
    Emulator,
}

pub const RULINGS: [&str; 9] = [
    "checkmate",
    "stalemate",
    "repetition",
    "fifty",
    "dead",
    "draw",
    "white-wins",
    "black-wins",
    "resign",
];

impl Config {
    /// Reads an engine file, with the lines of its family from `families`.
    pub fn load(text: &str, families: &Path) -> Result<Config, String> {
        let mut entries = read(text)?;
        let named: Vec<&str> = entries
            .iter()
            .filter(|(k, _)| k == "family")
            .map(|(_, v)| v.as_str())
            .collect();
        match named[..] {
            [] => {}
            [name] => {
                let mut merged = family(families, name)?;
                merged.retain(|(k, _)| entries.iter().all(|(own, _)| own != k));
                merged.append(&mut entries);
                entries = merged;
            }
            _ => return Err("an engine file names only one 'family'".into()),
        }
        Config::checked(entries)
    }

    /// An engine file without a family.
    #[cfg(test)]
    pub fn parse(text: &str) -> Result<Config, String> {
        Config::load(text, Path::new("/nowhere"))
    }

    fn checked(entries: Vec<(String, String)>) -> Result<Config, String> {
        let config = Config { entries };
        if config.get("format") != Some("1") {
            return Err("format must be 1".into());
        }
        for (key, _) in &config.entries {
            let kind = key
                .strip_prefix("say.")
                .or(key.strip_prefix("sign.").filter(|&k| k != "none"));
            if let Some(kind) = kind {
                if !RULINGS.contains(&kind) {
                    return Err(format!("unknown kind of ruling: {kind}"));
                }
            }
            if let Some(kind) = key.strip_prefix("score.") {
                if !matches!(kind, "checkmate" | "draw") {
                    return Err(format!("unknown kind of score: {kind}"));
                }
            }
        }
        for folder in config.all("read-only") {
            if !SYSTEM_FOLDERS.contains(&folder) {
                return Err(format!("not a folder that may be shown: {folder}"));
            }
        }
        for name in config.all("tool") {
            let plain = |c: char| c.is_ascii_alphanumeric() || "._+-".contains(c);
            if !name.starts_with(|c: char| c.is_ascii_alphanumeric()) || !name.chars().all(plain) {
                return Err(format!("not the name of a tool: '{name}'"));
            }
        }
        config.start_wait()?;
        if let Some(line) = config.get("uci.go") {
            let rest = line.replace("{movetime}", "");
            if rest.contains(['{', '}']) || config.get("connection") != Some("uci") {
                return Err(format!(
                    "uci.go is for uci, and {{movetime}} is its only placeholder: {line}"
                ));
            }
        }
        if let Some(color) = config.get("uci.turned") {
            if !["white", "black"].contains(&color) || config.get("connection") != Some("uci") {
                return Err(format!(
                    "uci.turned is for uci, and names white or black: {color}"
                ));
            }
        }
        let connection = config.connection()?;
        match (config.get("needs"), connection) {
            (None, _) => {}
            (Some("fen"), Connection::Uci) => {}
            (Some("fen"), Connection::Text) if config.get("text.position").is_some() => {}
            (Some("fen"), Connection::Text) => {
                return Err("a text engine with 'needs = fen' needs 'text.position'".into())
            }
            _ => return Err("'needs = fen' works only with uci and text".into()),
        }
        Ok(config)
    }

    /// The first value of a key. A key with an empty value is present.
    pub fn get(&self, key: &str) -> Option<&str> {
        let found = self.entries.iter().find(|(k, _)| k == key);
        found.map(|(_, v)| v.as_str())
    }

    pub fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn connection(&self) -> Result<Connection, String> {
        match self.get("connection") {
            Some("uci") => Ok(Connection::Uci),
            Some("xboard") => Ok(Connection::Xboard),
            Some("text") => Ok(Connection::Text),
            Some("web") => Ok(Connection::Web),
            Some("emulator") => Ok(Connection::Emulator),
            other => Err(format!("unknown connection: {other:?}")),
        }
    }

    /// How long the driver waits for the first board of a text engine.
    pub fn start_wait(&self) -> Result<u64, String> {
        let Some(value) = self.get("text.start-wait") else {
            return Ok(5);
        };
        match value.parse() {
            Ok(seconds) if seconds <= 60 => Ok(seconds),
            _ => Err(format!(
                "text.start-wait needs seconds, at most 60: {value}"
            )),
        }
    }

    /// Whether the engine is given the position before each move, not the moves.
    pub fn needs_fen(&self) -> bool {
        self.get("needs") == Some("fen")
    }

    /// Whether the engine can take in the name of the new piece.
    pub fn names_promotions(&self) -> bool {
        self.get("promo.name") != Some("no")
    }

    /// Every `<prefix><kind>` key, as (kind, value).
    pub fn patterns(&self, prefix: &str) -> Vec<(String, String)> {
        self.entries
            .iter()
            .filter_map(|(k, v)| {
                k.strip_prefix(prefix)
                    .map(|kind| (kind.to_string(), v.clone()))
            })
            .collect()
    }
}

fn read(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {}: expected key = value", number + 1))?;
        entries.push((key.trim().to_string(), value.trim().to_string()));
    }
    Ok(entries)
}

/// The folders of the system that `read-only` may show, as in build.py.
const SYSTEM_FOLDERS: [&str; 2] = ["/etc/java-17-openjdk", "/etc/java-21-openjdk"];

/// Keys that hold facts about one engine, so no family file has them. The same
/// goes for every `say.`, `score.` and `sign.` key, and for `family`.
const OF_ONE_ENGINE: [&str; 16] = [
    "source",
    "sha256",
    "count",
    "script",
    "other-script",
    "setting",
    "extra",
    "keep",
    "color",
    "more-source",
    "show",
    "free-setting",
    "reproduces",
    "source-name",
    "page-text",
    "uci.turned",
];

/// The lines of `<name>.family` that apply to its engines: all but those that
/// say what the file itself is.
fn family(folder: &Path, name: &str) -> Result<Vec<(String, String)>, String> {
    let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    if !name.starts_with(small) || !name.chars().all(|c| small(c) || c == '.' || c == '-') {
        return Err(format!(
            "a family name may hold only a-z, 0-9, '.' and '-': '{name}'"
        ));
    }
    let path = folder.join(format!("{name}.family"));
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("unknown family '{name}': {}: {e}", path.display()))?;
    let wrong = |why: String| format!("{name}.family {why}");
    let mut entries = read(&text).map_err(|e| wrong(format!("has a bad {e}")))?;
    for (key, _) in &entries {
        let engine_only = key == "family"
            || OF_ONE_ENGINE.contains(&key.as_str())
            || ["say.", "score.", "sign."]
                .iter()
                .any(|group| key.starts_with(group));
        if engine_only {
            return Err(wrong(format!("may not have '{key}'")));
        }
    }
    for (key, needed) in [("format", "1"), ("name", name)] {
        let mut found = entries.iter().filter(|(k, _)| k == key);
        if found.next().is_none_or(|(_, v)| v != needed) || found.next().is_some() {
            return Err(wrong(if key == "format" {
                "format must be 1".into()
            } else {
                format!("needs 'name = {name}'")
            }));
        }
    }
    entries.retain(|(k, _)| !matches!(k.as_str(), "format" | "name" | "title"));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMILY: &str = "format = 1\nname = lang\ntitle = Lang\nconnection = uci\n\
        memory = 100\nprocesses = 8\nuci.send = one\nuci.send = two\n";
    const ENGINE: &str = "format = 1\nname = e\ntitle = E\nfamily = lang\n";

    /// Loads an engine file with `family` as the family file `<name>.family`.
    fn load_as(test: &str, name: &str, family: &str, engine: &str) -> Result<Config, String> {
        let folder =
            std::env::temp_dir().join(format!("chessgolf-config-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(format!("{name}.family"));
        std::fs::write(&file, family).unwrap();
        let found = Config::load(engine, &folder);
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(folder).unwrap();
        found
    }

    fn refused(test: &str, family: &str, engine: &str, why: &str) {
        let error = load_as(test, "lang", family, engine).err().unwrap();
        assert!(error.contains(why), "{test}: {error}");
    }

    #[test]
    fn the_family_applies_where_the_engine_says_nothing() {
        let config = load_as("applies", "lang", FAMILY, ENGINE).unwrap();
        assert_eq!(config.get("connection"), Some("uci"));
        assert_eq!(config.get("memory"), Some("100"));
        assert_eq!(config.all("uci.send").collect::<Vec<_>>(), ["one", "two"]);
        // What the family file says about itself is not about the engine.
        assert_eq!(config.all("name").collect::<Vec<_>>(), ["e"]);
        assert_eq!(config.all("title").collect::<Vec<_>>(), ["E"]);
        assert_eq!(config.all("format").collect::<Vec<_>>(), ["1"]);
        let bare = "format = 1\nfamily = lang\n";
        let config = load_as("bare", "lang", FAMILY, bare).unwrap();
        assert_eq!((config.get("name"), config.get("title")), (None, None));
    }

    #[test]
    fn an_engine_key_replaces_every_family_line_of_that_key() {
        let engine = format!("{ENGINE}uci.send = three\nmemory =\n");
        let config = load_as("replaces", "lang", FAMILY, &engine).unwrap();
        assert_eq!(config.all("uci.send").collect::<Vec<_>>(), ["three"]);
        assert_eq!(config.all("memory").collect::<Vec<_>>(), [""]);
        assert_eq!(config.get("processes"), Some("8"));
    }

    #[test]
    fn families_that_may_not_be_used_are_refused() {
        refused(
            "unknown",
            FAMILY,
            "format = 1\nfamily = other\n",
            "unknown family 'other'",
        );
        for bad in ["../lang", "a/b", "", ".lang", "Lang"] {
            let engine = format!("format = 1\nfamily = {bad}\n");
            refused("name", FAMILY, &engine, "family name");
        }
        let twice = format!("{ENGINE}family = lang\n");
        refused("twice", FAMILY, &twice, "only one 'family'");
        let nested = format!("{FAMILY}family = lang\n");
        refused("nested", &nested, ENGINE, "may not have 'family'");
        for key in [
            "source",
            "sha256",
            "count",
            "script",
            "other-script",
            "setting",
            "extra",
            "keep",
            "color",
            "more-source",
            "show",
            "free-setting",
            "reproduces",
            "source-name",
            "page-text",
            "uci.turned",
            "say.draw",
            "score.draw",
            "sign.none",
        ] {
            let family = format!("{FAMILY}{key} = x\n");
            refused(
                "forbidden",
                &family,
                ENGINE,
                &format!("may not have '{key}'"),
            );
        }
        let other = FAMILY.replace("name = lang", "name = tongue");
        refused("misnamed", &other, ENGINE, "name = lang");
        let old = FAMILY.replace("format = 1", "format = 2");
        refused("format", &old, ENGINE, "format must be 1");
        refused("own-format", FAMILY, "family = lang\n", "format must be 1");
    }

    #[test]
    fn the_pilot_engines_have_the_settings_that_they_had_before_families() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut found = Vec::new();
        for name in [
            "aybars-chessai",
            "rusty-dragon",
            "sedchess",
            "sunfish",
            "toledo-nanochess",
            "tscp",
        ] {
            let file = home.join(format!("engines/{name}.engine"));
            let text = std::fs::read_to_string(file).unwrap();
            let config = Config::load(&text, &home.join("families")).unwrap();
            assert!(config.get("family").is_some(), "{name}");
            let mut entries: Vec<_> = config.entries().filter(|e| e.0 != "family").collect();
            // By key only: the lines of one key keep their order.
            entries.sort_by_key(|e| e.0);
            let lines = entries.into_iter();
            found.extend(lines.map(|(k, v)| format!("{name}: {k} = {v}").trim_end().to_string()));
        }
        let before = std::fs::read_to_string(home.join("tests/pilot-settings.txt")).unwrap();
        let before: Vec<&str> = before.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(found, before);
    }

    #[test]
    fn a_folder_or_tool_that_may_not_be_shown_is_refused() {
        let good = "format = 1\nconnection = uci\nread-only = /etc/java-17-openjdk\n\
            tool = go-1.27.5\nhost = java\n";
        assert!(Config::parse(good).is_ok());
        for bad in [
            "read-only = /etc",
            "read-only = /home",
            "read-only = /tmp",
            "read-only = /etc/java-17-openjdk/..",
            "tool = ..",
            "tool = a/b",
            "tool = /usr",
            "text.start-wait = 61",
            "text.start-wait = soon",
        ] {
            let text = format!("format = 1\nconnection = uci\n{bad}\n");
            assert!(Config::parse(&text).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_go_line_takes_only_the_time_of_the_move() {
        let file = |connection: &str, line: &str| {
            Config::parse(&format!(
                "format = 1\nconnection = {connection}\nuci.go = {line}\n"
            ))
        };
        assert!(file("uci", "go wtime {movetime} btime {movetime}").is_ok());
        assert!(file("uci", "go depth 4").is_ok());
        assert!(file("uci", "go wtime {time}").is_err());
        assert!(file("uci", "go wtime {movetime").is_err());
        assert!(file("web", "go movetime {movetime}").is_err());
    }

    #[test]
    fn turned_names_one_color_of_a_uci_engine() {
        let file = |connection: &str, color: &str| {
            Config::parse(&format!(
                "format = 1\nconnection = {connection}\nuci.turned = {color}\n"
            ))
        };
        assert!(file("uci", "black").is_ok());
        assert!(file("uci", "white").is_ok());
        assert!(file("uci", "both").is_err());
        assert!(file("xboard", "black").is_err());
    }

    #[test]
    fn needs_is_the_position_for_the_connections_that_can_pass_it_on() {
        for good in [
            "connection = uci",
            "connection = text\ntext.position = {fen}",
        ] {
            let text = format!("format = 1\n{good}\nneeds = fen\n");
            assert!(Config::parse(&text).unwrap().needs_fen(), "{good}");
        }
        for (bad, why) in [
            ("connection = uci\nneeds = moves", "needs"),
            ("connection = xboard\nneeds = fen", "needs"),
            ("connection = web\nneeds = fen", "needs"),
            ("connection = text\nneeds = fen", "text.position"),
        ] {
            let error = Config::parse(&format!("format = 1\n{bad}\n"))
                .err()
                .unwrap();
            assert!(error.contains(why), "{bad}: {error}");
        }
    }

    #[test]
    fn an_engine_without_a_family_reads_no_family_file() {
        let engine = "format = 1\nconnection = text\n";
        let config = Config::load(engine, Path::new("/nowhere")).unwrap();
        assert_eq!(config.entries().count(), 2);
    }
}
