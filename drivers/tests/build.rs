//! build.py refuses without a safety record, and unpacks safely.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::scratch;

/// Writes an archive folder, a source list and an engine file for one tarball.
const SETUP: &str = r##"
import hashlib, io, json, sys, tarfile
from pathlib import Path

root, how, engine = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
(root / "archive").mkdir(parents=True)
(root / "checks").mkdir()
saved = root / "archive" / "fake.tar.gz"
# Three scripts. The others are in a comment, a style and an attribute, where a
# browser finds no script. A script ends at its first end tag, even in a string
# or a comment, except after "<!--<script" inside it.
PAGE = (b'<!DOCTYPE html>\r\n<!-- <script>no()</script> -->\r\n'
        b'<style>p::after{content:"<script>"}</style>\r\n<p title="<script>">\r\n'
        b'<SCRIPT>\r\nvar a = "<\\/script>"; // end\r\nb()\r\n</SCRIPT>\r\n'
        b'<Script type="a>b">\r\nc("x"); // </script >\r\n'
        b"<script>var s='<!--<script></script>';d()</script>\r\n")
with tarfile.open(saved, "w:gz") as tar:
    def add(name, data=b"", **fields):
        item = tarfile.TarInfo(name)
        item.size = len(data)
        for key, value in fields.items():
            setattr(item, key, value)
        tar.addfile(item, io.BytesIO(data))

    add("top/source.c", b"int a; // a comment that does not count\n")
    add("top/sub/more.c", b"int b;\n")
    add("top/helper.h", b"int c;\n")
    add("top/main.py", b"import helper  # not counted\n")
    add("top/helper.py", b"x = 1\n")
    add("top/bundled", b"\x7fELF\0\0", mode=0o755)
    add("top/script", b"#!/bin/sh\n", mode=0o755)
    add("top/page.html", PAGE)
    add("top/loads.html", b'<script SRC="./js/engine.js"></script><script src=js/show.js></script>\n')
    add("top/js/engine.js", b"e()\n")
    add("top/js/show.js", b"show()\n")
    add("top/open.html", b"<script>a()")
    add("top/svg.html", b"<svg><script>a()</script></svg>")
    if how == "absolute":
        add("/outside", b"x")
    if how == "parent":
        add("top/../../outside", b"x")
    if how == "link":
        add("top/out", type=tarfile.SYMTYPE, linkname="../../outside")
    if how == "device":
        add("top/null", type=tarfile.CHRTYPE, devmajor=1, devminor=3)
digest = hashlib.sha256(saved.read_bytes()).hexdigest()
downloads = {"fake": {"file": "fake.tar.gz", "sha256": digest}}
(root / "sources.json").write_text(json.dumps({"downloads": downloads}))
(root / "families").mkdir()
family = sys.argv[4] if len(sys.argv) > 4 else ""
if family:
    (root / "families" / "lang.family").write_text(f"format = 1\nname = lang\ntitle = Lang\n{family}\n")
(root / "fake.engine").write_text(
    f"format = 1\nname = fake\nsource = fake\nsha256 = {digest}\n{engine}\n"
)
record = {"no-record": None, "other-checksum": ("0" * 64, "may run"),
          "may-not": (digest, "may not run")}.get(how, (digest, "may run"))
if record:
    (root / "checks" / "fake.md").write_text(f"sha256 {record[0]}\nResult: {record[1]}\n")
"##;

/// A compiled engine: the program is made from the two counted files.
const COMPILED: &str = "count = source.c\ncount = sub/more.c\n\
    build = cat source.c sub/more.c | tr a-z A-Z > program\nkeep = program";

fn command(root: &Path) -> Command {
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("build.py"))
        .arg(root.join("fake.engine"))
        .arg("--archive")
        .arg(root.join("archive"))
        .arg("--out")
        .arg(root.join("out"))
        .arg("--sources")
        .arg(root.join("sources.json"))
        .arg("--checks")
        .arg(root.join("checks"))
        // Where the family files are looked for.
        .env("CHESSGOLF_DRIVERS", root);
    command
}

fn setup(name: &str, how: &str, engine: &str) -> PathBuf {
    setup_in(name, how, engine, "")
}

/// With `family` as the lines of `families/lang.family`.
fn setup_in(name: &str, how: &str, engine: &str, family: &str) -> PathBuf {
    let root = scratch(&format!("build-{name}"));
    let done = Command::new("python3")
        .args(["-I", "-c", SETUP])
        .arg(&root)
        .arg(how)
        .arg(engine)
        .arg(family)
        .status()
        .unwrap();
    assert!(done.success());
    root
}

fn build(name: &str, how: &str, engine: &str) -> (PathBuf, Output) {
    let root = setup(name, how, engine);
    let out = command(&root).output().unwrap();
    (root, out)
}

/// The build is refused for this reason, and no run folder is left.
fn refused(name: &str, engine: &str, why: &str) {
    let (root, out) = build(name, "good", engine);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{name}: {out:?}");
    assert!(error.contains("refused:"), "{name}: {error}");
    assert!(error.contains(why), "{name}: {error}");
    assert!(!root.join("out").exists(), "{name}");
}

/// The files under a folder, by name.
fn files(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            found.extend(files(&entry.path()).iter().map(|f| format!("{name}/{f}")));
        } else {
            found.push(name);
        }
    }
    found.sort();
    found
}

fn record(root: &Path) -> String {
    std::fs::read_to_string(root.join("out.json")).unwrap()
}

#[test]
fn the_run_folder_holds_only_what_was_built() {
    let (root, out) = build("compiled", "good", COMPILED);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["program"]);
    assert_eq!(
        files(&root.join("out.build")),
        ["program", "source.c", "sub/more.c"]
    );
}

