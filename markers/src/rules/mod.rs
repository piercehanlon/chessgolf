//! Independent chess rules core: board state, FEN, make/undo and legal moves.
//! Written from the FIDE Laws using the standard library only.

// The core is complete on its own; the marker does not use every part of it.
#![allow(dead_code, unused_imports)]

mod game;
mod mate;
mod movegen;

pub use game::{Game, Outcome, Ruling, Side};
pub use mate::{
    analyse, analyse_by_search, explore, material_dead, mating_line, Analysis, Answer, Search,
    Tier, Verdict, DECLARED_BUDGET, DECLARED_PIECES,
};

// Castling rights bits.
const WK: u8 = 1;
const WQ: u8 = 2;
const BK: u8 = 4;
const BQ: u8 = 8;

// Pieces are signed: positive white, negative black.
const PAWN: i8 = 1;
const KNIGHT: i8 = 2;
const BISHOP: i8 = 3;
const ROOK: i8 = 4;
const QUEEN: i8 = 5;
const KING: i8 = 6;
const LETTERS: [char; 6] = ['p', 'n', 'b', 'r', 'q', 'k'];

/// Squares are `rank * 8 + file`, so a1 is 0 and h8 is 63.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    board: [i8; 64],
    /// Bit `sq` is set when the square holds a piece; kept in step with `board`.
    occupied: u64,
    white_to_move: bool,
    castling: u8,
    en_passant: Option<usize>,
    halfmove: u32,
    fullmove: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    from: usize,
    to: usize,
    /// Promotion piece kind (KNIGHT..QUEEN), or 0.
    promotion: i8,
}

/// What `make` changed beyond the move itself.
pub struct Undo {
    captured: i8,
    captured_square: usize,
    occupied: u64,
    castling: u8,
    en_passant: Option<usize>,
    halfmove: u32,
}

fn square_name(sq: usize) -> String {
    format!("{}{}", (b'a' + (sq % 8) as u8) as char, sq / 8 + 1)
}

impl Move {
    pub fn origin(&self) -> usize {
        self.from
    }

    pub fn target(&self) -> usize {
        self.to
    }

    /// The promotion piece as an upper-case letter, if any.
    pub fn promotion(&self) -> Option<char> {
        (self.promotion != 0).then(|| LETTERS[self.promotion as usize - 1].to_ascii_uppercase())
    }

    pub fn uci(&self) -> String {
        let promo = if self.promotion == 0 {
            String::new()
        } else {
            LETTERS[self.promotion as usize - 1].to_string()
        };
        format!("{}{}{promo}", square_name(self.from), square_name(self.to))
    }

    /// Rook start and end squares when this king move is a castling move.
    fn castle_rook(&self, board: &[i8; 64]) -> Option<(usize, usize)> {
        let king = board[self.from].abs() == KING || board[self.to].abs() == KING;
        (king && self.from.abs_diff(self.to) == 2).then(|| {
            if self.to > self.from {
                (self.to + 1, self.to - 1)
            } else {
                (self.to - 2, self.to + 1)
            }
        })
    }
}

impl Position {
    pub fn from_fen(fen: &str) -> Result<Position, String> {
        let [placement, side, rights, ep, half, full] =
            fen.split_whitespace().collect::<Vec<_>>()[..]
        else {
            return Err(format!("FEN needs six fields: {fen:?}"));
        };
        let mut board = [0i8; 64];
        let mut occupied = 0u64;
        for (i, rank) in placement.split('/').enumerate() {
            let mut sq = (7 - i) * 8;
            for c in rank.chars() {
                match (
                    c.to_digit(10),
                    LETTERS.iter().position(|&l| l == c.to_ascii_lowercase()),
                ) {
                    (Some(n), _) => sq += n as usize,
                    (_, Some(kind)) if sq < 64 => {
                        board[sq] = (kind as i8 + 1) * if c.is_ascii_uppercase() { 1 } else { -1 };
                        occupied |= 1 << sq;
                        sq += 1;
                    }
                    _ => return Err(format!("bad placement {placement:?}")),
                }
            }
        }
        let bit = |c: char| "KQkq".find(c).map_or(0, |i| 1 << i);
        let square = |t: &str| ((t.as_bytes()[0] - b'a') + (t.as_bytes()[1] - b'1') * 8) as usize;
        Ok(Position {
            board,
            occupied,
            white_to_move: side == "w",
            castling: rights.chars().map(bit).sum::<u8>(),
            en_passant: (ep != "-").then(|| square(ep)),
            halfmove: half.parse().map_err(|_| "bad halfmove")?,
            fullmove: full.parse().map_err(|_| "bad fullmove")?,
        })
    }

    /// The piece on a square as an upper-case letter, whatever its colour.
    pub fn piece_at(&self, sq: usize) -> Option<char> {
        (self.board[sq] != 0)
            .then(|| LETTERS[self.board[sq].unsigned_abs() as usize - 1].to_ascii_uppercase())
    }

