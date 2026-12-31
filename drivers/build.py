#!/usr/bin/env python3
"""Builds one engine from its saved copy. Run it with python3 -I.

We test exactly what we count. It refuses to go on without a safety record for
the exact saved file. It then copies only the `count` and `extra` files into a
new build folder, runs the build commands there through isolate.sh, and makes
the run folder with only the `keep` files. Of a web page named by `script` and
`other-script` lines, only the `script` ones are counted. `<run folder>.json` lists what was
counted, built and kept, with the checksums of the engine file and of its family
file, if it names one in `families/`.
"""

import argparse
import hashlib
import html
import importlib.util
import json
import os
import posixpath
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def beside(*names):
    """The first of these files that exists, relative to the folder above this one.
    count.py and sources.json lie in other folders in the published repository."""
    found = [HERE.parent / name for name in names]
    return next((path for path in found if path.is_file()), found[0])
MAX_MEMBERS = 40_000
MAX_BYTES = 512 << 20
# The first bytes of programs: ELF, Windows, Mach-O, Java classes and WebAssembly.
PROGRAMS = (
    b"\x7fELF",
    b"MZ",
    b"\xfe\xed\xfa\xce",
    b"\xfe\xed\xfa\xcf",
    b"\xce\xfa\xed\xfe",
    b"\xcf\xfa\xed\xfe",
    b"\xca\xfe\xba\xbe",
    b"\0asm",
)


# The options of a compiler or an interpreter that change nothing about the
# chess: speed, warnings, the name of the output, the version of the language
# and the standard libraries. Anything else has to be named by a `setting` line.
C_OPTIONS = re.compile(
    r"-(O([0-3sg]|fast)?|g|s|w|c|pipe|static|pthread|flto|ffast-math|funroll-loops"
    r"|fomit-frame-pointer|W(?![lap],)\S*|pedantic|m(arch|tune)=\S+|-?std=\S+"
    r"|l(m|c|pthread|dl|rt|stdc\+\+|n?curses))"
)
RUST_OPTIONS = re.compile(
    r"-(O|g|[AW]\S*|-edition=\S+|-crate-type=bin|-cap-lints=\S+"
    r"|C(opt-level|target-cpu|lto|codegen-units|strip)(=\S+)?)"
)
# By program: what is allowed, and which options take the next word. A tool that
# is not listed here may have no option at all, unless a line names it.
TOOLS = {
    **{name: (C_OPTIONS, {"-o"}) for name in ("cc", "gcc", "g++", "c++", "clang", "clang++", "tcc")},
    "rustc": (RUST_OPTIONS, {"-o", "--crate-name", "--edition", "--out-dir", "--cap-lints"}),
    "python": (re.compile(r"-[uBIE]+"), set()),
    "pypy": (re.compile(r"-[uBIE]+"), set()),
    "sed": (re.compile(r"-[fu]"), {"-f"}),
    "node": (re.compile(r"--stack-size=\d+"), set()),
    "java": (re.compile(r"-(jar|X(mx|ms|ss)\w+)"), {"-jar"}),
    "perl": (re.compile(r"-w"), set()),
    "ruby": (re.compile(r"-w"), set()),
    "lua": (re.compile(r"(?!)"), set()),
    "awk": (re.compile(r"-f"), {"-f"}),
    # Output format, where the files are, optimization and warnings.
    "nasm": (re.compile(r"-(f\w*|o\S*|I\S*|O[0-3xv]*|[wW]\S+|[sg])"), {"-f", "-o", "-I"}),
    "fasm": (re.compile(r"-[mp]\d*"), {"-m", "-p"}),
    "dasm": (re.compile(r"-([olsLI]\S+|f[123]|v[0-4]|[pPT]\d+|S)"), set()),
    "ld": (
        re.compile(
            r"-(o|m|static|O\d|s|S|N|n)|--(static|strip-all|gc-sections|as-needed|omagic"
            r"|nmagic|build-id=\S+)"
        ),
        {"-o", "-m"},
    ),
    "go": (re.compile(r"-(o|p|v|x|trimpath|buildvcs=false|mod=(vendor|readonly))"), {"-o", "-p"}),
    "dotnet": (
        re.compile(
            r"-(o|c|v|m:\d+|p:UseSharedCompilation=false)|--(nologo|no-restore|disable-build-servers)"
        ),
        {"-o", "-c", "-v"},
    ),
    "gs": (re.compile(r"-(q|f|dBATCH|dNOPAUSE|dQUIET|dSAFER|sDEVICE=nullpage)"), set()),
    "gforth": (re.compile(r"-[imdrfl]|--die-on-signal"), {"-i", "-m", "-d", "-r", "-f", "-l"}),
    # They move files about. Other options of such tools can change what is in them.
    **{
        name: (re.compile(r"-(-|[pfrRs]+)"), set())
        for name in ("cp", "mv", "rm", "ln", "mkdir", "cat", "cd", "chmod", "echo", "printf", "tr")
    },
    # They look at files or do nothing.
    **{name: (re.compile(r"-.*"), set()) for name in ("test", ":")},
    "stdbuf": (re.compile(r"-[ioe](0|L|\d+[KM]?)?"), {"-i", "-o", "-e"}),
    "nice": (re.compile(r"-n?\d*"), {"-n"}),
}
# Shells: the text after -c is read like a build line.
SHELLS = ("sh", "bash", "dash")
SHELL_OPTIONS = re.compile(r"-[eux]+|-o|pipefail")
# Programs that only start the one after them.
WRAPPERS = {"stdbuf", "nice", "env", "exec"}
# Options of rustc and gcc whose next word belongs to them.
JOINED = {"-C", "-A", "-W"}
# A value that may only be one of these, whatever option it follows.
VALUES = {("dotnet", "-c"): ("Release",)}
# Variables from which a tool takes further options.
OPTION_VARIABLES = {
    "CFLAGS", "CXXFLAGS", "CPPFLAGS", "LDFLAGS", "RUSTFLAGS", "GOFLAGS", "GOEXPERIMENT",
    "NASMENV", "GS_OPTIONS", "JAVA_TOOL_OPTIONS", "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS",
    "NODE_OPTIONS", "PYTHONOPTIMIZE", "PYTHONSTARTUP", "LUA_INIT",
}


