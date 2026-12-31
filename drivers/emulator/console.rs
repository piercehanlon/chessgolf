//! Turns typed lines into keys, and what the machine shows into lines. It knows
//! squares of a grid and whose turn it is by counting, and nothing about chess.

use std::collections::{HashMap, VecDeque};
use std::io::Write;

use crate::machine::Machine;
use crate::options::{hex, keys, Options};

/// How the characters of a typed square name a row and a column.
struct Squares {
    ranks: Vec<char>,
    files: Vec<char>,
}

impl Squares {
    fn new(ranks: &str, files: &str) -> Squares {
        Squares {
            ranks: ranks.chars().collect(),
            files: files.chars().collect(),
        }
    }

    /// (row, column) of two characters such as `e2`.
    fn find(&self, file: char, rank: char) -> Option<(usize, usize)> {
        let row = self.ranks.iter().position(|&c| c == rank)?;
        let column = self.files.iter().position(|&c| c == file)?;
        Some((row, column))
    }

    fn name(&self, row: usize, column: usize) -> Option<String> {
        Some(format!(
            "{}{}",
            self.files.get(column)?,
            self.ranks.get(row)?
        ))
    }
}

/// The two squares of a line such as `e2e4` or `e7e8q`.
fn squares_of(line: &str, squares: &Squares) -> Option<[(usize, usize); 2]> {
    let c: Vec<char> = line.chars().collect();
    if !(4..=5).contains(&c.len()) {
        return None;
    }
    Some([squares.find(c[0], c[1])?, squares.find(c[2], c[3])?])
}

/// A memory region that the machine shows as a grid.
struct Screen {
    at: u16,
    rows: u16,
    columns: u16,
    stride: u16,
    glyphs: Vec<char>,
    last: String,
    printed: String,
    /// Frames for which the picture has not changed.
    still: u64,
    settle: u64,
    quiet: u64,
    printed_since_line: bool,
}

/// A cursor on the screen that is moved and pressed with a joystick.
struct Pointer {
    cursor: (u16, u16),
    pad: HashMap<String, (u16, u8)>,
    hold: u64,
}

/// For a program that does not put the new piece on its board itself and whose
/// author says to do that with the machine's monitor: its lists of where each
/// piece stands, one for each side, one byte for a piece, the row in the high
/// digit and the column in the low one. A piece's place in its list says what
/// kind it is.
struct Promotion {
    lists: Vec<u16>,
    /// The places in a list that are pawns.
    pawns: Vec<u16>,
    /// For each letter of a new piece, the places of that kind.
    places: HashMap<char, Vec<u16>>,
    /// The value for a piece that is off the board.
    removed: u8,
}

/// A digit above 7 names no square.
fn off_board(value: u8) -> bool {
    value & 0x88 != 0
}

fn numbers(text: &str) -> Result<Vec<u16>, String> {
    text.split(',').map(hex).collect()
}

/// `--piece-lists`, `--pawn-places`, `--new-piece <letter>=<places>` and
/// `--removed`.
fn promotion(options: &Options) -> Result<Option<Promotion>, String> {
    let Some(lists) = options.get("piece-lists") else {
        return Ok(None);
    };
    let mut places = HashMap::new();
    for item in options.all("new-piece") {
        let (letter, list) = item
            .split_once('=')
            .ok_or("--new-piece needs letter=places")?;
        let letter = letter.chars().next().ok_or("--new-piece needs a letter")?;
        places.insert(letter, numbers(list)?);
    }
    Ok(Some(Promotion {
        lists: numbers(lists)?,
        pawns: numbers(
            options
                .get("pawn-places")
                .ok_or("--pawn-places is missing")?,
        )?,
        places,
        removed: hex(options.get("removed").ok_or("--removed is missing")?)? as u8,
    }))
}

impl Promotion {
    /// Takes the pawn that stands on `square` off the board and puts a piece of
    /// the new kind of the same side there. Without a free one, nothing changes.
    fn apply(&self, machine: &mut Machine, square: u8, letter: char) -> bool {
        for &list in &self.lists {
            let Some(pawn) = self
                .pawns
                .iter()
                .map(|p| list + p)
                .find(|&at| machine.peek(at) == square)
            else {
                continue;
            };
            let free = self
                .places
                .get(&letter)
                .into_iter()
                .flatten()
                .map(|p| list + p)
                .find(|&at| off_board(machine.peek(at)));
            return free.is_some_and(|piece| {
                machine.poke(pawn, self.removed);
                machine.poke(piece, square);
                true
            });
        }
        false
    }
}

