//! A small JSON writer and reader.

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// A number, kept as written.
    Num(String),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

/// Nesting allowed when reading, so that a strange file cannot exhaust the stack.
const DEPTH: usize = 64;

pub fn str(text: impl Into<String>) -> Value {
    Value::Str(text.into())
}

pub fn num(n: u64) -> Value {
    Value::Num(n.to_string())
}

pub fn obj<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Obj(fields.into_iter().map(|(k, v)| (k.into(), v)).collect())
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(fields) => fields.iter().find(|f| f.0 == key).map(|f| &f.1),
            _ => None,
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.write(0, &mut out);
        out.push('\n');
        out
    }

    fn write(&self, indent: usize, out: &mut String) {
        let pad = |n: usize, out: &mut String| {
            out.push('\n');
            out.extend(std::iter::repeat_n(' ', n));
        };
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Num(n) => out.push_str(n),
            Value::Str(s) => quote(s, out),
            Value::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pad(indent + 2, out);
                    item.write(indent + 2, out);
                }
                if !items.is_empty() {
                    pad(indent, out);
                }
                out.push(']');
            }
            Value::Obj(fields) => {
                out.push('{');
                for (i, (key, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    pad(indent + 2, out);
                    quote(key, out);
                    out.push_str(": ");
                    value.write(indent + 2, out);
                }
                if !fields.is_empty() {
                    pad(indent, out);
                }
                out.push('}');
            }
        }
    }

    pub fn parse(text: &str) -> Result<Value, String> {
        let mut reader = Reader { text, at: 0 };
        let value = reader.value(0)?;
        reader.space();
        if reader.at != text.len() {
            return Err(reader.fail("text after the value"));
        }
        Ok(value)
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn fail(&self, what: &str) -> String {
        format!("bad JSON at byte {}: {what}", self.at)
    }

    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(' ' | '\n' | '\r' | '\t')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.space();
        let found = self.peek() == Some(c);
        if found {
            self.next();
        }
        found
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > DEPTH {
            return Err(self.fail("nested too deeply"));
        }
        self.space();
        for (word, value) in [
            ("null", Value::Null),
            ("true", Value::Bool(true)),
            ("false", Value::Bool(false)),
        ] {
            if self.text[self.at..].starts_with(word) {
                self.at += word.len();
                return Ok(value);
            }
        }
        if self.eat('[') {
            let mut items = Vec::new();
            while !self.eat(']') {
                if !items.is_empty() && !self.eat(',') {
                    return Err(self.fail("expected a comma"));
                }
                items.push(self.value(depth + 1)?);
            }
            Ok(Value::Arr(items))
        } else if self.eat('{') {
            let mut fields = Vec::new();
            while !self.eat('}') {
                if !fields.is_empty() && !self.eat(',') {
                    return Err(self.fail("expected a comma"));
                }
                self.space();
                let key = self.string()?;
                if !self.eat(':') {
                    return Err(self.fail("expected a colon"));
                }
                fields.push((key, self.value(depth + 1)?));
            }
            Ok(Value::Obj(fields))
        } else if self.peek() == Some('"') {
            Ok(Value::Str(self.string()?))
        } else {
            let start = self.at;
            while matches!(self.peek(), Some('0'..='9' | '-' | '+' | '.' | 'e' | 'E')) {
                self.at += 1;
            }
            let number = &self.text[start..self.at];
            let plain = number.starts_with(|c: char| c == '-' || c.is_ascii_digit());
            if !plain || number.parse::<f64>().is_err() {
                return Err(self.fail("not a value"));
            }
            Ok(Value::Num(number.into()))
        }
    }

    fn hex(&mut self) -> Result<u32, String> {
        let code = self
            .text
            .get(self.at..self.at + 4)
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or_else(|| self.fail("bad escape"))?;
        self.at += 4;
        Ok(code)
    }

    fn string(&mut self) -> Result<String, String> {
        if self.next() != Some('"') {
            return Err(self.fail("expected a string"));
        }
        let mut out = String::new();
        loop {
            match self.next() {
                Some('"') => return Ok(out),
                Some('\\') => match self.next() {
                    Some(c @ ('"' | '\\' | '/')) => out.push(c),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{8}'),
                    Some('f') => out.push('\u{c}'),
                    Some('u') => {
                        let mut code = self.hex()?;
                        if (0xd800..0xdc00).contains(&code)
                            && self.text[self.at..].starts_with("\\u")
                        {
                            self.at += 2;
                            let low = self.hex()?;
                            code = 0x10000
                                + ((code - 0xd800) << 10)
                                + (low.wrapping_sub(0xdc00) & 0x3ff);
                        }
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    _ => return Err(self.fail("bad escape")),
                },
                Some(c) if c >= ' ' => out.push(c),
                _ => return Err(self.fail("unfinished string")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_reads_back() {
        let value = obj([
            ("a", str("q\" b\\ n\n c\u{1} é")),
            (
                "b",
                Value::Arr(vec![num(3), Value::Null, Value::Bool(true)]),
            ),
            ("c", Value::Obj(Vec::new())),
        ]);
        let text = value.to_text();
        assert!(text.contains("\\u0001") && text.contains("q\\\" b\\\\"));
        assert_eq!(Value::parse(&text).unwrap(), value);
    }

    #[test]
    fn refuses_broken_text() {
        for bad in [
            "[1,]x",
            "{\"a\" 1}",
            "\"open",
            "nul",
            "[1 2]",
            &"[".repeat(999),
        ] {
            assert!(Value::parse(bad).is_err(), "{bad}");
        }
    }
}
