//! The MOS 6502: the 151 documented instructions, with their cycle counts and
//! the decimal mode of the original (NMOS) chip. With `cmos` set, it also has
//! PHX, PHY, PLX and PLY of the later 65C02, and nothing else of that chip.

use crate::cpu::{Bus, Cpu};

const C: u8 = 1;
const Z: u8 = 2;
const I: u8 = 4;
const D: u8 = 8;
const B: u8 = 16;
const U: u8 = 32;
const V: u8 = 64;
const N: u8 = 128;

#[derive(Default)]
pub struct Mos6502 {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub s: u8,
    pub p: u8,
    pub cmos: bool,
}

#[derive(Clone, Copy)]
enum Mode {
    Imm,
    Zp,
    ZpX,
    ZpY,
    Abs,
    AbsX,
    AbsY,
    IndX,
    IndY,
}
use Mode::*;

impl Mos6502 {
    pub fn new(cmos: bool) -> Mos6502 {
        Mos6502 {
            s: 0xFD,
            p: I | U,
            cmos,
            ..Mos6502::default()
        }
    }

    fn byte(&mut self, bus: &mut dyn Bus) -> u8 {
        let value = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn word(&mut self, bus: &mut dyn Bus) -> u16 {
        let low = self.byte(bus);
        u16::from_le_bytes([low, self.byte(bus)])
    }

    /// A pointer in page zero wraps within that page.
    fn pointer(bus: &mut dyn Bus, at: u8) -> u16 {
        u16::from_le_bytes([
            bus.read(u16::from(at)),
            bus.read(u16::from(at.wrapping_add(1))),
        ])
    }

    /// The address of the operand, and whether indexing went into another page.
    fn address(&mut self, bus: &mut dyn Bus, mode: Mode) -> (u16, bool) {
        let indexed = |base: u16, by: u8| {
            let to = base.wrapping_add(u16::from(by));
            (to, to >> 8 != base >> 8)
        };
        match mode {
            Imm => {
                let at = self.pc;
                self.pc = self.pc.wrapping_add(1);
                (at, false)
            }
            Zp => (u16::from(self.byte(bus)), false),
            ZpX => (u16::from(self.byte(bus).wrapping_add(self.x)), false),
            ZpY => (u16::from(self.byte(bus).wrapping_add(self.y)), false),
            Abs => (self.word(bus), false),
            AbsX => {
                let base = self.word(bus);
                indexed(base, self.x)
            }
            AbsY => {
                let base = self.word(bus);
                indexed(base, self.y)
            }
            IndX => {
                let at = self.byte(bus).wrapping_add(self.x);
                (Self::pointer(bus, at), false)
            }
            IndY => {
                let at = self.byte(bus);
                let base = Self::pointer(bus, at);
                indexed(base, self.y)
            }
        }
    }

    /// Reads an operand. A read that crosses a page takes one cycle more.
    fn load(&mut self, bus: &mut dyn Bus, mode: Mode, cycles: &mut u32) -> u8 {
        let (at, crossed) = self.address(bus, mode);
        *cycles += u32::from(crossed);
        bus.read(at)
    }

    fn store(&mut self, bus: &mut dyn Bus, mode: Mode, value: u8) {
        let (at, _) = self.address(bus, mode);
        bus.write(at, value);
    }

    fn change(&mut self, bus: &mut dyn Bus, mode: Mode, f: fn(&mut Mos6502, u8) -> u8) {
        let (at, _) = self.address(bus, mode);
        let value = bus.read(at);
        let changed = f(self, value);
        bus.write(at, changed);
    }

    fn flag(&mut self, flag: u8, on: bool) {
        self.p = if on { self.p | flag } else { self.p & !flag };
    }

    /// Sets N and Z from a value and returns it.
    fn nz(&mut self, value: u8) -> u8 {
        self.flag(Z, value == 0);
        self.flag(N, value & 0x80 != 0);
        value
    }

    fn push(&mut self, bus: &mut dyn Bus, value: u8) {
        bus.write(0x100 | u16::from(self.s), value);
        self.s = self.s.wrapping_sub(1);
    }

    fn pull(&mut self, bus: &mut dyn Bus) -> u8 {
        self.s = self.s.wrapping_add(1);
        bus.read(0x100 | u16::from(self.s))
    }

    fn push_word(&mut self, bus: &mut dyn Bus, value: u16) {
        let [low, high] = value.to_le_bytes();
        self.push(bus, high);
        self.push(bus, low);
    }

    fn pull_word(&mut self, bus: &mut dyn Bus) -> u16 {
        let low = self.pull(bus);
        u16::from_le_bytes([low, self.pull(bus)])
    }

    fn adc(&mut self, value: u8) {
        let carry = u16::from(self.p & C);
        let a = self.a;
        let binary = u16::from(a) + u16::from(value) + carry;
        if self.p & D == 0 {
            self.flag(V, !(a ^ value) & (a ^ binary as u8) & 0x80 != 0);
            self.flag(C, binary > 0xFF);
            self.a = self.nz(binary as u8);
            return;
        }
        // NMOS: Z comes from the binary sum, N and V from the sum before the
        // high digit is adjusted.
        let mut low = u16::from(a & 0x0F) + u16::from(value & 0x0F) + carry;
        if low >= 0x0A {
            low = ((low + 6) & 0x0F) + 0x10;
        }
        let mut sum = u16::from(a & 0xF0) + u16::from(value & 0xF0) + low;
        self.flag(Z, binary as u8 == 0);
        self.flag(N, sum & 0x80 != 0);
        self.flag(V, !(a ^ value) & (a ^ sum as u8) & 0x80 != 0);
        if sum >= 0xA0 {
            sum += 0x60;
        }
        self.flag(C, sum > 0xFF);
        self.a = sum as u8;
    }

    fn sbc(&mut self, value: u8) {
        let carry = i16::from(self.p & C);
        let a = self.a;
        let decimal = self.p & D != 0;
        // NMOS: all flags come from the binary difference.
        self.flag(D, false);
        self.adc(!value);
        self.flag(D, decimal);
        if decimal {
            let mut low = i16::from(a & 0x0F) - i16::from(value & 0x0F) + carry - 1;
            if low < 0 {
                low = ((low - 6) & 0x0F) - 0x10;
            }
            let mut difference = i16::from(a & 0xF0) - i16::from(value & 0xF0) + low;
            if difference < 0 {
                difference -= 0x60;
            }
            self.a = difference as u8;
        }
    }

    fn compare(&mut self, register: u8, value: u8) {
        self.flag(C, register >= value);
        self.nz(register.wrapping_sub(value));
    }

    fn bit(&mut self, value: u8) {
        self.flag(Z, self.a & value == 0);
        self.flag(N, value & 0x80 != 0);
        self.flag(V, value & 0x40 != 0);
    }

    fn asl(&mut self, value: u8) -> u8 {
        self.flag(C, value & 0x80 != 0);
        self.nz(value << 1)
    }

    fn lsr(&mut self, value: u8) -> u8 {
        self.flag(C, value & 1 != 0);
        self.nz(value >> 1)
    }

    fn rol(&mut self, value: u8) -> u8 {
        let carry = self.p & C;
        self.flag(C, value & 0x80 != 0);
        self.nz(value << 1 | carry)
    }

    fn ror(&mut self, value: u8) -> u8 {
        let carry = self.p & C;
        self.flag(C, value & 1 != 0);
        self.nz(value >> 1 | carry << 7)
    }

    fn inc(&mut self, value: u8) -> u8 {
        self.nz(value.wrapping_add(1))
    }

    fn dec(&mut self, value: u8) -> u8 {
        self.nz(value.wrapping_sub(1))
    }

    fn branch(&mut self, bus: &mut dyn Bus, taken: bool) -> u32 {
        let offset = self.byte(bus) as i8;
        if !taken {
            return 2;
        }
        let from = self.pc;
        self.pc = from.wrapping_add_signed(i16::from(offset));
        3 + u32::from(from >> 8 != self.pc >> 8)
    }
}

impl Cpu for Mos6502 {
    fn jump(&mut self, address: u16) {
        self.pc = address;
    }

