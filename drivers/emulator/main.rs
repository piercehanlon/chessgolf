//! Runs one machine program. Lines on standard input become keys, and what the
//! program shows becomes lines on standard output. It knows no chess.
//!
//! The same input gives the same output: the machine runs only between two
//! lines of input, and nothing it sees depends on the host's clock.
#![forbid(unsafe_code)]

mod console;
mod cpu;
mod machine;
mod mos6502;
mod options;
mod step_test;

use std::io::{BufRead, Write};

use console::Console;
use cpu::Cpu;
use machine::{Kind, Machine, Serial};
use mos6502::Mos6502;
use options::{hex, Options};

/// `data=..,status=..,ready=..,empty=..`, all in hex.
fn serial(spec: &str) -> Result<Serial, String> {
    let value = |name: &str| {
        spec.split(',')
            .find_map(|item| item.strip_prefix(name)?.strip_prefix('='))
            .ok_or_else(|| format!("--serial has no '{name}'"))
            .and_then(hex)
    };
    Ok(Serial {
        data: value("data")?,
        status: value("status")?,
        ready: value("ready")? as u8,
        empty: value("empty")? as u8,
    })
}

fn read_file(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn set_up(options: &Options) -> Result<(Mos6502, Machine), String> {
    let cpu = match options.get("cpu").unwrap_or("6502") {
        "6502" => false,
        "65c02" => true,
        other => return Err(format!("unknown processor: {other}")),
    };
    let mut cpu = Mos6502::new(cpu);
    let kind = match options.get("machine").unwrap_or("flat") {
        "flat" => Kind::Flat,
        "atari2600" => Kind::Atari2600,
        other => return Err(format!("unknown machine: {other}")),
    };
    let mut machine = Machine::new(kind);
    for spec in options.all("load") {
        let (at, path) = spec.split_once('=').ok_or("--load needs address=file")?;
        machine.load(hex(at)?, &read_file(path)?)?;
    }
    if let Some(path) = options.get("rom") {
        machine.insert(read_file(path)?)?;
    }
    if let Some(spec) = options.get("serial") {
        machine.serial = Some(serial(spec)?);
    }
    if let Some(spec) = options.get("frame") {
        let (at, mask) = spec.split_once(':').ok_or("--frame needs address:mask")?;
        machine.frame = Some((hex(at)?, hex(mask)? as u8));
    }
    let start = match options.get("start") {
        Some(text) => hex(text)?,
        // The reset vector.
        None => u16::from_le_bytes([
            cpu::Bus::read(&mut machine, 0xFFFC),
            cpu::Bus::read(&mut machine, 0xFFFD),
        ]),
    };
    cpu.jump(start);
    Ok((cpu, machine))
}

fn run(options: &Options) -> Result<(), String> {
    let (mut cpu, mut machine) = set_up(options)?;
    let mut console = Console::new(options)?;
    let clock = options.number("clock", 1_000_000)?;
    // A program that asks for nothing for this many cycles has run away.
    let limit = options.number("limit", 20_000_000_000)?;
    let out = |e: std::io::Error| format!("cannot write: {e}");
    let mut input = std::io::stdin().lock();
    console
        .say(&format!(
            "emulator: {} at {clock} Hz machine time, run as fast as the host allows",
            options.get("cpu").unwrap_or("6502")
        ))
        .map_err(out)?;
    let mut asked_at = 0;
    loop {
        let cycles = match cpu.step(&mut machine) {
            Ok(cycles) => cycles,
            Err(why) => {
                console.out.flush().map_err(out)?;
                return Err(why);
            }
        };
        machine.pass(cycles);
        if !machine.sent.is_empty() {
            let sent = std::mem::take(&mut machine.sent);
            console.sent(&sent).map_err(out)?;
        }
        let mut waits = machine.polls >= 2 && machine.arriving.is_empty();
        if std::mem::take(&mut machine.frame_ended) {
            waits |= console.frame(&mut machine).map_err(out)?;
        }
        if waits {
            asked_at = machine.cycles;
            machine.polls = 0;
            if console.due(&mut machine) {
                continue;
            }
            console
                .say(&format!("emulator: cycles {}", machine.cycles))
                .map_err(out)?;
            let mut line = String::new();
            if input.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                return Ok(());
            }
            console.typed(&mut machine, line.trim()).map_err(out)?;
        } else if machine.cycles - asked_at > limit {
            return Err(format!("no input was asked for in {limit} cycles"));
        }
    }
}

fn main() {
    let done = Options::read(std::env::args().skip(1)).and_then(|options| {
        if options.get("step-test").is_some() {
            step_test::run()
        } else {
            run(&options)
        }
    });
    if let Err(why) = done {
        println!("\nemulator: {why}");
        std::process::exit(1);
    }
}