/// Keys typed at a program that shows the cursor nowhere, such as over a serial
/// line.
struct Typing {
    template: String,
    go_line: String,
    go_keys: Vec<u8>,
    flip_keys: Vec<u8>,
    flipped: Squares,
    /// The words of the line with the answer: `{from}`, `{to}` or anything.
    answer: Vec<String>,
}

pub struct Console {
    squares: Squares,
    boot: Vec<u8>,
    typing: Option<Typing>,
    screen: Option<Screen>,
    pointer: Option<Pointer>,
    promotion: Option<Promotion>,
    /// The square and letter of a typed move that made a new piece, done once
    /// the program has taken the move and waits again.
    promoting: Option<(u8, char)>,
    /// Keys still to be held, one entry for each frame.
    frames: VecDeque<Option<(u16, u8)>>,
    /// Moves that the program has, counted to know whose turn it is.
    moves: usize,
    flipped: bool,
    awaiting: bool,
    /// The sides are being swapped, and the go keys follow once that is done.
    go_next: bool,
    line: Vec<u8>,
    pub out: std::io::BufWriter<std::io::Stdout>,
}

fn pair(text: &str, separator: char) -> Result<(u16, u16), String> {
    let (a, b) = text
        .split_once(separator)
        .ok_or_else(|| format!("expected two values with '{separator}': {text}"))?;
    Ok((hex(a)?, hex(b)?))
}

/// `address,rows,columns,stride`, the address in hex.
fn screen(options: &Options, spec: &str) -> Result<Screen, String> {
    let wrong = || format!("--screen needs address,rows,columns,stride: {spec}");
    let parts: Vec<&str> = spec.split(',').collect();
    let [at, rows, columns, stride] = parts[..] else {
        return Err(wrong());
    };
    let number = |t: &str| t.parse::<u16>().map_err(|_| wrong());
    Ok(Screen {
        at: hex(at)?,
        rows: number(rows)?,
        columns: number(columns)?,
        stride: number(stride)?,
        glyphs: options.get("glyphs").unwrap_or_default().chars().collect(),
        last: String::new(),
        printed: String::new(),
        still: 0,
        settle: options.number("settle", 30)?,
        quiet: options.number("quiet", 100)?,
        printed_since_line: false,
    })
}

/// `--cursor column,row` and `--pad name=address:mask,...`.
fn pointer(options: &Options, cursor: &str) -> Result<Pointer, String> {
    let mut pad = HashMap::new();
    for item in options.get("pad").unwrap_or_default().split(',') {
        let (name, place) = item
            .split_once('=')
            .ok_or("--pad needs name=address:mask")?;
        let (address, mask) = pair(place, ':')?;
        pad.insert(name.to_string(), (address, mask as u8));
    }
    for name in ["right", "down", "press"] {
        if !pad.contains_key(name) {
            return Err(format!("--pad has no '{name}'"));
        }
    }
    Ok(Pointer {
        cursor: pair(cursor, ',')?,
        pad,
        hold: options.number("hold", 2)?,
    })
}

impl Console {
    pub fn new(options: &Options) -> Result<Console, String> {
        let ranks = options.get("ranks").unwrap_or("87654321");
        let files = options.get("files").unwrap_or("abcdefgh");
        let typing = options.get("type").map(|template| Typing {
            template: template.to_string(),
            go_line: options.get("go-line").unwrap_or("go").to_string(),
            go_keys: keys(options.get("go-keys").unwrap_or_default()),
            flip_keys: keys(options.get("flip-keys").unwrap_or_default()),
            flipped: Squares::new(
                options.get("flip-ranks").unwrap_or(ranks),
                options.get("flip-files").unwrap_or(files),
            ),
            answer: options
                .get("answer")
                .unwrap_or_default()
                .split_whitespace()
                .map(String::from)
                .collect(),
        });
        Ok(Console {
            squares: Squares::new(ranks, files),
            boot: keys(options.get("boot").unwrap_or_default()),
            typing,
            screen: options
                .get("screen")
                .map(|s| screen(options, s))
                .transpose()?,
            pointer: options
                .get("cursor")
                .map(|c| pointer(options, c))
                .transpose()?,
            promotion: promotion(options)?,
            promoting: None,
            frames: VecDeque::new(),
            moves: 0,
            flipped: false,
            awaiting: false,
            go_next: false,
            line: Vec::new(),
            out: std::io::BufWriter::new(std::io::stdout()),
        })
    }

    /// A line of the emulator's own, never joined to one of the program.
    pub fn say(&mut self, text: &str) -> std::io::Result<()> {
        if !self.line.is_empty() {
            self.line.clear();
            self.out.write_all(b"\n")?;
        }
        writeln!(self.out, "{text}")?;
        self.out.flush()
    }

