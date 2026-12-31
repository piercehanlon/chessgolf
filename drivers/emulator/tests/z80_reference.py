#!/usr/bin/env python3
"""Compares the Z80 core with a second reading of the documented behaviour.

usage: python3 -I -B z80_reference.py <emuz80> [<random tries per instruction>]

The model here is written apart from the core: its instructions are a list of
the forms in Zilog's manual with their T states, and DAA is the manual's table.
No Z80 chip and no other Z80 emulator was compared. z80_x86_flags.py compares
the arithmetic flags with another processor. The undocumented flag bits 3 and 5
and the flags that the manual calls unknown are not compared. The halves of IX
and IY are not in the manual; they are modeled as H and L would be.
"""

import itertools
import random
import subprocess
import sys

C, N, P, H, Z, S = 1, 2, 4, 16, 64, 128
ALL = C | N | P | H | Z | S
ORDER = ("a f b c d e h l a_ f_ b_ c_ d_ e_ h_ l_".split(), "ix iy sp pc i r iff".split())
NAMES = ORDER[0] + ORDER[1]

R = dict(enumerate("b c d e h l - a".split()))
R.pop(6)
RR = dict(enumerate("bc de hl sp".split()))
QQ = dict(enumerate("bc de hl af".split()))
CC = dict(enumerate("nz z nc c po pe p m".split()))
ALU = dict(enumerate("add adc sub sbc and xor or cp".split()))
ROT = {0: "rlc", 1: "rrc", 2: "rl", 3: "rr", 4: "sla", 5: "sra", 7: "srl"}
BITS = {n: str(n) for n in range(8)}

# (prefix, code bits, name, operands, T states or "taken/not taken")
FORMS = """
- 01dddsss ld d,s 4
- 00ddd110 ld d,n 7
- 01ddd110 ld d,(hl) 7
- 01110sss ld (hl),s 7
- 00110110 ld (hl),n 10
- 00001010 ld a,(bc) 7
- 00011010 ld a,(de) 7
- 00111010 ld a,(nn) 13
- 00000010 ld (bc),a 7
- 00010010 ld (de),a 7
- 00110010 ld (nn),a 13
- 00rr0001 ld r,nn 10
- 00101010 ld hl,(nn) 16
- 00100010 ld (nn),hl 16
- 11111001 ld sp,hl 6
- 11qq0101 push q 11
- 11qq0001 pop q 10
- 11101011 ex de,hl 4
- 00001000 exaf - 4
- 11011001 exx - 4
- 11100011 ex (sp),hl 19
- 10ooo sss alu o,s 4
- 10ooo110 alu o,(hl) 7
- 11ooo110 alu o,n 7
- 00ddd100 inc d 4
- 00110100 inc (hl) 11
- 00ddd101 dec d 4
- 00110101 dec (hl) 11
- 00100111 daa - 4
- 00101111 cpl - 4
- 00111111 ccf - 4
- 00110111 scf - 4
- 00000000 nop - 4
- 11110011 di - 4
- 11111011 ei - 4
- 00rr1001 add hl,r 11
- 00rr0011 incw r 6
- 00rr1011 decw r 6
- 00000111 rlca - 4
- 00001111 rrca - 4
- 00010111 rla - 4
- 00011111 rra - 4
- 11000011 jp nn 10
- 11ccc010 jpc c,nn 10
- 00011000 jr off 12
- 00111000 jrc c,off 12/7
- 00110000 jrc nc,off 12/7
- 00101000 jrc z,off 12/7
- 00100000 jrc nz,off 12/7
- 11101001 jp hl 4
- 00010000 djnz off 13/8
- 11001101 call nn 17
- 11ccc100 callc c,nn 17/10
- 11001001 ret - 10
- 11ccc000 retc c 11/5
- 11ttt111 rst t 11
cb 00mmm sss rot m,s 8
cb 00mmm110 rot m,(hl) 15
cb 01bbbsss bit b,s 8
cb 01bbb110 bit b,(hl) 12
cb 10bbbsss res b,s 8
cb 10bbb110 res b,(hl) 15
cb 11bbbsss set b,s 8
cb 11bbb110 set b,(hl) 15
ed 01010111 ld a,i 9
ed 01011111 ld a,r 9
ed 01000111 ld i,a 9
ed 01001111 ld r,a 9
ed 01rr1011 ld r,(nn) 20
ed 01rr0011 ld (nn),r 20
ed 10100000 ldi - 16
ed 10110000 ldir - 21/16
ed 10101000 ldd - 16
ed 10111000 lddr - 21/16
ed 10100001 cpi - 16
ed 10110001 cpir - 21/16
ed 10101001 cpd - 16
ed 10111001 cpdr - 21/16
ed 01000100 neg - 8
ed 01000110 im 0 8
ed 01010110 im 1 8
ed 01011110 im 2 8
ed 01rr1010 adc hl,r 15
ed 01rr0010 sbc hl,r 15
ed 01101111 rld - 18
ed 01100111 rrd - 18
ed 01001101 reti - 14
ed 01000101 retn - 14
"""

