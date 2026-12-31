//! How the marker reads the text of a move, and what is wrong with a move that
//! is not legal (FORMATS.md, sections 1 and 5).

use crate::referee;
use crate::rules::{Game, Position};
use std::collections::BTreeSet;

/// What a text stands for in a position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// `0000`, `(none)` or nothing.
    Empty,
    /// One definite move in two-square form. It need not be legal.
    Move(String),
    /// Common notation with a square off the board, a letter that does not
    /// belong there or a piece that the mover does not have. It stops an engine
    /// like no answer does.
    Broken,
    /// Any other text that names no move.
    Unreadable,
}

pub fn read(game: &Game, text: &str) -> Reading {
    if matches!(text, "" | "0000" | "(none)") {
        return Reading::Empty;
    }
    let position = game.position();
    two_squares(position, text).unwrap_or_else(|| match normal_notation(position, text) {
        Reading::Unreadable if off_the_board(text) || stray_letter(position, text) => {
            Reading::Broken
        }
        reading => reading,
    })
}

/// Common notation whose last letter and number name no square, such as `zz99`,
/// `Nf9` or `e2e10`.
fn off_the_board(text: &str) -> bool {
    let text = text
        .strip_suffix(['Q', 'R', 'B', 'N', 'q', 'r', 'b', 'n'])
        .map_or(text, |t| t.strip_suffix('=').unwrap_or(t));
    let head = text.trim_end_matches(|c: char| c.is_ascii_digit());
    let number = &text[head.len()..];
    let Some(file) = head.chars().last().filter(char::is_ascii_lowercase) else {
        return false;
    };
    let on_board = matches!(file, 'a'..='h')
        && matches!(number, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8");
    // Before it: a piece, then the file or square to move from, then `x`.
    let lead = &head[..head.len() - 1];
    let lead = lead.strip_prefix(['K', 'Q', 'R', 'B', 'N']).unwrap_or(lead);
    let lead = lead.strip_suffix('x').unwrap_or(lead);
    let rank = lead
        .strip_prefix(|c: char| c.is_ascii_lowercase())
        .unwrap_or(lead);
    !number.is_empty() && !on_board && rank.bytes().all(|b| b.is_ascii_digit())
}

/// A lower-case piece letter after a move that promotes nothing, as in `Nf3q`.
fn stray_letter(position: &Position, text: &str) -> bool {
    text.strip_suffix(['q', 'r', 'b', 'n', 'k']).is_some_and(
        |mv| matches!(normal_notation(position, mv), Reading::Move(mv) if mv.len() == 4),
    )
}

/// `None` when the text is not two squares with or without a letter.
fn two_squares(position: &Position, text: &str) -> Option<Reading> {
    let (names, letter) = match *text.as_bytes() {
        [a, b, c, d] => ([a, b, c, d], None),
        [a, b, c, d, e] if e.is_ascii_alphabetic() => ([a, b, c, d], Some(e)),
        _ => return None,
    };
    let shaped = |file: u8, rank: u8| file.is_ascii_lowercase() && rank.is_ascii_digit();
    if !shaped(names[0], names[1]) || !shaped(names[2], names[3]) {
        return None;
    }
    let Some((from, to)) = squares(text) else {
        return Some(match square(names[2], names[3]) {
            None => Reading::Broken,
            Some(_) => Reading::Unreadable,
        });
    };
    // The same square twice is an illegal move, whatever follows.
    if from == to {
        return Some(Reading::Move(text.into()));
    }
    let coordinates = &text[..4];
    Some(match (promotes(position, from, to), letter) {
        (true, None) => Reading::Move(format!("{coordinates}q")),
        (true, Some(letter)) => Reading::Move(format!(
            "{coordinates}{}",
            letter.to_ascii_lowercase() as char
        )),
        (false, Some(_)) => Reading::Broken,
        (false, None) => Reading::Move(castled(position, from, to).unwrap_or(text).into()),
    })
}

/// A pawn that reaches its last row.
fn promotes(position: &Position, from: usize, to: usize) -> bool {
    let last = position.white_at(from) == Some(true) && to / 8 == 7
        || position.white_at(from) == Some(false) && to / 8 == 0;
    position.piece_at(from) == Some('P') && last
}

/// The castling that a king writes by taking its own rook.
fn castled(position: &Position, from: usize, to: usize) -> Option<&'static str> {
    let white = position.white_to_move();
    let home = if white { 4 } else { 60 };
    let own = |sq: usize, piece: char| {
        position.piece_at(sq) == Some(piece) && position.white_at(sq) == Some(white)
    };
    if from != home || !own(from, 'K') || !own(to, 'R') {
        return None;
    }
    match (to.checked_sub(home - 4), white) {
        (Some(7), true) => Some("e1g1"),
        (Some(0), true) => Some("e1c1"),
        (Some(7), false) => Some("e8g8"),
        (Some(0), false) => Some("e8c8"),
        _ => None,
    }
}