#[test]
fn the_size_comes_from_the_list() {
    let (root, out) = build("size", "good", COMPILED);
    assert!(out.status.success(), "{out:?}");
    // "int a;\n" and "int b;\n": no comment, and nothing that was not listed.
    let check = "import json,sys; d=json.load(open(sys.argv[1])); \
        assert d['format'] == 1 and d['size'] == 14, d; \
        assert [(f['file'], f['size']) for f in d['files']] == \
        [('source.c', 7), ('sub/more.c', 7)], d; \
        assert all(len(f['sha256']) == 64 for f in d['files'] + d['keep']), d; \
        assert d['keep'][0]['file'] == 'program' and d['keep'][0]['from'] == 'build', d; \
        assert d['build'][0].startswith('cat ') and d['compiler'] == '', d";
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn a_needed_file_that_was_not_counted_is_missing() {
    refused(
        "uncounted-build",
        "count = source.c\nbuild = cat source.c helper.h > program\nkeep = program",
        "the build command failed",
    );
    // A script starts only with what is kept, so the import fails.
    let (root, out) = build("uncounted-run", "good", "count = main.py\nkeep = main.py");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["main.py"]);
    let run = Command::new("python3")
        .arg("-B")
        .arg(root.join("out/main.py"))
        .output()
        .unwrap();
    assert!(!run.status.success(), "{run:?}");
}

#[test]
fn an_uncounted_file_may_not_be_kept() {
    let engine = "count = main.py\nextra = helper.py\nkeep = main.py\nkeep = helper.py";
    refused("extra", engine, "both 'extra' and 'keep'");
}

