//! Reading printed boards and comparing two of them.
//!
//! Nothing here knows whether a move is allowed. A comparison only asks which
//! squares changed, and whether one written UCI move accounts for the change.

use crate::config::Config;

/// Squares from a1 to h8, rank by rank. `None` is an empty square.
pub type Board = [Option<char>; 64];

pub fn name(square: usize) -> String {
    let file = (b'a' + (square % 8) as u8) as char;
    format!("{file}{}", square / 8 + 1)
}

fn square(text: &str) -> usize {
    let b = text.as_bytes();
    usize::from(b[1] - b'1') * 8 + usize::from(b[0] - b'a')
}

/// The side that a sign shows, in one of two ways: by the case of a letter, or
/// by the two sets of chess signs.
fn side(sign: char) -> Option<(bool, bool)> {
    match sign {
        '\u{2654}'..='\u{2659}' => Some((true, false)),
        '\u{265a}'..='\u{265f}' => Some((true, true)),
        c if c.is_ascii_alphabetic() => Some((false, c.is_ascii_lowercase())),
        _ => None,
    }
}

/// Whether the board shows that two signs are of the same side. It shows sides
/// in one way only when it holds signs of both.
fn same_side(board: &Board, a: char, b: char) -> bool {
    let shows = |way: bool| {
        let has = |colour: bool| {
            board
                .iter()
                .flatten()
                .any(|&c| side(c) == Some((way, colour)))
        };
        has(false) && has(true)
    };
    matches!((side(a), side(b)), (Some(x), Some(y)) if x == y && shows(x.0))
}

/// The letters that stand for kings and for the pieces a pawn can become.
pub struct Letters {
    king: Vec<char>,
    /// For q, r, b and n: White's letter first, then Black's.
    promoted: Vec<(char, Vec<char>)>,
}

