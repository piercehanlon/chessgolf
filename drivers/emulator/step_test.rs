//! For the tests: runs single instructions from a given state.
//!
//! Each input line is `pc a x y s p cmos` in hex and then `address=value` pairs.
//! The output is `pc a x y s p cycles` and then every byte written.

use std::collections::BTreeMap;
use std::io::{BufRead, Write};

use crate::cpu::{Bus, Cpu};
use crate::mos6502::Mos6502;
use crate::options::hex;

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

pub fn run() -> Result<(), String> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() < 7 {
            return Err(format!("too few words: {line}"));
        }
        let number = |i: usize| hex(words[i]);
        let mut cpu = Mos6502::new(number(6)? != 0);
        cpu.pc = number(0)?;
        cpu.a = number(1)? as u8;
        cpu.x = number(2)? as u8;
        cpu.y = number(3)? as u8;
        cpu.s = number(4)? as u8;
        cpu.p = number(5)? as u8;
        let mut memory = Memory::default();
        for pair in &words[7..] {
            let (at, value) = pair.split_once('=').ok_or("expected address=value")?;
            memory.bytes.insert(hex(at)?, hex(value)? as u8);
        }
        let done = match cpu.step(&mut memory) {
            Ok(cycles) => {
                let written: String = memory
                    .written
                    .iter()
                    .map(|(at, v)| format!(" {at:04x}={v:02x}"))
                    .collect();
                format!(
                    "{:04x} {:02x} {:02x} {:02x} {:02x} {:02x} {cycles}{written}",
                    cpu.pc, cpu.a, cpu.x, cpu.y, cpu.s, cpu.p
                )
            }
            Err(why) => format!("error {why}"),
        };
        writeln!(out, "{done}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}