    /// Passes on what the program sent, unchanged, and after the line with its
    /// answer adds that answer as squares.
    pub fn sent(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        for &byte in bytes {
            self.out.write_all(&[byte])?;
            if byte != b'\n' {
                if byte != b'\r' && self.line.len() < 4096 {
                    self.line.push(byte);
                }
                continue;
            }
            let line = String::from_utf8_lossy(&std::mem::take(&mut self.line)).into_owned();
            if self.awaiting {
                if let Some(found) = self.answer(&line) {
                    self.awaiting = false;
                    self.say(&format!("move {found}"))?;
                }
            }
            self.out.flush()?;
        }
        Ok(())
    }

    /// The move on a line of the answer's shape. Codes that name no square are
    /// passed on as they are.
    fn answer(&mut self, line: &str) -> Option<String> {
        let typing = self.typing.as_ref()?;
        let words: Vec<&str> = line.split_whitespace().collect();
        let hexadecimal = |w: &&str| w.len() == 2 && w.chars().all(|c| c.is_ascii_hexdigit());
        if words.len() != typing.answer.len() || !words.iter().all(hexadecimal) {
            return None;
        }
        let squares = if self.flipped {
            &typing.flipped
        } else {
            &self.squares
        };
        let square = |wanted: &str| {
            let at = typing.answer.iter().position(|w| w == wanted)?;
            let mut digits = words[at].chars().map(|c| c.to_digit(16));
            squares.name(digits.next()?? as usize, digits.next()?? as usize)
        };
        match (square("{from}"), square("{to}")) {
            (Some(from), Some(to)) => {
                self.moves += 1;
                Some(format!("{from}{to}"))
            }
            _ => Some(words.join(" ")),
        }
    }

    /// Keys that are due now that the program waits: those of the start, or
    /// the go keys after the sides were swapped. Without any, a line is read.
    pub fn due(&mut self, machine: &mut Machine) -> bool {
        if let (Some((square, letter)), Some(promotion)) = (self.promoting.take(), &self.promotion)
        {
            let done = if promotion.apply(machine, square, letter) {
                "the new piece is put on the board"
            } else {
                "no piece is free for the new one"
            };
            // Only for the record: the driver does not read it.
            let _ = self.say(&format!("emulator: {letter}: {done}"));
        }
        if std::mem::take(&mut self.go_next) {
            self.ask(machine);
            return true;
        }
        let keys = std::mem::take(&mut self.boot);
        machine.arriving.extend(&keys);
        !keys.is_empty()
    }

    /// Types the go keys. The next line of the answer's shape is the answer.
    fn ask(&mut self, machine: &mut Machine) {
        if let Some(typing) = &self.typing {
            machine.arriving.extend(&typing.go_keys);
            self.awaiting = true;
        }
    }

    /// Acts on one typed line.
    pub fn typed(&mut self, machine: &mut Machine, line: &str) -> std::io::Result<()> {
        if let Some(screen) = &mut self.screen {
            screen.still = 0;
            screen.printed_since_line = false;
        }
        if self.typing.is_some() {
            self.type_keys(machine, line)
        } else {
            self.point(machine, line)
        }
    }

    fn type_keys(&mut self, machine: &mut Machine, line: &str) -> std::io::Result<()> {
        let Some(typing) = &self.typing else {
            return Ok(());
        };
        if line == typing.go_line {
            // The program plays the side that is to move now.
            if self.flipped != (self.moves % 2 == 1) && !typing.flip_keys.is_empty() {
                // What the program shows while it swaps is no answer.
                machine.arriving.extend(&typing.flip_keys);
                self.flipped = !self.flipped;
                self.go_next = true;
            } else {
                self.ask(machine);
            }
            return Ok(());
        }
        // With "+" in front, another entry of the same turn follows.
        let (entry, more) = match line.strip_prefix('+') {
            Some(entry) => (entry, true),
            None => (line, false),
        };
        let squares = if self.flipped {
            &typing.flipped
        } else {
            &self.squares
        };
        let Some([from, to]) = squares_of(entry, squares) else {
            return self.say(&format!("emulator: cannot type this line: {line}"));
        };
        let code = |(row, column): (usize, usize)| format!("{row}{column}");
        let text = typing
            .template
            .replace("{from}", &code(from))
            .replace("{to}", &code(to));
        machine.arriving.extend(keys(&text));
        if let (Some(letter), Some(_)) = (entry.chars().nth(4), &self.promotion) {
            self.promoting = Some(((to.0 * 16 + to.1) as u8, letter));
        }
        self.moves += usize::from(!more);
        Ok(())
    }