# The IX forms; IY has the same ones behind FD.
INDEXED = """
01ddd110 ld d,(x) 19
01110sss ld (x),s 19
00110110 ld (x),n 19
10ooo110 alu o,(x) 19
00110100 inc (x) 23
00110101 dec (x) 23
00100001 ld x,nn 14
00101010 ld x,(nn) 20
00100010 ld (nn),x 20
11111001 ld sp,x 10
11100101 push x 15
11100001 pop x 14
11100011 ex (sp),x 23
00001001 add x,bc 15
00011001 add x,de 15
00101001 add x,x 15
00111001 add x,sp 15
00100011 incw x 10
00101011 decw x 10
11101001 jp x 8
"""
INDEXED_CB = """
00mmm110 rot m,(x) 23
01bbb110 bit b,(x) 20
10bbb110 res b,(x) 23
11bbb110 set b,(x) 23
"""
# Not documented: H and L in these forms become the halves of IX or IY.
HALVES = ("h", "l")


def halves(found):
    for prefix, register in ((0xDD, "ix"), (0xFD, "iy")):
        for code in range(256):
            entry = found.get((code,))
            if not entry or entry[0] not in ("ld", "alu", "inc", "dec"):
                continue
            name, words, cycles = entry
            if any(w.startswith("(") or w == "nn" for w in words):
                continue
            if not any(w in HALVES for w in words):
                continue
            renamed = [register + w if w in HALVES else w for w in words]
            found[(prefix, code)] = (name, renamed, [cycles[0] + 4])


FIELDS = {"d": R, "s": R, "r": RR, "q": QQ, "c": CC, "o": ALU, "m": ROT, "b": BITS,
          "t": {n: str(n * 8) for n in range(8)}}


def expand(bits, operands):
    """(code, operands) for every filling of the letters in a code pattern."""
    bits = bits.replace(" ", "")
    letters = sorted({c for c in bits if c not in "01"})
    for values in itertools.product(*(FIELDS[c] for c in letters)):
        code, words = bits, operands.split(",")
        for letter, value in zip(letters, values):
            width = bits.count(letter)
            code = code.replace(letter * width, format(value, f"0{width}b"))
            words = [FIELDS[letter][value] if w == letter else w for w in words]
        yield int(code, 2), words


def table():
    found = {}

    def add(prefix, bits, name, operands, cycles):
        for code, words in expand(bits, operands):
            key = prefix + (code,)
            # A later, more exact form such as (hl) has the code of no register.
            assert key not in found or found[key][0] == "ld", (key, name)
            found[key] = (name, words, [int(n) for n in cycles.split("/")])

    for line in FORMS.strip().split("\n"):
        words = line.split()
        prefix, cycles = words[0], words[-1]
        bits = "".join(words[1:-3])
        add(() if prefix == "-" else (int(prefix, 16),), bits, words[-3], words[-2], cycles)
    for prefix in (0xDD, 0xFD):
        for text, inner in ((INDEXED, ()), (INDEXED_CB, (0xCB,))):
            for line in text.strip().split("\n"):
                bits, name, operands, cycles = line.split()
                register = "ix" if prefix == 0xDD else "iy"
                add((prefix,) + inner, bits, name, operands.replace("x", register)
                    if name != "exx" else operands, cycles)
    halves(found)
    return found


TABLE = table()


def parity(v):
    return P if bin(v).count("1") % 2 == 0 else 0


def sz(v):
    return (S if v & 128 else 0) | (Z if v == 0 else 0)


def signed(v, bits=8):
    return v - (1 << bits) if v >> (bits - 1) else v


