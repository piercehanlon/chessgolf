//! A small assembler for the 6502, for sources written like this:
//!
//! `label`s start in the first column and have no colon, names are read without
//! regard to case, and `;` starts a comment. Directives: `cpu 6502` or
//! `cpu 65c02` (which adds PHX, PHY, PLX and PLY), `page` (ignored), `*=`,
//! `name = value`, `db` and `asc`. A value is a sum or difference of `$hex`,
//! decimal numbers, `"c"` characters and names. It never changes its input.
//!
//! usage: asm6502 <source> -o <binary>
//!
//! The binary runs from the lowest address written to the highest, with zeros
//! in the gaps. The addresses are printed.
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashMap};

const IMPLIED: usize = 0;
const IMMEDIATE: usize = 1;
const ZP: usize = 2;
const ZPX: usize = 3;
const ZPY: usize = 4;
const ABS: usize = 5;
const ABSX: usize = 6;
const ABSY: usize = 7;
const INDIRECT: usize = 8;
const INDX: usize = 9;
const INDY: usize = 10;
const RELATIVE: usize = 11;

/// Every documented instruction: its name, then `mode:opcode` for each mode in
/// the order of the constants above (`i # z zx zy a ax ay n ix iy r`).
const TABLE: &str = "
adc #:69 z:65 zx:75 a:6d ax:7d ay:79 ix:61 iy:71
and #:29 z:25 zx:35 a:2d ax:3d ay:39 ix:21 iy:31
asl i:0a z:06 zx:16 a:0e ax:1e
bcc r:90
bcs r:b0
beq r:f0
bit z:24 a:2c
bmi r:30
bne r:d0
bpl r:10
brk i:00
bvc r:50
bvs r:70
clc i:18
cld i:d8
cli i:58
clv i:b8
cmp #:c9 z:c5 zx:d5 a:cd ax:dd ay:d9 ix:c1 iy:d1
cpx #:e0 z:e4 a:ec
cpy #:c0 z:c4 a:cc
dec z:c6 zx:d6 a:ce ax:de
dex i:ca
dey i:88
eor #:49 z:45 zx:55 a:4d ax:5d ay:59 ix:41 iy:51
inc z:e6 zx:f6 a:ee ax:fe
inx i:e8
iny i:c8
jmp a:4c n:6c
jsr a:20
lda #:a9 z:a5 zx:b5 a:ad ax:bd ay:b9 ix:a1 iy:b1
ldx #:a2 z:a6 zy:b6 a:ae ay:be
ldy #:a0 z:a4 zx:b4 a:ac ax:bc
lsr i:4a z:46 zx:56 a:4e ax:5e
nop i:ea
ora #:09 z:05 zx:15 a:0d ax:1d ay:19 ix:01 iy:11
pha i:48
php i:08
pla i:68
plp i:28
rol i:2a z:26 zx:36 a:2e ax:3e
ror i:6a z:66 zx:76 a:6e ax:7e
rti i:40
rts i:60
sbc #:e9 z:e5 zx:f5 a:ed ax:fd ay:f9 ix:e1 iy:f1
sec i:38
sed i:f8
sei i:78
sta z:85 zx:95 a:8d ax:9d ay:99 ix:81 iy:91
stx z:86 zy:96 a:8e
sty z:84 zx:94 a:8c
tax i:aa
tay i:a8
tsx i:ba
txa i:8a
txs i:9a
tya i:98
";

const CMOS: &str = "phx i:da\nphy i:5a\nplx i:fa\nply i:7a";

type Opcodes = HashMap<&'static str, [Option<u8>; 12]>;

fn table(text: &'static str, into: &mut Opcodes) {
    const MODES: [&str; 12] = [
        "i", "#", "z", "zx", "zy", "a", "ax", "ay", "n", "ix", "iy", "r",
    ];
    for line in text.lines().filter(|l| !l.is_empty()) {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap_or_default();
        let entry = into.entry(name).or_default();
        for word in words {
            let (mode, code) = word.split_once(':').unwrap_or_default();
            let mode = MODES.iter().position(|m| *m == mode);
            entry[mode.unwrap_or(IMPLIED)] = u8::from_str_radix(code, 16).ok();
        }
    }
}

struct Assembler {
    opcodes: Opcodes,
    symbols: HashMap<String, i64>,
    image: BTreeMap<u16, u8>,
    at: u16,
    second: bool,
    /// For each line, whether the first pass chose a page zero mode.
    short: HashMap<usize, bool>,
}

