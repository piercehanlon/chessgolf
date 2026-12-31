#!/usr/bin/env python3
"""Compares the Z80 core's arithmetic with another processor: the x86 of Unicorn.

usage: PYTHONPATH=... LD_LIBRARY_PATH=... python3 -B z80_x86_flags.py <emuz80>

The two share the sign, zero, half carry (AF), carry, overflow and parity flags
of 8-bit arithmetic. Every pair of operands of ADD, ADC, SUB, SBC, CP, AND, OR
and XOR is run, every value of INC, DEC, NEG and the rotates, and random pairs of
ADC HL and SBC HL, as two 8-bit steps.
"""

import random
import subprocess
import sys

from unicorn import UC_ARCH_X86, UC_MODE_16, Uc
from unicorn.x86_const import (UC_X86_REG_AX, UC_X86_REG_BX, UC_X86_REG_DX,
                               UC_X86_REG_EFLAGS)

CF, PF, AF, ZF, SF, OF = 1, 4, 16, 64, 128, 2048
uc = Uc(UC_ARCH_X86, UC_MODE_16)
uc.mem_map(0, 0x10000)
placed = {}


def x86(code, al, bl, carry, dx=0):
    at = placed.get(code)
    if at is None:
        at = placed[code] = 0x1000 + 16 * len(placed)
        uc.mem_write(at, code)
    uc.reg_write(UC_X86_REG_AX, al)
    uc.reg_write(UC_X86_REG_BX, bl)
    uc.reg_write(UC_X86_REG_DX, dx)
    uc.reg_write(UC_X86_REG_EFLAGS, 2 | carry)
    uc.emu_start(at, at + len(code))
    return uc.reg_read(UC_X86_REG_AX), uc.reg_read(UC_X86_REG_DX), uc.reg_read(UC_X86_REG_EFLAGS)


def f80(flags, overflow=True, half=True, extra=0):
    """The Z80 F byte that the x86 flags mean."""
    return ((flags & (SF | ZF | CF)) | (16 if half and flags & AF else 0)
            | (4 if flags & (OF if overflow else PF) else 0) | extra)


def main():
    cases = []  # (z80 state line, name, expected result, expected F, mask)

    def z80(code, a, f, b=0, hl=0, de=0):
        regs = [a, f, b, 0, de >> 8, de & 255, hl >> 8, hl & 255] + [0] * 8
        regs += [0, 0, 0xFF00, 0x100, 0, 0, 0]
        memory = " ".join(f"{0x100 + i:x}={v:x}" for i, v in enumerate(code))
        return " ".join(f"{n:x}" for n in regs) + " " + memory

    # name, Z80 code, x86 code, kind
    for name, code, host, kind in (
            ("add", 0x80, b"\x00\xd8", "sum"), ("adc", 0x88, b"\x10\xd8", "sum"),
            ("sub", 0x90, b"\x28\xd8", "difference"), ("sbc", 0x98, b"\x18\xd8", "difference"),
            ("and", 0xA0, b"\x20\xd8", "and"), ("xor", 0xA8, b"\x30\xd8", "logic"),
            ("or", 0xB0, b"\x08\xd8", "logic"), ("cp", 0xB8, b"\x38\xd8", "difference")):
        for a in range(256):
            for b in range(256):
                for carry in ((0, 1) if name in ("adc", "sbc") else (0,)):
                    ax, _, flags = x86(host, a, b, carry)
                    arith = kind in ("sum", "difference")
                    want = f80(flags, arith, arith,
                               2 if kind == "difference" else 16 if kind == "and" else 0)
                    cases.append((z80([code], a, carry, b), name, ax & 255, want, 0xD7))
    for name, code, host, extra in (("inc", 0x3C, b"\xfe\xc0", 0), ("dec", 0x3D, b"\xfe\xc8", 2),
                                    ("neg", 0xED, b"\xf6\xd8", 2)):
        for a in range(256):
            for carry in (0, 1):
                ax, _, flags = x86(host, a, 0, carry)
                code80 = [0xED, 0x44] if name == "neg" else [code]
                cases.append((z80(code80, a, carry), name, ax & 255, f80(flags, extra=extra), 0xD7))
    # RLC, RRC, RL, RR, SLA, SRA, SRL: result and carry from the x86 shift, and
    # sign, zero and parity of the result from "or al,al".
    for name, sub, modrm in (("rlc", 0x07, 0xC0), ("rrc", 0x0F, 0xC8), ("rl", 0x17, 0xD0),
                             ("rr", 0x1F, 0xD8), ("sla", 0x27, 0xE0), ("sra", 0x2F, 0xF8),
                             ("srl", 0x3F, 0xE8)):
        for a in range(256):
            for carry in (0, 1):
                ax, _, flags = x86(bytes([0xD0, modrm]), a, 0, carry)
                _, _, result = x86(b"\x08\xc0", ax & 255, 0, 0)
                want = f80(result, False, False) & ~1 | (flags & CF)
                cases.append((z80([0xCB, sub], a, carry), name, ax & 255, want, 0xD7))
    rng = random.Random(8086)
    for name, code, step in (("adc hl", 0x5A, 0x10), ("sbc hl", 0x52, 0x18)):
        # ADC or SBC of al with bl, then of ah with dh.
        host = bytes([step, 0xD8, step, 0xF4])
        for _ in range(20000):
            hl, de, carry = rng.randrange(65536), rng.randrange(65536), rng.randrange(2)
            if rng.random() < 0.1:
                de = hl
            ax, _, flags = x86(host, hl, de & 255, carry, de & 0xFF00)
            want = f80(flags, extra=2 if name == "sbc hl" else 0) & ~64
            want |= 64 if ax == 0 else 0
            cases.append((z80([0xED, code], 0, carry, hl=hl, de=de), name, ax, want, 0xD7))
    given = "".join(c[0] + "\n" for c in cases)
    done = subprocess.run([sys.argv[1], "--step-test"], input=given, capture_output=True,
                          text=True, check=True).stdout.splitlines()
    assert len(done) == len(cases)
    wrong = []
    for (line, name, result, flags, mask), answer in zip(cases, done):
        v = [int(w, 16) for w in answer.split()[:8]]
        got = v[6] * 256 + v[7] if " hl" in name else v[0]
        if name == "cp":
            got = result
        if got != result or v[1] & mask != flags & mask:
            wrong.append((name, line[:40], result, flags, got, v[1]))
    for w in wrong[:8]:
        print(w)
    print(f"{len(cases)} cases compared with Unicorn's x86, {len(wrong)} differ")
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