#[test]
fn settings_add_their_bytes_to_the_size() {
    let engine = format!("{COMPILED}\nsetting = -DPIECES=x\nsetting = -u");
    let (root, out) = build("setting", "good", &engine);
    assert!(out.status.success(), "{out:?}");
    let check = "import json,sys; d=json.load(open(sys.argv[1])); \
        assert d['settings'] == [{'text': '-DPIECES=x', 'size': 10}, \
        {'text': '-u', 'size': 2}], d; assert d['size'] == 14 + 12, d";
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn options_that_nobody_declared_are_refused() {
    let base = "count = source.c\ncount = main.py\nkeep = main.py\nkeep = source.c";
    for (name, line, option) in [
        ("define", "run = gcc -O2 -DPIECES=1 source.c", "-DPIECES=1"),
        (
            "include",
            "build = true && gcc -include helper.h source.c",
            "-include",
        ),
        ("code", "run = python3 -c 'print(1)'", "-c"),
        ("expression", "run = stdbuf -o0 sed -e s/a/b/ main.py", "-e"),
        ("cfg", "build = rustc --cfg big source.c", "--cfg"),
        (
            "linker",
            "build = gcc -Wl,--wrap=x source.c",
            "-Wl,--wrap=x",
        ),
    ] {
        refused(
            &format!("option-{name}"),
            &format!("{base}\n{line}"),
            &format!("option '{option}'"),
        );
    }
    let harmless = "build = true; : gcc -O3 -w -Wall -std=gnu89 -march=native -s -lm -o x\n\
        build = true; : rustc -O -C opt-level=3 --edition 2021 --crate-name x\n\
        build = true; : gcc -DPIECES=1\nsetting = -DPIECES=1\n\
        run = stdbuf -i0 -o0 sed -f main.py\nrun = python3 -u -B main.py";
    let engine = format!("count = main.py\nkeep = main.py\n{harmless}");
    // Built, the script would have to be made by the build, so keep nothing of the download.
    let engine = engine
        .replace("keep = main.py", "keep = x")
        .replace("build = true; : gcc -O3", "build = echo > x; : gcc -O3");
    let (_, out) = build("option-harmless", "good", &engine);
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn a_program_from_the_download_is_refused() {
    let build = "build = cp source.c program\n";
    for (name, engine, why) in [
        (
            "bundled-kept",
            "count = source.c\nbuild = true\nkeep = bundled",
            "not counted",
        ),
        (
            "bundled-extra",
            "count = source.c\nextra = bundled\nkeep = source.c",
            "may not be used",
        ),
        (
            "kept-uncounted",
            "count = main.py\nkeep = main.py\nkeep = script",
            "not counted",
        ),
        (
            "copied",
            "count = source.c\nbuild = cp source.c program\nkeep = program",
            "a copy from the download",
        ),
        (
            "link",
            "count = source.c\nbuild = ln -s /etc/hostname program\nkeep = program",
            "no plain file",
        ),
    ] {
        refused(name, engine, why);
    }
    refused(
        "source-kept",
        &format!("count = source.c\n{build}keep = source.c"),
        "may not keep its source",
    );
}

#[test]
fn refuses_bad_lists() {
    for (name, engine, why) in [
        (
            "absolute",
            "count = /source.c\nkeep = /source.c",
            "unsafe name",
        ),
        (
            "parent",
            "count = source.c\nbuild = true\nkeep = ../program",
            "unsafe name",
        ),
        ("dot", "count = ./source.c\nkeep = source.c", "unsafe name"),
        (
            "missing",
            "count = absent.c\nkeep = absent.c",
            "not a file in the download",
        ),
        ("no-count", "keep = source.c", "needs 'count'"),
        (
            "whole-page",
            "count = page.html\nkeep = page.html",
            "use 'script' lines",
        ),
        (
            "whole-htm",
            "count = a/b.HTM\nkeep = a/b.HTM",
            "use 'script' lines",
        ),
        (
            "whole-xhtml",
            "count = b.xhtml\nkeep = b.xhtml",
            "use 'script' lines",
        ),
        (
            "unkept",
            "count = main.py\ncount = helper.py\nkeep = main.py",
            "not kept",
        ),
        (
            "unlisted",
            "count = source.c\nbuild = true\nkeep = helper.h",
            "not counted",
        ),
        (
            "unknown-kind",
            "count = script\nkeep = script",
            "cannot count",
        ),
    ] {
        refused(name, engine, why);
    }
}

#[test]
fn refuses_a_run_folder_that_exists() {
    let root = setup("exists", "good", COMPILED);
    std::fs::create_dir(root.join("out")).unwrap();
    let out = command(&root).output().unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && error.contains("already exists"),
        "{error}"
    );
    assert!(!root.join("out.build").exists() && !root.join("out.json").exists());
}

#[test]
fn refuses_without_a_matching_record() {
    for how in ["no-record", "other-checksum", "may-not"] {
        let (root, out) = build(how, how, COMPILED);
        assert!(!out.status.success(), "{how}");
        assert!(!root.join("out.build").exists(), "{how}");
    }
}

#[test]
fn refuses_unsafe_archives() {
    for how in ["absolute", "parent", "link", "device"] {
        let (root, out) = build(&format!("archive-{how}"), how, COMPILED);
        assert!(!out.status.success(), "{how}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.starts_with("refused:"), "{how}: {error}");
        assert!(!root.join("outside").exists(), "{how}");
    }
}

/// Scripts 1 and 3 of the page count, and script 2 does not.
const PAGE: &str = "script = page.html 1\n# It only shows the board.\n\
    other-script = page.html 2\nscript = page.html 3\nkeep = page.html";

#[test]
fn only_the_named_scripts_of_a_page_count() {
    let (root, out) = build("page", "good", PAGE);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["page.html"]);
    // 27 bytes without the comment, with each CR LF as one, and 33 bytes.
    let check = r#"
import hashlib, json, sys
from pathlib import Path
d = json.load(open(sys.argv[1]))
page = (Path(sys.argv[2]) / "page.html").read_bytes()
assert [(f["file"], f["size"]) for f in d["files"]] == [
    ("page.html#script-1", 27), ("page.html#script-3", 33)], d
assert d["size"] == 60, d
first = b'\r\nvar a = "<\\/script>"; // end\r\nb()\r\n'
assert first in page and d["files"][0]["sha256"] == hashlib.sha256(first).hexdigest(), d
assert d["keep"] == [{"file": "page.html", "from": "count",
                      "sha256": hashlib.sha256(page).hexdigest()}], d
"#;
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .arg(root.join("out"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn a_script_in_a_file_of_its_own_is_counted_or_named() {
    let engine = "count = js/engine.js\n# It only shows the board.\n\
        other-script = loads.html 2\nkeep = loads.html\nkeep = js/engine.js\nkeep = js/show.js";
    let (root, out) = build("own-file", "good", engine);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        files(&root.join("out")),
        ["js/engine.js", "js/show.js", "loads.html"]
    );
    assert!(record(&root).contains("\"from\": \"other\""));
    assert!(record(&root).contains("\"size\": 4,"));
}

#[test]
fn refuses_a_page_that_is_not_fully_named() {
    let two = "other-script = page.html 2";
    let why = "# Why.\n";
    for (name, engine, message) in [
        (
            "unnamed",
            "script = page.html 1\nkeep = page.html".into(),
            "script 2 of page.html is not named",
        ),
        (
            "no-such",
            format!("{PAGE}\nscript = page.html 4"),
            "no script 4",
        ),
        ("zero", format!("{PAGE}\nscript = page.html 0"), "number"),
        (
            "twice",
            format!("{PAGE}\nscript = page.html 1"),
            "named twice",
        ),
        (
            "both",
            format!("{PAGE}\n{why}other-script = page.html 1"),
            "named twice",
        ),
        (
            "counted",
            format!("{PAGE}\ncount = page.html"),
            "cannot have both",
        ),
        (
            "unkept",
            format!("{PAGE}\n").replace("keep = page.html", "keep = loads.html"),
            "not kept",
        ),
        (
            "no-reason",
            PAGE.replace("# It only shows the board.\n", ""),
            "reason",
        ),
        (
            "nothing",
            format!("{why}{two}\nkeep = page.html"),
            "needs 'count' or 'script'",
        ),
        (
            "src",
            format!(
                "count = js/engine.js\n{why}other-script = loads.html 1\n\
                     keep = loads.html\nkeep = js/engine.js"
            ),
            "script 2 of loads.html is not named",
        ),
        (
            "src-numbered",
            "script = loads.html 1\nkeep = loads.html".into(),
            "list the file under 'count'",
        ),
        (
            "open",
            "script = open.html 1\nkeep = open.html".into(),
            "does not end",
        ),
        (
            "svg",
            "script = svg.html 1\nkeep = svg.html".into(),
            "inside <svg>",
        ),
    ] {
        refused(&format!("page-{name}"), &engine, message);
    }
}

#[test]
fn a_family_fills_in_what_the_engine_file_leaves_out() {
    // The family's build line is replaced by the engine's two.
    let engine = "family = lang\ncount = source.c\nbuild = cp source.c step\n\
        build = tr a-z A-Z < step > program";
    let family = "build = false\nkeep-it = no\nmemory = 7";
    let root = setup_in(
        "family",
        "good",
        &format!("{engine}\nkeep = program"),
        family,
    );
    let out = command(&root).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let check = r#"
import hashlib, json, sys
from pathlib import Path
root = Path(sys.argv[1])
d = json.loads((root / "out.json").read_text())
sha = lambda p: hashlib.sha256((root / p).read_bytes()).hexdigest()
assert d["family"] == {"name": "lang", "sha256": sha("families/lang.family")}, d
assert d["engine_file_sha256"] == sha("fake.engine"), d
assert d["build"] == ["cp source.c step", "tr a-z A-Z < step > program"], d
"#;
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(&root)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));

    // The family's build line, where the engine has none.
    let engine = "family = lang\ncount = source.c\nkeep = program";
    let root = setup_in(
        "family-build",
        "good",
        engine,
        "build = cat source.c > program; echo >> program",
    );
    let out = command(&root).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(record(&root).contains("cat source.c > program"));
}

#[test]
fn a_record_without_a_family_names_none() {
    let (root, out) = build("no-family", "good", COMPILED);
    assert!(out.status.success(), "{out:?}");
    assert!(record(&root).contains("\"engine_file_sha256\""));
    assert!(!record(&root).contains("\"family\""));
}

#[test]
fn an_option_in_a_family_line_needs_a_setting_line() {
    let engine = format!(
        "family = lang\n{}",
        COMPILED.replace("build = cat", "run = cat")
    );
    let root = setup_in(
        "family-option",
        "good",
        &engine,
        "build = gcc -DX=1 source.c",
    );
    let out = command(&root).output().unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("option '-DX=1'"), "{error}");
}