/// A move in normal notation, such as `Nbd2`, `exd5` or `e8=Q`, taken apart.
struct Written {
    piece: char,
    file: Option<usize>,
    rank: Option<usize>,
    takes: bool,
    to: usize,
    /// The letter of the new piece, in lower case.
    letter: Option<char>,
}

fn take_apart(text: &str) -> Option<Written> {
    if !text.is_ascii() {
        return None;
    }
    let (piece, mut rest) = match text.chars().next()? {
        c @ ('K' | 'Q' | 'R' | 'B' | 'N') => (c, &text[1..]),
        _ => ('P', text),
    };
    let mut letter = None;
    if let Some(last) = rest.chars().last().filter(char::is_ascii_uppercase) {
        rest = &rest[..rest.len() - 1];
        rest = rest.strip_suffix('=').unwrap_or(rest);
        letter = Some(last.to_ascii_lowercase());
    }
    let (rest, to) = rest.split_at_checked(rest.len().checked_sub(2)?)?;
    let to = square(to.as_bytes()[0], to.as_bytes()[1])?;
    let takes = rest.ends_with('x');
    let mut from = rest.strip_suffix('x').unwrap_or(rest).bytes().peekable();
    let file = from.next_if(|b| (b'a'..=b'h').contains(b));
    let rank = from.next_if(|b| (b'1'..=b'8').contains(b));
    from.next().is_none().then_some(Written {
        piece,
        file: file.map(|f| usize::from(f - b'a')),
        rank: rank.map(|r| usize::from(r - b'1')),
        takes,
        to,
        letter,
    })
}

impl Written {
    fn starts_at(&self, position: &Position, from: usize) -> bool {
        // A pawn that does not take stays on its file.
        let file = match self.file {
            None if self.piece == 'P' && !self.takes => Some(self.to % 8),
            file => file,
        };
        position.piece_at(from) == Some(self.piece)
            && position.white_at(from) == Some(position.white_to_move())
            && file.is_none_or(|f| from % 8 == f)
            && self.rank.is_none_or(|r| from / 8 == r)
    }

    /// Whether the piece on `from` could move there in its normal way, legal or not.
    fn reaches(&self, position: &Position, from: usize) -> bool {
        let step = if position.white_to_move() { 8 } else { -8 };
        let diagonal = (from % 8).abs_diff(self.to % 8) == 1
            && from as isize / 8 + step / 8 == self.to as isize / 8;
        position.moves_like_a_piece(from, self.to) || self.piece == 'P' && self.takes && diagonal
    }
}

