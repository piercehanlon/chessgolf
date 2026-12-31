//! Dead-position and possible-mate rules (FIDE Laws 5.2.2 and 6.9): a position
//! is dead when no sequence of legal moves, however unlikely, ends in checkmate.
//! Only conclusions that are sound by themselves are drawn here.

use super::*;
use std::collections::{HashSet, VecDeque};

/// Reachability identity: placement, side to move, castling rights and an en
/// passant file only when a legal en passant capture exists. Words 0..=2 hold
/// the occupied-square mask and one nibble per piece in square order; word 3
/// holds the other fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key([u64; 4]);

impl std::hash::Hash for Key {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.iter().for_each(|&word| state.write_u64(word));
    }
}

/// Cheap multiplicative hasher for [`Key`]; the sets hold millions of keys.
#[derive(Default)]
struct Mix(u64);

impl std::hash::Hasher for Mix {
    fn write(&mut self, _: &[u8]) {
        unreachable!("a Key hashes whole words");
    }
    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 ^= self.0 >> 29;
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

type Seen = HashSet<Key, std::hash::BuildHasherDefault<Mix>>;

impl Position {
    fn is_checkmate(&self, scratch: &mut Vec<Move>) -> bool {
        if !self.in_check() {
            return false;
        }
        let mut escapes = false;
        self.for_each_legal(scratch, |_, _| escapes = true);
        !escapes
    }

    /// The key of this position. Legal moves are tried only when an en
    /// passant square is set, the one field that depends on them.
    pub(super) fn key(&mut self) -> Key {
        let mut words = [self.occupied, 0, 0, 0];
        let mut bits = self.occupied;
        for placed in 0..bits.count_ones() as usize {
            let sq = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            words[1 + placed / 16] |= ((self.board[sq] + 6) as u64) << (4 * (placed % 16));
        }
        let ep = self.en_passant.filter(|&ep| self.captures_en_passant(ep));
        words[3] = u64::from(self.castling)
            | u64::from(self.white_to_move) << 4
            | ep.map_or(0, |sq| sq as u64 % 8 + 1) << 5;
        Key(words)
    }

    /// True when the en passant square is set and a legal move captures there.
    pub fn en_passant_capturable(&mut self) -> bool {
        self.en_passant
            .is_some_and(|ep| self.captures_en_passant(ep))
    }

    /// True when a pawn of the side to move can legally capture onto `ep`.
    fn captures_en_passant(&mut self, ep: usize) -> bool {
        let mover = self.white_to_move;
        let (pawn, row) = if mover {
            (PAWN, ep - 8)
        } else {
            (-PAWN, ep + 8)
        };
        let mut capturable = false;
        for from in [row.wrapping_sub(1), row + 1] {
            if from / 8 == row / 8 && self.board.get(from) == Some(&pawn) {
                let m = Move {
                    from,
                    to: ep,
                    promotion: 0,
                };
                let undo = self.make(m);
                capturable |= !self.attacked(self.king_square(mover), !mover);
                self.undo(m, undo);
            }
        }
        capturable
    }
}

/// True only when the material alone proves a dead position.
pub fn material_dead(pos: &Position) -> bool {
    let mut minors = Vec::new();
    for (sq, &piece) in pos.board.iter().enumerate() {
        match piece.abs() {
            0 | KING => {}
            // Any pawn, rook or queen can mate with help: a pawn promotes, a
            // rook or queen mates a bare king, and the other side may blunder.
            PAWN | ROOK | QUEEN => return false,
            kind => minors.push((kind, (sq % 8 + sq / 8) % 2)),
        }
    }
    match minors[..] {
        // Two bare kings cannot attack each other's square, so no mate.
        [] => true,
        // A lone knight cannot give mate against a king that has no other piece.
        [(KNIGHT, _)] => true,
        // Bishops confined to one square colour never cover a king's escape
        // squares of the other colour, so a king in a corner is never mated.
        [(BISHOP, colour), ..] => minors.iter().all(|&m| m == (BISHOP, colour)),
        _ => false,
    }
}

/// What a breadth-first search over every reachable position found.
pub struct Explored {
    /// The shortest mating line by White and by Black, when one was wanted and found.
    pub lines: [Option<Vec<String>>; 2],
    /// True when every reachable state was visited, so a missing line is a proof.
    /// False when the search stopped early, on the budget or on finding its lines.
    pub complete: bool,
    /// States discovered, the start included.
    pub states: usize,
}

/// One discovered state: the state it came from and the move into it.
struct Reach {
    parent: u32,
    from: u8,
    to: u8,
    promotion: i8,
}

/// Breadth-first search over legal moves with both sides cooperating. States
/// are identified by [`Key`]; move counters and repetition are ignored since
/// Article 5.2.2 sets no move limit. `budget` caps the states discovered. A
/// state is checked for mate when it is discovered, so the first line found is
/// the shortest. The search ends early once every `wanted` side has a line.
pub fn explore(start: &Position, wanted: [bool; 2], budget: usize) -> Explored {
    let mut lines = [None, None];
    let mut seen = Seen::default();
    let mut reached = vec![None::<Reach>];
    let mut queue = VecDeque::from([(0u32, start.clone())]);
    let (mut moves, mut scratch) = (Vec::new(), Vec::new());
    seen.insert(start.clone().key());
    // Checkmate by a side leaves the other side to move with no legal move.
    let mut record = |pos: &Position, at: usize, reached: &[Option<Reach>]| {
        let side = usize::from(pos.white_to_move); // 0 is White, 1 is Black
        if !wanted[side] || lines[side].is_some() || !pos.is_checkmate(&mut scratch) {
            return false;
        }
        lines[side] = Some(line_to(reached, at as u32));
        (0..2).all(|s| !wanted[s] || lines[s].is_some())
    };
    let mut done = record(start, 0, &reached);
    while !done {
        let Some((index, pos)) = queue.pop_front() else {
            break;
        };
        let mut over = false;
        pos.for_each_legal(&mut moves, |child, m| {
            if done || over || !seen.insert(child.key()) {
                return;
            }
            over = seen.len() > budget;
            reached.push(Some(Reach {
                parent: index,
                from: m.from as u8,
                to: m.to as u8,
                promotion: m.promotion,
            }));
            done = record(child, reached.len() - 1, &reached);
            queue.push_back((reached.len() as u32 - 1, child.clone()));
        });
        done = over || done;
    }
    Explored {
        lines,
        complete: !done,
        states: seen.len(),
    }
}

fn line_to(reached: &[Option<Reach>], mut at: u32) -> Vec<String> {
    let mut line = Vec::new();
    while let Some(step) = &reached[at as usize] {
        let (from, to) = (usize::from(step.from), usize::from(step.to));
        line.push(
            Move {
                from,
                to,
                promotion: step.promotion,
            }
            .uci(),
        );
        at = step.parent;
    }
    line.reverse();
    line
}

/// Result of a bounded cooperative search for a mate by one side.
#[derive(Debug, PartialEq, Eq)]
pub enum Search {
    /// The shortest line of coordinate moves ending in checkmate by the side.
    Line(Vec<String>),
    /// Every reachable state was visited and none is checkmate by the side:
    /// a proof that the side can never mate from this position.
    Exhausted,
    /// The budget ran out first, which decides nothing.
    Budget,
}

pub fn mating_line(start: &Position, side: Side, budget: usize) -> Search {
    let mut wanted = [false; 2];
    wanted[side as usize] = true;
    let found = explore(start, wanted, budget);
    match found.lines[side as usize].clone() {
        Some(line) => Search::Line(line),
        None if found.complete => Search::Exhausted,
        None => Search::Budget,
    }
}

/// Declared piece count: every position with at most this many
/// pieces, kings included, is decided exactly within [`DECLARED_BUDGET`].
pub const DECLARED_PIECES: u32 = 3;
/// States the search may visit to decide a position within the declared count.
pub const DECLARED_BUDGET: usize = 1_500_000;

/// What is known about one side's chance of ever giving mate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    CanMate,
    CannotMate,
    Unknown,
}