#[test]
fn refuses_families_that_may_not_be_used() {
    let engine = format!("family = lang\n{COMPILED}");
    let mut cases = vec![
        ("unknown", "family = other", "", "unknown family 'other'"),
        ("path", "family = ../lang", "memory = 1", "family name"),
        (
            "twice",
            "family = lang\nfamily = lang",
            "memory = 1",
            "only one 'family'",
        ),
        (
            "nested",
            "family = lang",
            "family = lang",
            "may not have 'family'",
        ),
    ];
    for key in [
        "source = x",
        "sha256 = x",
        "count = x",
        "data = x",
        "script = x 1",
        "# Why.\nother-script = x 1",
        "setting = x",
        "extra = x",
        "keep = x",
        "color = x",
        "say.draw = x",
        "score.draw = x",
        "sign.none = x",
        "more-source = x y",
        "# Why.\nshow = x",
        "# Why.\nfree-setting = -s",
        "reproduces = x y",
        "source-name = x.f",
        "uci.turned = black",
    ] {
        cases.push(("forbidden", "family = lang", key, "may not have"));
    }
    for (number, (name, line, family, why)) in cases.into_iter().enumerate() {
        let engine = engine.replace("family = lang", line);
        let root = setup_in(&format!("family-{name}-{number}"), "good", &engine, family);
        let out = command(&root).output().unwrap();
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{name}: {out:?}");
        assert!(error.contains(why), "{name} {family}: {error}");
        assert!(!root.join("out.build").exists(), "{name}");
    }
}

/// Adds two further saved files to the folder of `setup`: an archive with
/// `net/weights.nnue` and pictures, and a single file.
const MORE: &str = r##"
import hashlib, io, json, sys, tarfile
from pathlib import Path

root = Path(sys.argv[1])
def pack(name, members):
    with tarfile.open(root / "archive" / name, "w:gz") as tar:
        for path, data in members:
            item = tarfile.TarInfo(path)
            item.size = len(data)
            tar.addfile(item, io.BytesIO(data))

GIF = b"GIF89a\x01\x00"
pack("art.tar.gz", [("art/pawn.gif", GIF), ("art/code.gif", b"var a;"),
                    ("art/show.js", b"a()\n"), ("art/run.png", b"\x7fELF\0")])
pack("clash.tar.gz", [("x/source.c", b"int z;\n"), ("x/other", b"")])
(root / "archive" / "web__net-1.nnue").write_bytes(b"w\r\n//not a comment\x00")
# A network that starts with a block of zeros looks like an empty tar archive.
(root / "archive" / "web__net-2.bin").write_bytes(bytes(1024) + b"//x")
downloads = json.loads((root / "sources.json").read_text())["downloads"]
found = {}
for key, file in (("art", "art.tar.gz"), ("clash", "clash.tar.gz"),
                  ("https://example.org/n/net-1.nnue", "web__net-1.nnue"),
                  ("https://example.org/n/net-2.bin", "web__net-2.bin")):
    digest = hashlib.sha256((root / "archive" / file).read_bytes()).hexdigest()
    downloads[key] = {"file": file, "sha256": digest, "url": key}
    found[key] = digest
(root / "sources.json").write_text(json.dumps({"downloads": downloads}))
engine = (root / "fake.engine").read_text()
record = root / "checks" / "fake.md"
text = record.read_text()
for key, digest in found.items():
    engine = engine.replace(f"<{key.rsplit('/', 1)[-1]}>", digest)
    if key.rsplit("/", 1)[-1] in sys.argv[2:]:
        text += f"sha256 {digest}\n"
(root / "fake.engine").write_text(engine)
record.write_text(text)
"##;

fn with_more(name: &str, engine: &str, checked: &[&str]) -> (PathBuf, Output) {
    let root = setup(name, "good", engine);
    let done = Command::new("python3")
        .args(["-I", "-c", MORE])
        .arg(&root)
        .args(checked)
        .status()
        .unwrap();
    assert!(done.success());
    let out = command(&root).output().unwrap();
    (root, out)
}

const NET: &str = "more-source = https://example.org/n/net-1.nnue <net-1.nnue>";
const ART: &str = "more-source = art <art>\n# It only draws the pieces.\nshow = pawn.gif";
const CHECKED: [&str; 3] = ["art", "clash", "net-1.nnue"];

#[test]
fn more_saved_files_are_unpacked_counted_and_shown() {
    let engine = format!(
        "{NET}\n{ART}\n{}\ncount = net-1.nnue\nkeep = net-1.nnue",
        COMPILED.replace(
            "keep = program",
            "keep = program\nbuild = test ! -e pawn.gif"
        )
    );
    let (root, out) = with_more("more", &engine, &CHECKED);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        files(&root.join("out")),
        ["net-1.nnue", "pawn.gif", "program"]
    );
    // A data file counts whole, and a picture does not count.
    let check = r#"