class Refused(Exception):
    pass


# Keys whose lines need their reason in a comment line above them.
REASONED = ("other-script", "show", "free-setting")


def read_settings(path):
    """The values of one engine or family file, by key."""
    values, reason = {}, False
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("#"):
            reason = True
        elif line.partition("=")[0].strip() in REASONED and not reason:
            raise Refused(f"'{line}' needs its reason in a comment line above it")
        elif line.partition("=")[0].strip() not in REASONED:
            reason = False
        if line and not line.startswith("#"):
            key, sep, value = line.partition("=")
            if not sep:
                raise Refused(f"not a key = value line: {line}")
            values.setdefault(key.strip(), []).append(value.strip())
    return values


# Keys that hold facts about one engine, so no family file has them.
OF_ONE_ENGINE = {
    "family", "source", "sha256", "count", "script", "other-script", "setting",
    "extra", "keep", "color", "more-source", "show", "free-setting", "reproduces", "source-name", "page-text",
    "uci.turned", "data",
}


def family_folder():
    """Where the family files are: next to the other files of the drivers."""
    return Path(os.environ.get("CHESSGOLF_DRIVERS") or HERE) / "families"


def read_family(folder, name):
    """The lines of `<name>.family` that apply to its engines, and its path."""
    if not re.fullmatch(r"[a-z0-9][a-z0-9.-]*", name):
        raise Refused(f"a family name may hold only a-z, 0-9, '.' and '-': '{name}'")
    path = folder / f"{name}.family"
    if not path.is_file():
        raise Refused(f"unknown family '{name}': no {path}")
    values = read_settings(path)
    for key in values:
        if key in OF_ONE_ENGINE or key.startswith(("say.", "score.", "sign.")):
            raise Refused(f"{path.name} may not have '{key}'")
    if values.pop("format", None) != ["1"]:
        raise Refused(f"{path.name} format must be 1")
    if values.pop("name", None) != [name]:
        raise Refused(f"{path.name} needs 'name = {name}'")
    values.pop("title", None)
    return values, path


def read_engine(path, folder=None):
    """The settings of an engine file merged with those of its family.

    The engine's lines for a key replace all of the family's lines for it.
    Returns the settings and the family file, or None.
    """
    values = read_settings(path)
    named = values.get("family", [])
    if not named:
        return values, None
    if len(named) != 1:
        raise Refused("an engine file names only one 'family'")
    family, found = read_family(folder or family_folder(), named[0])
    return {**family, **values}, found


def one(values, key):
    if len(values.get(key, [])) != 1:
        raise Refused(f"the engine file needs exactly one '{key}'")
    return values[key][0]


def check_record(checks, name, sha256):
    record = checks / f"{name}.md"
    if not record.is_file():
        raise Refused(f"no safety record: {record.name}")
    text = record.read_text(encoding="utf-8")
    results = [s.strip() for s in text.splitlines() if s.strip().startswith("Result:")]
    if sha256 not in re.findall(r"\b[0-9a-f]{64}\b", text):
        raise Refused(f"{record.name} does not name the checksum {sha256}")
    if not results or any(r != "Result: may run" for r in results):
        raise Refused(f"{record.name} does not say 'Result: may run'")


def safe_name(name):
    parts = [p for p in name.split("/") if p not in ("", ".")]
    if name.startswith("/") or ".." in parts or "\0" in name:
        raise Refused(f"unsafe path in the archive: {name!r}")
    return tuple(parts)


def is_tar(path):
    """Whether the file is a tar archive with at least one member.

    tarfile takes any file that starts with a block of zeros, such as some
    network files, for an empty archive.
    """
    if not tarfile.is_tarfile(path):
        return False
    with tarfile.open(path) as archive:
        return archive.next() is not None


def is_zip(path):
    """Whether the file is a zip archive with a zip name.

    A saved copy is named after its address, with `__` for each `/`, so the name
    can be a part in the middle, as in `...__x.zip__download`. Other files that
    are zips inside, such as a `.jar`, stay single files.
    """
    named = any(part.lower().endswith(".zip") for part in path.name.split("__"))
    return named and zipfile.is_zipfile(path)


