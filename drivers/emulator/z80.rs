//! The documented instructions of the Z80, with their cycle counts (T states),
//! and the well known use of the halves of IX and IY as registers. Every other
//! code stops the emulator. There are no ports and no interrupts
//! here: IN, OUT and HALT stop it too. The undocumented bits 3 and 5 of F are
//! left at 0 by the arithmetic.

use crate::cpu::{Bus, Cpu};

pub const C: u8 = 1;
pub const N: u8 = 2;
pub const PV: u8 = 4;
pub const H: u8 = 16;
pub const Z: u8 = 64;
pub const S: u8 = 128;

#[derive(Default, Clone)]
pub struct Z80 {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    /// A', F', B', C', D', E', H', L'.
    pub other: [u8; 8],
    pub ix: u16,
    pub iy: u16,
    pub sp: u16,
    pub pc: u16,
    pub i: u8,
    pub r: u8,
    pub iff1: bool,
    pub iff2: bool,
    pub im: u8,
}

/// Which pair stands where HL does: HL, or IX or IY after a prefix.
#[derive(Clone, Copy, PartialEq)]
enum Index {
    Hl,
    Ix,
    Iy,
}

fn parity(v: u8) -> u8 {
    if v.count_ones() % 2 == 0 {
        PV
    } else {
        0
    }
}

fn sz(v: u8) -> u8 {
    (v & S) | if v == 0 { Z } else { 0 }
}

fn flag(on: bool, bit: u8) -> u8 {
    if on {
        bit
    } else {
        0
    }
}