import json, sys
d = json.load(open(sys.argv[1]))
assert [(f["file"], f["size"]) for f in d["files"]] == [
    ("source.c", 7), ("sub/more.c", 7), ("net-1.nnue", 19)], d
assert d["size"] == 33, d
assert {k["file"]: k["from"] for k in d["keep"]} == {
    "program": "build", "net-1.nnue": "count", "pawn.gif": "show"}, d
assert [s["source"] for s in d["sources"]] == [
    "fake", "https://example.org/n/net-1.nnue", "art"], d
assert d["sources"][0]["sha256"] == d["sha256"], d
"#;
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn a_named_data_file_counts_whole_and_a_saved_file_can_have_a_folder() {
    let engine = format!(
        "more-source = https://example.org/n/net-2.bin <net-2.bin>\n\
         more-source = clash <clash> lib/other\n{}\ncount = lib/other/source.c\n\
         data = net-2.bin\nkeep = net-2.bin",
        COMPILED.replace(
            "keep = program",
            "keep = program\nbuild = test -e lib/other/source.c"
        )
    );
    let (root, out) = with_more("data", &engine, &["clash", "net-2.bin"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["net-2.bin", "program"]);
    let check = r#"
import json, sys
d = json.load(open(sys.argv[1]))
assert [(f["file"], f["size"]) for f in d["files"]] == [
    ("source.c", 7), ("sub/more.c", 7), ("lib/other/source.c", 7), ("net-2.bin", 1027)], d
assert d["size"] == 1048, d
"#;
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn refuses_source_as_data_and_folders_outside() {
    refused(
        "data-source",
        "data = source.c\nkeep = source.c",
        "source code is never data",
    );
    refused(
        "data-twice",
        "count = main.py\ndata = main.py\nkeep = main.py",
        "both 'count' and 'data'",
    );
    let engine = "count = main.py\nkeep = main.py\nmore-source = art <art> ../up";
    let (_, out) = with_more("folder-outside", engine, &CHECKED);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("unsafe name"), "{error}");
}

#[test]
fn refuses_bad_further_files_and_pictures() {
    let base = "count = main.py\nkeep = main.py";
    for (number, (lines, why)) in [
        ("more-source = art <clash>", "checksum differs"),
        ("more-source = nowhere <art>", "is not in"),
        ("more-source = art", "needs a source and its checksum"),
        (
            "more-source = clash <clash>\ncount = source.c\nkeep = source.c",
            "two saved files",
        ),
        ("more-source = art <art>\nshow = pawn.gif", "reason"),
        (
            "more-source = art <art>\n# Why.\nshow = absent.gif",
            "not a file in the download",
        ),
        (
            "more-source = art <art>\n# Why.\nshow = show.js",
            "only a picture",
        ),
        (
            "more-source = art <art>\n# Why.\nshow = code.gif",
            "only a picture",
        ),
        (
            "more-source = art <art>\n# Why.\nshow = run.png",
            "may not be used",
        ),
        ("# Why.\nshow = main.py", "both"),
    ]
    .into_iter()
    .enumerate()
    {
        let engine = format!("{base}\n{lines}");
        let (root, out) = with_more(&format!("more-bad-{number}"), &engine, &CHECKED);
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{lines}: {out:?}");
        assert!(error.contains(why), "{lines}: {error}");
        assert!(!root.join("out").exists(), "{lines}");
    }
    // The safety record names every checksum.
    let engine = format!("{base}\n{NET}\ncount = net-1.nnue\nkeep = net-1.nnue");
    let (_, out) = with_more("more-unchecked", &engine, &["art"]);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(error.contains("does not name the checksum"), "{error}");
}

#[test]
fn build_py_merges_the_pilot_engines_as_they_were_before_families() {
    let check = r##"
import importlib.util, sys
from pathlib import Path
sys.dont_write_bytecode = True
home = Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("build", home / "build.py")
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)
text = (home / "tests/pilot-settings.txt").read_text(encoding="utf-8")
before = [line for line in text.splitlines() if not line.startswith("#")]
found = []
for name in dict.fromkeys(line.partition(":")[0] for line in before):
    values, family = build.read_engine(home / f"engines/{name}.engine", home / "families")
    assert family, name
    del values["family"]
    found += [f"{name}: {key} = {value}".rstrip() for key in sorted(values) for value in values[key]]
assert found == before, set(found) ^ set(before)
assert len({line.partition(":")[0] for line in found}) == 6
"##;
    let done = Command::new("python3")
        .args(["-I", "-c", check, env!("CARGO_MANIFEST_DIR")])
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
}

/// Builds with `ours/` as a host folder of the drivers, and `kits/kit-1.0` as a
/// tool. The drivers folder is the scratch folder itself, so the build runs with
/// the scripts of this crate and finds `families/` and `ours/` beside them.
fn with_host(name: &str, engine: &str) -> (PathBuf, Output) {
    let root = setup(name, "good", engine);
    std::fs::create_dir_all(root.join("ours/sub")).unwrap();
    std::fs::write(
        root.join("ours/make.sh"),
        "tr a-z A-Z < source.c > program\n",
    )
    .unwrap();
    std::fs::write(root.join("ours/sub/data"), "our data\n").unwrap();
    std::fs::create_dir_all(root.join("kits/kit-1.0/bin")).unwrap();
    std::fs::write(root.join("kits/kit-1.0/bin/mark"), "from the tool\n").unwrap();
    let out = command(&root)
        .env("CHESSGOLF_TOOLS", root.join("kits"))
        .output()
        .unwrap();
    (root, out)
}