def members(source, single=None):
    """Yields (parts, kind, data or link target, runnable)."""
    if is_tar(source):
        with tarfile.open(source) as archive:
            for item in archive:
                parts = safe_name(item.name)
                if item.isdir():
                    yield parts, "dir", None, False
                elif item.isfile():
                    data = archive.extractfile(item)
                    yield parts, "file", data, bool(item.mode & 0o100)
                elif item.issym():
                    yield parts, "link", item.linkname, False
                else:
                    # Hard links, devices and pipes.
                    raise Refused(f"unsafe member in the archive: {item.name!r}")
    elif is_zip(source):
        with zipfile.ZipFile(source) as archive:
            for item in archive.infolist():
                parts = safe_name(item.filename)
                kind = stat.S_IFMT(item.external_attr >> 16)
                if item.is_dir():
                    yield parts, "dir", None, False
                elif kind not in (0, stat.S_IFREG):
                    raise Refused(f"unsafe member in the archive: {item.filename!r}")
                else:
                    runnable = bool(item.external_attr >> 16 & 0o100)
                    with archive.open(item) as data:
                        yield parts, "file", data, runnable
    else:
        with source.open("rb") as data:
            name = single or source.name.rsplit("__", 1)[-1]
            yield (name,), "file", data, False


def common_top(source):
    """The single folder that holds everything, if there is one."""
    tops, nested = set(), True
    for parts, kind, _, _ in members(source):
        if parts:
            tops.add(parts[0])
            nested = nested and (kind == "dir" or len(parts) > 1)
    return 1 if nested and len(tops) == 1 else 0


def unpack(source, out, wanted, found, single=None, into=()):
    """Checks every member and writes only the wanted files into `out`.

    Adds the SHA-256 of every file in the download to `found`, by name. A name
    that another saved file already holds is refused. `single` is the name for a
    file that is no archive, and `into` the folder below `out` for this one.
    """
    strip = common_top(source)
    earlier, count, size = set(found), 0, 0
    for parts, kind, data, runnable in members(source, single):
        count += 1
        if count > MAX_MEMBERS:
            raise Refused("too many files in the archive")
        parts = parts[strip:]
        if not parts:
            continue
        name = "/".join((*into, *parts))
        if kind == "link":
            inside = posixpath.normpath(posixpath.join(*parts[:-1], data))
            if data.startswith("/") or inside == ".." or inside.startswith("../"):
                raise Refused(f"a link leaves the folder: {name}")
        if kind != "file":
            continue
        if name in earlier:
            raise Refused(f"two saved files hold a file of this name: {name}")
        digest, blocks = hashlib.sha256(), []
        while block := data.read(1 << 20):
            size += len(block)
            if size > MAX_BYTES:
                raise Refused("the archive unpacks to too much data")
            digest.update(block)
            if name in wanted:
                blocks.append(block)
        found[name] = digest.hexdigest()
        if name in wanted:
            content = b"".join(blocks)
            if content.startswith(PROGRAMS):
                raise Refused(f"a program from the download may not be used: {name}")
            target = out.joinpath(*into, *parts)
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as copy:
                copy.write(content)
            target.chmod(0o755 if runnable else 0o644)


# What `show` may name: pictures, by their names and their first bytes.
PICTURES = {".gif": (b"GIF87a", b"GIF89a"), ".png": (b"\x89PNG\r\n\x1a\n",),
            ".jpg": (b"\xff\xd8\xff",), ".jpeg": (b"\xff\xd8\xff",)}


def further(engine):
    """The (source, checksum, folder) of each `more-source` line.

    The folder, "" for the top, is where this saved file is put.
    """
    listed = []
    for value in engine.get("more-source", []):
        found = re.fullmatch(r"(.+?) +([0-9a-f]{64})(?: +(\S+))?", value)
        if not found:
            raise Refused(f"'more-source' needs a source and its checksum: {value!r}")
        source, sha256, folder = found[1].strip(), found[2], found[3] or ""
        if folder:
            names({"more-source": [folder]}, "more-source")
        listed.append((source, sha256, folder))
    return listed


def source_name(engine, saved):
    """The `source-name` line: the real name of a saved file, or None."""
    if not engine.get("source-name"):
        return None
    name = one(engine, "source-name")
    if "/" in name or "\\" in name or ".." in name or name in ("", "."):
        raise Refused(f"'source-name' is a plain file name: {name!r}")
    if is_tar(saved) or is_zip(saved):
        raise Refused("'source-name' is only for a saved source that is a single file")
    return name


def saved_copy(args, listed, source, sha256):
    """The saved file of one source, once its checksum and record agree."""
    if source not in listed:
        raise Refused(f"{source} is not in {args.sources.name}")
    archive = args.archive.resolve()
    saved = (archive / listed[source]["file"]).resolve()
    if not saved.is_relative_to(archive) or not saved.is_file():
        raise Refused(f"no saved copy: {listed[source]['file']}")
    found = digest(saved)
    if not found == sha256 == listed[source]["sha256"]:
        raise Refused(f"checksum differs: file {found}, engine file {sha256}")
    check_record(args.checks, one(args.engine_values, "name"), sha256)
    return saved