def daa_table():
    """The manual's DAA table: (N, C, high digit, H, low digit) to (add, C)."""
    rows = """
    0 0 0-9 0 0-9 00 0
    0 0 0-8 0 A-F 06 0
    0 0 0-9 1 0-3 06 0
    0 0 A-F 0 0-9 60 1
    0 0 9-F 0 A-F 66 1
    0 0 A-F 1 0-3 66 1
    0 1 0-2 0 0-9 60 1
    0 1 0-2 0 A-F 66 1
    0 1 0-3 1 0-3 66 1
    1 0 0-9 0 0-9 00 0
    1 0 0-8 1 6-F FA 0
    1 1 7-F 0 0-9 A0 1
    1 1 6-7 1 6-F 9A 1
    """
    found = {}
    for line in rows.strip().split("\n"):
        n, c, high, h, low, add, out = line.split()
        span = lambda t: range(int(t[0], 16), int(t[-1], 16) + 1)
        for i, j in itertools.product(span(high), span(low)):
            found[int(n), int(c), i, int(h), j] = (int(add, 16), int(out))
    return found


DAA = daa_table()


class Model:
    def __init__(self, state, memory):
        self.v = dict(zip(NAMES, state))
        self.memory, self.written = dict(memory), {}
        # Flags that the manual defines; the others are not compared.
        self.known = ALL

    def get8(self, at):
        return self.memory.get(at % 65536, 0)

    def put8(self, at, value):
        self.memory[at % 65536] = self.written[at % 65536] = value % 256

    def get16(self, at):
        return self.get8(at) + 256 * self.get8(at + 1)

    def put16(self, at, value):
        self.put8(at, value)
        self.put8(at + 1, value >> 8)

    def pair(self, name):
        if name in ("ix", "iy", "sp", "pc"):
            return self.v[name]
        return 256 * self.v[name[0]] + self.v[name[1]]

    def set_pair(self, name, value):
        value %= 65536
        if name in ("ix", "iy", "sp", "pc"):
            self.v[name] = value
        else:
            self.v[name[0]], self.v[name[1]] = divmod(value, 256)

    def fetch(self, count=1):
        value = self.get8(self.v["pc"]) if count == 1 else self.get16(self.v["pc"])
        self.set_pair("pc", self.v["pc"] + count)
        return value

    def push(self, value):
        self.set_pair("sp", self.v["sp"] - 2)
        self.put16(self.v["sp"], value)

    def pop(self):
        value = self.get16(self.v["sp"])
        self.set_pair("sp", self.v["sp"] + 2)
        return value

    def refresh(self):
        r = self.v["r"]
        self.v["r"] = (r & 128) | ((r + 1) & 127)

    def address(self, word):
        inner = word.strip("()")
        if inner == "nn":
            return self.nn
        if inner in ("ix", "iy"):
            return (self.v[inner] + signed(self.d)) % 65536
        return self.pair(inner)

    def half(self, word, value=None):
        """ixh, ixl, iyh or iyl."""
        high, low = divmod(self.v[word[:2]], 256)
        if value is None:
            return high if word[2] == "h" else low
        high, low = (value, low) if word[2] == "h" else (high, value)
        self.v[word[:2]] = high * 256 + low

    def get(self, word):
        if word in ("ixh", "ixl", "iyh", "iyl"):
            return self.half(word)
        if word == "n":
            return self.n
        if word == "nn":
            return self.nn
        if word[0] == "(":
            return self.get8(self.address(word))
        return self.v[word] if word in self.v else self.pair(word)

    def put(self, word, value):
        if word in ("ixh", "ixl", "iyh", "iyl"):
            self.half(word, value % 256)
        elif word[0] == "(":
            self.put8(self.address(word), value)
        elif word in "abcdehlir":
            self.v[word] = value % 256
        else:
            self.set_pair(word, value)

    def step(self):
        self.refresh()
        key = (self.fetch(),)
        if key[0] in (0xCB, 0xED, 0xDD, 0xFD):
            if key[0] in (0xDD, 0xFD):
                self.refresh()
                key += (self.fetch(),)
                if key[1] == 0xCB:
                    self.d = self.fetch()
                    key += (self.fetch(),)
            else:
                self.refresh()
                key += (self.fetch(),)
        if key not in TABLE:
            return None
        name, words, cycles = TABLE[key]
        indexed = any(w in ("(ix)", "(iy)") for w in words)
        if indexed and len(key) == 2:
            self.d = self.fetch()
        if "n" in words:
            self.n = self.fetch()
        if "nn" in words or "(nn)" in words:
            self.nn = self.fetch(2)
        if "off" in words:
            self.e_ = self.fetch()
        taken = self.run(name, words)
        return cycles[0 if taken is not False else -1]

    def holds(self, condition):
        bit = {"z": Z, "c": C, "pe": P, "m": S}
        opposite = {"nz": "z", "nc": "c", "po": "pe", "p": "m"}
        if condition in opposite:
            return not self.v["f"] & bit[opposite[condition]]
        return bool(self.v["f"] & bit[condition])

    def flags(self, value, keep=0):
        self.v["f"] = (self.v["f"] & keep) | value

    def arithmetic(self, a, b, carry, minus, bits=8):
        """(result, flags) of an addition or subtraction with carry."""
        sign = -1 if minus else 1
        total = a + sign * (b + carry)
        half = 1 << (bits - 4)
        nibble = a % half + sign * (b % half + carry)
        both = signed(a, bits) + sign * (signed(b, bits) + carry)
        out = total % (1 << bits)
        f = (S if out >> (bits - 1) else 0) | (Z if out == 0 else 0)
        f |= H if not 0 <= nibble < half else 0
        f |= P if not -(1 << bits - 1) <= both < (1 << bits - 1) else 0
        f |= C if not 0 <= total < (1 << bits) else 0
        return out, f | (N if minus else 0)

    def rotated(self, how, value):
        bits = [(value >> i) & 1 for i in range(8)]
        carry = self.v["f"] & C
        if how in ("rlc", "rl", "sla"):
            new = {"rlc": bits[7], "rl": carry, "sla": 0}[how]
            out, c = [new] + bits[:7], bits[7]
        else:
            new = {"rrc": bits[0], "rr": carry, "sra": bits[7], "srl": 0}[how]
            out, c = bits[1:] + [new], bits[0]
        return sum(b << i for i, b in enumerate(out)), c

    def run(self, name, words):
        v = self.v
        x = words[0]
        y = words[1] if len(words) > 1 else None
        if name == "ld":
            wide = x in ("bc", "de", "hl", "sp", "ix", "iy") or y in ("hl", "bc", "de", "sp", "ix", "iy")
            wide = wide and x not in ("(bc)", "(de)") and y not in ("(bc)", "(de)")
            narrow = list(R.values()) + ["n", "ixh", "ixl", "iyh", "iyl"]
            wide = wide and not (x in narrow or y in narrow)
            if wide and x == "(nn)":
                self.put16(self.nn, self.pair(y))
            elif wide and y == "(nn)":
                self.set_pair(x, self.get16(self.nn))
            elif wide:
                self.set_pair(x, self.nn if y == "nn" else self.pair(y))
            else:
                value = self.get(y)
                self.put(x, value)
                if x == "a" and y in ("i", "r"):
                    self.flags(sz(value) | (P if v["iff"] else 0), C)
        elif name == "push":
            self.push(self.pair("af" if x == "af" else x))
        elif name == "pop":
            self.set_pair(x, self.pop())
        elif name == "ex":
            if x == "de":
                de, hl = self.pair("de"), self.pair("hl")
                self.set_pair("de", hl)
                self.set_pair("hl", de)
            else:
                value = self.get16(v["sp"])
                self.put16(v["sp"], self.pair(y))
                self.set_pair(y, value)
        elif name in ("exaf", "exx"):
            for r in ("af" if name == "exaf" else "bcdehl"):
                v[r], v[r + "_"] = v[r + "_"], v[r]
        elif name == "alu":
            value, carry = self.get(y), v["f"] & C
            if x in ("add", "adc", "sub", "sbc", "cp"):
                out, f = self.arithmetic(v["a"], value, carry if x in ("adc", "sbc") else 0,
                                         x in ("sub", "sbc", "cp"))
            else:
                out = {"and": v["a"] & value, "xor": v["a"] ^ value, "or": v["a"] | value}[x]
                f = sz(out) | parity(out) | (H if x == "and" else 0)
            self.flags(f)
            if x != "cp":
                v["a"] = out
        elif name in ("inc", "dec"):
            out, f = self.arithmetic(self.get(x), 1, 0, name == "dec")
            self.put(x, out)
            self.flags(f & ~C, C)
        elif name == "daa":
            a, f = v["a"], v["f"]
            found = DAA.get((int(bool(f & N)), f & C, a >> 4, int(bool(f & H)), a & 15))
            if found is None:
                # Not in the table: no addition or subtraction leaves this.
                return "outside"
            add, carry = found
            out = (a + add) % 256
            half = H if (a ^ out) & 16 else 0
            v["a"] = out
            self.flags(sz(out) | parity(out) | half | (C if carry else 0), N)
        elif name == "cpl":
            v["a"] ^= 255
            v["f"] |= H | N
        elif name == "ccf":
            old = v["f"] & C
            self.flags((H if old else 0) | (old ^ C), S | Z | P)
        elif name == "scf":
            self.flags(C, S | Z | P)
        elif name == "neg":
            v["a"], f = self.arithmetic(0, v["a"], 0, True)
            self.flags(f)
        elif name in ("di", "ei"):
            v["iff"] = int(name == "ei")
        elif name == "add":
            a, b = self.pair(x), self.pair(y)
            f = (C if a + b > 0xFFFF else 0) | (H if a % 4096 + b % 4096 > 4095 else 0)
            self.set_pair(x, a + b)
            self.flags(f, S | Z | P)
        elif name in ("adc", "sbc"):
            out, f = self.arithmetic(self.pair(x), self.pair(y), v["f"] & C, name == "sbc", 16)
            self.set_pair(x, out)
            self.flags(f)
        elif name in ("incw", "decw"):
            self.set_pair(x, self.pair(x) + (1 if name == "incw" else -1))
        elif name in ("rlca", "rrca", "rla", "rra"):
            v["a"], c = self.rotated(name[:-1], v["a"])
            self.flags(c, S | Z | P)
        elif name == "rot":
            out, c = self.rotated(x, self.get(y))
            self.put(y, out)
            self.flags(sz(out) | parity(out) | c)
        elif name == "bit":
            zero = not self.get(y) >> int(x) & 1
            self.flags((Z if zero else 0) | H, C)
            self.known = C | H | N | Z
        elif name in ("res", "set"):
            mask = 1 << int(x)
            self.put(y, self.get(y) & ~mask if name == "res" else self.get(y) | mask)
        elif name in ("ldi", "ldir", "ldd", "lddr", "cpi", "cpir", "cpd", "cpdr"):
            step = 1 if name[2] == "i" else -1
            value = self.get8(self.pair("hl"))
            self.set_pair("hl", self.pair("hl") + step)
            self.set_pair("bc", self.pair("bc") - 1)
            left = self.pair("bc") != 0
            if name[0] == "l":
                self.put8(self.pair("de"), value)
                self.set_pair("de", self.pair("de") + step)
                self.flags(P if left else 0, S | Z | C)
                again = left
            else:
                out, f = self.arithmetic(v["a"], value, 0, True)
                self.flags((f & (S | Z | H)) | N | (P if left else 0), C)
                again = left and out != 0
            if name.endswith("r") and again:
                self.set_pair("pc", v["pc"] - 2)
                return True
            return False
        elif name in ("rld", "rrd"):
            at = self.pair("hl")
            a, m = v["a"], self.get8(at)
            digits = [a & 15, m >> 4, m & 15]
            digits = digits[1:] + digits[:1] if name == "rld" else digits[-1:] + digits[:-1]
            v["a"] = (a & 0xF0) | digits[0]
            self.put8(at, digits[1] * 16 + digits[2])
            self.flags(sz(v["a"]) | parity(v["a"]), C)
        elif name in ("jp", "jpc"):
            if name == "jp":
                self.set_pair("pc", self.nn if x == "nn" else self.pair(x))
            elif self.holds(x):
                self.set_pair("pc", self.nn)
        elif name in ("jr", "jrc", "djnz"):
            if name == "djnz":
                v["b"] = (v["b"] - 1) % 256
                go = v["b"] != 0
            else:
                go = name == "jr" or self.holds(x)
            if go:
                self.set_pair("pc", v["pc"] + signed(self.e_))
            return go
        elif name in ("call", "callc"):
            go = name == "call" or self.holds(x)
            if go:
                self.push(v["pc"])
                self.set_pair("pc", self.nn)
            return go
        elif name in ("ret", "retc", "reti", "retn"):
            go = name != "retc" or self.holds(x)
            if go:
                self.set_pair("pc", self.pop())
            return go
        elif name == "rst":
            self.push(v["pc"])
            self.set_pair("pc", int(x))
        else:
            assert name in ("nop", "im"), name
        return None


