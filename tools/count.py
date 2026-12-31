"""Counts the bytes of a source file without its comments.

usage: count.py FILE...
A comment goes together with the blanks in front of it, and with its line if nothing else is on it.
If two words would run together, one space stays. Each line break counts as one byte.
Everything else counts: spaces, names, line breaks.
In assembly, comments start with ";".
A data file, such as a network (.nnue), holds no code: every byte of it counts.
Another file that holds no code counts whole when an engine file names it under `data`.
"""
import re,sys,os,io,tokenize
STR=r'"(?:\\.|[^"\\\n])*"'
CH=r"'(?:\\(?:x[0-9a-fA-F]+|u\{[0-9a-fA-F]+\}|[0-7]{1,3}|.)|[^'\\\n])+'"
C=re.compile(rf'(?P<keep>{STR}|{CH})|(?P<com>[ \t]*(?:/\*.*?\*/|//[^\n]*))',re.S)
# In Rust a single quote also starts a lifetime, so only complete one-character literals are kept.
RS=re.compile(rf"""(?P<keep>r(?P<h>#*)".*?"(?P=h)|{STR}|'(?:\\(?:x..|u\{{[^}}]*\}}|.)|[^'\\\n])')|(?P<com>[ \t]*(?:/\*.*?\*/|//[^\n]*))""",re.S)
class JavaScript:
    """Finds the comments of JavaScript, for strip().

    A "/" starts a comment, a regex literal or a division. Comments come first,
    because no regex starts with "//" or "/*". Otherwise the token before it
    decides: after a name, a number, a string, a regex, a template, ")", "]",
    "++" or "--" it divides, and anywhere else it starts a regex, also after a
    keyword such as "return". Strings, regexes and the text of templates are
    passed over whole; the code inside "${}" is read like any other.

    Where this can fail: a regex right after ")", as in "if (x) /a/.test(s)", is
    taken for a division, and a division right after "}", as in "({}) / 2" without
    the ")", is taken for a regex. Either matters only when "//", "/*" or a quote
    then follows on the same line. A regex does not span lines.
    """

    BEFORE_A_REGEX = frozenset(
        "await case delete do else in instanceof new of return throw typeof void yield".split()
    )
    TOKEN = re.compile(
        r"""(?P<space>\s+)
        |(?P<com>/\*.*?\*/|//[^\n]*)
        |(?P<string>"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*')
        |(?P<word>(?:[\w$]|[^\x00-\x7f\s])+)
        |(?P<other>\+\+|--|.)""",
        re.S | re.X,
    )
    REGEX = re.compile(r"/(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\[\n])+/")
    # The text of a template, up to its end or to the next "${".
    TEMPLATE = re.compile(r"(?:\\.|\$(?!\{)|[^`\\$])*(`|\$\{)", re.S)

    class Comment:
        def __init__(self, start, end):
            self.span = start, end

        def start(self):
            return self.span[0]

        def end(self):
            return self.span[1]

        def group(self, _):
            return self.span

    def finditer(self, t):
        at = done = 0  # done: where the last token or comment ended
        regex = True  # whether a "/" here starts a regex
        dot = False  # the last token was ".", so a word is a property
        braces = []  # for each open "{", whether it is a "${"
        while at < len(t):
            found = self.TOKEN.match(t, at)
            kind, token, end = found.lastgroup, found[0], found.end()
            if kind == "space":
                at = end
                continue
            if kind == "com":
                # The blanks in front go with the comment.
                start = at
                while start > done and t[start - 1] in " \t":
                    start -= 1
                yield self.Comment(start, end)
                at = done = end
                continue
            template = token == "`" or (token == "}" and braces and braces[-1])
            if template:
                if token == "}":
                    braces.pop()
                part = self.TEMPLATE.match(t, end)
                if part:
                    end = part.end()
                    regex = part[1] == "${"
                    if regex:
                        braces.append(True)
            elif token == "/" and regex and (literal := self.REGEX.match(t, at)):
                end, regex = literal.end(), False
            elif kind == "word":
                regex = token in self.BEFORE_A_REGEX and not dot
            elif kind == "string":
                regex = False
            else:
                if token == "{":
                    braces.append(False)
                elif token == "}" and braces:
                    braces.pop()
                regex = token not in (")", "]", "++", "--")
            dot = token == "."
            at = done = end