def hold_pictures(built, show):
    """Takes the pictures out of the build folder, which then cannot use them."""
    held = {}
    for name in show:
        path = built / name
        data = path.read_bytes()
        starts = PICTURES.get(path.suffix.lower())
        if not starts or not data.startswith(starts):
            raise Refused(f"'show' takes only a picture (GIF, PNG or JPEG): {name}")
        held[name] = data
        path.unlink()
    return held


def return_pictures(built, held):
    for name, data in held.items():
        path = built / name
        if path.exists() or path.is_symlink() or path.parent.resolve() != (built.resolve() / name).parent:
            raise Refused(f"the build made something in the place of a picture: {name}")
        path.write_bytes(data)


# The folders of the system that an engine or family file may show with
# `read-only`: the settings that a Java library links to. Nothing below /home,
# /root, /var or /tmp, and never /etc as a whole.
SYSTEM_FOLDERS = ("/etc/java-17-openjdk", "/etc/java-21-openjdk")


def sandbox_options(engine):
    """The options of isolate.sh for the `read-only` and `tool` lines."""
    options = []
    for folder in engine.get("read-only", []):
        if folder not in SYSTEM_FOLDERS:
            raise Refused(f"not a folder that may be shown: {folder}")
        options += ["--ro", folder]
    for name in engine.get("tool", []):
        if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._+-]*", name):
            raise Refused(f"not the name of a tool: {name!r}")
        tools = os.environ.get("CHESSGOLF_TOOLS")
        if not tools or not (Path(tools) / name).is_dir():
            raise Refused(f"no tool '{name}' in the folder that CHESSGOLF_TOOLS names")
        options += ["--tool", name, str((Path(tools) / name).resolve())]
    return options


def copy_host(engine, folder):
    """Copies the `host` folder, one of ours below drivers/, to `folder`/host.

    Returns the SHA-256 of every file, by the name that it has there.
    """
    named = engine.get("host", [])
    if not named:
        return {}
    if len(named) != 1:
        raise Refused("only one 'host' folder can be named")
    drivers = family_folder().parent.resolve()
    source = (drivers / named[0]).resolve()
    if source == drivers or not source.is_relative_to(drivers):
        raise Refused(f"'host' names a folder inside the drivers folder: {named[0]}")
    if not source.is_dir():
        raise Refused(f"no folder for 'host': {named[0]}")
    target = folder / "host"
    if target.exists() or target.is_symlink():
        raise Refused("the download already holds 'host'")
    found = {}
    for path in sorted(source.rglob("*")):
        relative = path.relative_to(source)
        if "__pycache__" in relative.parts:
            continue
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise Refused(f"the host folder holds a link or a special file: {relative}")
        if path.is_file():
            copy = target / relative
            copy.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, copy)
            found[f"host/{relative.as_posix()}"] = digest(copy)
    return found


def names(engine, key):
    """The files that the engine file lists under `key`."""
    listed = engine.get(key, [])
    for name in listed:
        if (
            name in ("", ".")
            or name != posixpath.normpath(name)
            or name.startswith(("/", "../"))
            or name == ".."
            or "\0" in name
        ):
            raise Refused(f"unsafe name in '{key}': {name!r}")
    if len(set(listed)) != len(listed):
        raise Refused(f"a file is listed twice in '{key}'")
    return listed


# A tag as a browser reads it: its name, then attributes, whose values may hold
# ">" when they are quoted.
ATTRIBUTE = re.compile(
    r"""[\s/]*([^\s/>][^\s/>=]*)(?:\s*=\s*("[^"]*"|'[^']*'|[^\s>]*))?"""
)
TAG = re.compile(rf"<(/?)([a-zA-Z][^\s/>]*)((?:{ATTRIBUTE.pattern})*)[\s/]*>")
COMMENT = re.compile(r"<!--(?:>|->|.*?(?:--!?>|\Z))|<[!?][^>]*>?|</(?![a-zA-Z])[^>]*>?", re.S)
# Elements whose content holds no tags.
RAW = {"style", "textarea", "title", "xmp", "iframe", "noembed", "noframes", "noscript"}


def script_end(page, start):
    """Where the content of a script ends, or -1.

    It is the first "</script", also inside a string or a comment of the script.
    Only between "<!--<script" and its end tag or "-->" does one not count.
    """
    marks = re.compile(r"<!--|-->|<(/?)script(?=[\s/>])", re.I)
    escaped = double = False
    while found := marks.search(page, start):
        mark, start = found[0], found.end()
        if mark == "<!--":
            # Its two dashes may also be those of "-->".
            escaped, start = True, found.start() + 2
        elif mark == "-->":
            escaped = double = False
        elif found[1]:
            if not double:
                return found.start()
            double = False
        elif escaped:
            double = True
    return -1


