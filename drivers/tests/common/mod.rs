//! Runs the driver and plays the part of the marker.

// Each test program uses only part of this.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

pub fn scratch(name: &str) -> PathBuf {
    let folder =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// The lines that end a turn.
pub const ENDS: [&str; 4] = [
    "bestmove",
    "info string fault",
    "info string limit",
    "info string change",
];

pub struct Marker {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
    pub seen: Vec<String>,
}

impl Marker {
    pub fn start(engine: &str, dir: &Path, extra: &[&str]) -> Marker {
        Marker::start_in(None, engine, dir, extra)
    }

    /// With `tools` as the folder of the tools that engine files name.
    pub fn start_with_tools(tools: &Path, engine: &str, dir: &Path, extra: &[&str]) -> Marker {
        let variables = [("CHESSGOLF_TOOLS", tools)];
        Marker::spawn(&variables, engine, dir, extra)
    }

    /// With `temporary` as the folder that the driver makes its copies in.
    pub fn start_in(temporary: Option<&Path>, engine: &str, dir: &Path, extra: &[&str]) -> Marker {
        let variables: Vec<_> = temporary.map(|t| ("TMPDIR", t)).into_iter().collect();
        Marker::spawn(&variables, engine, dir, extra)
    }

    fn spawn(variables: &[(&str, &Path)], engine: &str, dir: &Path, extra: &[&str]) -> Marker {
        static NUMBER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let number = NUMBER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let file = scratch("engines").join(format!("{number}.engine"));
        std::fs::write(&file, engine).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_driver"));
        command.envs(variables.iter().copied());
        let mut child = command
            .arg(&file)
            .arg("--dir")
            .arg(dir)
            .args(extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in output.split(b'\n') {
                let Ok(line) = line else { break };
                let line = String::from_utf8_lossy(&line).into_owned();
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Marker {
            child,
            input: Some(input),
            lines,
            seen: Vec::new(),
        }
    }

    pub fn send(&mut self, line: &str) {
        writeln!(self.input.as_mut().unwrap(), "{line}").unwrap();
    }

    /// The first line from the driver that starts with one of these.
    pub fn find(&mut self, starts: &[&str], seconds: u64) -> Option<String> {
        let end = Instant::now() + Duration::from_secs(seconds);
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left).ok()?;
            self.seen.push(line.clone());
            if starts.iter().any(|s| line.starts_with(s)) {
                return Some(line);
            }
        }
    }

    pub fn expect(&mut self, start: &str) -> String {
        let found = self.find(&[start], 20);
        found.unwrap_or_else(|| panic!("no '{start}' line; saw {:#?}", self.tail()))
    }

    /// The next line that ends a turn.
    pub fn turn(&mut self) -> String {
        let found = self.find(&ENDS, 20);
        found.unwrap_or_else(|| panic!("the turn did not end; saw {:#?}", self.tail()))
    }

    pub fn tail(&self) -> &[String] {
        &self.seen[self.seen.len().saturating_sub(30)..]
    }

    pub fn has(&self, line: &str) -> bool {
        self.seen.iter().any(|l| l == line)
    }

    /// Ends the driver's input and waits for it to leave.
    pub fn close_input(mut self) {
        drop(self.input.take());
        self.wait();
    }

    fn wait(&mut self) {
        let end = Instant::now() + Duration::from_secs(10);
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < end, "the driver did not leave");
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Sends `quit` and checks that the driver leaves.
    pub fn quit(mut self) {
        self.send("quit");
        self.wait();
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
