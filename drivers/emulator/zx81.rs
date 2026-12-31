//! Runs one ZX81 tape with 1 KB of memory. A line on standard input becomes
//! keys, and the picture becomes lines on standard output when the program waits
//! for a key. It knows no chess.
//!
//! There is no ROM here. Three of its routines are replaced by our own, which
//! follow only their documented effect:
//!
//!   $02BB  keyboard scan: waits for a typed key and returns it in HL
//!   $07BD  key to character: HL points to the character, carry set
//!   $0207  slow or fast display, as bit 6 of $403B says: copies it to bit 7
//!   $02E7  fast: clears bit 7 of $403B
//!   $0724  store: B, C, E and D go to HL, HL-1, HL-2 and HL-3, HL ends four
//!          lower, and no flag changes. It is a few instructions near the end
//!          of the BASIC line editor, described from Logan and O'Hara's listing
//!
//! Any other call into the ROM stops the emulator.
#![forbid(unsafe_code)]

mod cpu;
mod z80;

use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, Write};

use cpu::{Bus, Cpu};
use z80::Z80;

const KEYBOARD: u16 = 0x02BB;
const DECODE: u16 = 0x07BD;
const STORE: u16 = 0x0724;
const DISPLAY: u16 = 0x0207;
const FAST: u16 = 0x02E7;
const CDFLAG: u16 = 0x403B;
/// The last key, as the ROM keeps it: the row byte, $FF for none.
const LAST_K: u16 = 0x4025;
const ENTER: u8 = 0xBF;
/// Where the ROM keeps its table of characters; here it holds ours.
const TABLE: u16 = 0x007E;
const NEWLINE: u8 = 0x76;
const RAM: usize = 0x400;
const CLOCK: u64 = 3_250_000;

struct Zx81 {
    ram: [u8; RAM],
    /// The first read of a place that a ZX81 with 1 KB and no ROM has not.
    missing: Option<u16>,
}

impl Bus for Zx81 {
    fn read(&mut self, at: u16) -> u8 {
        match at {
            0x4000..=0x7FFF => self.ram[usize::from(at) % RAM],
            _ if (TABLE..TABLE + 64).contains(&at) => match at - TABLE {
                1 => NEWLINE,
                code => code as u8,
            },
            _ => {
                self.missing.get_or_insert(at);
                0
            }
        }
    }

    fn write(&mut self, at: u16, value: u8) {
        // A write to the ROM does nothing, as on the machine.
        if (0x4000..=0x7FFF).contains(&at) {
            self.ram[usize::from(at) % RAM] = value;
        }
    }
}

/// The character codes of the ZX81. Inverse letters are printed in lower case,
/// and the blank, black and gray squares as '.'.
fn glyph(code: u8) -> char {
    let inverse = code & 0x80 != 0;
    match code & 0x7F {
        0 | 8 => '.',
        c @ 28..=37 => char::from(b'0' + c - 28),
        c @ 38..=63 => {
            let letter = char::from(b'A' + c - 38);
            if inverse {
                letter.to_ascii_lowercase()
            } else {
                letter
            }
        }
        _ => '?',
    }
}

fn code_of(key: char) -> Option<u8> {
    match key.to_ascii_uppercase() {
        c @ '0'..='9' => Some(28 + (c as u8 - b'0')),
        c @ 'A'..='Z' => Some(38 + (c as u8 - b'A')),
        // The Enter key, at its place in the table.
        '\n' => Some(1),
        _ => None,
    }
}

struct Options {
    tape: String,
    start: u16,
    /// Address, rows, columns, stride.
    screen: (u16, u16, u16, u16),
    /// Which character of the typed line each key is.
    order: Vec<usize>,
    /// The picture is also printed when the program reaches this address.
    show: Option<u16>,
    /// A board to print before the program starts; then one line is awaited.
    first: Option<String>,
    /// For a program that moves a cursor: the address of the instruction that
    /// takes a key from LAST_K. The cursor is then in register E, its row in
    /// the high digit and its column in the low one.
    key_read: Option<u16>,
    files: Vec<char>,
    ranks: Vec<char>,
    limit: u64,
}