def scripts(name, page):
    """The script elements of a page in order, as (src or None, content)."""
    found, at, foreign = [], 0, 0
    while (at := page.find("<", at)) >= 0:
        if skipped := COMMENT.match(page, at):
            at = skipped.end()
            continue
        tag = TAG.match(page, at)
        if not tag:
            if re.match(r"</?[a-zA-Z]", page[at : at + 3]):
                break  # A tag that never ends takes the rest of the page.
            at += 1
            continue
        closing, element, inside, at = tag[1], tag[2].lower(), tag[3], tag.end()
        if element in ("svg", "math") and not tag[0].endswith("/>"):
            foreign = max(0, foreign + (-1 if closing else 1))
        if closing:
            continue
        if element == "script":
            if foreign:
                raise Refused(f"{name}: a script inside <svg> or <math> is not read")
            end = script_end(page, at)
            if end < 0:
                raise Refused(f"{name}: script {len(found) + 1} does not end")
            source = None
            for key, value in ATTRIBUTE.findall(inside):
                if key.lower() == "src" and source is None:
                    source = html.unescape(value.strip("\"'")).strip()
            found.append((source, page[at:end]))
            at = end
        elif element == "plaintext" and not foreign:
            break
        elif element in RAW and not foreign:
            end = re.compile(rf"</{element}(?=[\s/>])", re.I).search(page, at)
            at = end.start() if end else len(page)
    return found


def named_scripts(engine):
    """{page: {number: whether it counts}} from the two script keys."""
    pages = {}
    for key in ("script", "other-script"):
        for value in engine.get(key, []):
            page, _, number = value.rpartition(" ")
            page = page.strip()
            if not page or not re.fullmatch(r"[1-9][0-9]*", number):
                raise Refused(f"'{key}' needs a page and a number from 1: {value!r}")
            names({key: [page]}, key)
            numbers = pages.setdefault(page, {})
            if int(number) in numbers:
                raise Refused(f"a script is named twice: {page} {number}")
            numbers[int(number)] = key == "script"
    return pages


def loaded_file(page, source):
    """The file of the download that a `src` of the page means, if it can be one."""
    if re.match(r"[a-zA-Z][a-zA-Z0-9+.-]*:|/", source) or set("?#%\\") & set(source):
        return None
    return posixpath.normpath(posixpath.join(posixpath.dirname(page), source))


def read_pages(folder, pages, count):
    """Checks that every script of each page is counted or named.

    Returns the counted scripts and the files that the other scripts load.
    """
    counted, others = [], set()
    for page, numbers in pages.items():
        data = (folder / page).read_bytes()
        if data.startswith((b"\xff\xfe", b"\xfe\xff")):
            raise Refused(f"{page}: a page in UTF-16 is not read")
        # Latin-1 keeps one character for each byte.
        found = scripts(page, data.decode("latin-1"))
        for number in sorted(numbers):
            if number > len(found):
                raise Refused(f"{page} has no script {number}")
        for number, (source, content) in enumerate(found, 1):
            counts = numbers.get(number)
            if source is None:
                if counts is None:
                    raise Refused(f"script {number} of {page} is not named")
                if counts:
                    counted.append((f"{page}#script-{number}", content))
                continue
            file = loaded_file(page, source)
            if counts:
                raise Refused(
                    f"script {number} of {page} loads {source}:"
                    " list the file under 'count'"
                )
            if counts is None and file not in count:
                raise Refused(
                    f"script {number} of {page} is not named: it loads {source}"
                )
            if counts is False and file:
                others.add(file)
    return counted, others


def check_options(engine):
    """Refuses an option that is not on a list of harmless ones or named.

    A `setting` line names what counts, and a `free-setting` line what only
    affects speed, warnings, file names or the language version, which the rules
    do not count. Options of the engine's own programs and of our own tools,
    which are started from the build folder, are not looked at.
    """
    counted = {word for text in engine.get("setting", []) for word in text.split()}
    free = {word for text in engine.get("free-setting", []) for word in text.split()}
    for word in sorted(counted & free):
        raise Refused(f"'{word}' is under both 'setting' and 'free-setting'")
    texts = engine.get("setting", []) + engine.get("free-setting", [])
    for line in engine.get("build", []) + engine.get("run", []):
        check_command(line, counted | free, texts)


