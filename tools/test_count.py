"""Tests of how count.py reads JavaScript. Run: python3 -I -B test_count.py"""

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    "count", Path(__file__).resolve().with_name("count.py")
)
count = importlib.util.module_from_spec(spec)
spec.loader.exec_module(count)


def bare(text):
    return count.strip(text, count.JS)


class JavaScript(unittest.TestCase):
    def kept(self, *texts):
        for text in texts:
            with self.subTest(text=text):
                self.assertEqual(bare(text), text)
                # A comment after it is still found.
                self.assertEqual(bare(text + " // c"), text)

    def test_comments_go_with_their_blanks_and_lines(self):
        self.assertEqual(bare("a() // c\n  /* c */\nb()\n"), "a()\nb()\n")
        self.assertEqual(bare("var/* c */a"), "var a")

    def test_slashes_in_a_regex_are_no_comment(self):
        self.kept(
            "s.replace(/\\/\\//g, '')",
            "a = /[//]/;",
            "a = /[/*]/; b = 1 /* c */ + 2;".replace(" /* c */", ""),
            "a = /\\/*x/.test(s)",
            "a = [/a\\/\\*/, /\\]\\//]",
            "return /[^/]*/.exec(s)",
            "x = typeof /a*/ == y ? /b/ : /c/",
            "if (a) {} /x*\\//.test(s)",
        )

    def test_a_quote_in_a_regex_starts_no_string(self):
        self.assertEqual(bare("a = /'/g; // c\nb = '//'"), "a = /'/g;\nb = '//'")
        self.assertEqual(bare('a = x.split(/"/) /* c */'), 'a = x.split(/"/)')

    def test_a_division_is_no_regex(self):
        for text in ("a / 2", "f(x) / 2", "a[0] / 2", "x++ / 2", "o.in / 2", "4 / 2", "'4' / 2"):
            with self.subTest(text=text):
                self.assertEqual(bare(text + " // 3 / 1"), text)
                self.assertEqual(bare(text + "; b = c / d /* e */"), text + "; b = c / d")
        self.assertEqual(bare("a = b\n/ c // d"), "a = b\n/ c")

    def test_templates_keep_their_text(self):
        self.kept(
            "`//not ${a} /* not */`",
            "`${'}'}//`",
            "`${ {a: 1}.a }/*`",
            "`a ${`b ${c} //`} /*`",
            "`\\`//` + `\\${//`",
            "`${a / 2}//`",
            "`${ /[}`]/.source }//`",
        )
        # Inside "${}" is code, so a comment there is one.
        self.assertEqual(bare("`${a /* c */}`"), "`${a}`")

    def test_what_is_not_closed_is_kept(self):
        for text in ("a /* b", "'a\nb'", "x = (1) / 2", "`a"):
            with self.subTest(text=text):
                self.assertEqual(bare(text), text)



def counted(name, data):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / name
        path.write_bytes(data)
        return count.count(str(path))[1].encode("latin-1")


class Files(unittest.TestCase):
    def test_python_splits_lines_only_at_line_feeds(self):
        self.assertEqual(counted("a.py", b"a = 1\n\x0c\nb = 2 # c\n"), b"a = 1\n\x0c\nb = 2\n")
        self.assertEqual(counted("a.py", b"a = 1  # \xd1\x85 x\nb = 2\n"), b"a = 1\nb = 2\n")
        self.assertEqual(counted("a.py", b"a = '\x1c\x85' # c\nb # d\n"), b"a = '\x1c\x85'\nb\n")

    def test_every_byte_of_a_data_file_counts(self):
        data = b"\x00// no comment\r\n# nor this \xff"
        for name in ("a.nnue", "a.p"):
            self.assertEqual(counted(name, data), data)

    def test_a_p_file_of_plain_text_is_no_tape(self):
        with self.assertRaises(SystemExit):
            counted("a.p", b"program a;\r\nbegin end.\n\t\f")

    def test_a_file_named_as_data_counts_whole(self):
        text = b"// no comment\r\n# nor this\r\n"
        with tempfile.TemporaryDirectory() as folder:
            for name in ("a.ini", "a.net", "a.csv", "a.nn", "a.tbin.compr", "a.bin", "a.p"):
                path = Path(folder, name)
                path.write_bytes(text)
                self.assertEqual(count.count(str(path), True)[1].encode("latin-1"), text)

    def test_source_code_is_never_data(self):
        for name in ("a.c", "a.HPP", "a.py", "a.s", "a.pas", "a.js", "a.html", "Microchess6502.txt"):
            with self.subTest(name=name), self.assertRaises(SystemExit):
                count.count(name, True)

    def test_a_json_file_counts_whole_with_one_byte_for_a_line_break(self):
        self.assertEqual(counted("a.json", b'[["//", "# x"]]\r\n'), b'[["//", "# x"]]\n')

    def test_assembly_comments_go_with_their_blanks_and_lines(self):
        for name in ("a.asm", "a.a65", "Microchess6502.txt"):
            with self.subTest(name=name):
                source = b"; title\nstart:  lda #0   ; clear\n\t; alone\n  rts;\n"
                self.assertEqual(counted(name, source), b"start:  lda #0\n  rts\n")

    def test_a_semicolon_in_an_assembly_string_is_not_a_comment(self):
        for line in (
            b"db \"a;b\", 0", b"db 'a;b', 0", b"db `a\\`;b`, 0", b"mov al, ';'",
            b"cmp #';", b"lda #'a", b'lda #";"',
        ):
            with self.subTest(line=line):
                self.assertEqual(counted("a.asm", line + b"\n"), line + b"\n")
                self.assertEqual(counted("a.asm", line + b" ; it's a comment\n"), line + b"\n")

    def test_the_second_af_of_a_z80_opens_no_string(self):
        self.assertEqual(counted("a.asm", b"ex af,af' ; don't\n"), b"ex af,af'\n")

    def test_other_text_files_and_gnu_assembly_are_not_counted(self):
        # In GNU assembly ";" separates statements.
        for name in ("a.txt", "a.s"):
            with self.subTest(name=name), self.assertRaises(SystemExit):
                counted(name, b"a ; b\n")

    def test_a_web_page_is_refused(self):
        for name in ("p.html", "p.HTM", "p.xhtml"):
            with self.subTest(name=name), self.assertRaises(SystemExit) as refused:
                counted(name, b"<script>a()</script>")
            self.assertIn("count the scripts", str(refused.exception))


if __name__ == "__main__":
    unittest.main()
