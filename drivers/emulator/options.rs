//! The command line. All that is special to one program is an option here, so
//! that it can stand in its engine file.

use std::collections::HashMap;

#[derive(Default)]
pub struct Options {
    values: HashMap<String, Vec<String>>,
}

const NAMES: [&str; 31] = [
    "cpu",
    "machine",
    "load",
    "rom",
    "start",
    "clock",
    "limit",
    "serial",
    "boot",
    "type",
    "go-line",
    "go-keys",
    "ranks",
    "files",
    "flip-keys",
    "flip-ranks",
    "flip-files",
    "answer",
    "screen",
    "glyphs",
    "frame",
    "settle",
    "quiet",
    "cursor",
    "pad",
    "hold",
    "step-test",
    "piece-lists",
    "pawn-places",
    "new-piece",
    "removed",
];

impl Options {
    /// Reads `--name value` pairs.
    pub fn read(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
        let mut options = Options::default();
        while let Some(arg) = args.next() {
            let name = arg
                .strip_prefix("--")
                .filter(|name| NAMES.contains(name))
                .ok_or_else(|| format!("unknown option: {arg}"))?;
            let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
            let listed = options.values.entry(name.to_string()).or_default();
            listed.push(value);
        }
        Ok(options)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values
            .get(name)
            .and_then(|v| v.last())
            .map(String::as_str)
    }

    pub fn all(&self, name: &str) -> &[String] {
        self.values.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn number(&self, name: &str, otherwise: u64) -> Result<u64, String> {
        self.get(name).map_or(Ok(otherwise), |text| {
            text.parse()
                .map_err(|_| format!("--{name} needs a number: {text}"))
        })
    }
}

/// A hexadecimal number, with or without `$` or `0x`.
pub fn hex(text: &str) -> Result<u16, String> {
    let digits = text.strip_prefix('$').or_else(|| text.strip_prefix("0x"));
    u16::from_str_radix(digits.unwrap_or(text), 16).map_err(|_| format!("not a hex number: {text}"))
}

/// The characters of an option that holds keys. `\r` is the Enter key.
pub fn keys(text: &str) -> Vec<u8> {
    text.replace("\\r", "\r").into_bytes()
}