def check_command(line, declared, texts):
    """`check_options` for one command line, and for the shell text in it."""

    def refuse(word, why="is not on the list of harmless ones"):
        kind = "the option " if word.startswith("-") else ""
        raise Refused(f"{kind}'{word}' in '{line}' {why}: name it with a 'setting' line")

    lexer = shlex.shlex(line, posix=True, punctuation_chars=True)
    lexer.whitespace_split = True
    # `program` is None until the word that names it, and "" after our own.
    program, wrapper, skip, file, words = None, None, False, False, iter(lexer)
    for word in words:
        if word and set(word) <= set("();<>|&"):
            # After `<` or `>` comes the name of a file, not of a program.
            file = set(word) <= set("<>&") and word != "&" and "&&" not in word
            if not file:
                program, wrapper, skip = None, None, False
            continue
        if file:
            file = False
            continue
        if ("`" in word or "$(" in word or word.startswith(("$", "@"))) and word not in declared:
            refuse(word, "stands for words that cannot be seen")
        if skip:
            skip = False
            continue
        variable = re.match(r"([A-Za-z_][A-Za-z0-9_]*)=", word)
        if program is None and variable:
            if variable[1] in OPTION_VARIABLES and word not in declared:
                refuse(word, "hands options to a tool")
            continue
        base = re.sub(r"(-?[0-9.]+)$", "", posixpath.basename(word))
        if program is None:
            if word.startswith("-"):
                allowed, takes = TOOLS.get(wrapper, (re.compile(r"(?!)"), set()))
                if not (allowed.fullmatch(word) or word in declared):
                    refuse(word)
                skip = word in takes
            elif base in WRAPPERS:
                wrapper = base
            elif "/" in word and not word.startswith("/"):
                program = ""  # A file of the build folder.
            else:
                program = base
            continue
        if program == "":
            continue
        if program in SHELLS:
            if word == "-c":
                check_command(next(words, ""), declared, texts)
                program = ""
            elif not word.startswith("-"):
                if word != "pipefail":
                    program = ""  # A script and what it is given.
            elif not (SHELL_OPTIONS.fullmatch(word) or word in declared):
                refuse(word)
            continue
        if not word.startswith("-") or word == "-":
            continue
        allowed, takes = TOOLS.get(program, (re.compile(r"(?!)"), set()))
        option = word + next(words, "") if word in JOINED else word
        if not (allowed.fullmatch(option) or word in takes or word in declared):
            refuse(word)
        if (program, word) in VALUES or word in ("-c", "-e") and program in ("gs", "gforth"):
            value = next(words, "")
            if program in ("gs", "gforth"):
                # Code on the command line: the very text has to be named.
                if not any(value in text for text in texts):
                    refuse(value, "is code that no line holds")
            elif value not in VALUES[program, word] and value not in declared:
                refuse(value)
            continue
        skip = word in takes


def page_text(engine, built, download):
    """The `page-text` line: the source is the text of a <pre> block of a page.

    `<page> <number> <file>` writes the text of that block, numbered from 1, to
    a new file of the build folder, which `count` and the build then name. The
    text is what a browser shows: entities are read, a line break is one LF and
    the one right after <pre> is left out. Every other byte is kept.
    """
    if not engine.get("page-text"):
        return None
    words = one(engine, "page-text").split()
    if len(words) != 3 or not re.fullmatch(r"[1-9][0-9]*", words[1]):
        raise Refused("'page-text' needs a page, a number from 1 and a file name")
    page, number, name = words[0], int(words[1]), words[2]
    if "/" in name or "\\" in name or ".." in name or name == ".":
        raise Refused(f"'page-text' makes a plain file name: {name!r}")
    if page not in download:
        raise Refused(f"not a file in the download: {page}")
    if name in download or (built / name).exists() or (built / name).is_symlink():
        raise Refused(f"'page-text' may not replace a file of the download: {name}")
    # Latin-1 keeps one character for each byte.
    text = (built / page).read_bytes().decode("latin-1")
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    found = re.findall(r"<pre(?:\s[^>]*)?>(.*?)</pre\s*>", COMMENT.sub("", text), re.S | re.I)
    if number > len(found):
        raise Refused(f"{page} has no <pre> block {number}")
    block = found[number - 1].removeprefix("\n")
    if re.search(r"<[a-zA-Z/!]", block):
        raise Refused(f"<pre> block {number} of {page} holds markup, not only text")
    try:
        data = html.unescape(block).encode("latin-1")
    except UnicodeEncodeError:
        raise Refused(f"<pre> block {number} of {page} holds a sign that is not one byte") from None
    (built / name).write_bytes(data)
    download[name] = digest(built / name)
    return {"page": page, "block": number, "file": name}


def lists(engine, pages):
    count, extra, keep, show = (names(engine, k) for k in ("count", "extra", "keep", "show"))
    data = names(engine, "data")
    if set(count) & set(data):
        raise Refused("a file cannot be both 'count' and 'data'")
    # A data file counts like any other counted file, but whole.
    count = count + data
    for name in show:
        if name in count or name in extra or name in pages:
            raise Refused(f"a file cannot be both 'show' and counted, 'extra' or a page: {name}")
    if not (count or any(any(p.values()) for p in pages.values())) or not (keep or show):
        raise Refused("the engine file needs 'count' or 'script', and 'keep' lines")
    for page in pages:
        if page in count or page in extra:
            raise Refused(f"a page cannot have both 'script' and 'count' lines: {page}")
        if page not in keep:
            raise Refused(f"a page with scripts is not kept: {page}")
    for name in count:
        if name.lower().endswith((".html", ".htm", ".xhtml")):
            raise Refused(f"a web page is not counted whole, use 'script' lines: {name}")
    if pages and engine.get("build"):
        raise Refused("a page with 'script' lines is not built")
    if set(count) & set(extra):
        raise Refused("a file cannot be both 'count' and 'extra'")
    if set(extra) & set(keep):
        raise Refused("a file cannot be both 'extra' and 'keep'")
    if not engine.get("build"):
        # Not compiled: the run folder holds exactly what was counted.
        for name in count:
            if name not in keep:
                raise Refused(f"a counted file is not kept: {name}")
    return count, extra, keep + [name for name in show if name not in keep], show


def reproduced(engine, keep, download):
    """The `reproduces` lines, as {kept file: file in the download}."""
    listed = {}
    for value in engine.get("reproduces", []):
        words = value.split()
        if len(words) != 2:
            raise Refused(f"'reproduces' needs a kept file and a file of the download: {value!r}")
        kept, original = words
        if kept not in keep:
            raise Refused(f"the file under 'reproduces' is not kept: {kept}")
        if original not in download:
            raise Refused(f"not a file in the download: {original}")
        if not engine.get("build") or kept in listed:
            raise Refused(f"'reproduces' is for one file that the build makes: {kept}")
        listed[kept] = original
    return listed


