#!/usr/bin/env python3
"""Compares the 6502 core with a second reading of the documented behaviour.

usage: python3 -I -B cpu_reference.py <emu> [<random tries per instruction>]

The model here is written apart from the core: its instruction list is by name,
its cycle counts are a table by opcode, and its decimal mode follows the steps
that Bruce Clark published ("Decimal Mode", 6502.org) in signed arithmetic.
It runs every documented instruction from random states, ADC and SBC with every
pair of operands, carry and decimal flag, and every other opcode.
"""

import random
import subprocess
import sys

# name: mode opcode, ...
OPCODES = """
ADC imm 69 zp 65 zpx 75 abs 6D abx 7D aby 79 inx 61 iny 71
AND imm 29 zp 25 zpx 35 abs 2D abx 3D aby 39 inx 21 iny 31
ASL acc 0A zp 06 zpx 16 abs 0E abx 1E
BCC rel 90
BCS rel B0
BEQ rel F0
BIT zp 24 abs 2C
BMI rel 30
BNE rel D0
BPL rel 10
BRK imp 00
BVC rel 50
BVS rel 70
CLC imp 18
CLD imp D8
CLI imp 58
CLV imp B8
CMP imm C9 zp C5 zpx D5 abs CD abx DD aby D9 inx C1 iny D1
CPX imm E0 zp E4 abs EC
CPY imm C0 zp C4 abs CC
DEC zp C6 zpx D6 abs CE abx DE
DEX imp CA
DEY imp 88
EOR imm 49 zp 45 zpx 55 abs 4D abx 5D aby 59 inx 41 iny 51
INC zp E6 zpx F6 abs EE abx FE
INX imp E8
INY imp C8
JMP abs 4C ind 6C
JSR abs 20
LDA imm A9 zp A5 zpx B5 abs AD abx BD aby B9 inx A1 iny B1
LDX imm A2 zp A6 zpy B6 abs AE aby BE
LDY imm A0 zp A4 zpx B4 abs AC abx BC
LSR acc 4A zp 46 zpx 56 abs 4E abx 5E
NOP imp EA
ORA imm 09 zp 05 zpx 15 abs 0D abx 1D aby 19 inx 01 iny 11
PHA imp 48
PHP imp 08
PLA imp 68
PLP imp 28
ROL acc 2A zp 26 zpx 36 abs 2E abx 3E
ROR acc 6A zp 66 zpx 76 abs 6E abx 7E
RTI imp 40
RTS imp 60
SBC imm E9 zp E5 zpx F5 abs ED abx FD aby F9 inx E1 iny F1
SEC imp 38
SED imp F8
SEI imp 78
STA zp 85 zpx 95 abs 8D abx 9D aby 99 inx 81 iny 91
STX zp 86 zpy 96 abs 8E
STY zp 84 zpx 94 abs 8C
TAX imp AA
TAY imp A8
TSX imp BA
TXA imp 8A
TXS imp 9A
TYA imp 98
"""
CMOS = "PHX imp DA\nPHY imp 5A\nPLX imp FA\nPLY imp 7A"

# Cycles by opcode, one row for each high digit, without page crossings.
CYCLES = """
7 6 0 0 0 3 5 0 3 2 2 0 0 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
6 6 0 0 3 3 5 0 4 2 2 0 4 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
6 6 0 0 0 3 5 0 3 2 2 0 3 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
6 6 0 0 0 3 5 0 4 2 2 0 5 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
0 6 0 0 3 3 3 0 2 0 2 0 4 4 4 0
2 6 0 0 4 4 4 0 2 5 2 0 0 5 0 0
2 6 2 0 3 3 3 0 2 2 2 0 4 4 4 0
2 5 0 0 4 4 4 0 2 4 2 0 4 4 4 0
2 6 0 0 3 3 5 0 2 2 2 0 4 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
2 6 0 0 3 3 5 0 2 2 2 0 4 4 6 0
2 5 0 0 0 4 6 0 2 4 0 0 0 4 7 0
"""
CYCLE = [int(n) for n in CYCLES.split()]
# Reads that take a cycle more when the index leaves the page.
READS = {"ADC", "AND", "CMP", "EOR", "LDA", "LDX", "LDY", "ORA", "SBC"}
FLAGS = {"C": 1, "Z": 2, "I": 4, "D": 8, "B": 16, "U": 32, "V": 64, "N": 128}