fn hex(text: &str) -> Result<u16, String> {
    u16::from_str_radix(text, 16).map_err(|_| format!("not a hex number: {text}"))
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut found = Options {
        tape: String::new(),
        start: 0,
        screen: (0x4000, 8, 8, 9),
        order: Vec::new(),
        show: None,
        first: None,
        key_read: None,
        files: "hgfedcba".chars().collect(),
        ranks: "12345678".chars().collect(),
        limit: 4_000_000_000,
    };
    for pair in args.chunks(2) {
        let [name, value] = pair else {
            return Err(format!("{} needs a value", pair[0]));
        };
        match name.as_str() {
            "--tape" => found.tape = value.clone(),
            "--start" => found.start = hex(value)?,
            "--screen" => {
                let p: Vec<&str> = value.split(',').collect();
                let [at, rows, columns, stride] = p[..] else {
                    return Err("--screen needs address,rows,columns,stride".into());
                };
                found.screen = (hex(at)?, hex(rows)?, hex(columns)?, hex(stride)?);
            }
            "--order" => {
                found.order = value
                    .chars()
                    .map(|c| c.to_digit(10).map(|d| d as usize))
                    .collect::<Option<_>>()
                    .ok_or("--order needs digits")?;
            }
            "--first" => found.first = Some(value.replace('/', "\n")),
            "--key-read" => found.key_read = Some(hex(value)?),
            "--files" => found.files = value.chars().collect(),
            "--ranks" => found.ranks = value.chars().collect(),
            "--show" => found.show = Some(hex(value)?),
            "--limit" => found.limit = value.parse().map_err(|_| "--limit needs a number")?,
            _ => return Err(format!("unknown option: {name}")),
        }
    }
    Ok(found)
}

/// The row bytes that move the cursor to two squares and press Enter on each:
/// B right, A down, then Enter. A fifth character 5, 6 or y is pressed before
/// the last Enter. `go` presses Enter twice where the cursor is, which such a
/// program takes as a request for its own move.
fn cursor_keys(line: &str, cursor: u8, options: &Options) -> Option<Vec<u8>> {
    let mut keys = Vec::new();
    let (mut row, mut column) = (cursor >> 4 & 7, cursor & 7);
    if line == "go" {
        // Right and left put a cursor that starts off the board onto it.
        keys.extend([0x7F, 0xFE, ENTER, ENTER]);
        return Some(keys);
    }
    let typed: Vec<char> = line.chars().collect();
    if !(4..=5).contains(&typed.len()) {
        return None;
    }
    if cursor & 0x88 != 0 {
        keys.extend([0x7F, 0xFE]);
    }
    for square in typed[..4].chunks(2) {
        let to_column = options.files.iter().position(|&c| c == square[0])? as u8;
        let to_row = options.ranks.iter().position(|&c| c == square[1])? as u8;
        keys.extend((0..(to_column + 8 - column) % 8).map(|_| 0x7F));
        keys.extend((0..(to_row + 8 - row) % 8).map(|_| 0xFD));
        keys.push(ENTER);
        (row, column) = (to_row, to_column);
    }
    if let Some(piece) = typed.get(4) {
        let key = match piece {
            '5' => 0xF7,
            '6' => 0xEF,
            'y' => 0xDF,
            _ => return None,
        };
        keys.insert(keys.len() - 1, key);
    }
    Some(keys)
}

fn picture(machine: &mut Zx81, screen: (u16, u16, u16, u16)) -> String {
    let (at, rows, columns, stride) = screen;
    let mut text = String::new();
    for row in 0..rows {
        for column in 0..columns {
            text.push(glyph(machine.read(at + row * stride + column)));
        }
        text.push('\n');
    }
    text
}