def check_absent(built, same, download):
    """Before the build: none of the files to be reproduced may be there."""
    here = {digest(path) for path in built.rglob("*") if path.is_file()}
    for kept, original in same.items():
        path = built / kept
        if download[original] in here or path.exists() or path.is_symlink():
            raise Refused(f"'{original}' or '{kept}' is there before the build")


def check_keep(engine, count, keep, download, loose=(), host=(), same=()):
    """Refuses what may not go into the run folder, before anything is built."""
    kinds = counter().DATA
    declared = set(engine.get("data", []))
    for name in keep:
        if name in host or name in same:
            continue
        if name in download:
            if name not in count and name not in loose:
                raise Refused(f"kept from the download but not counted: {name}")
            # A data file that the program reads is kept as it was counted.
            source = Path(name).suffix.lower() not in kinds and name not in declared
            if engine.get("build") and name in count and source:
                raise Refused(f"a compiled engine may not keep its source: {name}")
        elif not engine.get("build"):
            raise Refused(f"not a file in the download: {name}")


def counter():
    """count.py, the one place that says how bytes are counted."""
    spec = importlib.util.spec_from_file_location("count", beside("count.py", "tools/count.py"))
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()


def measure_scripts(counted):
    """Counts each script as count.py counts JavaScript."""
    module, measured = counter(), []
    for name, content in counted:
        # A browser reads CR LF and CR as one line break.
        text = content.replace("\r\n", "\n").replace("\r", "\n")
        measured.append(
            {
                "file": name,
                "size": len(module.strip(text, module.JS)),
                "sha256": hashlib.sha256(content.encode("latin-1")).hexdigest(),
            }
        )
    return measured


def measure(folder, count, data=()):
    measured, module = [], counter()
    for name in count:
        try:
            size = len(module.count(str(folder / name), name in data)[1])
        except (SystemExit, SyntaxError, ValueError) as error:
            raise Refused(f"cannot count {name}: {error}") from None
        measured.append({"file": name, "size": size, "sha256": digest(folder / name)})
    return measured


def make_run_folder(built, out, keep, count, download, loose=(), host={}, same={}):
    """Copies the kept files and returns their record."""
    kept, root = [], built.resolve()
    for name in keep:
        source = built / name
        # A build could leave a link that points anywhere.
        if source.resolve() != root / name or not source.is_file():
            raise Refused(f"the build made no plain file of this name: {name}")
        found = digest(source)
        origin = "count" if name in count else "build"
        if name in host:
            origin = "host"
        elif name in loose and name not in count:
            # A page, or a file that one of its other scripts loads.
            origin = loose[name]
        if name in same:
            if found != download[same[name]]:
                raise Refused(f"the built file is not the same as {same[name]}: {name}")
        elif origin == "build" and found in download.values():
            raise Refused(f"the kept file is a copy from the download: {name}")
        if origin != "build" and found != {**download, **host}[name]:
            raise Refused(f"the build changed a file of the download: {name}")
        kept.append({"file": name, "sha256": found, "from": origin})
    out.mkdir()
    for item in kept:
        target = out / item["file"]
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(built / item["file"], target)
    return kept


# First words that build nothing themselves, so there is no version to record.
NOT_COMPILERS = {
    "bash", "cat", "cd", "chmod", "cp", "dash", "echo", "export", "install", "ln",
    "mkdir", "mv", "printf", "rm", "sed", "set", "sh", "tar", "test", "touch", "tr",
}


def compiler_question(step):
    """The command that asks the program of a build line for its version.

    Leading `env` and NAME=VALUE words are kept, so that the program is asked
    with the settings it builds with. Empty if the line names no compiler.
    """
    words = shlex.split(step)
    for place, word in enumerate(words):
        if word == "env" or re.match(r"[A-Za-z_][A-Za-z0-9_]*=", word):
            continue
        program = word.rsplit("/", 1)[-1]
        if word.startswith("-") or program in NOT_COMPILERS:
            return ""
        option = "version" if program == "go" else "--version"
        return shlex.join([*words[: place + 1], option])
    return ""


