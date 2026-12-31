//! Attack detection, legal move generation and perft.

use super::*;

const KNIGHT_STEPS: [(i8, i8); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
const KING_STEPS: [(i8, i8); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
const ROOK_STEPS: [(i8, i8); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const BISHOP_STEPS: [(i8, i8); 4] = [(1, 1), (-1, 1), (-1, -1), (1, -1)];

fn step(sq: usize, df: i8, dr: i8) -> Option<usize> {
    let (file, rank) = ((sq % 8) as i8 + df, (sq / 8) as i8 + dr);
    ((0..8).contains(&file) && (0..8).contains(&rank)).then_some((rank * 8 + file) as usize)
}

impl Position {
    /// True when a piece of the given color attacks `sq`.
    pub fn attacked(&self, sq: usize, by_white: bool) -> bool {
        let mut bits = self.occupied;
        while bits != 0 {
            let from = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let piece = self.board[from];
            if (piece > 0) == by_white && self.piece_attacks(from, piece, sq) {
                return true;
            }
        }
        false
    }

    /// True when `piece` on `from` attacks `target`: its move pattern reaches
    /// the square and, for a slider, nothing stands in between.
    fn piece_attacks(&self, from: usize, piece: i8, target: usize) -> bool {
        let df = (target % 8) as i8 - (from % 8) as i8;
        let dr = (target / 8) as i8 - (from / 8) as i8;
        let (adf, adr) = (df.abs(), dr.abs());
        let (diagonal, straight) = (adf == adr, df == 0 || dr == 0);
        let reaches = match piece.abs() {
            PAWN => return dr == piece.signum() && adf == 1,
            KNIGHT => return adf * adr == 2,
            KING => return adf.max(adr) == 1,
            BISHOP => diagonal,
            ROOK => straight,
            _ => diagonal || straight,
        };
        let delta = dr.signum() * 8 + df.signum();
        let mut at = from as i8 + delta;
        while reaches && at as usize != target {
            if self.board[at as usize] != 0 {
                return false;
            }
            at += delta;
        }
        reaches
    }

    pub(super) fn king_square(&self, white: bool) -> usize {
        let king = if white { KING } else { -KING };
        self.board
            .iter()
            .position(|&p| p == king)
            .expect("each side has a king")
    }

    /// True when the side to move has its king attacked.
    pub fn in_check(&self) -> bool {
        self.attacked(self.king_square(self.white_to_move), !self.white_to_move)
    }

    /// Pseudo-legal moves of the side to move, written into `moves` (cleared first).
    fn pseudo_legal_into(&self, moves: &mut Vec<Move>) {
        moves.clear();
        let s: i8 = if self.white_to_move { 1 } else { -1 };
        let mut bits = self.occupied;
        while bits != 0 {
            let from = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let piece = self.board[from];
            if piece * s <= 0 {
                continue;
            }
            match piece.abs() {
                PAWN => self.pawn_moves(from, s, moves),
                KNIGHT => self.step_moves(from, s, &KNIGHT_STEPS, moves),
                KING => self.step_moves(from, s, &KING_STEPS, moves),
                BISHOP => self.slide_moves(from, s, &BISHOP_STEPS, moves),
                ROOK => self.slide_moves(from, s, &ROOK_STEPS, moves),
                _ => {
                    self.slide_moves(from, s, &ROOK_STEPS, moves);
                    self.slide_moves(from, s, &BISHOP_STEPS, moves);
                }
            }
        }
        self.add_castling(moves);
    }

    pub(super) fn pseudo_legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        self.pseudo_legal_into(&mut moves);
        moves
    }

    fn step_moves(&self, from: usize, s: i8, steps: &[(i8, i8)], moves: &mut Vec<Move>) {
        for &(df, dr) in steps {
            if let Some(to) = step(from, df, dr).filter(|&t| self.board[t] * s <= 0) {
                moves.push(Move {
                    from,
                    to,
                    promotion: 0,
                });
            }
        }
    }

    fn slide_moves(&self, from: usize, s: i8, dirs: &[(i8, i8)], moves: &mut Vec<Move>) {
        for &(df, dr) in dirs {
            let mut at = step(from, df, dr);
            while let Some(to) = at {
                if self.board[to] * s <= 0 {
                    moves.push(Move {
                        from,
                        to,
                        promotion: 0,
                    });
                }
                at = if self.board[to] == 0 {
                    step(to, df, dr)
                } else {
                    None
                };
            }
        }
    }

    fn pawn_moves(&self, from: usize, s: i8, moves: &mut Vec<Move>) {
        let white = self.white_to_move;
        let mut add = |to: usize| {
            if to / 8 == if white { 7 } else { 0 } {
                for promotion in [QUEEN, ROOK, BISHOP, KNIGHT] {
                    moves.push(Move {
                        from,
                        to,
                        promotion,
                    });
                }
            } else {
                moves.push(Move {
                    from,
                    to,
                    promotion: 0,
                });
            }
        };
        let one = step(from, 0, s).expect("pawns never stand on the last rank");
        if self.board[one] == 0 {
            add(one);
            let two = step(from, 0, 2 * s);
            if let Some(two) =
                two.filter(|&t| from / 8 == if white { 1 } else { 6 } && self.board[t] == 0)
            {
                add(two);
            }
        }
        for df in [-1, 1] {
            if let Some(to) = step(from, df, s) {
                if self.board[to] * s < 0 || Some(to) == self.en_passant {
                    add(to);
                }
            }
        }
    }

    /// Castling needs the right, empty squares between, and no attack on the
    /// king's start, crossed or landing square.
    fn add_castling(&self, moves: &mut Vec<Move>) {
        let (base, king_right, queen_right) = if self.white_to_move {
            (0, WK, WQ)
        } else {
            (56, BK, BQ)
        };
        let (king, rook) = if self.white_to_move {
            (KING, ROOK)
        } else {
            (-KING, -ROOK)
        };
        let enemy = !self.white_to_move;
        let empty = |files: &[usize]| files.iter().all(|&f| self.board[base + f] == 0);
        let safe = |files: &[usize]| files.iter().all(|&f| !self.attacked(base + f, enemy));
        if self.board[base + 4] != king {
            return;
        }
        if self.castling & king_right != 0
            && self.board[base + 7] == rook
            && empty(&[5, 6])
            && safe(&[4, 5, 6])
        {
            moves.push(Move {
                from: base + 4,
                to: base + 6,
                promotion: 0,
            });
        }
        if self.castling & queen_right != 0
            && self.board[base] == rook
            && empty(&[1, 2, 3])
            && safe(&[4, 3, 2])
        {
            moves.push(Move {
                from: base + 4,
                to: base + 2,
                promotion: 0,
            });
        }
    }

    /// Calls `visit` with each legal move and the position after it. `buf` is
    /// scratch space reused between calls. The opponent's pieces are listed once,
    /// since a move is legal when none of them attacks the mover's king after it.
    pub fn for_each_legal(&self, buf: &mut Vec<Move>, mut visit: impl FnMut(&mut Position, Move)) {
        let mover = self.white_to_move;
        let mut king = 0;
        let mut enemies = [(0, 0); 16];
        let mut count = 0;
        let mut bits = self.occupied;
        while bits != 0 {
            let sq = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let piece = self.board[sq];
            if piece == if mover { KING } else { -KING } {
                king = sq;
            } else if (piece > 0) != mover {
                enemies[count] = (sq, piece);
                count += 1;
            }
        }
        self.pseudo_legal_into(buf);
        for &m in buf.iter() {
            let mut child = self.clone();
            let undo = child.make(m);
            let at = if m.from == king { m.to } else { king };
            let mut safe = true;
            for &(sq, piece) in &enemies[..count] {
                if sq != undo.captured_square && child.piece_attacks(sq, piece, at) {
                    safe = false;
                    break;
                }
            }
            if safe {
                visit(&mut child, m);
            }
        }
    }

    pub fn legal_moves(&mut self) -> Vec<Move> {
        let mut legal = Vec::new();
        self.for_each_legal(&mut Vec::new(), |_, m| legal.push(m));
        legal
    }

    /// Pseudo-legal moves that leave the mover's own king attacked.
    pub fn self_check_moves(&mut self) -> Vec<Move> {
        let mover = self.white_to_move;
        let mut illegal = Vec::new();
        for m in self.pseudo_legal_moves() {
            let undo = self.make(m);
            if self.attacked(self.king_square(mover), !mover) {
                illegal.push(m);
            }
            self.undo(m, undo);
        }
        illegal
    }

    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        moves
            .into_iter()
            .map(|m| {
                let undo = self.make(m);
                let nodes = self.perft(depth - 1);
                self.undo(m, undo);
                nodes
            })
            .sum()
    }

    /// Node counts below each legal move, keyed by coordinate notation.
    pub fn divide(&mut self, depth: u32) -> Vec<(String, u64)> {
        let mut rows: Vec<(String, u64)> = self
            .legal_moves()
            .into_iter()
            .map(|m| {
                let undo = self.make(m);
                let nodes = self.perft(depth - 1);
                self.undo(m, undo);
                (m.uci(), nodes)
            })
            .collect();
        rows.sort();
        rows
    }
}
