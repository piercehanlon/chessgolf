//! The machines: memory and the few devices that a program talks to. Nothing
//! here can reach a file, the network or another program.

use std::collections::{HashMap, VecDeque};

use crate::cpu::Bus;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// 64 KB of memory and, if asked for, a serial chip.
    Flat,
    /// The Atari VCS: 128 bytes of memory, a ROM, a timer and a joystick. The
    /// picture chip draws nothing here: only its two signals that hold the
    /// processor up or start a new frame are kept.
    Atari2600,
}

/// A serial chip with a data and a status register, such as the 6551.
#[derive(Clone, Copy)]
pub struct Serial {
    pub data: u16,
    pub status: u16,
    /// The status bit that says a byte has arrived.
    pub ready: u8,
    /// The status bit that says a byte can be sent.
    pub empty: u8,
}

/// Cycles of one line of the picture: writing to WSYNC waits for its end.
const LINE: u64 = 76;

pub struct Machine {
    kind: Kind,
    memory: Vec<u8>,
    rom: Vec<u8>,
    pub serial: Option<Serial>,
    /// Bytes on their way to the program.
    pub arriving: VecDeque<u8>,
    /// Bytes that the program sent.
    pub sent: Vec<u8>,
    /// Reads of the status register since a byte last moved.
    pub polls: u32,
    /// A write of a value with one of these bits to this address ends a frame.
    pub frame: Option<(u16, u8)>,
    pub frame_ended: bool,
    /// Input registers: bits that are held down read as 0.
    pub held: HashMap<u16, u8>,
    pub cycles: u64,
    wait_for_line: bool,
    timer_start: u64,
    timer_value: u8,
    timer_step: u64,
}

impl Machine {
    pub fn new(kind: Kind) -> Machine {
        Machine {
            kind,
            memory: vec![0; 0x10000],
            rom: Vec::new(),
            serial: None,
            arriving: VecDeque::new(),
            sent: Vec::new(),
            polls: 0,
            frame: None,
            frame_ended: false,
            held: HashMap::new(),
            cycles: 0,
            wait_for_line: false,
            timer_start: 0,
            timer_value: 0,
            timer_step: 1024,
        }
    }

    pub fn load(&mut self, at: u16, data: &[u8]) -> Result<(), String> {
        let end = usize::from(at) + data.len();
        let to = self.memory.get_mut(usize::from(at)..end);
        to.ok_or("the file does not fit into memory")?
            .copy_from_slice(data);
        Ok(())
    }

    /// The cartridge of an Atari. A ROM below 4 KB repeats to fill it.
    pub fn insert(&mut self, rom: Vec<u8>) -> Result<(), String> {
        if !rom.len().is_power_of_two() || rom.len() > 0x1000 {
            return Err("a cartridge needs 1, 2 or 4 KB, or a smaller power of two".into());
        }
        self.rom = rom;
        Ok(())
    }

    /// Memory as it is, without the effects of reading a device.
    pub fn peek(&self, at: u16) -> u8 {
        match self.kind {
            Kind::Flat => self.memory[usize::from(at)],
            Kind::Atari2600 => self.memory[usize::from(at & 0xFF)],
        }
    }

    /// Changes memory between two lines, as with a machine's monitor program.
    pub fn poke(&mut self, at: u16, value: u8) {
        match self.kind {
            Kind::Flat => self.memory[usize::from(at)] = value,
            Kind::Atari2600 => self.memory[usize::from(at & 0xFF)] = value,
        }
    }

    /// The end of one instruction.
    pub fn pass(&mut self, cycles: u32) {
        self.cycles += u64::from(cycles);
        if std::mem::take(&mut self.wait_for_line) {
            self.cycles = self.cycles.next_multiple_of(LINE);
        }
    }

    fn timer(&self) -> u8 {
        let passed = self.cycles - self.timer_start;
        let run_out = u64::from(self.timer_value) * self.timer_step;
        if passed < run_out {
            (u64::from(self.timer_value) - 1 - passed / self.timer_step) as u8
        } else {
            // Once below zero it counts every cycle.
            0xFF - (passed - run_out) as u8
        }
    }

    fn input(&self, register: u16, idle: u8) -> u8 {
        idle & !self.held.get(&register).copied().unwrap_or(0)
    }

    fn ended(&mut self, at: u16, value: u8) {
        if let Some((frame, mask)) = self.frame {
            self.frame_ended |= at == frame && value & mask != 0;
        }
    }
}

impl Bus for Machine {
    fn read(&mut self, at: u16) -> u8 {
        if self.kind == Kind::Atari2600 {
            // The processor of the Atari has 13 address lines.
            let at = at & 0x1FFF;
            return if at & 0x1000 != 0 {
                let size = self.rom.len().max(1);
                self.rom.get(usize::from(at) % size).copied().unwrap_or(0)
            } else if at & 0x80 == 0 {
                self.input(at & 0x0F, 0xFF)
            } else if at & 0x200 == 0 {
                self.memory[usize::from(at & 0xFF)]
            } else if at & 0x05 == 0x04 {
                self.timer()
            } else {
                self.input(0x280 | at & 0x07, 0xFF)
            };
        }
        if let Some(serial) = self.serial {
            if at == serial.status {
                self.polls = self.polls.saturating_add(1);
                let ready = if self.arriving.is_empty() {
                    0
                } else {
                    serial.ready
                };
                return serial.empty | ready;
            }
            if at == serial.data {
                self.polls = 0;
                return self.arriving.pop_front().unwrap_or(0);
            }
        }
        self.memory[usize::from(at)]
    }

    fn write(&mut self, at: u16, value: u8) {
        if self.kind == Kind::Atari2600 {
            let at = at & 0x1FFF;
            if at & 0x1000 != 0 {
            } else if at & 0x80 == 0 {
                self.wait_for_line |= at & 0x3F == 0x02;
                self.ended(at & 0x3F, value);
            } else if at & 0x200 == 0 {
                self.memory[usize::from(at & 0xFF)] = value;
            } else if at & 0x14 == 0x14 {
                self.timer_step = [1, 8, 64, 1024][usize::from(at & 3)];
                self.timer_value = value;
                self.timer_start = self.cycles;
            }
            return;
        }
        if self.serial.is_some_and(|serial| at == serial.data) {
            self.polls = 0;
            self.sent.push(value);
            return;
        }
        self.ended(at, value);
        self.memory[usize::from(at)] = value;
    }
}