def build(args):
    engine, family = read_engine(args.engine)
    name, source, sha256 = (one(engine, k) for k in ("name", "source", "sha256"))
    if not re.fullmatch(r"[a-z0-9][a-z0-9.-]*", name):
        raise Refused("the name may hold only a-z, 0-9, '.' and '-'")
    listed = json.loads(args.sources.read_text(encoding="utf-8"))["downloads"]
    args.engine_values = engine
    saved = saved_copy(args, listed, source, sha256)
    renamed = source_name(engine, saved)
    sources = [(saved, renamed, ())]
    for more, checksum, folder in further(engine):
        path = saved_copy(args, listed, more, checksum)
        last = safe_name(listed[more].get("url", more).partition("?")[0].rsplit("/", 1)[-1])
        if len(last) != 1:
            raise Refused(f"no file name at the end of {more}")
        sources.append((path, last[0], safe_name(folder)))
    check_options(engine)
    shown = sandbox_options(engine)
    pages = named_scripts(engine)
    count, extra, keep, show = lists(engine, pages)
    built = args.out.with_name(args.out.name + ".build")
    record = args.out.with_name(args.out.name + ".json")
    for path in (args.out, built, record):
        if path.exists() or path.is_symlink():
            raise Refused(f"{path} already exists")
    # Pages are not built, so all that such an engine keeps is in the download.
    wanted = set(count) | set(extra) | set(pages) | set(show) | (set(keep) if pages else set())
    cut = one(engine, "page-text").split() if engine.get("page-text") else []
    if len(cut) == 3:
        wanted = wanted - {cut[2]} | {cut[0]}
    built.mkdir()
    download = {}
    for path, single, into in sources:
        unpack(path, built, wanted, download, single, into)
    block = page_text(engine, built, download)
    for missing in sorted(wanted - download.keys()):
        raise Refused(f"not a file in the download: {missing}")
    held = hold_pictures(built, show)
    host = copy_host(engine, built)
    counted, others = read_pages(built, pages, count)
    # Files that go into the run folder although no `count` line names them.
    loose = {name: "other" for name in others if name in download}
    loose.update((page, "count") for page in pages)
    loose.update((name, "show") for name in show)
    same = reproduced(engine, keep, download)
    check_keep(engine, count, keep, download, loose, host, same)
    check_absent(built, same, download)
    # Counted before the build can touch anything.
    files = measure(built, count, engine.get("data", [])) + measure_scripts(counted)
    command = ["bash", str(HERE / "isolate.sh"), "--dir", str(built)]
    command += ["--memory", str(args.memory), "--processes", str(args.processes)]
    command += ["--timeout", str(args.timeout)]
    command += shown
    for folder in args.ro:
        command += ["--ro", folder]
    for folder in args.path:
        command += ["--path", folder]
    steps, compiler = engine.get("build", []), ""
    for step in steps:
        print(f"build: {step}", flush=True)
        done = subprocess.run([*command, "--", "sh", "-c", step], check=False)
        if done.returncode:
            raise Refused(f"the build command failed with status {done.returncode}")
    named = engine.get("compiler", [])
    if named:
        ask = one(engine, "compiler")
    else:
        ask = compiler_question(steps[0]) if steps else ""
    if ask:
        done = subprocess.run(
            [*command, "--", "sh", "-c", ask], check=False, capture_output=True
        )
        if done.returncode == 0:
            answer = (done.stdout.strip() or done.stderr.strip()).decode(errors="replace")
            compiler = answer.partition("\n")[0]
        elif named:
            raise Refused(f"the compiler command failed with status {done.returncode}")
    return_pictures(built, held)
    kept = make_run_folder(built, args.out, keep, count, download, loose, host, same)
    settings = [
        {"text": text, "size": len(text.encode("utf-8"))}
        for text in engine.get("setting", [])
    ]
    total = sum(item["size"] for item in files + settings)
    data = {
        "format": 1,
        "name": name,
        "source": source,
        "sha256": sha256,
        "sources": [{"source": source, "sha256": sha256}]
        + [{"source": more, "sha256": checksum} for more, checksum, _ in further(engine)],
        "files": files,
        "settings": settings,
        "size": total,
        "build": steps,
        "compiler": compiler,
        "keep": kept,
    }
    data["engine_file_sha256"] = digest(args.engine)
    if same:
        data["reproduces"] = [
            {"file": kept_name, "of": original, "sha256": download[original]}
            for kept_name, original in same.items()
        ]
    if block:
        data["page_text"] = block
    if renamed:
        data["source_name"] = {"saved": saved.name.rsplit("__", 1)[-1], "name": renamed}
    if engine.get("free-setting"):
        data["free_settings"] = engine["free-setting"]
    if host:
        data["host"] = {
            "folder": one(engine, "host"),
            "files": [{"file": file, "sha256": found} for file, found in host.items()],
        }
    if engine.get("tool"):
        data["tools"] = engine["tool"]
    if family:
        data["family"] = {"name": one(engine, "family"), "sha256": digest(family)}
    record.write_text(json.dumps(data, indent=1) + "\n", encoding="utf-8")
    print(
        f"size: {total} bytes in {len(files)} file(s) and {len(settings)} setting(s);"
        f" record: {record.name}"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", type=Path)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True, help="a new run folder")
    parser.add_argument("--sources", type=Path, default=beside("sources.json", "drivers/sources.json"))
    parser.add_argument("--checks", type=Path, default=HERE / "checks")
    parser.add_argument("--ro", action="append", default=[])
    parser.add_argument("--path", action="append", default=[])
    parser.add_argument("--memory", type=int, default=4096)
    parser.add_argument("--processes", type=int, default=128)
    parser.add_argument("--timeout", type=int, default=600)
    args = parser.parse_args()
    if shutil.which("bwrap") is None:
        sys.exit("refused: bwrap is not installed")
    try:
        build(args)
    except (Refused, OSError, tarfile.TarError, zipfile.BadZipFile) as error:
        sys.exit(f"refused: {error}")


if __name__ == "__main__":
    main()