fn chars(text: &str) -> Vec<char> {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

impl Letters {
    pub fn from(config: &Config) -> Letters {
        let king = chars(config.get("text.king").unwrap_or("K k"));
        let promoted = [('q', "Q q"), ('r', "R r"), ('b', "B b"), ('n', "N n")]
            .into_iter()
            .map(|(p, default)| {
                let key = format!("text.letters.{p}");
                (p, chars(config.get(&key).unwrap_or(default)))
            })
            .collect();
        Letters { king, promoted }
    }

    fn promotion(&self, letter: char) -> Option<char> {
        self.promoted
            .iter()
            .find(|(_, l)| l.contains(&letter))
            .map(|(p, _)| *p)
    }

    /// The board as it looks after the squares of one typed move change.
    pub fn typed(&self, before: &Board, mv: &str, white: bool) -> Board {
        let mut after = *before;
        let (from, to) = (square(&mv[0..2]), square(&mv[2..4]));
        after[to] = before[from];
        after[from] = None;
        if let Some(p) = mv.chars().nth(4) {
            let letters = self.promoted.iter().find(|(c, _)| *c == p);
            if let Some(l) = letters.and_then(|(_, l)| l.get(usize::from(!white))) {
                after[to] = Some(*l);
            }
        }
        after
    }

    /// The board after one typed move, with the second piece that the move
    /// takes along: the rook in castling and the pawn taken en passant. This
    /// is reading a move, and nothing asks whether it is allowed.
    pub fn applied(&self, before: &Board, mv: &str, white: bool) -> Board {
        let mut after = self.typed(before, mv, white);
        let (from, to) = (square(&mv[0..2]), square(&mv[2..4]));
        let Some(mover) = before[from] else {
            return after;
        };
        if self.king.contains(&mover) {
            if from / 8 == to / 8 && from.abs_diff(to) == 2 {
                let corner = from / 8 * 8 + if to > from { 7 } else { 0 };
                after[(from + to) / 2] = before[corner];
                after[corner] = None;
            }
        } else if self.promotion(mover).is_none() && from % 8 != to % 8 && before[to].is_none() {
            after[from / 8 * 8 + to % 8] = None;
        }
        after
    }

    /// The engine's move on one board that shows our typed move and its
    /// answer. `shown` is the board before our move and `expected` the one with
    /// it. A square that still looks as `shown` did was not changed by the
    /// engine, so where only such squares are wrong, they do not count.
    pub fn answer_to(
        &self,
        shown: &Board,
        expected: &Board,
        after: &Board,
    ) -> Result<Option<String>, String> {
        let untouched = |s: usize| expected[s] != after[s] && after[s] == shown[s];
        let own = (0..64).any(|s| expected[s] != after[s] && !untouched(s));
        match self.read_move(expected, after) {
            Ok(found) if own => Ok(found),
            _ => {
                let mut kept = *expected;
                for s in 0..64 {
                    if untouched(s) {
                        kept[s] = shown[s];
                    }
                }
                self.read_move(&kept, after)
            }
        }
    }

    /// Whether the change lies on the two squares of a move and leaves the
    /// first one empty.
    pub fn only(before: &Board, after: &Board, mv: &str) -> bool {
        let (from, to) = (square(&mv[0..2]), square(&mv[2..4]));
        after[from].is_none() && (0..64).all(|s| s == from || s == to || before[s] == after[s])
    }

    /// The letter of the new piece, when a piece turns into another on the way
    /// from the row before the last to the last. A king is named too, so that
    /// every such move is passed on.
    fn new_piece(&self, before: &Board, from: usize, to: usize, letter: char) -> Option<char> {
        let named = |l: char| self.king.contains(&l) || self.promotion(l).is_some();
        let forward =
            matches!((from / 8, to / 8), (6, 7) | (1, 0)) && (from % 8).abs_diff(to % 8) <= 1;
        if !forward || before[from].is_none_or(named) {
            return None;
        }
        let king = self.king.contains(&letter).then_some('k');
        self.promotion(letter).or(king)
    }

    /// The single move that accounts for the change, `None` for no change.
    pub fn read_move(&self, before: &Board, after: &Board) -> Result<Option<String>, String> {
        let changed: Vec<usize> = (0..64).filter(|&s| before[s] != after[s]).collect();
        let (left, arrived): (Vec<usize>, Vec<usize>) =
            changed.iter().partition(|&&s| after[s].is_none());
        let unclear = || {
            let names: Vec<String> = changed.iter().map(|&s| name(s)).collect();
            format!("the board change fits no single move: {}", names.join(" "))
        };
        let simple = |from: usize, to: usize| -> Result<Option<String>, String> {
            let mut mv = name(from) + &name(to);
            if before[from] != after[to] {
                let letter = after[to].ok_or_else(unclear)?;
                mv.push(
                    self.new_piece(before, from, to, letter)
                        .ok_or_else(unclear)?,
                );
            }
            Ok(Some(mv))
        };
        match (left.as_slice(), arrived.as_slice()) {
            ([], []) => Ok(None),
            (&[from], &[to]) => simple(from, to),
            // En passant: one step diagonally to an empty square, and a piece
            // of the other side empties beside the start. The mover is neither
            // a king nor a named piece.
            (&[a, b], &[to]) => [(a, b), (b, a)]
                .into_iter()
                .find(|&(from, other)| {
                    let (Some(mover), Some(taken)) = (before[from], before[other]) else {
                        return false;
                    };
                    after[to] == Some(mover)
                        && before[to].is_none()
                        && (from % 8).abs_diff(to % 8) == 1
                        && (from / 8).abs_diff(to / 8) == 1
                        && other == from / 8 * 8 + to % 8
                        && !self.king.contains(&mover)
                        && self.promotion(mover).is_none()
                        && !same_side(before, mover, taken)
                })
                .map_or_else(|| Err(unclear()), |(from, _)| simple(from, to)),
            // Castling: a king moves two files, and the piece in the corner on
            // that side lands between.
            (&[a, b], &[c, d]) => [(a, c, b, d), (a, d, b, c), (b, c, a, d), (b, d, a, c)]
                .into_iter()
                .find(|&(from, to, other, lands)| {
                    before[from] == after[to]
                        && before[other] == after[lands]
                        && before[from].is_some_and(|l| self.king.contains(&l))
                        && from / 8 == to / 8
                        && from.abs_diff(to) == 2
                        && lands == (from + to) / 2
                        && other == from / 8 * 8 + if to > from { 7 } else { 0 }
                        && before[other].is_some_and(|l| !self.king.contains(&l))
                })
                .map_or_else(|| Err(unclear()), |(from, to, ..)| simple(from, to)),
            _ => Err(unclear()),
        }
    }
}

/// Collects printed lines until they make a whole board.
pub enum Reader {
    /// Eight lines in a row that fit a pattern with one `?` for each square.
    Rows {
        pattern: Vec<char>,
        squares: Vec<char>,
        empty: char,
        flipped: bool,
        rows: Vec<Vec<char>>,
    },
    /// Cursor positions of a terminal: `ESC[row;columnH` then the piece.
    Cells {
        /// What the screen shows now.
        screen: Box<[Option<char>; 64]>,
        /// The squares drawn since the last board.
        rows: Vec<u32>,
        columns: Vec<u32>,
        empty: char,
        drawn: Box<[bool; 64]>,
    },
}

/// The board that a screen shows. A blank sign covers every blank, a no-break
/// space too, and a square that was never drawn is blank.
fn screen_board(screen: &[Option<char>; 64], empty: char) -> Board {
    screen.map(|c| c.filter(|&c| c != empty && !(empty.is_whitespace() && c.is_whitespace())))
}

fn numbers(text: &str) -> Vec<u32> {
    text.split_whitespace()
        .filter_map(|n| n.parse().ok())
        .collect()
}

impl Reader {
    pub fn from(config: &Config) -> Result<Option<Reader>, String> {
        let empty = config.get("text.empty").map(|e| e.chars().next());
        match config.get("text.board") {
            None => Ok(None),
            Some("rows") => {
                // A `text.empty` with no value stands for a space.
                let blank = config.get("text.empty") == Some("");
                let empty = empty.flatten().unwrap_or(if blank { ' ' } else { '.' });
                let pattern: Vec<char> = config
                    .get("text.row")
                    .unwrap_or("????????")
                    .chars()
                    .collect();
                if pattern.iter().filter(|&&c| c == '?').count() != 8 {
                    return Err("text.row needs eight ? marks".into());
                }
                let mut squares = chars(config.get("text.pieces").unwrap_or("PNBRQKpnbrqk"));
                squares.push(empty);
                Ok(Some(Reader::Rows {
                    pattern,
                    squares,
                    empty,
                    flipped: config.get("text.flipped") == Some("yes"),
                    rows: Vec::new(),
                }))
            }
            Some("cells") => {
                let rows = numbers(config.get("text.rows").unwrap_or(""));
                let columns = numbers(config.get("text.columns").unwrap_or(""));
                if rows.len() != 8 || columns.len() != 8 {
                    return Err("text.rows and text.columns need eight numbers".into());
                }
                Ok(Some(Reader::Cells {
                    rows,
                    columns,
                    empty: empty.flatten().unwrap_or(' '),
                    screen: Box::new([None; 64]),
                    drawn: Box::new([false; 64]),
                }))
            }
            Some(other) => Err(format!("unknown text.board: {other}")),
        }
    }

    fn row(pattern: &[char], squares: &[char], line: &str) -> Option<Vec<char>> {
        let mut line: Vec<char> = line.trim_end().chars().collect();
        // A `*` at the start or end allows any text there.
        let mut pattern = pattern;
        if let Some((&'*', rest)) = pattern.split_first() {
            pattern = rest;
            line.drain(..line.len().saturating_sub(rest.len()));
        }
        if let Some((&'*', rest)) = pattern.split_last() {
            pattern = rest;
            line.truncate(rest.len());
        }
        if line.len() != pattern.len() {
            return None;
        }
        let mut found = Vec::new();
        for (&p, &c) in pattern.iter().zip(&line) {
            if p == '?' && squares.contains(&c) {
                found.push(c);
            } else if p != c {
                return None;
            }
        }
        Some(found)
    }

    /// Whether a board has begun and is not whole.
    pub fn half(&self) -> bool {
        match self {
            Reader::Rows { rows, .. } => !rows.is_empty(),
            Reader::Cells { drawn, .. } => drawn.contains(&true),
        }
    }

    /// Whether an unfinished line would complete a board.
    pub fn completes(&self, partial: &str) -> bool {
        match self {
            Reader::Rows {
                pattern,
                squares,
                rows,
                ..
            } => {
                // Text after the squares may still be coming, so with a final
                // `*` only a whole line completes a board.
                pattern.last() != Some(&'*')
                    && rows.len() == 7
                    && Self::row(pattern, squares, partial).is_some()
            }
            Reader::Cells { .. } => false,
        }
    }

    pub fn line(&mut self, line: &str) -> Option<Board> {
        match self {
            Reader::Rows {
                pattern,
                squares,
                empty,
                flipped,
                rows,
            } => {
                match Self::row(pattern, squares, line) {
                    Some(row) => rows.push(row),
                    None => rows.clear(),
                }
                if rows.len() < 8 {
                    return None;
                }
                let mut board = [None; 64];
                for (i, &c) in rows.iter().flatten().enumerate() {
                    let at = if *flipped { 63 - i } else { i };
                    board[(7 - at / 8) * 8 + at % 8] = (c != *empty).then_some(c);
                }
                rows.clear();
                Some(board)
            }
            Reader::Cells {
                rows,
                columns,
                empty,
                screen,
                drawn,
            } => {
                let mut at = None;
                for part in line.split('\u{1b}') {
                    let Some(body) = part.strip_prefix('[') else {
                        continue;
                    };
                    let Some(end) = body.find(|c: char| ('@'..='~').contains(&c)) else {
                        continue;
                    };
                    let (args, rest) = body.split_at(end);
                    // A cleared screen starts a new board.
                    if rest.starts_with('J') && matches!(args, "2" | "3") {
                        **screen = [None; 64];
                        **drawn = [false; 64];
                    }
                    if rest.starts_with('H') {
                        at = args.split_once(';').and_then(|(r, c)| {
                            let r = rows.iter().position(|&n| Some(n) == r.parse().ok())?;
                            let c = columns.iter().position(|&n| Some(n) == c.parse().ok())?;
                            Some((7 - r) * 8 + c)
                        });
                    } else if !rest.starts_with('m') {
                        at = None;
                    }
                    if let (Some(square), Some(piece)) = (at, rest.chars().nth(1)) {
                        screen[square] = Some(piece);
                        drawn[square] = true;
                        at = None;
                    }
                }
                if drawn.contains(&false) {
                    return None;
                }
                **drawn = [false; 64];
                Some(screen_board(screen, *empty))
            }
        }
    }

    /// Whether the engine draws on a screen, which can be read at any time.
    pub fn has_screen(&self) -> bool {
        matches!(self, Reader::Cells { .. })
    }

    /// The board as the screen shows it, when not every square was drawn.
    pub fn take_screen(&mut self) -> Option<Board> {
        match self {
            Reader::Rows { .. } => None,
            Reader::Cells {
                screen,
                drawn,
                empty,
                ..
            } => {
                **drawn = [false; 64];
                Some(screen_board(screen, *empty))
            }
        }
    }

    /// For a new start of the engine, on an empty screen.
    pub fn clear(&mut self) {
        self.reset();
        if let Reader::Cells { screen, .. } = self {
            **screen = [None; 64];
        }
    }

    pub fn reset(&mut self) {
        match self {
            Reader::Rows { rows, .. } => rows.clear(),
            Reader::Cells { drawn, .. } => **drawn = [false; 64],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters() -> Letters {
        Letters::from(&Config::parse("format=1\nconnection=text").unwrap())
    }

    fn board(pieces: &[(&str, char)]) -> Board {
        let mut b = [None; 64];
        for &(at, piece) in pieces {
            b[square(at)] = Some(piece);
        }
        b
    }

    fn read(before: &[(&str, char)], after: &[(&str, char)]) -> Result<Option<String>, String> {
        letters().read_move(&board(before), &board(after))
    }

    #[test]
    fn reads_the_shapes_of_one_move() {
        let mv = |m: &str| Ok(Some(m.to_string()));
        assert_eq!(read(&[("e2", 'P')], &[("e2", 'P')]), Ok(None));
        assert_eq!(read(&[("e2", 'P')], &[("e4", 'P')]), mv("e2e4"));
        assert_eq!(read(&[("e7", 'P')], &[("e8", 'N')]), mv("e7e8n"));
        assert_eq!(
            read(&[("e5", 'P'), ("d5", 'p')], &[("d6", 'P')]),
            mv("e5d6")
        );
        assert_eq!(
            read(&[("e1", 'K'), ("h1", 'R')], &[("g1", 'K'), ("f1", 'R')]),
            mv("e1g1")
        );
        assert_eq!(
            read(&[("e8", 'k'), ("a8", 'r')], &[("c8", 'k'), ("d8", 'r')]),
            mv("e8c8")
        );
    }

    #[test]
    fn only_real_en_passant_and_castling_shapes_are_one_move() {
        let parse = |text: &str| {
            let mut found = [None; 64];
            for piece in text.split_whitespace() {
                found[square(piece)] = piece.chars().nth(2);
            }
            found
        };
        for line in include_str!("../tests/shapes.txt").lines() {
            if line.starts_with('#') {
                continue;
            }
            let [name, before, after, expected] =
                line.split('|').map(str::trim).collect::<Vec<_>>()[..]
            else {
                panic!("{line}")
            };
            let found = letters().read_move(&parse(before), &parse(after));
            let found = found.map_or("change".into(), |mv| mv.unwrap_or_default());
            assert_eq!(found, expected, "{name}");
        }
    }

    /// The answer on a board that shows our move and the engine's together,
    /// with `edits` on top of our move: `e2` empties, `e4P` sets a sign.
    fn together(start: &[(&str, char)], mv: &str, edits: &str) -> Result<Option<String>, String> {
        let letters = letters();
        let shown = board(start);
        let expected = letters.applied(&shown, mv, true);
        let mut after = expected;
        for edit in edits.split_whitespace() {
            after[square(&edit[0..2])] = edit.chars().nth(2);
        }
        letters.answer_to(&shown, &expected, &after)
    }

    #[test]
    fn our_castling_and_en_passant_are_taken_off_one_board() {
        let mv = |m: &str| Ok(Some(m.to_string()));
        let castle = [
            ("e1", 'K'),
            ("h1", 'R'),
            ("a1", 'R'),
            ("g8", 'n'),
            ("a7", 'p'),
        ];
        assert_eq!(together(&castle, "e1g1", "g8 f6n"), mv("g8f6"));
        assert_eq!(together(&castle, "e1c1", "a7 a5p"), mv("a7a5"));
        let passing = [("e5", 'P'), ("d5", 'p'), ("g8", 'n')];
        assert_eq!(together(&passing, "e5d6", "g8 f6n"), mv("g8f6"));
    }

    #[test]
    fn what_the_engine_did_not_change_is_no_move_of_its_own() {
        let mv = |m: &str| Ok(Some(m.to_string()));
        let castle = [("e1", 'K'), ("h1", 'R'), ("g8", 'n')];
        assert_eq!(together(&castle, "e1g1", ""), Ok(None));
        // It did not move the rook, or did not remove the pawn.
        assert_eq!(together(&castle, "e1g1", "f1 h1R"), Ok(None));
        assert_eq!(together(&castle, "e1g1", "f1 h1R g8 f6n"), mv("g8f6"));
        let passing = [("e5", 'P'), ("d5", 'p'), ("g8", 'n')];
        assert_eq!(together(&passing, "e5d6", "d5p"), Ok(None));
        assert_eq!(together(&passing, "e5d6", "d5p g8 f6n"), mv("g8f6"));
        // A recapture puts the same sign back, and it is a move.
        let take = [("e4", 'P'), ("d5", 'p'), ("c6", 'p')];
        assert_eq!(together(&take, "e4d5", "c6 d5p"), mv("c6d5"));
    }

    #[test]
    fn a_row_pattern_may_allow_text_before_and_after() {
        let row = |pattern: &str, line: &str| {
            let chars: Vec<char> = pattern.chars().collect();
            Reader::row(&chars, &['.', 'P'], line).map(String::from_iter)
        };
        assert_eq!(
            row("????????*", "P.......   black e7 e5").as_deref(),
            Some("P.......")
        );
        assert_eq!(row("????????*", "P......").as_deref(), None);
        assert_eq!(
            row("*|????????|", "8 |.......P|").as_deref(),
            Some(".......P")
        );
        assert_eq!(row("*|????????|", "|......|").as_deref(), None);
    }

    #[test]
    fn an_empty_value_for_the_empty_square_is_a_space() {
        let config = Config::parse(
            "format=1\nconnection=text\ntext.board=rows\ntext.row=|????????|\ntext.empty =",
        )
        .unwrap();
        let mut reader = Reader::from(&config).unwrap().unwrap();
        let mut found = None;
        for _ in 0..8 {
            found = reader.line("|P       |");
        }
        let found = found.unwrap();
        assert_eq!((found[0], found[1]), (Some('P'), None));
    }

    #[test]
    fn a_move_from_an_odd_place_is_reported_as_shown() {
        assert_eq!(
            read(&[("a1", 'R')], &[("b8", 'R')]),
            Ok(Some("a1b8".into()))
        );
    }

    #[test]
    fn other_changes_fit_no_move() {
        // A second piece vanishes far away.
        assert!(read(&[("e2", 'P'), ("h8", 'r')], &[("e4", 'P')]).is_err());
        // The second piece lands on the wrong square.
        assert!(read(&[("e1", 'K'), ("h1", 'R')], &[("g1", 'K'), ("e1", 'R')]).is_err());
        // Only a piece appears.
        assert!(read(&[], &[("e4", 'Q')]).is_err());
        // A piece turns into another away from the last row.
        assert!(read(&[("a1", 'R')], &[("a5", 'Q')]).is_err());
        assert!(read(&[("a7", 'R')], &[("a8", 'Q')]).is_err());
    }

    #[test]
    fn a_pawn_on_the_last_row_is_sent_as_it_shows() {
        let mv = |m: &str| Ok(Some(m.to_string()));
        assert_eq!(read(&[("e7", 'P')], &[("e8", 'K')]), mv("e7e8k"));
        assert_eq!(read(&[("e7", 'P')], &[("e8", 'P')]), mv("e7e8"));
    }
}