#[test]
fn a_host_folder_is_copied_listed_and_not_counted() {
    let engine = "host = ours\ncount = source.c\nbuild = sh host/make.sh\n\
        keep = program\nkeep = host/sub/data";
    let (root, out) = with_host("host", engine);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["host/sub/data", "program"]);
    let check = r#"
import hashlib, json, sys
from pathlib import Path
root = Path(sys.argv[1])
d = json.loads((root / "out.json").read_text())
sha = lambda p: hashlib.sha256((root / p).read_bytes()).hexdigest()
assert d["size"] == 7 and [f["file"] for f in d["files"]] == ["source.c"], d
assert d["host"] == {"folder": "ours", "files": [
    {"file": "host/make.sh", "sha256": sha("ours/make.sh")},
    {"file": "host/sub/data", "sha256": sha("ours/sub/data")}]}, d
assert {k["file"]: k["from"] for k in d["keep"]} == {
    "program": "build", "host/sub/data": "host"}, d
"#;
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(&root)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn a_tool_is_shown_read_only_under_tools() {
    let engine = "tool = kit-1.0\ncount = source.c\nkeep = program\n\
        build = cat /tools/kit-1.0/bin/mark > program && ! touch /tools/kit-1.0/new";
    let (root, out) = with_host("tool", engine);
    assert!(out.status.success(), "{out:?}");
    let built = std::fs::read_to_string(root.join("out/program")).unwrap();
    assert_eq!(built, "from the tool\n");
    assert!(record(&root).contains("\"kit-1.0\""));
    // No path of this computer is written down.
    assert!(!record(&root).contains(root.to_str().unwrap()));
}

#[test]
fn a_host_or_a_folder_that_may_not_be_shown_is_refused() {
    let base = "count = source.c\nbuild = cp source.c program\nkeep = program";
    for (number, (line, why)) in [
        ("host = ..", "inside the drivers folder"),
        ("host = ../checks", "inside the drivers folder"),
        ("host = /etc", "inside the drivers folder"),
        ("host = .", "inside the drivers folder"),
        ("host = absent", "no folder"),
        ("host = ours\nhost = ours", "only one 'host'"),
        ("read-only = /etc", "not a folder that may be shown"),
        ("read-only = /home", "not a folder that may be shown"),
        (
            "read-only = /etc/java-17-openjdk/..",
            "not a folder that may be shown",
        ),
        ("tool = ../checks", "name of a tool"),
        ("tool = kit/..", "name of a tool"),
        ("tool = absent-1", "no tool"),
    ]
    .into_iter()
    .enumerate()
    {
        let (root, out) = with_host(&format!("host-bad-{number}"), &format!("{base}\n{line}"));
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{line}: {out:?}");
        assert!(error.contains(why), "{line}: {error}");
        assert!(!root.join("out").exists(), "{line}");
    }
}