    fn step(&mut self, bus: &mut dyn Bus) -> Result<u32, String> {
        let at = self.pc;
        let code = self.byte(bus);
        let mut n: u32;
        // Instructions that read an operand: the cycles without a page crossing.
        macro_rules! read {
            ($cycles:expr, $mode:expr, |$v:ident| $body:expr) => {{
                n = $cycles;
                let $v = self.load(bus, $mode, &mut n);
                $body;
            }};
        }
        macro_rules! store {
            ($cycles:expr, $mode:expr, $value:expr) => {{
                n = $cycles;
                let value = $value;
                self.store(bus, $mode, value);
            }};
        }
        macro_rules! change {
            ($cycles:expr, $mode:expr, $f:ident) => {{
                n = $cycles;
                self.change(bus, $mode, Mos6502::$f);
            }};
        }
        // ORA, AND, EOR, ADC, LDA, CMP and SBC share their eight addressing modes.
        let group = match code & 0x1F {
            0x01 => Some((IndX, 6)),
            0x05 => Some((Zp, 3)),
            0x09 => Some((Imm, 2)),
            0x0D => Some((Abs, 4)),
            0x11 => Some((IndY, 5)),
            0x15 => Some((ZpX, 4)),
            0x19 => Some((AbsY, 4)),
            0x1D => Some((AbsX, 4)),
            _ => None,
        };
        if let Some((mode, cycles)) = group {
            if code >> 5 == 4 {
                if code != 0x89 {
                    // STA always takes the cycle of a page crossing.
                    let cycles = cycles + u32::from(matches!(mode, AbsX | AbsY | IndY));
                    store!(cycles, mode, self.a);
                    return Ok(n);
                }
            } else {
                read!(cycles, mode, |v| match code >> 5 {
                    0 => self.a = self.nz(self.a | v),
                    1 => self.a = self.nz(self.a & v),
                    2 => self.a = self.nz(self.a ^ v),
                    3 => self.adc(v),
                    5 => self.a = self.nz(v),
                    6 => self.compare(self.a, v),
                    _ => self.sbc(v),
                });
                return Ok(n);
            }
        }
        match code {
            0x06 => change!(5, Zp, asl),
            0x16 => change!(6, ZpX, asl),
            0x0E => change!(6, Abs, asl),
            0x1E => change!(7, AbsX, asl),
            0x26 => change!(5, Zp, rol),
            0x36 => change!(6, ZpX, rol),
            0x2E => change!(6, Abs, rol),
            0x3E => change!(7, AbsX, rol),
            0x46 => change!(5, Zp, lsr),
            0x56 => change!(6, ZpX, lsr),
            0x4E => change!(6, Abs, lsr),
            0x5E => change!(7, AbsX, lsr),
            0x66 => change!(5, Zp, ror),
            0x76 => change!(6, ZpX, ror),
            0x6E => change!(6, Abs, ror),
            0x7E => change!(7, AbsX, ror),
            0xC6 => change!(5, Zp, dec),
            0xD6 => change!(6, ZpX, dec),
            0xCE => change!(6, Abs, dec),
            0xDE => change!(7, AbsX, dec),
            0xE6 => change!(5, Zp, inc),
            0xF6 => change!(6, ZpX, inc),
            0xEE => change!(6, Abs, inc),
            0xFE => change!(7, AbsX, inc),
            0x0A => (n, self.a) = (2, self.asl(self.a)),
            0x2A => (n, self.a) = (2, self.rol(self.a)),
            0x4A => (n, self.a) = (2, self.lsr(self.a)),
            0x6A => (n, self.a) = (2, self.ror(self.a)),
            0x86 => store!(3, Zp, self.x),
            0x96 => store!(4, ZpY, self.x),
            0x8E => store!(4, Abs, self.x),
            0x84 => store!(3, Zp, self.y),
            0x94 => store!(4, ZpX, self.y),
            0x8C => store!(4, Abs, self.y),
            0xA2 => read!(2, Imm, |v| self.x = self.nz(v)),
            0xA6 => read!(3, Zp, |v| self.x = self.nz(v)),
            0xB6 => read!(4, ZpY, |v| self.x = self.nz(v)),
            0xAE => read!(4, Abs, |v| self.x = self.nz(v)),
            0xBE => read!(4, AbsY, |v| self.x = self.nz(v)),
            0xA0 => read!(2, Imm, |v| self.y = self.nz(v)),
            0xA4 => read!(3, Zp, |v| self.y = self.nz(v)),
            0xB4 => read!(4, ZpX, |v| self.y = self.nz(v)),
            0xAC => read!(4, Abs, |v| self.y = self.nz(v)),
            0xBC => read!(4, AbsX, |v| self.y = self.nz(v)),
            0xE0 => read!(2, Imm, |v| self.compare(self.x, v)),
            0xE4 => read!(3, Zp, |v| self.compare(self.x, v)),
            0xEC => read!(4, Abs, |v| self.compare(self.x, v)),
            0xC0 => read!(2, Imm, |v| self.compare(self.y, v)),
            0xC4 => read!(3, Zp, |v| self.compare(self.y, v)),
            0xCC => read!(4, Abs, |v| self.compare(self.y, v)),
            0x24 => read!(3, Zp, |v| self.bit(v)),
            0x2C => read!(4, Abs, |v| self.bit(v)),
            0x10 => n = self.branch(bus, self.p & N == 0),
            0x30 => n = self.branch(bus, self.p & N != 0),
            0x50 => n = self.branch(bus, self.p & V == 0),
            0x70 => n = self.branch(bus, self.p & V != 0),
            0x90 => n = self.branch(bus, self.p & C == 0),
            0xB0 => n = self.branch(bus, self.p & C != 0),
            0xD0 => n = self.branch(bus, self.p & Z == 0),
            0xF0 => n = self.branch(bus, self.p & Z != 0),
            0x4C => (n, self.pc) = (3, self.word(bus)),
            0x6C => {
                let pointer = self.word(bus);
                // NMOS: the pointer's high byte comes from the same page.
                let next = pointer & 0xFF00 | u16::from((pointer as u8).wrapping_add(1));
                self.pc = u16::from_le_bytes([bus.read(pointer), bus.read(next)]);
                n = 5;
            }
            0x20 => {
                let to = self.word(bus);
                self.push_word(bus, self.pc.wrapping_sub(1));
                (n, self.pc) = (6, to);
            }
            0x60 => (n, self.pc) = (6, self.pull_word(bus).wrapping_add(1)),
            0x00 => {
                self.push_word(bus, self.pc.wrapping_add(1));
                self.push(bus, self.p | B | U);
                self.flag(I, true);
                self.pc = u16::from_le_bytes([bus.read(0xFFFE), bus.read(0xFFFF)]);
                n = 7;
            }
            0x40 => {
                self.p = self.pull(bus) & !B | U;
                (n, self.pc) = (6, self.pull_word(bus));
            }
            0x48 => {
                self.push(bus, self.a);
                n = 3;
            }
            0x08 => {
                self.push(bus, self.p | B | U);
                n = 3;
            }
            0x68 => {
                let v = self.pull(bus);
                (n, self.a) = (4, self.nz(v));
            }
            0x28 => (n, self.p) = (4, self.pull(bus) & !B | U),
            0xDA | 0x5A if self.cmos => {
                self.push(bus, if code == 0xDA { self.x } else { self.y });
                n = 3;
            }
            0xFA | 0x7A if self.cmos => {
                let v = self.pull(bus);
                let v = self.nz(v);
                if code == 0xFA {
                    self.x = v;
                } else {
                    self.y = v;
                }
                n = 4;
            }
            0x18 | 0x38 => {
                self.flag(C, code == 0x38);
                n = 2;
            }
            0x58 | 0x78 => {
                self.flag(I, code == 0x78);
                n = 2;
            }
            0xD8 | 0xF8 => {
                self.flag(D, code == 0xF8);
                n = 2;
            }
            0xB8 => {
                self.flag(V, false);
                n = 2;
            }
            0xAA => (n, self.x) = (2, self.nz(self.a)),
            0x8A => (n, self.a) = (2, self.nz(self.x)),
            0xA8 => (n, self.y) = (2, self.nz(self.a)),
            0x98 => (n, self.a) = (2, self.nz(self.y)),
            0xBA => (n, self.x) = (2, self.nz(self.s)),
            0x9A => (n, self.s) = (2, self.x),
            0xE8 => (n, self.x) = (2, self.inc(self.x)),
            0xC8 => (n, self.y) = (2, self.inc(self.y)),
            0xCA => (n, self.x) = (2, self.dec(self.x)),
            0x88 => (n, self.y) = (2, self.dec(self.y)),
            0xEA => n = 2,
            _ => {
                return Err(format!(
                    "undocumented instruction ${code:02X} at ${at:04X}; the emulator stops"
                ))
            }
        }
        Ok(n)
    }
}