/// A line without its comment. A `;` inside quotes is not one.
fn code(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Splits at commas that are not inside quotes.
fn list(text: &str) -> Vec<&str> {
    let (mut parts, mut quoted, mut from) = (Vec::new(), false, 0);
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                parts.push(text[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[from..].trim());
    parts
}

fn first_word(text: &str) -> (&str, &str) {
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    (&text[..end], text[end..].trim())
}

fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

impl Assembler {
    /// The value, and whether every name in it was already defined.
    fn value(&self, text: &str) -> Result<(i64, bool), String> {
        let (mut total, mut known, mut sign) = (0, true, 1);
        let mut rest = text.trim();
        loop {
            let length = if let Some(quoted) = rest.strip_prefix('"') {
                quoted.find('"').ok_or("a quote is not closed")? + 2
            } else {
                rest.find(['+', '-']).unwrap_or(rest.len())
            };
            let term = rest[..length].trim();
            let number = if let Some(hex) = term.strip_prefix('$') {
                i64::from_str_radix(hex, 16).map_err(|_| format!("bad number: {term}"))?
            } else if term.starts_with('"') {
                let mut c = term.trim_matches('"').bytes();
                match (c.next(), c.next()) {
                    (Some(c), None) => i64::from(c),
                    _ => return Err(format!("not one character: {term}")),
                }
            } else if let Ok(number) = term.parse() {
                number
            } else if is_name(term) {
                match self.symbols.get(&term.to_ascii_lowercase()) {
                    Some(value) => *value,
                    None if !self.second => {
                        known = false;
                        0
                    }
                    None => return Err(format!("unknown name: {term}")),
                }
            } else {
                return Err(format!("cannot read the value: '{text}'"));
            };
            total += sign * number;
            rest = rest[length..].trim_start();
            if rest.is_empty() {
                return Ok((total, known));
            }
            sign = match rest.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return Err(format!("cannot read the value: '{text}'")),
            };
            rest = rest[1..].trim_start();
        }
    }

    fn emit(&mut self, byte: i64) -> Result<(), String> {
        if self.second {
            if !(-128..=255).contains(&byte) {
                return Err(format!("does not fit in a byte: {byte}"));
            }
            if self.image.insert(self.at, byte as u8).is_some() {
                return Err(format!("address ${:04X} is written twice", self.at));
            }
        }
        self.at = self.at.wrapping_add(1);
        Ok(())
    }

    fn instruction(&mut self, line: usize, name: &str, operand: &str) -> Result<(), String> {
        let modes = *self
            .opcodes
            .get(name)
            .ok_or_else(|| format!("unknown instruction: {name}"))?;
        let squeezed: String = operand
            .to_ascii_lowercase()
            .replace(char::is_whitespace, "");
        // The mode by the form of the operand: the text of its value, the mode
        // for page zero and the mode for any address.
        let (text, zero, any) = if operand.is_empty() {
            ("", None, IMPLIED)
        } else if let Some(value) = operand.strip_prefix('#') {
            (value, None, IMMEDIATE)
        } else if modes[RELATIVE].is_some() {
            (operand, None, RELATIVE)
        } else if squeezed.starts_with('(') && squeezed.ends_with(",x)") {
            (&operand[1..operand.rfind(',').unwrap_or(1)], None, INDX)
        } else if squeezed.starts_with('(') && squeezed.ends_with("),y") {
            (&operand[1..operand.rfind(')').unwrap_or(1)], None, INDY)
        } else if squeezed.starts_with('(') && squeezed.ends_with(')') {
            (&operand[1..operand.len() - 1], None, INDIRECT)
        } else if squeezed.ends_with(",x") {
            (&operand[..operand.rfind(',').unwrap_or(0)], Some(ZPX), ABSX)
        } else if squeezed.ends_with(",y") {
            (&operand[..operand.rfind(',').unwrap_or(0)], Some(ZPY), ABSY)
        } else {
            (operand, Some(ZP), ABS)
        };
        let (value, known) = if text.is_empty() {
            (0, true)
        } else {
            self.value(text)?
        };
        let mut mode = any;
        if let Some(zero) = zero.filter(|&z| modes[z].is_some()) {
            let short = if self.second {
                self.short.get(&line) == Some(&true)
            } else {
                modes[any].is_none() || (known && (0..256).contains(&value))
            };
            self.short.insert(line, short);
            if short {
                mode = zero;
            }
        }
        let opcode = modes[mode].ok_or_else(|| format!("{name} cannot take '{operand}'"))?;
        self.emit(i64::from(opcode))?;
        match mode {
            IMPLIED => Ok(()),
            RELATIVE => {
                let offset = value - (i64::from(self.at) + 1);
                if self.second && !(-128..=127).contains(&offset) {
                    return Err(format!("branch too far: {operand}"));
                }
                self.emit(if self.second { offset } else { 0 })
            }
            ABS | ABSX | ABSY | INDIRECT => {
                if !(0..=0xFFFF).contains(&value) {
                    return Err(format!("not an address: {operand}"));
                }
                self.emit(value & 0xFF)?;
                self.emit(value >> 8)
            }
            _ => self.emit(value),
        }
    }

    fn define(&mut self, name: &str, value: i64) -> Result<(), String> {
        let name = name.to_ascii_lowercase();
        if !is_name(&name) {
            return Err(format!("not a name: {name}"));
        }
        let old = self.symbols.insert(name.clone(), value);
        if old.is_some_and(|old| !self.second || old != value) {
            return Err(format!("'{name}' is defined twice or changes"));
        }
        Ok(())
    }

    fn line(&mut self, number: usize, line: &str) -> Result<(), String> {
        let line = code(line).trim_end();
        let mut rest = line.trim_start();
        if let Some(origin) = rest.strip_prefix("*=") {
            let (value, known) = self.value(origin)?;
            if !known {
                return Err("'*=' needs a value that is already known".into());
            }
            self.at = u16::try_from(value).map_err(|_| "not an address")?;
            return Ok(());
        }
        if let Some((name, value)) = rest.split_once('=').filter(|(n, _)| is_name(n.trim())) {
            let (value, known) = self.value(value)?;
            if !known {
                return Err("a name needs a value that is already known".into());
            }
            return self.define(name.trim(), value);
        }
        if !line.starts_with(char::is_whitespace) && !rest.is_empty() {
            let (label, after) = first_word(rest);
            self.define(label, i64::from(self.at))?;
            rest = after;
        }
        let (word, operand) = first_word(rest);
        match word.to_ascii_lowercase().as_str() {
            "" | "page" => Ok(()),
            "cpu" => {
                match operand.to_ascii_lowercase().as_str() {
                    "6502" => {}
                    "65c02" => table(CMOS, &mut self.opcodes),
                    other => return Err(format!("unknown processor: {other}")),
                }
                Ok(())
            }
            "db" => {
                for item in list(operand) {
                    let (value, _) = self.value(item)?;
                    self.emit(value)?;
                }
                Ok(())
            }
            "asc" => {
                let text = operand
                    .strip_prefix('"')
                    .and_then(|t| t.strip_suffix('"'))
                    .ok_or("asc needs a text in quotes")?;
                for byte in text.bytes() {
                    self.emit(i64::from(byte))?;
                }
                Ok(())
            }
            name => self.instruction(number, name, operand),
        }
    }
}

/// The lowest address written and the bytes from there on.
fn assemble(source: &str) -> Result<(u16, Vec<u8>), String> {
    let mut opcodes = Opcodes::new();
    table(TABLE, &mut opcodes);
    let mut assembler = Assembler {
        opcodes,
        symbols: HashMap::new(),
        image: BTreeMap::new(),
        at: 0,
        second: false,
        short: HashMap::new(),
    };
    for second in [false, true] {
        assembler.second = second;
        assembler.at = 0;
        for (number, line) in source.lines().enumerate() {
            assembler
                .line(number, line)
                .map_err(|why| format!("line {}: {why}", number + 1))?;
        }
    }
    let low = assembler.image.keys().next().copied().ok_or("no code")?;
    let high = assembler.image.keys().next_back().copied().unwrap_or(low);
    let mut bytes = vec![0; usize::from(high - low) + 1];
    for (at, byte) in &assembler.image {
        bytes[usize::from(at - low)] = *byte;
    }
    Ok((low, bytes))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [source, flag, out] = &args[..] else {
        eprintln!("usage: asm6502 <source> -o <binary>");
        std::process::exit(2);
    };
    let done = std::fs::read(source)
        .map_err(|e| format!("{source}: {e}"))
        .and_then(|data| assemble(&String::from_utf8_lossy(&data)))
        .and_then(|(low, bytes)| {
            if flag != "-o" {
                return Err(format!("unknown argument: {flag}"));
            }
            std::fs::write(out, &bytes).map_err(|e| format!("{out}: {e}"))?;
            let high = usize::from(low) + bytes.len() - 1;
            println!("{out}: ${low:04X}-${high:04X}, {} bytes", bytes.len());
            Ok(())
        });
    if let Err(why) = done {
        eprintln!("asm6502: {why}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::assemble;

    #[test]
    fn labels_modes_data_and_origins() {
        let source = "Zp = $10\n\
            \t*=$1000\n\
            Start  LDA #$01   ; a comment\n\
            \tsta Zp\n\
            \tSTA $1234,x\n\
            \tlda later,Y\n\
            \tsty zp,X\n\
            \tASL\n\
            \tjmp (start)\n\
            \tbne START\n\
            \tlda #\";\"\n\
            \t*= $1020\n\
            later  db $02, later-start, 3+1\n\
            \tasc \"A;B\"\n";
        let (low, bytes) = assemble(source).unwrap();
        assert_eq!(low, 0x1000);
        assert_eq!(
            bytes[..19],
            [
                0xA9, 1, 0x85, 0x10, 0x9D, 0x34, 0x12, 0xB9, 0x20, 0x10, 0x94, 0x10, 0x0A, 0x6C, 0,
                0x10, 0xD0, 0xEE, 0xA9
            ]
        );
        assert_eq!(bytes[19], b';');
        assert_eq!(bytes[20..32], [0; 12]);
        assert_eq!(bytes[32..], [2, 0x20, 4, b'A', b';', b'B']);
    }

    #[test]
    fn what_it_cannot_read_is_an_error() {
        for (source, why) in [
            ("\tfoo", "unknown instruction"),
            ("\tphy", "unknown instruction"),
            ("\tlda nowhere", "unknown name"),
            ("a1 nop\na1 nop", "defined twice"),
            ("\t*=$10\n\tnop\n\t*=$10\n\tnop", "written twice"),
        ] {
            let error = assemble(source).unwrap_err();
            assert!(error.contains(why), "{source}: {error}");
        }
    }
}
