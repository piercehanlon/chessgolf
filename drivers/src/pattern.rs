//! Line patterns and the written forms of a move.
//!
//! Nothing here reads a move. It only finds where one stands, takes off the
//! marks around it and writes two squares in one form.

/// The longest text that `{move}` stands for.
const TEXT: usize = 200;

/// Matches a whole line. `*` stands for any text and `{move}` for a text that
/// `is_move` accepts, the longest one first. Returns that text, or an empty
/// string if the pattern has no `{move}`.
pub fn matches(pattern: &str, line: &str, is_move: &dyn Fn(&str) -> bool) -> Option<String> {
    let ends = || line.char_indices().map(|(i, _)| i).chain([line.len()]);
    if let Some(rest) = pattern.strip_prefix('*') {
        return ends().find_map(|i| matches(rest, &line[i..], is_move));
    }
    if let Some(rest) = pattern.strip_prefix("{move}") {
        let short: Vec<usize> = ends().take_while(|&end| end <= TEXT).collect();
        return short.into_iter().rev().find_map(|end| {
            let found = line[..end].trim();
            (is_move(found) && matches(rest, &line[end..], is_move).is_some())
                .then(|| found.to_string())
        });
    }
    let mut wanted = pattern.chars();
    match wanted.next() {
        None => line.is_empty().then(String::new),
        Some(c) => line
            .strip_prefix(c)
            .and_then(|tail| matches(wanted.as_str(), tail, is_move)),
    }
}

/// What stands in place of `{move}` when the words around it are there but no
/// move is. A pattern without words of its own says nothing about such a line.
pub fn unread(pattern: &str, line: &str) -> Option<String> {
    let words = pattern.replace("{move}", "").replace('*', "");
    if words.trim().is_empty() {
        return None;
    }
    matches(pattern, line, &|_| true)
}

/// Whether a line matches a pattern of words.
pub fn is(pattern: &str, line: &str) -> bool {
    matches(pattern, line, &|_| false).is_some()
}

/// Takes off the marks after a move: `#`, `++`, `+`, `!`, `?`, `(=)`, and
/// `ep` or `e.p.` for en passant. Also says whether one of them announces
/// checkmate.
pub fn unmarked(text: &str) -> (&str, bool) {
    let (mut rest, mut mate) = (text.trim(), false);
    loop {
        let cut = if let Some(cut) = rest.strip_suffix("++").or(rest.strip_suffix('#')) {
            mate = true;
            cut
        } else if let Some(cut) = rest
            .strip_suffix("(=)")
            .or(rest.strip_suffix(['+', '!', '?']))
        {
            cut
        } else if let Some(cut) = before_en_passant(rest) {
            cut
        } else {
            return (rest, mate);
        };
        rest = cut.trim_end();
    }
}

fn is_square(b: &[u8]) -> bool {
    matches!(b, [b'a'..=b'h', b'1'..=b'8'])
}

/// The text before `ep` or `e.p.`, if a square ends it. No move ends in those
/// letters, so this shortens none.
fn before_en_passant(text: &str) -> Option<&str> {
    let cut = text.strip_suffix("e.p.").or(text.strip_suffix("ep"))?;
    let b = cut.trim_end().as_bytes();
    (b.len() >= 2 && is_square(&b[b.len() - 2..])).then_some(cut)
}

/// A move written as two squares, such as `E2-E4` or `e7xd8=Q`, in UCI form.
/// Any letter may follow the squares.
pub fn two_squares(text: &str) -> Option<String> {
    // `B2c3` is a bishop from rank 2: its capital is a piece, not the b file.
    let mut letters = text
        .chars()
        .skip(1)
        .filter(|c| !matches!(c, 'x' | '='))
        .peekable();
    if text.starts_with('B')
        && letters.next_if(char::is_ascii_digit).is_some()
        && letters.any(|c| ('a'..='h').contains(&c))
    {
        return None;
    }
    let mut plain = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let promotes = c == '=' && chars.peek().is_some_and(char::is_ascii_alphabetic);
        if !(matches!(c, '-' | 'x' | ' ' | ':') || promotes) {
            plain.push(c.to_ascii_lowercase());
        }
    }
    let b = plain.as_bytes();
    let length = b.len() == 4 || (b.len() == 5 && b[4].is_ascii_alphabetic());
    (length && is_square(&b[0..2]) && is_square(&b[2..4])).then_some(plain)
}

/// Whether a text has the shape of a move in common notation.
pub fn like_move(text: &str) -> bool {
    let (bare, _) = unmarked(text);
    if two_squares(bare).is_some() || (no_move(bare) && !bare.is_empty()) {
        return true;
    }
    if ["O-O", "O-O-O", "0-0", "0-0-0", "o-o", "o-o-o"].contains(&bare) {
        return true;
    }
    // Normal notation: a piece, where it comes from, `x`, a square, a new piece.
    let mut b = bare.as_bytes();
    if let [head @ .., b'Q' | b'R' | b'B' | b'N' | b'K'] = b {
        b = head.strip_suffix(b"=").unwrap_or(head);
    }
    if b.len() < 2 || !is_square(&b[b.len() - 2..]) {
        return false;
    }
    let mut from = &b[..b.len() - 2];
    from = from.strip_suffix(b"x").unwrap_or(from);
    if let [b'K' | b'Q' | b'R' | b'B' | b'N' | b'P', rest @ ..] = from {
        from = rest;
    }
    matches!(
        from,
        [] | [b'a'..=b'h'] | [b'1'..=b'8'] | [b'a'..=b'h', b'1'..=b'8']
    )
}

/// Words that stand for "no move" in an answer.
pub fn no_move(text: &str) -> bool {
    matches!(text, "" | "0000" | "(none)" | "@@@@")
}

/// Leaves out the control characters that a screen does not show, such as NUL.
/// Tab, the line ends, backspace and the start of an escape sequence stay.
pub fn shown(text: &str) -> String {
    let kept = |c: &char| *c >= ' ' || matches!(c, '\t' | '\n' | '\r' | '\u{8}' | '\u{1b}');
    text.chars().filter(kept).collect()
}

/// Removes terminal control sequences, for matching only.
pub fn strip_ansi(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
        } else if chars.next() == Some('[') {
            for d in chars.by_ref() {
                if ('@'..='~').contains(&d) {
                    break;
                }
            }
        }
    }
    out
}