    pub fn to_fen(&self) -> String {
        let rank = |row: usize| {
            let mut text = String::new();
            for &p in &self.board[row * 8..row * 8 + 8] {
                match (p, text.pop()) {
                    (0, Some(n)) if n.is_ascii_digit() => text.push((n as u8 + 1) as char),
                    (0, last) => text.extend(last.into_iter().chain(['1'])),
                    (_, last) => {
                        text.extend(last);
                        let c = LETTERS[p.unsigned_abs() as usize - 1];
                        text.push(if p > 0 { c.to_ascii_uppercase() } else { c });
                    }
                }
            }
            text
        };
        let board: Vec<String> = (0..8).rev().map(rank).collect();
        let rights: String = "KQkq"
            .chars()
            .enumerate()
            .filter(|&(i, _)| self.castling >> i & 1 == 1)
            .map(|x| x.1)
            .collect();
        let (side, ep) = (
            if self.white_to_move { 'w' } else { 'b' },
            self.en_passant.map_or("-".into(), square_name),
        );
        let rights = if rights.is_empty() { "-" } else { &rights };
        format!(
            "{} {side} {rights} {ep} {} {}",
            board.join("/"),
            self.halfmove,
            self.fullmove
        )
    }

    /// Plays a move assumed to be pseudo-legal and returns what `undo` needs.
    pub fn make(&mut self, m: Move) -> Undo {
        let piece = self.board[m.from];
        let en_passant_capture = piece.abs() == PAWN && Some(m.to) == self.en_passant;
        let captured_square = if en_passant_capture {
            m.from / 8 * 8 + m.to % 8
        } else {
            m.to
        };
        let undo = Undo {
            captured: self.board[captured_square],
            captured_square,
            occupied: self.occupied,
            castling: self.castling,
            en_passant: self.en_passant,
            halfmove: self.halfmove,
        };
        if let Some((from, to)) = m.castle_rook(&self.board) {
            self.board.swap(from, to);
            self.occupied ^= 1 << from | 1 << to;
        }
        self.board[captured_square] = 0;
        self.board[m.from] = 0;
        self.occupied = self.occupied & !(1 << captured_square) & !(1 << m.from) | 1 << m.to;
        self.board[m.to] = if m.promotion == 0 {
            piece
        } else {
            piece.signum() * m.promotion
        };
        // A right is lost when its king or rook square is left or entered.
        for sq in [m.from, m.to] {
            self.castling &= !match sq {
                0 => WQ,
                7 => WK,
                4 => WK | WQ,
                56 => BQ,
                63 => BK,
                60 => BK | BQ,
                _ => 0,
            };
        }
        self.en_passant =
            (piece.abs() == PAWN && m.from.abs_diff(m.to) == 16).then(|| (m.from + m.to) / 2);
        self.halfmove = if piece.abs() == PAWN || undo.captured != 0 {
            0
        } else {
            self.halfmove + 1
        };
        self.fullmove += u32::from(!self.white_to_move);
        self.white_to_move = !self.white_to_move;
        undo
    }

    pub fn undo(&mut self, m: Move, u: Undo) {
        self.white_to_move = !self.white_to_move;
        self.fullmove -= u32::from(!self.white_to_move);
        let moved = if m.promotion == 0 {
            self.board[m.to]
        } else if self.white_to_move {
            PAWN
        } else {
            -PAWN
        };
        if let Some((from, to)) = m.castle_rook(&self.board) {
            self.board.swap(from, to);
        }
        self.board[m.to] = 0;
        self.board[m.from] = moved;
        self.board[u.captured_square] = u.captured;
        self.occupied = u.occupied;
        (self.castling, self.en_passant, self.halfmove) = (u.castling, u.en_passant, u.halfmove);
    }

    /// Finds the legal move written in coordinate notation, such as `e7e8q`.
    pub fn parse_move(&mut self, text: &str) -> Result<Move, String> {
        self.legal_moves()
            .into_iter()
            .find(|m| m.uci() == text)
            .ok_or(format!("illegal move {text}"))
    }
}

impl Position {
    /// The position before the first move of a game.
    pub fn start() -> Position {
        Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
            .expect("the starting position is valid")
    }

    pub fn white_to_move(&self) -> bool {
        self.white_to_move
    }

    /// Half-moves since the last capture or pawn move.
    pub fn halfmove(&self) -> u32 {
        self.halfmove
    }

    /// True for a white piece, false for a black one, `None` for an empty square.
    pub fn white_at(&self, sq: usize) -> Option<bool> {
        (self.board[sq] != 0).then(|| self.board[sq] > 0)
    }

    /// True when a move with these squares follows the way the piece moves,
    /// whether or not it leaves the king attacked.
    pub fn moves_like_a_piece(&self, from: usize, to: usize) -> bool {
        self.pseudo_legal_moves()
            .iter()
            .any(|m| m.from == from && m.to == to)
    }
}

#[cfg(test)]
mod tests;