JS=JavaScript()
# Line comments start with one mark; strings are kept whole.
line=lambda start,keep:re.compile(rf"(?P<keep>{keep})|(?P<com>[ \t]*(?:{start}))",re.S)
Q=STR+r"|'(?:\\.|[^'\\\n])*'"
CS=re.compile(rf'(?P<keep>[$@]*@[$@]*"(?:[^"]|"")*"|{STR}|{CH})|(?P<com>[ \t]*(?:/\*.*?\*/|//[^\n]*))',re.S)
GO=re.compile(rf"(?P<keep>`[^`]*`|{STR}|{CH})|(?P<com>[ \t]*(?:/\*.*?\*/|//[^\n]*))",re.S)
CSS=re.compile(rf"(?P<keep>{Q})|(?P<com>[ \t]*/\*.*?\*/)",re.S)
LUA=line(r'--\[(?P<e>=*)\[.*?\](?P=e)\]|--[^\n]*',Q+r'|\[(?P<k>=*)\[.*?\](?P=k)\]')
RUBY=line(r'(?<![\w?$#])#(?!\{)[^\n]*',Q+r'|\A#![^\n]*|/(?:\\.|[^/\\\n ])(?:\\.|[^/\\\n])*/')
PS=line(r'%[^\n]*',r'\A%![^\n]*|\((?:\\.|[^()\\]|\((?:\\.|[^()\\])*\))*\)')
SED=re.compile(r'(?P<keep>\A#(?:n(?=\n)|![^\n]*))|(?P<com>(?m:^)[ \t]*#[^\n]*)')
FORTH=re.compile(r'(?P<keep>(?<!\S)(?:[.SCsc,]*"|\.\()\s[^"\n)]*["\)])|(?P<com>[ \t]*(?<!\S)(?:\\(?=\s)[^\n]*|\((?=\s)[^)]*\)))')
# Assembly with ";" comments: NASM, dasm and the like. A ";" in quotes is text.
# NASM's backquotes take "\" escapes, dasm writes a character as #'x without a
# closing quote, and the Z80 register af' opens no string.
ASM=line(r';[^\n]*',r"""(?<=#)'[^\n'](?!')|(?<=[Aa][Ff])'|"[^"\n]*"|'[^'\n]*'|`(?:\\.|[^`\\\n])*`""")
# Listings that are assembly although their name does not say so.
NAMED={'Microchess6502.txt':ASM}
KINDS={'.asm':ASM,'.a65':ASM,'.c':C,'.h':C,'.cpp':C,'.hpp':C,'.cc':C,'.java':C,'.rs':RS,'.js':JS,'.cs':CS,'.go':GO,'.css':CSS,'.lua':LUA,'.rb':RUBY,'.ps':PS,'.sed':SED,'.f':FORTH,'.fs':FORTH,'.forth':FORTH}
def python(t):
    # Lines end only at a line feed, as for tokenize: not at a form feed or 0x85.
    lines=io.StringIO(t).readlines()
    for k in reversed([k for k in tokenize.generate_tokens(io.StringIO(t).readline) if k.type==tokenize.COMMENT]):
        n,c=k.start; l=lines[n-1]; h=l[:c].rstrip(' \t')
        if not(n==1 and k.string.startswith('#!')): lines[n-1]=h+l[k.end[1]:] if h else ''
    return "".join(lines)
def strip(t,rx):
    out=[];pos=0
    for m in rx.finditer(t):
        if m.group('com') is None: continue
        out.append(t[pos:m.start()]); pos=m.end()
        before="".join(out)[-1:]; after=t[pos:pos+1]; atstart=before in('','\n'); atend=after in('','\n')
        if atstart and atend: pos+=len(after)
        elif re.match(r'\w',before or ' ') and re.match(r'\w',after or ' '): out.append(' ')
    return "".join(out)+t[pos:]
# Files that a program reads and that hold no code, so every byte counts.
DATA={'.nnue','.p'}  # `.p` is a ZX81 tape, not a text.
# Bytes that no text has: NUL and the other control characters.
BINARY=re.compile(rb'[\x00-\x08\x0e-\x1f]')
# Names of source code. A file with such a name is never taken for data.
SOURCE=set(KINDS)|set('.py .html .htm .xhtml .cxx .c++ .hh .hxx .h++ .inl .inc .ipp .tcc .s .sh .bash .pl .pm .bas .pas .f90 .for .kt .swift .ts .mjs .cjs .tcl .php .l .y .el .lisp .scm .zig .nim .d .jl .hs .ml .awk .m4 .mk .cmake'.split())
def count(f,data=False):
    """(bytes of the file, what counts). `data`: the engine file says it holds no code."""
    if data and (os.path.splitext(f)[1].lower() in SOURCE or os.path.basename(f) in NAMED): raise SystemExit('source code is never data: '+f)
    if data or os.path.splitext(f)[1].lower() in DATA:
        b=open(f,'rb').read()
        if not data and f.lower().endswith('.p') and not BINARY.search(b): raise SystemExit('unknown language: '+f)
        t=b.decode('latin-1'); return len(t),t
    t=open(f,encoding='latin-1',newline='').read().replace('\r\n','\n'); e=os.path.splitext(f)[1].lower()
    if e=='.json': t2=t  # JSON has no comments.
    elif os.path.basename(f) in NAMED: t2=strip(t,NAMED[os.path.basename(f)])
    elif e in KINDS: t2=strip(t,KINDS[e])
    elif e=='.py': t2=python(t)
    elif e in ('.html','.htm','.xhtml'): raise SystemExit(f'a web page is not counted whole, count the scripts that play chess: {f} (see `script` lines in drivers/README.md)')
    else: raise SystemExit('unknown language: '+f)
    return len(t),t2
if __name__=='__main__':
    for f in sys.argv[1:]:
        n,t=count(f); print(f'{len(t):7,} without comments, {n:7,} whole, {len(re.sub(chr(92)+"s","",t)):6,} not blank  {f}')