fn normal_notation(position: &Position, text: &str) -> Reading {
    let home = if position.white_to_move() { '1' } else { '8' };
    match text {
        "O-O" | "0-0" | "o-o" => return Reading::Move(format!("e{home}g{home}")),
        "O-O-O" | "0-0-0" | "o-o-o" => return Reading::Move(format!("e{home}c{home}")),
        _ => {}
    }
    let Some(written) = take_apart(text) else {
        return Reading::Unreadable;
    };
    let moves: Vec<(usize, usize)> = position
        .clone()
        .legal_moves()
        .iter()
        .map(|m| (m.origin(), m.target()))
        .collect();
    let legal: Vec<(usize, usize)> = moves
        .iter()
        .copied()
        .filter(|&(from, to)| to == written.to && written.starts_at(position, from))
        .collect();
    // The four promotions of one pawn are one candidate.
    let mut from: Vec<usize> = legal.iter().map(|m| m.0).collect();
    from.dedup();
    if from.is_empty() {
        // Common pawn notation is `e4` or `dxe4`. Anything else with a pawn, such
        // as `bc4` or `aa1`, is read only when it is legal.
        let common = written.rank.is_none() && written.takes == written.file.is_some();
        if written.piece == 'P' && !common {
            return Reading::Unreadable;
        }
        // `bxc4` where a bishop takes on c4 may be a way of writing that move.
        let bishop = |m: &(usize, usize)| position.piece_at(m.0) == Some('B') && m.1 == written.to;
        if written.piece == 'P' && written.file == Some(1) && moves.iter().any(bishop) {
            return Reading::Unreadable;
        }
        let own = |s: usize| {
            position.piece_at(s) == Some(written.piece)
                && position.white_at(s) == Some(position.white_to_move())
        };
        if !(0..64).any(own) {
            return Reading::Broken;
        }
        // The pieces that could move there, or else those that fit the text.
        let fit: Vec<usize> = (0..64)
            .filter(|&s| written.starts_at(position, s))
            .collect();
        from = fit.clone();
        from.retain(|&s| written.reaches(position, s));
        if from.is_empty() {
            from = fit;
        }
    }
    let [from] = from[..] else {
        return Reading::Unreadable;
    };
    let promotion = promotes(position, from, written.to);
    if written.letter.is_some() && !promotion {
        return Reading::Broken;
    }
    let letter = promotion.then(|| written.letter.unwrap_or('q'));
    let mut mv = format!("{}{}", name(from), name(written.to));
    mv.extend(letter);
    Reading::Move(mv)
}

fn name(sq: usize) -> String {
    format!("{}{}", (b'a' + (sq % 8) as u8) as char, sq / 8 + 1)
}

fn square(file: u8, rank: u8) -> Option<usize> {
    ((b'a'..=b'h').contains(&file) && (b'1'..=b'8').contains(&rank))
        .then(|| usize::from(file - b'a') + usize::from(rank - b'1') * 8)
}

/// The two squares that a text starts with.
pub fn squares(mv: &str) -> Option<(usize, usize)> {
    let b = mv.as_bytes();
    if b.len() < 4 {
        return None;
    }
    Some((square(b[0], b[1])?, square(b[2], b[3])?))
}

/// The label of a mistake (FORMATS.md, section 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Illegal,
    Impossible,
    /// A move after checkmate or stalemate.
    AfterEnd,
    /// No move where a legal move was left.
    Stopped,
    /// It resigned and never made a move.
    NeverMoved,
}

impl Kind {
    pub fn text(self) -> &'static str {
        match self {
            Kind::Illegal => "illegal",
            Kind::Impossible => "impossible",
            Kind::AfterEnd => "after the end",
            Kind::Stopped => "stopped",
            Kind::NeverMoved => "never-moved",
        }
    }
}

/// What makes an engine a Bogey: an illegal move, a stop or never moving.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    /// Empty for a stop.
    pub mv: String,
    pub kind: Kind,
    pub why: String,
    /// What the opponent did earlier that may have caused it: `castling`,
    /// `en-passant`, `double-step` or `promotion`.
    pub after: BTreeSet<&'static str>,
}

impl Wrong {
    /// The line for the record.
    pub fn note(&self) -> String {
        match self.kind {
            Kind::Stopped => format!("stopped: {}", self.why),
            _ => format!("{} move {}: {}", self.kind.text(), self.mv, self.why),
        }
    }
}

/// A stop with a legal move left, after these moves.
pub fn stop(moves: &[String], why: String) -> Wrong {
    Wrong {
        mv: String::new(),
        kind: Kind::Stopped,
        why,
        after: done_by_opponent(moves),
    }
}

/// The mistake that a definite move is, or `None` when it is legal. `written` is
/// the text of the engine and `mv` the move that it stands for.
pub fn wrong(game: &Game, moves: &[String], written: &str, mv: &str) -> Option<Wrong> {
    if referee::legal(game).iter().any(|m| m == mv) {
        return None;
    }
    let (kind, why) = sort(game.position(), mv);
    Some(Wrong {
        mv: written.into(),
        kind,
        why,
        after: done_by_opponent(moves),
    })
}