    /// Moves the cursor to each of the two squares and presses there.
    fn point(&mut self, machine: &mut Machine, line: &str) -> std::io::Result<()> {
        let (Some(pointer), Some(screen)) = (&self.pointer, &self.screen) else {
            return Ok(());
        };
        let Some(targets) = squares_of(line, &self.squares) else {
            return self.say(&format!("emulator: cannot type this line: {line}"));
        };
        let (rows, columns) = (usize::from(screen.rows), usize::from(screen.columns));
        let mut column = usize::from(machine.peek(pointer.cursor.0)) % columns;
        let mut row = usize::from(machine.peek(pointer.cursor.1)) % rows;
        let hold = pointer.hold;
        let mut tap = |name: &str, times: usize| {
            for _ in 0..times {
                let key = pointer.pad.get(name).copied();
                self.frames.extend((0..hold).map(|_| key));
                self.frames.extend((0..hold).map(|_| None));
            }
        };
        for (to_row, to_column) in targets {
            // The cursor goes round at the edges, so right and down reach all.
            tap("right", (to_column + columns - column) % columns);
            tap("down", (to_row + rows - row) % rows);
            tap("press", 1);
            (row, column) = (to_row, to_column);
        }
        Ok(())
    }

    fn picture(screen: &Screen, machine: &Machine) -> String {
        let mut text = String::new();
        for row in 0..screen.rows {
            for column in 0..screen.columns {
                let at = screen.at + row * screen.stride + column;
                let value = usize::from(machine.peek(at));
                text.push(screen.glyphs.get(value).copied().unwrap_or('?'));
            }
            text.push('\n');
        }
        text
    }

    /// The end of a frame: the next key, and the picture if it has settled.
    /// Returns whether the program now only waits for input.
    pub fn frame(&mut self, machine: &mut Machine) -> std::io::Result<bool> {
        let busy = !self.frames.is_empty();
        machine.held.clear();
        if let Some(Some((address, mask))) = self.frames.pop_front() {
            machine.held.insert(address, mask);
        }
        let Some(screen) = &mut self.screen else {
            return Ok(false);
        };
        let now = Self::picture(screen, machine);
        // Frames count as still only once the last key has been released.
        screen.still = if !busy && now == screen.last {
            screen.still + 1
        } else {
            0
        };
        screen.last = now;
        let idle = screen.still >= screen.quiet;
        let settled = screen.still == screen.settle && screen.last != screen.printed;
        // A line that changed nothing is answered with the picture as it is.
        if settled || (idle && !screen.printed_since_line) {
            screen.printed.clone_from(&screen.last);
            screen.printed_since_line = true;
            self.out.write_all(screen.printed.as_bytes())?;
            self.out.flush()?;
        }
        Ok(idle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::{Kind, Machine};

    /// Two lists of four places: a king, a place of kind `q`, and two pawns.
    fn lists() -> Promotion {
        Promotion {
            lists: vec![0x50, 0x60],
            pawns: vec![2, 3],
            places: HashMap::from([('q', vec![1])]),
            removed: 0xCC,
        }
    }

    fn holds(machine: &Machine, at: u16) -> [u8; 4] {
        std::array::from_fn(|i| machine.peek(at + i as u16))
    }

    #[test]
    fn the_pawn_leaves_and_a_free_piece_of_its_side_takes_the_square() {
        let mut machine = Machine::new(Kind::Flat);
        for (i, v) in [0x03, 0x04, 0x10, 0x11, 0x73, 0xAB, 0x07, 0x61]
            .iter()
            .enumerate()
        {
            machine.poke(if i < 4 { 0x50 } else { 0x5C } + i as u16, *v);
        }
        assert!(lists().apply(&mut machine, 0x07, 'q'));
        assert_eq!(holds(&machine, 0x60), [0x73, 0x07, 0xCC, 0x61]);
        // The other side's list is as it was.
        assert_eq!(holds(&machine, 0x50), [0x03, 0x04, 0x10, 0x11]);
    }

    #[test]
    fn without_a_free_piece_nothing_changes() {
        let mut machine = Machine::new(Kind::Flat);
        for (i, v) in [0x03, 0x04, 0x70, 0x11].iter().enumerate() {
            machine.poke(0x50 + i as u16, *v);
        }
        for (square, letter) in [(0x70, 'q'), (0x70, 'n'), (0x22, 'q')] {
            assert!(!lists().apply(&mut machine, square, letter));
            assert_eq!(holds(&machine, 0x50), [0x03, 0x04, 0x70, 0x11]);
        }
    }
}