def table(text):
    found = {}
    for line in text.split("\n"):
        words = line.split()
        for mode, code in zip(words[1::2], words[2::2]):
            found[int(code, 16)] = (words[0], mode)
    return found


def signed(value):
    return value - 256 if value & 0x80 else value


def add(a, b, carry, decimal):
    """(result, N, V, Z, C) of ADC."""
    total = a + b + carry
    z = total & 0xFF == 0
    if not decimal:
        both = signed(a) + signed(b) + carry
        return total & 0xFF, total & 0x80 != 0, not -128 <= both <= 127, z, total > 255
    low = (a % 16) + (b % 16) + carry
    if low > 9:
        low = ((low + 6) % 16) + 16
    result = (a // 16) * 16 + (b // 16) * 16 + low
    both = signed(a & 0xF0) + signed(b & 0xF0) + low
    n, v = bool(both & 0x80), not -128 <= both <= 127
    if result >= 160:
        result += 96
    return result % 256, n, v, z, result >= 256


def subtract(a, b, carry, decimal):
    """(result, N, V, Z, C) of SBC: the flags are those of the binary one."""
    total = a - b - (1 - carry)
    both = signed(a) - signed(b) - (1 - carry)
    n, v = bool(total & 0x80), not -128 <= both <= 127
    z, c = total % 256 == 0, total >= 0
    if decimal:
        low = (a % 16) - (b % 16) + carry - 1
        if low < 0:
            low = ((low - 6) % 16) - 16
        total = (a // 16) * 16 - (b // 16) * 16 + low
        if total < 0:
            total -= 96
    return total % 256, n, v, z, c


class Model:
    def __init__(self, state, memory, cmos):
        self.pc, self.a, self.x, self.y, self.s, self.p = state
        self.memory, self.written = dict(memory), {}
        self.names = table(OPCODES)
        self.cmos = cmos
        if cmos:
            self.names.update(table(CMOS))

    def get(self, at):
        return self.memory.get(at % 65536, 0)

    def put(self, at, value):
        self.memory[at % 65536] = self.written[at % 65536] = value % 256

    def two(self, at):
        return self.get(at) + 256 * self.get(at + 1)

    def zero_two(self, at):
        return self.get(at % 256) + 256 * self.get((at + 1) % 256)

    def flag(self, name, on=None):
        if on is None:
            return bool(self.p & FLAGS[name])
        self.p = self.p | FLAGS[name] if on else self.p & ~FLAGS[name]

    def result(self, value):
        value %= 256
        self.flag("Z", value == 0)
        self.flag("N", value > 127)
        return value

    def push(self, value):
        self.put(256 + self.s, value)
        self.s = (self.s - 1) % 256

    def pull(self):
        self.s = (self.s + 1) % 256
        return self.get(256 + self.s)

    def step(self):
        code = self.get(self.pc)
        if code not in self.names:
            return None
        name, mode = self.names[code]
        cycles = {0xDA: 3, 0x5A: 3, 0xFA: 4, 0x7A: 4}[code] if self.cmos and code in (
            0xDA, 0x5A, 0xFA, 0x7A) else CYCLE[code]
        one, two = self.get(self.pc + 1), self.two(self.pc + 1)
        size = {"imp": 1, "acc": 1, "abs": 3, "abx": 3, "aby": 3, "ind": 3}.get(mode, 2)
        self.pc = (self.pc + size) % 65536
        at, base = None, None
        if mode == "imm":
            at = (self.pc - 1) % 65536
        elif mode == "zp":
            at = one
        elif mode == "zpx":
            at = (one + self.x) % 256
        elif mode == "zpy":
            at = (one + self.y) % 256
        elif mode == "abs":
            at = two
        elif mode in ("abx", "aby"):
            base = two
            at = (two + (self.x if mode == "abx" else self.y)) % 65536
        elif mode == "inx":
            at = self.zero_two(one + self.x)
        elif mode == "iny":
            base = self.zero_two(one)
            at = (base + self.y) % 65536
        if base is not None and name in READS and base // 256 != at // 256:
            cycles += 1
        self.run(name, mode, at, one, two)
        if mode == "rel" and self.branched:
            after = (self.pc - signed(one)) % 65536
            cycles += 1 + (after // 256 != self.pc // 256)
        return cycles

    def run(self, name, mode, at, one, two):
        value = self.get(at) if at is not None else None
        self.branched = False
        if name in ("ADC", "SBC"):
            f = add if name == "ADC" else subtract
            self.a, n, v, z, c = f(self.a, value, int(self.flag("C")), self.flag("D"))
            for flag, on in zip("NVZC", (n, v, z, c)):
                self.flag(flag, on)
        elif name in ("AND", "ORA", "EOR"):
            a = self.a
            self.a = self.result({"AND": a & value, "ORA": a | value, "EOR": a ^ value}[name])
        elif name in ("ASL", "LSR", "ROL", "ROR"):
            value = self.a if mode == "acc" else value
            carry = int(self.flag("C"))
            if name in ("ASL", "ROL"):
                self.flag("C", value >= 128)
                value = value * 2 + (carry if name == "ROL" else 0)
            else:
                self.flag("C", value % 2 == 1)
                value = value // 2 + (128 * carry if name == "ROR" else 0)
            value = self.result(value)
            if mode == "acc":
                self.a = value
            else:
                self.put(at, value)
        elif name[0] == "B" and mode == "rel":
            flag, wanted = {"BCC": ("C", False), "BCS": ("C", True), "BNE": ("Z", False),
                            "BEQ": ("Z", True), "BPL": ("N", False), "BMI": ("N", True),
                            "BVC": ("V", False), "BVS": ("V", True)}[name]
            if self.flag(flag) == wanted:
                self.pc = (self.pc + signed(one)) % 65536
                self.branched = True
        elif name == "BIT":
            self.flag("Z", self.a & value == 0)
            self.flag("N", value & 128 != 0)
            self.flag("V", value & 64 != 0)
        elif name == "BRK":
            back = (self.pc + 1) % 65536
            self.push(back // 256)
            self.push(back % 256)
            self.push(self.p | 48)
            self.flag("I", True)
            self.pc = self.two(0xFFFE)
        elif name[:2] in ("CL", "SE"):
            self.flag(name[2], name[:2] == "SE")
        elif name in ("CMP", "CPX", "CPY"):
            register = {"CMP": self.a, "CPX": self.x, "CPY": self.y}[name]
            self.result(register - value)
            self.flag("C", register >= value)
        elif name in ("DEC", "INC"):
            self.put(at, self.result(value + (1 if name == "INC" else -1)))
        elif name in ("DEX", "DEY", "INX", "INY"):
            register = name[2].lower()
            step = 1 if name[0] == "I" else -1
            setattr(self, register, self.result(getattr(self, register) + step))
        elif name == "JMP":
            if mode == "abs":
                self.pc = two
            else:
                high = two - 255 if two % 256 == 255 else two + 1
                self.pc = self.get(two) + 256 * self.get(high)
        elif name == "JSR":
            back = (self.pc - 1) % 65536
            self.push(back // 256)
            self.push(back % 256)
            self.pc = two
        elif name in ("LDA", "LDX", "LDY"):
            setattr(self, name[2].lower(), self.result(value))
        elif name in ("STA", "STX", "STY"):
            self.put(at, getattr(self, name[2].lower()))
        elif name in ("PHA", "PHX", "PHY"):
            self.push(getattr(self, name[2].lower()))
        elif name in ("PLA", "PLX", "PLY"):
            setattr(self, name[2].lower(), self.result(self.pull()))
        elif name == "PHP":
            self.push(self.p | 48)
        elif name == "PLP":
            self.p = self.pull() & ~16 | 32
        elif name == "RTI":
            self.p = self.pull() & ~16 | 32
            low = self.pull()
            self.pc = low + 256 * self.pull()
        elif name == "RTS":
            low = self.pull()
            self.pc = (low + 256 * self.pull() + 1) % 65536
        elif name in ("TAX", "TAY", "TXA", "TYA", "TSX", "TXS"):
            source, target = name[1].lower(), name[2].lower()
            value = getattr(self, source)
            setattr(self, target, value if name == "TXS" else self.result(value))
        else:
            assert name == "NOP", name

    def answer(self):
        cycles = self.step()
        if cycles is None:
            return "error"
        state = (f"{self.pc:04x} {self.a:02x} {self.x:02x} {self.y:02x} {self.s:02x}"
                 f" {self.p:02x} {cycles}")
        return state + "".join(f" {a:04x}={v:02x}" for a, v in sorted(self.written.items()))


def random_case(code, rng):
    """A state and a memory for one instruction at a random address."""
    pc = rng.randrange(0x0200, 0xFF00)
    # P as the processor keeps it: bit 5 set, B clear.
    state = [pc, rng.randrange(256), rng.randrange(256), rng.randrange(256),
             rng.randrange(256), rng.randrange(256) & ~16 | 32]
    # Low bytes near the end of a page make indexed reads cross it often.
    one, two = rng.choice([rng.randrange(256), 0xFF, 0xFE]), rng.randrange(256)
    memory = {pc: code, pc + 1: one, pc + 2: two}
    program = set(memory)
    model = Model(state, memory, False)
    x, y = state[2], state[3]
    target = one + 256 * two
    zero = [one, (one + x) % 256, (one + y) % 256, (one + 1) % 256, (one + x + 1) % 256]
    others = zero + [256 + (state[4] + i) % 256 for i in range(1, 4)]
    others += [target, target + x, target + y, target + 1, target - 255, 0xFFFE, 0xFFFF]
    for at in others:
        if at % 65536 not in program:
            memory[at % 65536] = rng.choice([0, 0xFF, rng.randrange(256)])
            model.memory[at % 65536] = memory[at % 65536]
    for at in [model.zero_two(one + x), (model.zero_two(one) + y) % 65536]:
        if at not in program:
            memory[at] = rng.randrange(256)
    return state, memory


def line(state, memory, cmos):
    pairs = " ".join(f"{a:x}={v:x}" for a, v in memory.items())
    return " ".join(f"{n:x}" for n in state) + f" {int(cmos)} {pairs}"


def main():
    emu = sys.argv[1]
    tries = int(sys.argv[2]) if len(sys.argv) > 2 else 200
    documented = table(OPCODES)
    assert len(documented) == 151, len(documented)
    assert all((CYCLE[code] > 0) == (code in documented) for code in range(256))
    rng = random.Random(6502)
    cases = []
    for cmos in (False, True):
        codes = table(CMOS) if cmos else range(256)
        for code in codes:
            for _ in range(tries if code in documented or cmos else 1):
                cases.append((*random_case(code, rng), cmos))
    for code in (0x69, 0xE9):
        for a in range(256):
            for b in range(256):
                for p in (0x20, 0x21, 0x28, 0x29):
                    cases.append(([0x400, a, 0, 0, 0xFF, p], {0x400: code, 0x401: b}, False))
    given = "".join(line(*case) + "\n" for case in cases)
    done = subprocess.run([emu, "--step-test", "1"], input=given, capture_output=True,
                          text=True, check=True)
    answers = done.stdout.splitlines()
    assert len(answers) == len(cases), (len(answers), len(cases))
    wrong = []
    for case, answer in zip(cases, answers):
        expected = Model(*case).answer()
        if expected != ("error" if answer.startswith("error ") else answer):
            wrong.append((line(*case), expected, answer))
    for text, expected, answer in wrong[:5]:
        print(f"state  {text}\nmodel  {expected}\ncore   {answer}")
    print(f"{len(cases)} single instructions compared, {len(wrong)} differ;"
          f" {len(documented)} documented opcodes, {256 - len(documented)} others refused")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