def random_case(key, rng, a=None, f=None):
    state = [rng.randrange(256) for _ in ORDER[0]]
    pc = rng.randrange(0x0200, 0xFF00)
    state += [rng.randrange(65536), rng.randrange(65536), rng.randrange(65536), pc,
              rng.randrange(256), rng.randrange(256), rng.randrange(2)]
    if a is not None:
        state[0], state[1] = a, f
    # Small counts make the repeating instructions end here too.
    if rng.random() < 0.3:
        state[2], state[3] = 0, rng.choice([1, 2])
    code = list(key[:-1]) if len(key) == 3 else list(key)
    code += ([rng.randrange(256), key[-1]] if len(key) == 3
             else [rng.randrange(256) for _ in range(3)])
    memory = {pc + i: b for i, b in enumerate(code)}
    values = dict(zip(NAMES, state))
    near = [values[h] * 256 + values[low] for h, low in ("bc", "de", "hl")]
    near += [values["sp"], values["sp"] + 1]
    for reg in ("ix", "iy"):
        near += [values[reg] + i for i in range(-128, 128, 1)] if len(key) > 1 and key[0] in (
            0xDD, 0xFD) else []
    nn = memory[pc + len(key)] + 256 * memory.get(pc + len(key) + 1, 0)
    near += [nn, nn + 1]
    for at in near:
        if at % 65536 not in memory:
            # Often the accumulator itself, for CPIR.
            memory[at % 65536] = rng.choice([state[0], 0, 0xFF, rng.randrange(256)])
    return state, memory