/// Runs the tape.
fn run(options: &Options) -> Result<(), String> {
    let tape = std::fs::read(&options.tape).map_err(|e| format!("{}: {e}", options.tape))?;
    let mut machine = Zx81 {
        ram: [0; RAM],
        missing: None,
    };
    // A tape holds the memory from $4009 on.
    if tape.len() > RAM - 9 {
        return Err("the tape does not fit into 1 KB".into());
    }
    machine.ram[9..9 + tape.len()].copy_from_slice(&tape);
    // What the ROM leaves: no error, and the end of memory.
    machine.write(0x4000, 0xFF);
    machine.write(0x4004, 0x00);
    machine.write(0x4005, 0x44);
    let mut cpu = Z80 {
        iy: 0x4000,
        i: 0x1E,
        im: 1,
        sp: 0x43FE,
        ..Z80::default()
    };
    // As after RAND USR: BC holds the address, and a return ends the program.
    cpu.set_bc(options.start);
    cpu.push(&mut machine, 0);
    cpu.jump(options.start);

    talk(options, &mut cpu, &mut machine)
}

fn talk(options: &Options, cpu: &mut Z80, machine: &mut Zx81) -> Result<(), String> {
    let out = |e: std::io::Error| format!("cannot write: {e}");
    let mut output = std::io::stdout().lock();
    let mut input = std::io::stdin().lock();
    let mut keys: VecDeque<u8> = VecDeque::new();
    let (mut cycles, mut asked_at) = (0u64, 0u64);
    writeln!(output, "emulator: ZX81 with 1 KB, {CLOCK} Hz machine time").map_err(out)?;
    if let Some(board) = &options.first {
        writeln!(output, "{board}\nemulator: cycles 0").map_err(out)?;
        output.flush().map_err(out)?;
        if input
            .read_line(&mut String::new())
            .map_err(|e| e.to_string())?
            == 0
        {
            return Ok(());
        }
    }
    let mut rows: VecDeque<u8> = VecDeque::new();
    loop {
        match cpu.pc {
            at if options.key_read == Some(at) => {
                while rows.is_empty() {
                    write!(output, "{}", picture(machine, options.screen)).map_err(out)?;
                    writeln!(output, "emulator: cycles {cycles}").map_err(out)?;
                    output.flush().map_err(out)?;
                    let mut line = String::new();
                    if input.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                        return Ok(());
                    }
                    match cursor_keys(line.trim(), cpu.e, options) {
                        Some(typed) => rows.extend(typed),
                        None => writeln!(output, "emulator: cannot type: {}", line.trim())
                            .map_err(out)?,
                    }
                    asked_at = cycles;
                }
                // The key is down for this one read, and up for every other.
                machine.write(LAST_K, rows.pop_front().unwrap_or(0xFF));
                cycles += u64::from(cpu.step(machine)?);
                machine.write(LAST_K, 0xFF);
            }
            DISPLAY => {
                let flags = machine.read(CDFLAG);
                machine.write(CDFLAG, flags & 0x7F | (flags & 0x40) << 1);
                cpu.pc = cpu.pop(machine);
            }
            FAST => {
                let flags = machine.read(CDFLAG);
                machine.write(CDFLAG, flags & 0x7F);
                cpu.pc = cpu.pop(machine);
            }
            // IN A,($FE) reads the keyboard port: no key is down.
            at if at >= 0x4000 && machine.read(at) == 0xDB && machine.read(at + 1) == 0xFE => {
                cpu.a = 0xFF;
                cpu.pc += 2;
                cycles += 11;
            }
            KEYBOARD => {
                while keys.is_empty() {
                    write!(output, "{}", picture(machine, options.screen)).map_err(out)?;
                    writeln!(output, "emulator: cycles {cycles}").map_err(out)?;
                    output.flush().map_err(out)?;
                    let mut line = String::new();
                    if input.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                        return Ok(());
                    }
                    let typed: Vec<char> = line.trim().chars().collect();
                    let ordered: Vec<char> = if options.order.len() == typed.len() {
                        options.order.iter().map(|&i| typed[i]).collect()
                    } else {
                        typed
                    };
                    for key in ordered {
                        match code_of(key) {
                            Some(code) => keys.push_back(code),
                            None => {
                                writeln!(output, "emulator: cannot type: {key}").map_err(out)?;
                            }
                        }
                    }
                    asked_at = cycles;
                }
                let code = keys.pop_front().unwrap_or(0);
                // L is never $FF for a key that is down.
                cpu.set_hl(u16::from(code));
                cpu.pc = cpu.pop(machine);
            }
            DECODE => {
                let at = TABLE + (cpu.bc() & 0x3F);
                cpu.set_hl(at);
                cpu.f |= z80::C;
                cpu.pc = cpu.pop(machine);
            }
            STORE => {
                let at = cpu.hl();
                for (below, value) in [cpu.b, cpu.c, cpu.e, cpu.d].into_iter().enumerate() {
                    machine.write(at.wrapping_sub(below as u16), value);
                }
                cpu.set_hl(at.wrapping_sub(4));
                cpu.pc = cpu.pop(machine);
            }
            0 => return Err("the program ended".into()),
            at if at < 0x4000 => {
                return Err(format!(
                    "the program calls the ZX81 ROM at ${at:04X}, which we do not have (after {cycles} cycles)"
                ));
            }
            _ => {
                if options.show == Some(cpu.pc) {
                    write!(output, "{}", picture(machine, options.screen)).map_err(out)?;
                }
                cycles += u64::from(cpu.step(machine)?);
                if let Some(at) = machine.missing {
                    return Err(format!("the program reads ${at:04X}, which we do not have"));
                }
                if cycles - asked_at > options.limit {
                    return Err(format!(
                        "no key was asked for in {} cycles; the program is at ${:04X}",
                        options.limit, cpu.pc
                    ));
                }
            }
        }
    }
}

