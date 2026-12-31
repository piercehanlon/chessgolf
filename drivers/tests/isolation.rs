//! What a build or a run can and cannot reach through isolate.sh.

mod common;

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use common::scratch;

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("isolate.sh")
}

fn isolate(dir: &Path, options: &[&str], code: &str) -> Command {
    let mut command = Command::new("bash");
    command.arg(script()).arg("--dir").arg(dir).args(options);
    command.args(["--", "sh", "-c", code]);
    command
}

fn run(dir: &Path, options: &[&str], code: &str) -> Output {
    isolate(dir, options, code).output().unwrap()
}

fn ok(dir: &Path, code: &str) -> String {
    let out = run(dir, &[], code);
    assert!(out.status.success(), "{code}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Whether a process whose command line holds `mark` is running.
fn running(mark: &str) -> bool {
    std::fs::read_dir("/proc").unwrap().flatten().any(|entry| {
        std::fs::read(entry.path().join("cmdline"))
            .is_ok_and(|c| String::from_utf8_lossy(&c).split('\0').any(|a| a == mark))
    })
}

fn wait_until(what: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if what() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn has_no_network() {
    let dir = scratch("network");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let code = format!(
        "python3 -I -c 'import socket; socket.create_connection((\"127.0.0.1\", {port}), 2)'"
    );
    assert!(!run(&dir, &[], &code).status.success());
    let interfaces = ok(&dir, "tail -n +3 /proc/net/dev | cut -d: -f1 | tr -d ' '");
    assert_eq!(interfaces, "lo");
}

#[test]
fn sees_no_home_and_a_clean_environment() {
    let dir = scratch("home");
    assert_eq!(ok(&dir, "test -e /home && echo yes || echo no"), "no");
    assert_eq!(ok(&dir, "test -e /root && echo yes || echo no"), "no");
    assert_eq!(ok(&dir, "echo $HOME"), "/tmp");
    let out = isolate(&dir, &[], "env")
        .env("SECRET_MARK", "1")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&out.stdout).contains("SECRET_MARK"));
}

#[test]
fn sees_no_uncounted_libraries_or_other_programs() {
    let dir = scratch("libraries");
    // A package that is installed here and is not part of Python.
    let find = "import os, pkgutil\nfor m in pkgutil.iter_modules():\n    \
                path = getattr(m.module_finder, 'path', '')\n    \
                if path.endswith(('dist-packages', 'site-packages')) and m.ispkg \
                and not m.name.startswith('_'):\n        print(m.name); break";
    let found = Command::new("python3")
        .args(["-I", "-c", find])
        .output()
        .unwrap();
    let package = String::from_utf8_lossy(&found.stdout).trim().to_string();
    assert!(!package.is_empty(), "no package to try on this computer");
    let import = |name: &str| format!("python3 -I -c 'import {name}'");
    assert!(run(&dir, &[], &import("json")).status.success());
    let out = run(&dir, &[], &import(&package));
    assert!(!out.status.success(), "{package} was imported");
    assert_eq!(
        ok(
            &dir,
            "ls -A /usr/local /usr/games 2>/dev/null | grep -v :$ | grep . || true"
        ),
        ""
    );
    // A named folder is still shown.
    if Path::new("/usr/local/bin").is_dir() {
        let out = run(&dir, &["--ro", "/usr/local/bin"], "test -d /usr/local/bin");
        assert!(out.status.success(), "{out:?}");
    }
}

#[test]
fn writes_only_in_its_folder_and_its_own_tmp() {
    let dir = scratch("write");
    ok(
        &dir,
        "echo here > /engine/file && echo there > /tmp/private",
    );
    assert!(dir.join("file").exists());
    assert!(!Path::new("/tmp/private").exists());
    for place in ["/file", "/usr/file", "/etc/file", "/dev/shm/file"] {
        let out = run(&dir, &[], &format!("echo x > {place}"));
        assert!(!out.status.success(), "{place} was writable");
    }
}

#[test]
fn an_extra_folder_is_read_only() {
    let (dir, other) = (scratch("extra"), scratch("extra-ro"));
    std::fs::write(other.join("data"), "seen").unwrap();
    let option = other.to_str().unwrap();
    let out = run(&dir, &["--ro", option], &format!("cat '{option}/data'"));
    assert_eq!(out.stdout, b"seen", "{out:?}");
    let out = run(&dir, &["--ro", option], &format!("echo x > '{option}/new'"));
    assert!(!out.status.success());
}

#[test]
fn limits_hold() {
    let dir = scratch("limits");
    let memory = "python3 -I -c 'bytearray(400 << 20)'";
    assert!(run(&dir, &["--memory", "1024"], memory).status.success());
    assert!(!run(&dir, &["--memory", "256"], memory).status.success());
    let threads = "python3 -I -c 'import threading, time\n\
                   for _ in range(40): threading.Thread(target=time.sleep, args=(1,)).start()'";
    // Each thread reserves address space, so lift that limit for this part.
    let out = run(&dir, &["--memory", "0", "--processes", "100"], threads);
    assert!(out.status.success(), "{out:?}");
    let out = run(&dir, &["--memory", "0", "--processes", "16"], threads);
    assert!(String::from_utf8_lossy(&out.stderr).contains("can't start new thread"));
    let big = "head -c 3000000 /dev/zero > /engine/big";
    assert!(!run(&dir, &["--file-size", "1"], big).status.success());
    assert!(dir.join("big").metadata().unwrap().len() <= 1 << 20);
    assert_eq!(ok(&dir, "ulimit -c"), "0");
}

#[test]
fn stops_at_the_timeout() {
    let dir = scratch("timeout");
    let start = Instant::now();
    let out = run(&dir, &["--timeout", "1"], "sleep 30");
    assert!(!out.status.success());
    assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn the_timeout_stops_a_program_that_ignores_term_and_is_the_only_command() {
    let dir = scratch("stubborn");
    let mark = format!("43.{}", std::process::id());
    let code = format!(
        "exec python3 -I -c 'import signal, time; signal.signal(signal.SIGTERM, signal.SIG_IGN); time.sleep(60)' {mark}"
    );
    let start = Instant::now();
    let out = run(&dir, &["--timeout", "1"], &code);
    assert!(!out.status.success());
    assert!(start.elapsed() < Duration::from_secs(10));
    assert!(wait_until(|| !running(&mark)), "it is still running");
}

#[test]
fn everything_stops_when_the_program_that_started_the_sandbox_dies() {
    let dir = scratch("orphaned");
    let mark = format!("44.{}", std::process::id());
    // A shell starts the sandbox, as the driver does, and is then killed.
    let mut parent = Command::new("sh")
        .args(["-c", "bash \"$0\" --dir \"$1\" -- sleep \"$2\" & wait"])
        .arg(script())
        .arg(&dir)
        .arg(&mark)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    // The shell's own command line holds the mark too, so look for the sleep
    // inside: the shell must not be killed before the sandbox is up.
    let inside = format!("sleep\0{mark}\0");
    let sleeps = || {
        std::fs::read_dir("/proc").unwrap().flatten().any(|entry| {
            std::fs::read(entry.path().join("cmdline")).is_ok_and(|c| c == inside.as_bytes())
        })
    };
    assert!(wait_until(sleeps));
    parent.kill().unwrap();
    parent.wait().unwrap();
    assert!(wait_until(|| !sleeps()), "the child is still running");
}

#[test]
fn children_do_not_outlive_the_command() {
    let dir = scratch("children");
    let mark = format!("41.{}", std::process::id());
    let code = format!("setsid sleep {mark} >/dev/null 2>&1 & sleep 0.2");
    ok(&dir, &code);
    assert!(wait_until(|| !running(&mark)), "the child is still running");
}

#[test]
fn killing_the_sandbox_kills_everything_inside() {
    let dir = scratch("killed");
    let mark = format!("42.{}", std::process::id());
    let code = format!("sleep {mark} & wait");
    let mut child = isolate(&dir, &[], &code)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    assert!(wait_until(|| running(&mark)));
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(wait_until(|| !running(&mark)), "the child is still running");
}