def line(state, memory):
    pairs = " ".join(f"{a:x}={v:x}" for a, v in memory.items())
    return " ".join(f"{n:x}" for n in state) + " " + pairs


def main():
    emu = sys.argv[1]
    tries = int(sys.argv[2]) if len(sys.argv) > 2 else 100
    rng = random.Random(80)
    cases = [random_case(key, rng) for key in sorted(TABLE) for _ in range(tries)]
    # Every pair of operands of the eight arithmetic instructions, and every
    # state that DAA can be given.
    for operation in range(8):
        for a in range(256):
            for b in range(256):
                for carry in ((0, C) if operation in (1, 3) else (0,)):
                    state, memory = random_case((0xC6 + 8 * operation,), rng, a, carry)
                    memory[state[19] + 1] = b
                    cases.append((state, memory))
    for a in range(256):
        for f in range(256):
            cases.append(random_case((0x27,), rng, a, f))
    # Every other code is refused.
    other = []
    for prefix in ((), (0xCB,), (0xED,), (0xDD,), (0xFD,), (0xDD, 0xCB), (0xFD, 0xCB)):
        for code in range(256):
            key = prefix + (code,)
            if key not in TABLE and (prefix or code not in (0xCB, 0xED, 0xDD, 0xFD)) and not (
                    code == 0xCB and prefix in ((0xDD,), (0xFD,))):
                other.append(random_case(key, rng))
    cases += other
    given = "".join(line(*case) + "\n" for case in cases)
    done = subprocess.run([emu, "--step-test"], input=given, capture_output=True,
                          text=True, check=True)
    answers = done.stdout.splitlines()
    assert len(answers) == len(cases), (len(answers), len(cases))
    wrong, skipped = [], 0
    for case, answer in zip(cases, answers):
        model = Model(*case)
        cycles = model.step()
        if cycles is None:
            if not answer.startswith("error "):
                wrong.append((line(*case), "error", answer))
            continue
        words = answer.split()
        if words[0] == "error":
            wrong.append((line(*case), model.v, answer))
            continue
        if model.v.get("outside") or (TABLE_DAA(case) and outside(case)):
            skipped += 1
            continue
        got = [int(w, 16) for w in words[:23]]
        want = [model.v[n] for n in NAMES]
        for at in (1,):
            got[at] &= model.known
            want[at] &= model.known
        writes = {int(a, 16): int(b, 16) for a, b in (w.split("=") for w in words[24:])}
        if got != want or int(words[23]) != cycles or writes != model.written:
            differ = [f"{n} {w:x}/{g:x}" for n, w, g in zip(NAMES, want, got) if w != g]
            wrong.append((line(*case)[:80], f"{differ} cycles {cycles}/{words[23]}"
                          f" writes {model.written}/{writes}", ""))
    for text in wrong[:8]:
        print(*text, sep="\n  ")
    print(f"{len(cases)} single instructions compared, {len(wrong)} differ;"
          f" {len(TABLE)} documented codes, {len(other)} others refused,"
          f" {skipped} DAA states that the manual does not define skipped")
    sys.exit(1 if wrong else 0)


def TABLE_DAA(case):
    state, memory = case
    return memory[state[19]] == 0x27


def outside(case):
    a, f = case[0][0], case[0][1]
    return (int(bool(f & N)), f & C, a >> 4, int(bool(f & H)), a & 15) not in DAA


if __name__ == "__main__":
    main()