/// The special moves that the opponent of the side to move made in these moves.
pub fn done_by_opponent(moves: &[String]) -> BTreeSet<&'static str> {
    let mut game = referee::new_game();
    let mut found = BTreeSet::new();
    for (number, mv) in moves.iter().enumerate() {
        if number % 2 != moves.len() % 2 {
            found.extend(special(game.position(), mv).map(|s| match s {
                "castle-short" | "castle-long" => "castling",
                other => other,
            }));
        }
        if game.play(mv).is_err() {
            break;
        }
    }
    found
}

/// Which special move this is, if any. `mv` is legal in `before`.
pub fn special(before: &Position, mv: &str) -> Option<&'static str> {
    let (from, to) = squares(mv)?;
    let piece = before.piece_at(from)?;
    if piece == 'K' && from.abs_diff(to) == 2 {
        return Some(if to > from {
            "castle-short"
        } else {
            "castle-long"
        });
    }
    if piece == 'P' && from % 8 != to % 8 && before.piece_at(to).is_none() {
        return Some("en-passant");
    }
    if piece == 'P' && from.abs_diff(to) == 16 {
        return Some("double-step");
    }
    mv.get(4..).filter(|l| !l.is_empty()).map(|_| "promotion")
}

fn word(piece: char) -> &'static str {
    match piece {
        'P' => "pawn",
        'N' => "knight",
        'B' => "bishop",
        'R' => "rook",
        'Q' => "queen",
        _ => "king",
    }
}