#[test]
fn a_free_setting_is_listed_and_adds_no_bytes() {
    let engine = format!(
        "{COMPILED}\nbuild = true; : gcc -DNDEBUG -DPIECES=1\nsetting = -DPIECES=1\n\
         # It only switches checks off.\nfree-setting = -DNDEBUG"
    );
    let (root, out) = build("free-setting", "good", &engine);
    assert!(out.status.success(), "{out:?}");
    let check = "import json,sys; d=json.load(open(sys.argv[1])); \
        assert d['free_settings'] == ['-DNDEBUG'], d; \
        assert d['settings'] == [{'text': '-DPIECES=1', 'size': 10}] and d['size'] == 24, d";
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn a_free_setting_needs_a_reason_and_may_not_also_count() {
    let base = format!("{COMPILED}\nbuild = true; : gcc -DNDEBUG");
    refused(
        "free-reason",
        &format!("{base}\nfree-setting = -DNDEBUG"),
        "reason",
    );
    let both = format!("{base}\nsetting = -DNDEBUG\n# Why.\nfree-setting = -DNDEBUG");
    refused("free-both", &both, "both 'setting' and 'free-setting'");
}

/// `rebuilt` is made by the build and is, byte for byte, the file `script` of
/// the download.
const REBUILT: &str = "count = source.c\nkeep = rebuilt\n\
    build = printf '\\043!/bin/sh\\n' > rebuilt";

#[test]
fn a_build_may_reproduce_a_file_that_the_engine_file_names() {
    refused("copy", REBUILT, "a copy from the download");
    let engine = format!("{REBUILT}\nreproduces = rebuilt script");
    let (root, out) = build("reproduces", "good", &engine);
    assert!(out.status.success(), "{out:?}");
    let check = "import json,sys; d=json.load(open(sys.argv[1])); \
        assert d['keep'][0]['from'] == 'build', d; \
        assert d['reproduces'] == [{'file': 'rebuilt', 'of': 'script', \
        'sha256': d['keep'][0]['sha256']}], d";
    let done = Command::new("python3")
        .args(["-I", "-c", check])
        .arg(root.join("out.json"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}\n{}", record(&root));
}

#[test]
fn reproducing_is_refused_when_the_file_could_have_been_copied() {
    for (number, (line, why)) in [
        (
            "extra = script\nreproduces = rebuilt script",
            "there before the build",
        ),
        ("reproduces = rebuilt helper.h", "not the same as"),
        ("reproduces = rebuilt absent", "not a file in the download"),
        ("reproduces = other script", "is not kept"),
        ("reproduces = rebuilt", "needs a kept file and a file"),
    ]
    .into_iter()
    .enumerate()
    {
        refused(
            &format!("reproduces-{number}"),
            &format!("{REBUILT}\n{line}"),
            why,
        );
    }
}

#[test]
fn the_compiler_is_asked_of_the_compiler_and_never_guessed() {
    let check = r#"
import importlib.util, sys
spec = importlib.util.spec_from_file_location("build", sys.argv[1])
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)
for step, ask in [
    ("gcc -O2 -o a a.c", "gcc --version"),
    ("env A=1 B=x /tools/n/nasm -f bin a.asm", "env A=1 B=x /tools/n/nasm --version"),
    ("A=1 gcc a.c", "A=1 gcc --version"),
    ("env CGO_ENABLED=0 /tools/go/bin/go build -o a .", "env CGO_ENABLED=0 /tools/go/bin/go version"),
    ("sh host/make.sh", ""),
    ("cp a b", ""),
    ("env A=1 mkdir o", ""),
    ("env -i gcc a.c", ""),
]:
    assert build.compiler_question(step) == ask, (step, build.compiler_question(step))
"#;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("build.py");
    let done = Command::new("python3")
        .args(["-I", "-B", "-c", check])
        .arg(script)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
}

#[test]
fn a_compiler_line_names_the_program_to_ask() {
    let engine = format!("{COMPILED}\ncompiler = echo seen 1.0; echo more");
    let (root, out) = build("compiler", "good", &engine);
    assert!(out.status.success(), "{out:?}");
    assert!(record(&root).contains("\"seen 1.0\""), "{}", record(&root));
    refused(
        "compiler-fails",
        &format!("{COMPILED}\ncompiler = false"),
        "the compiler command failed",
    );
}

/// Replaces the archive by one file that is saved as `raw`.
const SINGLE: &str = r#"
import hashlib, json, sys
from pathlib import Path
root = Path(sys.argv[1])
(root / "archive" / "site__raw").write_bytes(b": go ;\n")
new = hashlib.sha256(b": go ;\n").hexdigest()
listed = json.loads((root / "sources.json").read_text())
old = listed["downloads"]["fake"]["sha256"]
listed["downloads"]["fake"] = {"file": "site__raw", "sha256": new}
(root / "sources.json").write_text(json.dumps(listed))
for name in ("fake.engine", "checks/fake.md"):
    path = root / name
    path.write_text(path.read_text().replace(old, new))
"#;

fn build_single(name: &str, engine: &str) -> (PathBuf, Output) {
    let root = setup(name, "good", engine);
    let done = Command::new("python3")
        .args(["-I", "-c", SINGLE])
        .arg(&root)
        .status()
        .unwrap();
    assert!(done.success());
    let out = command(&root).output().unwrap();
    (root, out)
}

#[test]
fn a_saved_file_can_be_given_its_real_name() {
    let engine = "source-name = GAME.F\ncount = GAME.F\nkeep = GAME.F";
    let (root, out) = build_single("source-name", engine);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(files(&root.join("out")), ["GAME.F"]);
    let text = record(&root);
    assert!(text.contains("\"saved\": \"raw\""), "{text}");
    assert!(text.contains("\"name\": \"GAME.F\""), "{text}");
}

#[test]
fn a_name_for_the_saved_file_may_not_leave_the_folder() {
    for (number, name) in [
        "../x.f",
        "a/x.f",
        "..",
        "a..f",
        "x.f y.f\nsource-name = z.f",
    ]
    .into_iter()
    .enumerate()
    {
        let engine = format!("source-name = {name}\ncount = x.f\nkeep = x.f");
        let (root, out) = build_single(&format!("source-name-{number}"), &engine);
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{name}: {out:?}");
        assert!(error.contains("source-name"), "{name}: {error}");
        assert!(!root.join("out").exists(), "{name}");
    }
    refused(
        "source-name-archive",
        &format!("{COMPILED}\nsource-name = x.f"),
        "a single file",
    );
}

/// Turns the download into a zip that is saved under the name of an address that
/// goes on after the `.zip`.
const ZIPPED: &str = r#"
import hashlib, io, json, sys, zipfile
from pathlib import Path

root = Path(sys.argv[1])
saved = root / "archive" / sys.argv[2]
with zipfile.ZipFile(saved, "w") as archive:
    archive.writestr("top/source.c", b"int a;\n")
    archive.writestr("top/sub/more.c", b"int b;\n")
new = hashlib.sha256(saved.read_bytes()).hexdigest()
listed = json.loads((root / "sources.json").read_text())
old = listed["downloads"]["fake"]["sha256"]
listed["downloads"]["fake"] = {"file": saved.name, "sha256": new}
(root / "sources.json").write_text(json.dumps(listed))
for name in ("fake.engine", "checks/fake.md"):
    path = root / name
    path.write_text(path.read_text().replace(old, new))
"#;

fn build_zipped(name: &str, saved: &str, engine: &str) -> (PathBuf, Output) {
    let root = setup(name, "good", engine);
    let done = Command::new("python3")
        .args(["-I", "-c", ZIPPED])
        .arg(&root)
        .arg(saved)
        .status()
        .unwrap();
    assert!(done.success());
    let out = command(&root).output().unwrap();
    (root, out)
}

#[test]
fn a_zip_is_known_by_the_name_in_its_address() {
    for (number, saved) in ["game.zip", "site__files__game-1.0.zip__download"]
        .into_iter()
        .enumerate()
    {
        let (root, out) = build_zipped(&format!("zip-{number}"), saved, COMPILED);
        assert!(out.status.success(), "{saved}: {out:?}");
        assert_eq!(files(&root.join("out")), ["program"], "{saved}");
    }
    // A zip inside without a zip name stays one file, as a `.jar` does.
    let (root, out) = build_zipped("zip-jar", "site__game.jar", COMPILED);
    assert!(!out.status.success(), "{out:?}");
    assert!(!root.join("out").exists());
}

/// Turns the download into one saved page with two <pre> blocks.
const PRE: &str = r#"
import hashlib, json, sys
from pathlib import Path

root = Path(sys.argv[1])
saved = root / "archive" / "site__game.html"
saved.write_bytes(b'<!-- <pre>no</pre> -->\r\n<PRE>\r\nif(a&lt;b&amp;&amp;c)  d();\r\n\r\n</PRE>\r\n<pre><b>x</b></pre>\r\n')
new = hashlib.sha256(saved.read_bytes()).hexdigest()
listed = json.loads((root / "sources.json").read_text())
old = listed["downloads"]["fake"]["sha256"]
listed["downloads"]["fake"] = {"file": saved.name, "sha256": new}
(root / "sources.json").write_text(json.dumps(listed))
for name in ("fake.engine", "checks/fake.md"):
    path = root / name
    path.write_text(path.read_text().replace(old, new))
"#;

fn build_page_text(name: &str, engine: &str) -> (PathBuf, Output) {
    let root = setup(name, "good", engine);
    let done = Command::new("python3")
        .args(["-I", "-c", PRE])
        .arg(&root)
        .status()
        .unwrap();
    assert!(done.success());
    let out = command(&root).output().unwrap();
    (root, out)
}

#[test]
fn the_text_of_a_pre_block_can_be_the_source() {
    let lines = "count = game.c\nbuild = tr a-z A-Z < game.c > program\nkeep = program";
    let engine = format!("page-text = game.html 1 game.c\n{lines}");
    let (root_two, out) = build_page_text("page-text-built", &engine);
    assert!(out.status.success(), "{out:?}");
    let made = std::fs::read(root_two.join("out/program")).unwrap();
    assert_eq!(made, b"IF(A<B&&C)  D();\n\n");
    assert!(record(&root_two).contains("\"page_text\""));
    for (number, line, why) in [
        (0, "game.html 2 game.c", "markup"),
        (1, "game.html 3 game.c", "no <pre> block"),
        (2, "game.html 1 ../game.c", "plain file name"),
    ] {
        let engine = format!("page-text = {line}\n{lines}");
        let (root, out) = build_page_text(&format!("page-text-{number}"), &engine);
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{line}: {out:?}");
        assert!(error.contains(why), "{line}: {error}");
        assert!(!root.join("out").exists(), "{line}");
    }
}

/// Lines that pass and lines that are refused, asked of `check_options` itself.
#[test]
fn every_option_is_harmless_or_named() {
    let check = r#"
import importlib.util, sys
from pathlib import Path
spec = importlib.util.spec_from_file_location("build", sys.argv[1])
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)
def passes(engine):
    try:
        build.check_options(engine)
    except build.Refused:
        return False
    return True
for line in [
    "/tools/n/nasm -f bin -I src/ -o a a.asm && chmod +x a",
    "nasm -felf64 -O3 -w+all a.asm",
    "/tools/f/fasm -m 65536 a.asm a.com",
    "/tools/d/dasm a.asm -f3 -oa.bin",
    "ld -m elf_x86_64 --static -O3 --gc-sections --as-needed --omagic -o A a.o",
    "env CGO_ENABLED=0 /tools/go/bin/go build -p 2 -trimpath -o engine .",
    "env A=1 /tools/x/dotnet build -c Release -m:1 -p:UseSharedCompilation=false --disable-build-servers -o out a.csproj",
    "gs -q -dBATCH -dNOPAUSE -f a.ps",
    "stdbuf -oL /tools/g/gforth -i /tools/g/gforth.fi a.fs",
    "sh -c 'cp -- *.ps /tmp && cd /tmp && exec gs -q -f a.ps'",
    "sh host/make.sh",
    "./emu --cpu 65c02 --load 1000=a.bin",
    "python3 -B host/pc16.py file=a mode=com",
    "mkdir -p out && cp -r a out && cat a | tr a-z A-Z > b",
]:
    assert passes({"build": [line]}), line
for line in [
    "nasm -dSIZE=1 a.asm",
    "nasm -p extra.inc a.asm",
    "fasm a.asm -d SIZE=1",
    "dasm a.asm -DSIZE=1",
    "dasm a.asm -MSIZE=1",
    "ld -e other -o a a.o",
    "go build -tags fast .",
    "go build -ldflags=-X=main.a=1 .",
    "env GOFLAGS=-tags=fast go build .",
    "dotnet build -p:DefineConstants=FAST a.csproj",
    "dotnet build -c Other a.csproj",
    "gs -sDEVICE=x a.ps",
    "gs -c '/a 1 def' -f a.ps",
    "gforth -e '1 constant depth' a.fs",
    "sh -c 'gcc -DSIZE=1 a.c'",
    "bash -c \"exec gs -dFAST a.ps\"",
    "bash -c 'exec ./a < <(exec sed -e p)'",
    "sh -c \"sh -c 'nasm -dX a.asm'\"",
    "tool --fast a",
    "cat a | xargs gcc -DSIZE=1",
    "tr -d x < a > b",
    "gcc @flags a.c",
    "gcc $FLAGS a.c",
    "gcc `cat flags` a.c",
]:
    assert not passes({"build": [line]}), line
    assert not passes({"run": [line]}), line
assert passes({"run": ["gs -c '/a 1 def' -f a.ps"], "setting": ['-c "/a 1 def" -f']})
assert not passes({"run": ["gs -c '/a 2 def' -f a.ps"], "setting": ['-c "/a 1 def" -f']})
assert passes({"run": ["tool --fast a"], "setting": ["--fast"]})
drivers = Path(sys.argv[1]).parent
for path in sorted((drivers / "engines").glob("*.engine")):
    engine, _ = build.read_engine(path, drivers / "families")
    build.check_options(engine)
"#;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("build.py");
    let done = Command::new("python3")
        .args(["-I", "-B", "-c", check])
        .arg(script)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
}