/// How an answer was reached. Unknown decides nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Every reachable state was visited.
    Exact,
    /// A sound rule decided it: a replayed mating line or the material rule.
    Sufficient,
    Unknown,
}

/// One side's verdict, carrying its own evidence. There is no conversion to
/// `bool` and no default: an unknown verdict can be neither dead, nor a mate,
/// nor a pass, and the compiler requires every caller to match it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The shortest line of coordinate moves ending in checkmate by the side.
    CanMate(Vec<String>),
    /// The material cannot produce a mate by this side.
    CannotMateByMaterial,
    /// Every reachable state was visited and none is a checkmate by this side.
    CannotMateByExhaustion,
    Unknown,
}

impl Verdict {
    pub fn answer(&self) -> Answer {
        match self {
            Verdict::CanMate(_) => Answer::CanMate,
            Verdict::CannotMateByMaterial | Verdict::CannotMateByExhaustion => Answer::CannotMate,
            Verdict::Unknown => Answer::Unknown,
        }
    }

    pub fn tier(&self) -> Tier {
        match self {
            Verdict::CanMate(_) | Verdict::CannotMateByMaterial => Tier::Sufficient,
            Verdict::CannotMateByExhaustion => Tier::Exact,
            Verdict::Unknown => Tier::Unknown,
        }
    }

    /// The witness line, present only for [`Verdict::CanMate`].
    pub fn line(&self) -> Option<&[String]> {
        match self {
            Verdict::CanMate(line) => Some(line),
            _ => None,
        }
    }
}

/// The verdict for each side on one position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
    pub white: Verdict,
    pub black: Verdict,
}

impl Analysis {
    /// Article 5.2.2: `Some(true)` only when neither side can ever mate,
    /// `Some(false)` when one can, and `None` while that is undecided.
    pub fn dead(&self) -> Option<bool> {
        match (self.white.answer(), self.black.answer()) {
            (Answer::CannotMate, Answer::CannotMate) => Some(true),
            (Answer::CanMate, _) | (_, Answer::CanMate) => Some(false),
            _ => None,
        }
    }
}

/// Decides each side's mate, trying the material rule first and then the search.
pub fn analyse(start: &Position, budget: usize) -> Analysis {
    if material_dead(start) {
        return Analysis {
            white: Verdict::CannotMateByMaterial,
            black: Verdict::CannotMateByMaterial,
        };
    }
    analyse_by_search(start, budget)
}

/// Decides each side's mate by one search alone, without the material rule.
/// A side with no line is `CannotMateByExhaustion` only if the search finished.
pub fn analyse_by_search(start: &Position, budget: usize) -> Analysis {
    let found = explore(start, [true, true], budget);
    let verdict = |line: &Option<Vec<String>>| match line {
        Some(line) => Verdict::CanMate(line.clone()),
        None if found.complete => Verdict::CannotMateByExhaustion,
        None => Verdict::Unknown,
    };
    Analysis {
        white: verdict(&found.lines[0]),
        black: verdict(&found.lines[1]),
    }
}