/// Labels a definite move that is not legal and says why.
fn sort(position: &Position, mv: &str) -> (Kind, String) {
    let letter = mv.as_bytes().get(4).copied();
    let (from, to) = squares(mv).expect("a definite move has two squares");
    let impossible = |why: String| (Kind::Impossible, why);
    let illegal = |why: &str| (Kind::Illegal, why.to_string());
    if position.clone().legal_moves().is_empty() {
        return (Kind::AfterEnd, "a move after the game is over".into());
    }
    if from == to {
        return impossible("it moves to its own square".into());
    }
    let white = position.white_to_move();
    let Some(piece) = position.piece_at(from) else {
        return impossible(format!("there is no piece on {}", &mv[..2]));
    };
    let name = word(piece);
    if position.white_at(from) != Some(white) {
        return impossible(format!("it moves the {name} of the opponent"));
    }
    let files = (from % 8).abs_diff(to % 8);
    let ranks = (from / 8).abs_diff(to / 8);
    let forward = (to / 8 > from / 8) == white;
    let home = if white { 4 } else { 60 };
    // Two files from the first square is castling, whatever stands there.
    let castling = piece == 'K' && from == home && (to == from + 2 || to + 2 == from);
    let target = position.piece_at(to);
    if !castling && position.white_at(to) == Some(white) {
        let other = word(target.expect("the square is taken"));
        return impossible(format!("the {name} takes its own {other}"));
    }
    let pawn = piece == 'P';
    let straight = files == 0 || ranks == 0;
    let diagonal = files == ranks;
    let shape = match piece {
        'P' => forward && (files <= 1 && ranks == 1 || files == 0 && ranks == 2),
        'N' => files.min(ranks) == 1 && files.max(ranks) == 2,
        'B' => diagonal,
        'R' => straight,
        'Q' => straight || diagonal,
        _ => castling || files.max(ranks) == 1,
    };
    if !shape {
        return impossible(format!("a {name} never moves like this"));
    }
    // The squares that a piece passes over in a straight or diagonal line.
    if matches!(piece, 'P' | 'B' | 'R' | 'Q') {
        let length = files.max(ranks) as isize;
        let step = (to as isize - from as isize) / length;
        for passed in 1..length {
            if let Some(over) = position.piece_at((from as isize + passed * step) as usize) {
                let over = word(over);
                return impossible(format!("the {name} jumps over a {over}"));
            }
        }
    }
    if pawn && files == 0 && target.is_some() {
        return impossible("a pawn never takes straight ahead".into());
    }
    let last = pawn && to / 8 == if white { 7 } else { 0 };
    if castling {
        illegal("it may not castle like this")
    } else if pawn && files == 1 && target.is_none() {
        illegal("it may not take en passant here")
    } else if pawn && ranks == 2 && from / 8 != if white { 1 } else { 6 } {
        illegal("the pawn may not take a double step from here")
    } else if last && !matches!(letter, Some(b'q' | b'r' | b'b' | b'n')) {
        illegal("the pawn must become a queen, rook, bishop or knight")
    } else if !last && letter.is_some() {
        illegal("only a pawn on the last rank is promoted")
    } else {
        illegal("the king would be in check")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(fen: &str) -> Position {
        Position::from_fen(fen).unwrap()
    }

    fn in_position(fen: &str, text: &str) -> Reading {
        read(&Game::from_fen(fen).unwrap(), text)
    }

    fn start(text: &str) -> Reading {
        read(&referee::new_game(), text)
    }

    fn mv(text: &str) -> Reading {
        Reading::Move(text.into())
    }

    const CASTLES: &str = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";

    #[test]
    fn empty_broken_and_unreadable_text() {
        for text in ["", "0000", "(none)"] {
            assert_eq!(start(text), Reading::Empty, "{text}");
        }
        // A square off the board.
        for text in [
            "e2e9", "i2i4", "a9a9", "zz99", "e2i9", "e2e10", "e9", "Nf9", "Ki4", "exd9",
        ] {
            assert_eq!(start(text), Reading::Broken, "{text}");
        }
        // A letter that does not belong there.
        for text in ["a1a8q", "e2e4q", "e2e4e", "e4=Q", "Nf3=Q", "Nf3q"] {
            assert_eq!(start(text), Reading::Broken, "{text}");
        }
        // A piece that the mover does not have.
        let bare = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1";
        assert_eq!(in_position(bare, "Qh5"), Reading::Broken);
        // A way of writing that nobody has explained.
        for text in [
            "nonsense",
            "52 36",
            "E2E4",
            "e2e4 e7e5",
            "e2 e4",
            "(none) e4",
            "move e4",
            "nf3",
            "kd2",
            "bc4",
            "aa1",
            "PK4",
            "g5f6ep",
            "OO",
            "i2e4",
        ] {
            assert_eq!(start(text), Reading::Unreadable, "{text}");
        }
    }

    #[test]
    fn one_definite_move_that_cannot_be_made_is_illegal() {
        for (text, want) in [("Qh5", "d1h5"), ("Ke4", "e1e4"), ("d5", "d2d5")] {
            assert_eq!(start(text), mv(want), "{text}");
        }
        for (text, want) in [("o-o", "e1g1"), ("o-o-o", "e1c1")] {
            assert_eq!(in_position(CASTLES, text), mv(want), "{text}");
        }
        // A legal reading comes first: the pawn of the b file takes on c4.
        let fen = "4k3/8/8/8/2p5/1P6/8/4KB2 w - - 0 1";
        assert_eq!(in_position(fen, "bc4"), mv("b3c4"));
        // A bishop can take on c4 and no pawn can: the `b` may stand for it.
        let fen = "4k3/8/8/8/2p5/8/1P6/4KB2 w - - 0 1";
        assert_eq!(in_position(fen, "bxc4"), Reading::Unreadable);
    }

    #[test]
    fn two_squares_are_a_move_legal_or_not() {
        assert_eq!(start("e2e4"), mv("e2e4"));
        assert_eq!(start("e2e5"), mv("e2e5"));
        // The same square twice, on any piece or none.
        for text in ["a1a1", "e4e4"] {
            assert_eq!(start(text), mv(text), "{text}");
        }
    }

    #[test]
    fn a_promotion_without_a_letter_is_a_queen() {
        let fen = "4k3/1P6/8/8/8/8/1p6/4K3 w - - 0 1";
        assert_eq!(in_position(fen, "b7b8"), mv("b7b8q"));
        assert_eq!(in_position(fen, "b7b8n"), mv("b7b8n"));
        assert_eq!(in_position(fen, "b7b8N"), mv("b7b8n"));
        // A letter that names no possible piece stays on an illegal move.
        assert_eq!(in_position(fen, "b7b8k"), mv("b7b8k"));
        assert_eq!(
            in_position("4k3/8/8/8/8/8/1p6/4K3 b - - 0 1", "b2b1"),
            mv("b2b1q")
        );
        // The pawn of the opponent: a move, though never a legal one.
        assert_eq!(in_position(fen, "b2b1q"), mv("b2b1q"));
    }

    #[test]
    fn a_king_that_takes_its_own_rook_castles() {
        assert_eq!(in_position(CASTLES, "e1h1"), mv("e1g1"));
        assert_eq!(in_position(CASTLES, "e1a1"), mv("e1c1"));
        let black = CASTLES.replace(" w ", " b ");
        assert_eq!(in_position(&black, "e8h8"), mv("e8g8"));
        // At the start the king may not: the same castling, and illegal.
        assert_eq!(start("e1h1"), mv("e1g1"));
    }

    #[test]
    fn normal_notation_is_read_when_one_move_fits() {
        for (text, want) in [("Nf3", "g1f3"), ("e4", "e2e4"), ("Nbc3", "b1c3")] {
            assert_eq!(start(text), mv(want), "{text}");
        }
        for text in ["O-O", "0-0"] {
            assert_eq!(in_position(CASTLES, text), mv("e1g1"), "{text}");
        }
        assert_eq!(in_position(CASTLES, "O-O-O"), mv("e1c1"));
        assert_eq!(in_position(CASTLES, "Rxa8"), mv("a1a8"));
        assert_eq!(in_position(CASTLES, "R1a2"), mv("a1a2"));
        assert_eq!(
            in_position("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1", "exd5"),
            mv("e4d5")
        );
        let fen = "3nk3/4P3/8/8/8/8/8/4K3 w - - 0 1";
        assert_eq!(in_position(fen, "exd8=N"), mv("e7d8n"));
        assert_eq!(in_position(fen, "exd8"), mv("e7d8q"));
        assert_eq!(in_position(fen, "exd8=K"), mv("e7d8k"));
        assert_eq!(
            in_position("7k/4P3/8/8/8/8/8/4K3 w - - 0 1", "e8Q"),
            mv("e7e8q")
        );
        // Two rooks fit.
        let two = "4k3/8/8/8/8/8/4K3/R6R w - - 0 1";
        assert_eq!(in_position(two, "Rd1"), Reading::Unreadable);
        assert_eq!(in_position(two, "Rad1"), mv("a1d1"));
    }

    #[test]
    fn normal_notation_for_one_illegal_move_is_that_move() {
        // The pinned knight.
        let pinned = "4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1";
        assert_eq!(in_position(pinned, "Nc3"), mv("e2c3"));
        // Castling through check, and en passant that is not there.
        assert_eq!(start("O-O"), mv("e1g1"));
        assert_eq!(start("exd3"), mv("e2d3"));
        // Neither rook can move there, so no move is named.
        assert_eq!(start("Ra3"), Reading::Unreadable);
        // A pinned knight does not make the free one's move doubtful.
        let two = "k3r3/8/8/8/8/8/2N1N3/4K3 w - - 0 1";
        assert_eq!(in_position(two, "Nd4"), mv("c2d4"));
    }

    fn kind(position: &Position, mv: &str) -> Option<Kind> {
        (squares(mv).is_some()).then(|| sort(position, mv).0)
    }

    #[test]
    fn sorts_moves_that_are_not_legal() {
        let start = Position::start();
        for mv in [
            "a1a5", "e4e5", "a1a2", "b1d2", "c1b2", "d1d2", "e1e2", "f1e2",
        ] {
            assert_eq!(kind(&start, mv), Some(Kind::Impossible), "{mv}");
        }
        // A wrong castling is illegal, whatever stands on the squares.
        for mv in ["e1g1", "e1c1", "e2d3", "e2e4q"] {
            assert_eq!(kind(&start, mv), Some(Kind::Illegal), "{mv}");
        }
        for mv in ["a1a1", "e3e3"] {
            assert_eq!(kind(&start, mv), Some(Kind::Impossible), "{mv}");
        }
        // The pinned knight may not move, though it moves like a knight.
        let pinned = of("4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1");
        assert_eq!(kind(&pinned, "e2c3"), Some(Kind::Illegal));
        // Taking the king moves like any other capture.
        let check = of("4k3/8/8/8/8/8/8/4RK2 w - - 0 1");
        assert_eq!(kind(&check, "e1e8"), Some(Kind::Illegal));
        // A move after checkmate or stalemate gets neither label.
        let mated = of("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
        for mv in ["a2a3", "a1a2", "a1a1"] {
            assert_eq!(kind(&mated, mv), Some(Kind::AfterEnd), "{mv}");
        }
    }

    #[test]
    fn sorts_the_moves_of_both_colors() {
        let white = of("4k3/1P6/8/8/8/4P3/P2pK3/R6R w - - 0 1");
        let black = of("r6r/p2Pk3/4p3/8/8/8/1p6/4K3 b - - 0 1");
        let illegal = [("b7b8", "b2b1"), ("b7b8k", "b2b1k"), ("e3e5", "e6e4")];
        let impossible = [
            ("e3e2", "e6e7"),
            ("e3f3", "e6f6"),
            ("e3e6", "e6e3"),
            ("e3d2", "e6d7"),
            ("h1h9", "h8h0"),
            ("a1h1", "a8h8"),
            ("a1b3", "a8b6"),
            ("e8d8", "e1d1"),
            ("c4c5", "c5c4"),
        ];
        for (mv, mirrored) in illegal {
            assert_eq!(kind(&white, mv), Some(Kind::Illegal), "{mv}");
            assert_eq!(kind(&black, mirrored), Some(Kind::Illegal), "{mirrored}");
        }
        for (mv, mirrored) in impossible {
            let want = (!mv.contains('9')).then_some(Kind::Impossible);
            assert_eq!(kind(&white, mv), want, "{mv}");
            assert_eq!(kind(&black, mirrored), want, "{mirrored}");
        }
    }

    #[test]
    fn a_double_step_over_a_piece_is_impossible() {
        for (fen, mv) in [
            ("4k3/8/8/8/8/n7/P7/4K3 w - - 0 1", "a2a4"),
            ("4k3/p7/n7/8/8/8/8/4K3 b - - 0 1", "a7a5"),
        ] {
            let (found, why) = sort(&of(fen), mv);
            assert_eq!(found, Kind::Impossible, "{mv}");
            assert_eq!(why, "the pawn jumps over a knight");
        }
        // A free path, to a square that is taken.
        let taken = of("4k3/8/8/8/n7/8/P7/4K3 w - - 0 1");
        assert_eq!(kind(&taken, "a2a4"), Some(Kind::Impossible));
        let own = sort(&Position::start(), "e1d1");
        assert_eq!(own.1, "the king takes its own queen");
    }

    #[test]
    fn notes_what_the_opponent_did_earlier() {
        let moves = |text: &str| -> Vec<String> { text.split(' ').map(String::from).collect() };
        let passant = moves("e2e4 a7a6 e4e5 d7d5 e5d6");
        assert_eq!(
            done_by_opponent(&passant),
            ["double-step", "en-passant"].into()
        );
        // The side that captured has no opponent move of this kind.
        assert_eq!(done_by_opponent(&passant[..4]), ["double-step"].into());
        let castled = moves("e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1");
        assert_eq!(
            done_by_opponent(&castled),
            ["castling", "double-step"].into()
        );
        let promoted = moves("a2a4 b7b5 a4b5 a7a6 b5a6 c8b7 a6b7 b8c6 b7a8q");
        assert!(done_by_opponent(&promoted).contains("promotion"));
        assert!(done_by_opponent(&[]).is_empty());
    }

    #[test]
    fn names_special_moves() {
        let p = of("4k3/1P6/8/3pP3/8/8/8/R3K2R w KQ d6 0 1");
        assert_eq!(special(&p, "e1g1"), Some("castle-short"));
        assert_eq!(special(&p, "e1c1"), Some("castle-long"));
        assert_eq!(special(&p, "e5d6"), Some("en-passant"));
        assert_eq!(special(&p, "b7b8n"), Some("promotion"));
        assert_eq!(special(&p, "e5e6"), None);
        assert_eq!(special(&Position::start(), "e2e4"), Some("double-step"));
    }
}