/// For the tests: each input line is `a f b c d e h l a' f' b' c' d' e' h' l'
/// ix iy sp pc i r iff2` in hex and then `address=value` pairs. The output is
/// the same registers, the cycles and every byte written.
fn step_test() -> Result<(), String> {
    #[derive(Default)]
    struct Memory {
        bytes: BTreeMap<u16, u8>,
        written: BTreeMap<u16, u8>,
    }
    impl Bus for Memory {
        fn read(&mut self, at: u16) -> u8 {
            self.bytes.get(&at).copied().unwrap_or(0)
        }
        fn write(&mut self, at: u16, value: u8) {
            self.bytes.insert(at, value);
            self.written.insert(at, value);
        }
    }
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() < 23 {
            return Err(format!("too few words: {line}"));
        }
        let mut v = [0u16; 23];
        for (value, word) in v.iter_mut().zip(&words) {
            *value = hex(word)?;
        }
        let byte = |i: usize| v[i] as u8;
        let mut cpu = Z80 {
            a: byte(0),
            f: byte(1),
            b: byte(2),
            c: byte(3),
            d: byte(4),
            e: byte(5),
            h: byte(6),
            l: byte(7),
            other: std::array::from_fn(|i| byte(8 + i)),
            ix: v[16],
            iy: v[17],
            sp: v[18],
            pc: v[19],
            i: byte(20),
            r: byte(21),
            iff1: v[22] != 0,
            iff2: v[22] != 0,
            im: 0,
        };
        let mut memory = Memory::default();
        for pair in &words[23..] {
            let (at, value) = pair.split_once('=').ok_or("expected address=value")?;
            memory.bytes.insert(hex(at)?, hex(value)? as u8);
        }
        let done = match cpu.step(&mut memory) {
            Ok(cycles) => {
                let mut text = format!(
                    "{:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}",
                    cpu.a, cpu.f, cpu.b, cpu.c, cpu.d, cpu.e, cpu.h, cpu.l
                );
                for v in cpu.other {
                    text += &format!(" {v:02x}");
                }
                text += &format!(
                    " {:04x} {:04x} {:04x} {:04x} {:02x} {:02x} {:x} {cycles}",
                    cpu.ix,
                    cpu.iy,
                    cpu.sp,
                    cpu.pc,
                    cpu.i,
                    cpu.r,
                    u8::from(cpu.iff2)
                );
                for (at, v) in &memory.written {
                    text += &format!(" {at:04x}={v:02x}");
                }
                text
            }
            Err(why) => format!("error {why}"),
        };
        writeln!(out, "{done}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = if args.first().is_some_and(|a| a == "--step-test") {
        step_test()
    } else {
        options(&args).and_then(|options| run(&options))
    };
    if let Err(why) = done {
        println!("\nemulator: {why}");
        std::process::exit(1);
    }
}