impl Z80 {
    fn fetch(&mut self, bus: &mut dyn Bus) -> u8 {
        let v = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    /// An opcode byte, which also steps the refresh counter.
    fn opcode(&mut self, bus: &mut dyn Bus) -> u8 {
        self.r = (self.r & 0x80) | (self.r.wrapping_add(1) & 0x7F);
        self.fetch(bus)
    }

    fn word(&mut self, bus: &mut dyn Bus) -> u16 {
        let low = self.fetch(bus);
        u16::from_le_bytes([low, self.fetch(bus)])
    }

    fn read16(bus: &mut dyn Bus, at: u16) -> u16 {
        u16::from_le_bytes([bus.read(at), bus.read(at.wrapping_add(1))])
    }

    fn write16(bus: &mut dyn Bus, at: u16, v: u16) {
        bus.write(at, v as u8);
        bus.write(at.wrapping_add(1), (v >> 8) as u8);
    }

    pub fn push(&mut self, bus: &mut dyn Bus, v: u16) {
        self.sp = self.sp.wrapping_sub(2);
        Self::write16(bus, self.sp, v);
    }

    pub fn pop(&mut self, bus: &mut dyn Bus) -> u16 {
        let v = Self::read16(bus, self.sp);
        self.sp = self.sp.wrapping_add(2);
        v
    }

    pub fn bc(&self) -> u16 {
        u16::from_be_bytes([self.b, self.c])
    }

    pub fn de(&self) -> u16 {
        u16::from_be_bytes([self.d, self.e])
    }

    pub fn hl(&self) -> u16 {
        u16::from_be_bytes([self.h, self.l])
    }

    pub fn set_bc(&mut self, v: u16) {
        [self.b, self.c] = v.to_be_bytes();
    }

    pub fn set_de(&mut self, v: u16) {
        [self.d, self.e] = v.to_be_bytes();
    }

    pub fn set_hl(&mut self, v: u16) {
        [self.h, self.l] = v.to_be_bytes();
    }

    fn paired(&self, index: Index) -> u16 {
        match index {
            Index::Hl => self.hl(),
            Index::Ix => self.ix,
            Index::Iy => self.iy,
        }
    }

    fn set_paired(&mut self, index: Index, v: u16) {
        match index {
            Index::Hl => self.set_hl(v),
            Index::Ix => self.ix = v,
            Index::Iy => self.iy = v,
        }
    }

    /// Exchanges HL with IX or IY.
    fn swap_halves(&mut self, index: Index) {
        let (hl, other) = (self.hl(), self.paired(index));
        self.set_hl(other);
        self.set_paired(index, hl);
    }

    /// BC, DE, HL (or IX, IY), SP.
    fn pair(&self, p: u8, index: Index) -> u16 {
        match p {
            0 => self.bc(),
            1 => self.de(),
            2 => self.paired(index),
            _ => self.sp,
        }
    }

    fn set_pair(&mut self, p: u8, index: Index, v: u16) {
        match p {
            0 => self.set_bc(v),
            1 => self.set_de(v),
            2 => self.set_paired(index, v),
            _ => self.sp = v,
        }
    }

    /// Register 0 to 7 without the memory operand 6.
    fn get(&self, r: u8) -> u8 {
        match r {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            _ => self.a,
        }
    }

    fn set(&mut self, r: u8, v: u8) {
        match r {
            0 => self.b = v,
            1 => self.c = v,
            2 => self.d = v,
            3 => self.e = v,
            4 => self.h = v,
            5 => self.l = v,
            _ => self.a = v,
        }
    }

    fn condition(&self, y: u8) -> bool {
        let bit = [Z, C, PV, S][usize::from(y >> 1)];
        (self.f & bit != 0) == (y & 1 == 1)
    }

    fn add8(&mut self, v: u8, carry: u8) -> u8 {
        let wide = u16::from(self.a) + u16::from(v) + u16::from(carry);
        let out = wide as u8;
        self.f = sz(out)
            | flag((self.a & 15) + (v & 15) + carry > 15, H)
            | flag((self.a ^ out) & (v ^ out) & 0x80 != 0, PV)
            | flag(wide > 255, C);
        out
    }

    fn sub8(&mut self, v: u8, carry: u8) -> u8 {
        let out = self.a.wrapping_sub(v).wrapping_sub(carry);
        self.f = sz(out)
            | N
            | flag((self.a & 15) < (v & 15) + carry, H)
            | flag((self.a ^ v) & (self.a ^ out) & 0x80 != 0, PV)
            | flag(u16::from(self.a) < u16::from(v) + u16::from(carry), C);
        out
    }

    /// ADD, ADC, SUB, SBC, AND, XOR, OR, CP.
    fn alu(&mut self, y: u8, v: u8) {
        let carry = self.f & C;
        match y {
            0 => self.a = self.add8(v, 0),
            1 => self.a = self.add8(v, carry),
            2 => self.a = self.sub8(v, 0),
            3 => self.a = self.sub8(v, carry),
            7 => {
                self.sub8(v, 0);
            }
            _ => {
                self.a = match y {
                    4 => self.a & v,
                    5 => self.a ^ v,
                    _ => self.a | v,
                };
                self.f = sz(self.a) | parity(self.a) | flag(y == 4, H);
            }
        }
    }

    fn inc(&mut self, v: u8) -> u8 {
        let out = v.wrapping_add(1);
        self.f = (self.f & C) | sz(out) | flag(v & 15 == 15, H) | flag(v == 0x7F, PV);
        out
    }

    fn dec(&mut self, v: u8) -> u8 {
        let out = v.wrapping_sub(1);
        self.f = (self.f & C) | N | sz(out) | flag(v & 15 == 0, H) | flag(v == 0x80, PV);
        out
    }

    /// RLC, RRC, RL, RR, SLA, SRA, (none), SRL: the result and the carry.
    fn shifted(&self, y: u8, v: u8) -> (u8, bool) {
        let carry = self.f & C;
        match y {
            0 => (v.rotate_left(1), v & 0x80 != 0),
            1 => (v.rotate_right(1), v & 1 != 0),
            2 => (v << 1 | carry, v & 0x80 != 0),
            3 => (v >> 1 | carry << 7, v & 1 != 0),
            4 => (v << 1, v & 0x80 != 0),
            5 => (v >> 1 | (v & 0x80), v & 1 != 0),
            _ => (v >> 1, v & 1 != 0),
        }
    }

    fn daa(&mut self) {
        let (a, f) = (self.a, self.f);
        let mut add = 0;
        let mut carry = f & C;
        if f & H != 0 || a & 15 > 9 {
            add = 0x06;
        }
        if carry != 0 || a > 0x99 {
            add |= 0x60;
            carry = C;
        }
        let (out, half) = if f & N != 0 {
            (a.wrapping_sub(add), f & H != 0 && a & 15 < 6)
        } else {
            (a.wrapping_add(add), a & 15 > 9)
        };
        self.a = out;
        self.f = sz(out) | parity(out) | (f & N) | carry | flag(half, H);
    }

    fn add16(&mut self, a: u16, b: u16) -> u16 {
        let wide = u32::from(a) + u32::from(b);
        self.f = (self.f & (S | Z | PV))
            | flag((a & 0xFFF) + (b & 0xFFF) > 0xFFF, H)
            | flag(wide > 0xFFFF, C);
        wide as u16
    }

    /// ADC HL or SBC HL.
    fn carried16(&mut self, v: u16, subtract: bool) {
        let hl = self.hl();
        let carry = u16::from(self.f & C);
        let (out, half, over, c) = if subtract {
            let out = hl.wrapping_sub(v).wrapping_sub(carry);
            (
                out,
                (hl & 0xFFF) < (v & 0xFFF) + carry,
                (hl ^ v) & (hl ^ out) & 0x8000 != 0,
                u32::from(hl) < u32::from(v) + u32::from(carry),
            )
        } else {
            let wide = u32::from(hl) + u32::from(v) + u32::from(carry);
            let out = wide as u16;
            (
                out,
                (hl & 0xFFF) + (v & 0xFFF) + carry > 0xFFF,
                (hl ^ out) & (v ^ out) & 0x8000 != 0,
                wide > 0xFFFF,
            )
        };
        self.set_hl(out);
        self.f = flag(out & 0x8000 != 0, S)
            | flag(out == 0, Z)
            | flag(half, H)
            | flag(over, PV)
            | flag(c, C)
            | flag(subtract, N);
    }

    fn refused(at: u16, bytes: &[u8]) -> String {
        let codes: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
        format!(
            "undocumented or unsupported instruction {} at ${at:04x}",
            codes.join(" ")
        )
    }

    /// The address of the memory operand, reading the offset after a prefix.
    fn address(&mut self, bus: &mut dyn Bus, index: Index) -> u16 {
        if index == Index::Hl {
            self.hl()
        } else {
            let offset = self.fetch(bus) as i8;
            self.paired(index).wrapping_add_signed(i16::from(offset))
        }
    }

    fn prefixed_cb(&mut self, bus: &mut dyn Bus, index: Index, start: u16) -> Result<u32, String> {
        let (at, code) = if index == Index::Hl {
            let code = self.opcode(bus);
            (self.hl(), code)
        } else {
            let at = self.address(bus, index);
            (at, self.fetch(bus))
        };
        let (x, y, z) = (code >> 6, (code >> 3) & 7, code & 7);
        if (x == 0 && y == 6) || (index != Index::Hl && z != 6) {
            return Err(Self::refused(start, &[0xCB, code]));
        }
        let memory = z == 6;
        let v = if memory { bus.read(at) } else { self.get(z) };
        let extra = if index == Index::Hl { 0 } else { 8 };
        let out = match x {
            0 => {
                let (out, carry) = self.shifted(y, v);
                self.f = sz(out) | parity(out) | flag(carry, C);
                out
            }
            1 => {
                let out = v & (1 << y);
                self.f = (self.f & C) | H | sz(out) | parity(out);
                return Ok(if memory { 12 + extra } else { 8 });
            }
            2 => v & !(1 << y),
            _ => v | (1 << y),
        };
        if memory {
            bus.write(at, out);
            Ok(15 + extra)
        } else {
            self.set(z, out);
            Ok(8)
        }
    }

    /// LDI, LDD, CPI, CPD and their repeating forms.
    fn block(&mut self, bus: &mut dyn Bus, y: u8, z: u8) -> u32 {
        let step: u16 = if y & 1 == 0 { 1 } else { 0xFFFF };
        let v = bus.read(self.hl());
        self.set_hl(self.hl().wrapping_add(step));
        self.set_bc(self.bc().wrapping_sub(1));
        let left = self.bc() != 0;
        let again = if z == 0 {
            bus.write(self.de(), v);
            self.set_de(self.de().wrapping_add(step));
            self.f = (self.f & (S | Z | C)) | flag(left, PV);
            left
        } else {
            let out = self.a.wrapping_sub(v);
            self.f = (self.f & C) | N | sz(out) | flag((self.a & 15) < (v & 15), H) | flag(left, PV);
            left && out != 0
        };
        if y >= 6 && again {
            self.pc = self.pc.wrapping_sub(2);
            21
        } else {
            16
        }
    }

    fn prefixed_ed(&mut self, bus: &mut dyn Bus, start: u16) -> Result<u32, String> {
        let code = self.opcode(bus);
        let (x, y, z) = (code >> 6, (code >> 3) & 7, code & 7);
        let (p, q) = (y >> 1, y & 1);
        if x == 2 && y >= 4 && z <= 1 {
            return Ok(self.block(bus, y, z));
        }
        Ok(match code {
            0x44 => {
                let v = self.a;
                self.a = 0;
                self.a = self.sub8(v, 0);
                8
            }
            0x45 | 0x4D => {
                self.iff1 = self.iff2;
                self.pc = self.pop(bus);
                14
            }
            0x46 | 0x56 | 0x5E => {
                self.im = match code {
                    0x46 => 0,
                    0x56 => 1,
                    _ => 2,
                };
                8
            }
            0x47 => {
                self.i = self.a;
                9
            }
            0x4F => {
                self.r = self.a;
                9
            }
            0x57 | 0x5F => {
                self.a = if code == 0x57 { self.i } else { self.r };
                self.f = (self.f & C) | sz(self.a) | flag(self.iff2, PV);
                9
            }
            0x67 | 0x6F => {
                let at = self.hl();
                let v = bus.read(at);
                let low = self.a & 15;
                let (memory, a) = if code == 0x67 {
                    (v >> 4 | low << 4, v & 15)
                } else {
                    (v << 4 | low, v >> 4)
                };
                bus.write(at, memory);
                self.a = (self.a & 0xF0) | a;
                self.f = (self.f & C) | sz(self.a) | parity(self.a);
                18
            }
            _ if x == 1 && z == 2 => {
                let v = self.pair(p, Index::Hl);
                self.carried16(v, q == 0);
                15
            }
            _ if x == 1 && z == 3 => {
                let at = self.word(bus);
                if q == 0 {
                    Self::write16(bus, at, self.pair(p, Index::Hl));
                } else {
                    let v = Self::read16(bus, at);
                    self.set_pair(p, Index::Hl, v);
                }
                20
            }
            _ => return Err(Self::refused(start, &[0xED, code])),
        })
    }

    /// One instruction of the main table, with HL, IX or IY.
    fn main(
        &mut self,
        bus: &mut dyn Bus,
        code: u8,
        index: Index,
        start: u16,
    ) -> Result<u32, String> {
        let (x, y, z) = (code >> 6, (code >> 3) & 7, code & 7);
        let (p, q) = (y >> 1, y & 1);
        // After DD or FD, an instruction that names H or L and no memory uses
        // the halves of IX or IY. It is not documented, but programs use it.
        let half = |r: u8| r == 4 || r == 5;
        let halves = match x {
            0 => matches!(z, 4..=6) && half(y),
            1 => y != 6 && z != 6 && (half(y) || half(z)),
            2 => half(z),
            _ => false,
        };
        if index != Index::Hl && halves {
            self.swap_halves(index);
            let done = self.main(bus, code, Index::Hl, start);
            self.swap_halves(index);
            return done.map(|cycles| cycles + 4);
        }
        // Otherwise only the instructions that name HL or (HL) are documented.
        if index != Index::Hl {
            let named = matches!(code, 0x21..=0x23 | 0x29..=0x2B | 0x34..=0x36 | 0xE1 | 0xE3 | 0xE5 | 0xE9 | 0xF9)
                || matches!(code, 0x09 | 0x19 | 0x39)
                || (x == 1 && (y == 6) != (z == 6))
                || (x == 2 && z == 6);
            if !named {
                let prefix = if index == Index::Ix { 0xDD } else { 0xFD };
                return Err(Self::refused(start, &[prefix, code]));
            }
        }
        // What the prefix and the offset add.
        let wide = if index == Index::Hl { 0 } else { 4 };
        let far = if index == Index::Hl { 0 } else { 12 };
        Ok(match (x, z) {
            (0, 0) => match y {
                0 => 4,
                1 => {
                    std::mem::swap(&mut self.a, &mut self.other[0]);
                    std::mem::swap(&mut self.f, &mut self.other[1]);
                    4
                }
                _ => {
                    let offset = self.fetch(bus) as i8;
                    let taken = match y {
                        2 => {
                            self.b = self.b.wrapping_sub(1);
                            self.b != 0
                        }
                        3 => true,
                        _ => self.condition(y - 4),
                    };
                    if taken {
                        self.pc = self.pc.wrapping_add_signed(i16::from(offset));
                    }
                    match (y, taken) {
                        (2, true) => 13,
                        (2, false) => 8,
                        (_, true) => 12,
                        (_, false) => 7,
                    }
                }
            },
            (0, 1) if q == 0 => {
                let v = self.word(bus);
                self.set_pair(p, index, v);
                10 + wide
            }
            (0, 1) => {
                let sum = self.add16(self.paired(index), self.pair(p, index));
                self.set_paired(index, sum);
                11 + wide
            }
            (0, 2) => match (p, q) {
                (0, 0) | (1, 0) => {
                    bus.write(self.pair(p, Index::Hl), self.a);
                    7
                }
                (0, 1) | (1, 1) => {
                    self.a = bus.read(self.pair(p, Index::Hl));
                    7
                }
                (2, _) => {
                    let at = self.word(bus);
                    if q == 0 {
                        Self::write16(bus, at, self.paired(index));
                    } else {
                        let v = Self::read16(bus, at);
                        self.set_paired(index, v);
                    }
                    16 + wide
                }
                _ => {
                    let at = self.word(bus);
                    if q == 0 {
                        bus.write(at, self.a);
                    } else {
                        self.a = bus.read(at);
                    }
                    13
                }
            },
            (0, 3) => {
                let v = self.pair(p, index);
                let step: u16 = if q == 0 { 1 } else { 0xFFFF };
                self.set_pair(p, index, v.wrapping_add(step));
                6 + wide
            }
            (0, 4) | (0, 5) => {
                if y == 6 {
                    let at = self.address(bus, index);
                    let v = bus.read(at);
                    let out = if z == 4 { self.inc(v) } else { self.dec(v) };
                    bus.write(at, out);
                    11 + far
                } else {
                    let v = self.get(y);
                    let out = if z == 4 { self.inc(v) } else { self.dec(v) };
                    self.set(y, out);
                    4
                }
            }
            (0, 6) => {
                if y == 6 {
                    let at = self.address(bus, index);
                    let v = self.fetch(bus);
                    bus.write(at, v);
                    // LD (IX+d),n takes 19 cycles, not 22.
                    if index == Index::Hl {
                        10
                    } else {
                        19
                    }
                } else {
                    let v = self.fetch(bus);
                    self.set(y, v);
                    7
                }
            }
            (0, 7) => {
                match y {
                    0..=3 => {
                        let (out, carry) = self.shifted(y, self.a);
                        self.a = out;
                        self.f = (self.f & (S | Z | PV)) | flag(carry, C);
                    }
                    4 => self.daa(),
                    5 => {
                        self.a = !self.a;
                        self.f |= H | N;
                    }
                    6 => self.f = (self.f & (S | Z | PV)) | C,
                    _ => {
                        let old = self.f & C;
                        self.f = (self.f & (S | Z | PV)) | flag(old != 0, H) | (old ^ C);
                    }
                }
                4
            }
            (1, _) => {
                if y == 6 && z == 6 {
                    return Err(format!("HALT at ${start:04x}: there is no interrupt"));
                }
                if y == 6 {
                    let at = self.address(bus, index);
                    bus.write(at, self.get(z));
                    7 + far
                } else if z == 6 {
                    let at = self.address(bus, index);
                    let v = bus.read(at);
                    self.set(y, v);
                    7 + far
                } else {
                    let v = self.get(z);
                    self.set(y, v);
                    4
                }
            }
            (2, _) => {
                if z == 6 {
                    let at = self.address(bus, index);
                    let v = bus.read(at);
                    self.alu(y, v);
                    7 + far
                } else {
                    self.alu(y, self.get(z));
                    4
                }
            }
            (3, 0) => {
                if self.condition(y) {
                    self.pc = self.pop(bus);
                    11
                } else {
                    5
                }
            }
            (3, 1) if q == 0 => {
                let v = self.pop(bus);
                if p == 3 {
                    [self.a, self.f] = v.to_be_bytes();
                } else {
                    self.set_pair(p, index, v);
                }
                10 + wide
            }
            (3, 1) => match p {
                0 => {
                    self.pc = self.pop(bus);
                    10
                }
                1 => {
                    for (i, r) in [0u8, 1, 2, 3, 4, 5].into_iter().enumerate() {
                        let v = self.get(r);
                        self.set(r, self.other[i + 2]);
                        self.other[i + 2] = v;
                    }
                    4
                }
                2 => {
                    self.pc = self.paired(index);
                    4 + wide
                }
                _ => {
                    self.sp = self.paired(index);
                    6 + wide
                }
            },
            (3, 2) => {
                let at = self.word(bus);
                if self.condition(y) {
                    self.pc = at;
                }
                10
            }
            (3, 3) => match y {
                0 => {
                    self.pc = self.word(bus);
                    10
                }
                4 => {
                    let v = Self::read16(bus, self.sp);
                    Self::write16(bus, self.sp, self.paired(index));
                    self.set_paired(index, v);
                    19 + wide
                }
                5 => {
                    let v = self.de();
                    self.set_de(self.hl());
                    self.set_hl(v);
                    4
                }
                6 => {
                    self.iff1 = false;
                    self.iff2 = false;
                    4
                }
                7 => {
                    self.iff1 = true;
                    self.iff2 = true;
                    4
                }
                _ => return Err(format!("IN or OUT at ${start:04x}: no port is connected")),
            },
            (3, 4) => {
                let at = self.word(bus);
                if self.condition(y) {
                    self.push(bus, self.pc);
                    self.pc = at;
                    17
                } else {
                    10
                }
            }
            (3, 5) if q == 0 => {
                let v = if p == 3 {
                    u16::from_be_bytes([self.a, self.f])
                } else {
                    self.pair(p, index)
                };
                self.push(bus, v);
                11 + wide
            }
            (3, 5) => {
                let at = self.word(bus);
                self.push(bus, self.pc);
                self.pc = at;
                17
            }
            (3, 6) => {
                let v = self.fetch(bus);
                self.alu(y, v);
                7
            }
            _ => {
                self.push(bus, self.pc);
                self.pc = u16::from(y) * 8;
                11
            }
        })
    }
}

impl Cpu for Z80 {
    fn step(&mut self, bus: &mut dyn Bus) -> Result<u32, String> {
        let start = self.pc;
        let code = self.opcode(bus);
        match code {
            0xCB => self.prefixed_cb(bus, Index::Hl, start),
            0xED => self.prefixed_ed(bus, start),
            0xDD | 0xFD => {
                let index = if code == 0xDD { Index::Ix } else { Index::Iy };
                let next = self.opcode(bus);
                match next {
                    0xCB => self.prefixed_cb(bus, index, start),
                    0xDD | 0xED | 0xFD => Err(Self::refused(start, &[code, next])),
                    _ => self.main(bus, next, index, start),
                }
            }
            _ => self.main(bus, code, Index::Hl, start),
        }
    }

    fn jump(&mut self, address: u16) {
        self.pc = address;
    }
}
