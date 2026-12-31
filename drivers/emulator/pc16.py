#!/usr/bin/env python3
"""Runs one 16-bit x86 program, a DOS .com file or a boot sector.

usage: python3 -B pc16.py file=<program> mode=com|boot [seed=<n>]
                          [first=<code>,<board>] [count=1] [zero=<sign>]
                          [board=<row>,<column> [blank=<sign>]
                           [cursor=1] [files=<8 letters>] [ranks=<8 digits>]]
                          [answer=1] [mirror=1] [compact=1]

The processor is Unicorn's. A line on standard input becomes keys, and what the
program writes to the screen becomes lines on standard output. It knows no
chess. It gives the program the BIOS and DOS calls below and nothing else; any
other call, port or place stops it.

  int 16h AH=00h   wait for a key
  int 10h AH=00h   set the screen mode (the screen is cleared)
  int 10h AH=02h   set the cursor's row and column
  int 10h AH=0Eh   write one character
  int 10h AH=13h   write a string at a row and column
  int 20h          end the program (com only)
  int 21h AH=01h   wait for a key and write its character (com only)
  int 21h AH=09h   write the string up to "$", with tabs and line ends (com only)
  int 29h          write one character (com only)
  in  port 40h     the timer: a fixed sequence from seed=, so that the same
                   input gives the same output

first=: the program moves before it shows any board. When it reaches <code> for
the first time, the 8 rows of 8 characters at <board>, 16 bytes apart, are
printed and the program waits for one line before it goes on.

zero=: the sign written for a zero byte of int 29h, which a PC screen shows as a
blank.

board=<row>,<column>: the program draws by writing into the text screen's memory
at B800:0000. <row>,<column> is the screen place of the upper left square of its
board, with one place for each square. Each time the program waits for a key, the
8 rows of 8 places from there are printed, a blank or zero place as blank= (a
point). Modes 0 and 1 have 40 columns, the others 80.

cursor=1: for a program in which squares are picked with the arrow keys and
Enter, on the board of board=. A line such as e2e4 is typed as the arrows from
where the program last put its cursor, Enter, the arrows to the end square and
Enter. A fifth character is typed before the last Enter. The line "go" is Enter
twice on the same square. files= names the columns from the left (abcdefgh) and
ranks= the rows from the top (87654321).

answer=1: for a program that writes the typed move and then its answer as four
characters each, with nothing between them. When it has written eight or more
characters since it last waited, the line "move <the last four>" is added. When
it has written nothing after a typed line, which is how such a program leaves a
move untaken, the line "emulator: nothing written" is added.

mirror=1: for a program that counts the ranks from the other side. Rank digits
1 to 8 become 8 to 1 in the typed keys and in the line that answer= adds. What
the program writes itself is left as it is.

compact=1: empty lines in what the program writes with int 29h are left out, so
that a board drawn with a blank line between its ranks can be read as eight
lines in a row.

count=1 prints the number of instructions run so far each time the program
waits. It is slow and only for measuring.
"""

import sys

from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_HOOK_INSN, UC_HOOK_INTR, UC_MODE_16, Uc, UcError
from unicorn import x86_const as x86

COM_SEGMENT = 0x1000
MEMORY = 0x110000
# The scan codes of the keys of a PC, by character.
SCAN = {c: code for row, first in (("1234567890", 0x02), ("qwertyuiop", 0x10),
                                   ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C))
        for code, c in enumerate(row, first)}
SCAN["\r"] = 0x1C
ENTER = 0x1C0D
# Up, down, left and right: a scan code and no character.
UP, DOWN, LEFT, RIGHT = 0x4800, 0x5000, 0x4B00, 0x4D00
TEXT_SCREEN = 0xB8000
MIRROR = str.maketrans("12345678", "87654321")


class Stop(Exception):
    pass


class Machine:
    def __init__(self, settings):
        self.settings = settings
        self.uc = Uc(UC_ARCH_X86, UC_MODE_16)
        self.uc.mem_map(0, MEMORY)
        self.keys = []
        # Rows that were written with int 10h AH=13h: {row: [characters]}.
        self.screen, self.drawn = {}, False
        self.column = 0
        # Where int 10h AH=02h put the cursor, and the width of the screen.
        self.cursor, self.width = (0, 0), 80
        # The characters written one by one since the program last waited.
        self.said = []
        self.typed = False
        self.zero = settings.get("zero", "\0").encode("latin-1")
        self.video = "board" in settings
        self.random = int(settings.get("seed", "1"))
        self.instructions = 0
        self.failed = None
        self.out = sys.stdout.buffer
        self.boot = settings.get("mode") == "boot"
        self.load()
        if self.video:
            self.clear_screen()
        self.uc.hook_add(UC_HOOK_INTR, self.guard(self.interrupt))
        self.uc.hook_add(UC_HOOK_INSN, self.guard(self.port_in), aux1=x86.UC_X86_INS_IN)
        self.uc.hook_add(UC_HOOK_INSN, self.guard(self.port_out), aux1=x86.UC_X86_INS_OUT)
        if "first" in settings:
            code, board = (int(v, 16) for v in settings["first"].split(","))
            self.board = self.base + board
            self.first_hook = self.uc.hook_add(
                UC_HOOK_CODE, self.guard(self.first), begin=self.base + code, end=self.base + code)
        if settings.get("count"):
            self.uc.hook_add(UC_HOOK_CODE, self.count)

    def load(self):
        with open(self.settings["file"], "rb") as program:
            code = program.read()
        uc = self.uc
        if self.boot:
            # As a BIOS leaves it: the sector at 0000:7C00.
            if len(code) != 512 or code[510:] != b"\x55\xaa":
                raise Stop("not a boot sector of 512 bytes")
            segment, self.start, stack = 0, 0x7C00, 0x7C00
            uc.mem_write(0x7C00, code)
            registers = {}
        else:
            # As DOS starts a .com file: a zero word on the stack, and AX=0,
            # CX=00FFh, SI=IP, DI=SP, DX=the segment.
            segment, self.start, stack = COM_SEGMENT, 0x100, 0xFFFE
            uc.mem_write(segment * 16, b"\xcd\x20")
            uc.mem_write(segment * 16 + 0x100, code)
            registers = {x86.UC_X86_REG_CX: 0x00FF, x86.UC_X86_REG_DX: segment,
                         x86.UC_X86_REG_SI: 0x100, x86.UC_X86_REG_DI: 0xFFFE,
                         x86.UC_X86_REG_BP: 0x091C}
        self.base = segment * 16
        for register in (x86.UC_X86_REG_CS, x86.UC_X86_REG_DS, x86.UC_X86_REG_ES,
                         x86.UC_X86_REG_SS):
            uc.reg_write(register, segment)
        uc.reg_write(x86.UC_X86_REG_SP, stack)
        for register, value in registers.items():
            uc.reg_write(register, value)

    def guard(self, hook):
        """A hook whose errors stop the machine and are reported."""
        def guarded(uc, *args):
            try:
                return hook(*args[:-1])
            except Exception as error:
                self.failed = error
                uc.emu_stop()
                return 0
        return guarded

    def clear_screen(self):
        self.uc.mem_write(TEXT_SCREEN, b" \x07" * (self.width * 25))

    def show_screen(self):
        top, left = (int(v) for v in self.settings["board"].split(","))
        blank = self.settings.get("blank", ".").encode("latin-1")
        if self.column:
            self.write(b"\n")
        for row in range(top, top + 8):
            at = TEXT_SCREEN + 2 * (row * self.width + left)
            cells = bytes(self.uc.mem_read(at, 16))[::2]
            self.write(cells.replace(b"\0", b" ").replace(b" ", blank) + b"\n")

    def teletype(self, byte):
        """One character, as int 29h and int 21h write it."""
        data = bytes([byte]) if byte else self.zero
        self.said.append(data.decode("latin-1"))
        if self.settings.get("compact") and (byte == 13 or byte == 10 and not self.column):
            return
        # Not flushed: the line goes out when it ends or the program waits, so
        # that it does not depend on how long the program thinks.
        self.write(data)

    def string(self, segment, at):
        """int 21h AH=09h: writes up to the "$" as the screen shows it, with a tab
        to the next eighth place and a new line after the last place of a row."""
        for _ in range(0x10000):
            byte = self.uc.mem_read(segment + at, 1)[0]
            at = (at + 1) & 0xFFFF
            if byte == ord("$"):
                self.out.flush()
                return
            if byte in (10, 13):
                self.write(bytes([byte]))
                continue
            for _ in range(8 - self.column % 8 if byte == 9 else 1):
                self.teletype(32 if byte == 9 else byte)
                if self.column >= self.width:
                    self.write(b"\n")
        raise Stop("a string without an end")

    def write(self, data):
        for byte in data:
            self.column = 0 if byte in (10, 13) else self.column + 1
        self.out.write(data)

    def say(self, text):
        """A line of the emulator's own, never joined to one of the program."""
        if self.column:
            self.write(b"\n")
        self.write(f"emulator: {text}\n".encode())
        self.out.flush()

    def show(self):
        if not self.drawn:
            return
        self.drawn = False
        if self.column:
            self.write(b"\n")
        for row in sorted(self.screen):
            self.write("".join(self.screen[row]).rstrip().encode("latin-1") + b"\n")

    def line(self):
        """Waits for one typed line; None at the end of the input."""
        note = f", {self.instructions} instructions" if self.settings.get("count") else ""
        self.say("waiting for a key" + note)
        line = sys.stdin.readline()
        return line.strip() if line else None

    def count(self, *_):
        self.instructions += 1

    def arrows(self, line):
        """The keys that pick the squares of `line` with a cursor, or None."""
        top, left = (int(v) for v in self.settings["board"].split(","))
        row, column = self.cursor[0] - top, self.cursor[1] - left
        files = self.settings.get("files", "abcdefgh")
        ranks = self.settings.get("ranks", "87654321")
        if line == "go":
            return [ENTER, ENTER]
        if len(line) not in (4, 5):
            return None
        keys = []
        for square in (line[:2], line[2:4]):
            if square[0] not in files or square[1] not in ranks:
                return None
            to_row, to_column = ranks.index(square[1]), files.index(square[0])
            keys += [DOWN if to_row > row else UP] * abs(to_row - row)
            keys += [RIGHT if to_column > column else LEFT] * abs(to_column - column)
            keys.append(ENTER)
            row, column = to_row, to_column
        if len(line) == 5:
            if line[4] not in SCAN:
                return None
            keys.insert(-1, SCAN[line[4]] << 8 | ord(line[4]))
        return keys

    def type(self, line):
        """Turns one typed line into keys, each a scan code and a character."""
        if self.settings.get("mirror"):
            line = line.translate(MIRROR)
        if self.settings.get("cursor"):
            keys = self.arrows(line)
            if keys is None:
                self.say(f"cannot type: {line}")
            else:
                self.keys += keys
            return
        for key in line:
            if key.lower() not in SCAN:
                self.say(f"cannot type: {key}")
                continue
            self.keys.append(SCAN[key.lower()] << 8 | ord(key))

    def key(self):
        """The next key; waits for a typed line when there is none."""
        while not self.keys:
            self.show()
            if self.video:
                self.show_screen()
            if self.settings.get("answer") and len(self.said) >= 8:
                move = "".join(self.said[-4:])
                if self.settings.get("mirror"):
                    move = move.translate(MIRROR)
                if self.column:
                    self.write(b"\n")
                self.write(f"move {move}\n".encode("latin-1"))
            elif self.settings.get("answer") and self.typed and not self.said:
                self.say("nothing written")
            self.said = []
            line = self.line()
            if line is None:
                raise Stop("")
            self.typed = True
            self.type(line)
        return self.keys.pop(0)

    def first(self, *_):
        for row in range(8):
            self.write(bytes(self.uc.mem_read(self.board + 16 * row, 8)) + b"\n")
        if self.line() is None:
            raise Stop("")
        self.uc.hook_del(self.first_hook)

    def interrupt(self, number):
        uc = self.uc
        ax = uc.reg_read(x86.UC_X86_REG_AX)
        function = ax >> 8
        if number == 0x16 and function == 0:
            uc.reg_write(x86.UC_X86_REG_AX, self.key())
        elif number == 0x21 and function == 0x01 and not self.boot:
            character = self.key() & 255
            self.teletype(character)
            uc.reg_write(x86.UC_X86_REG_AX, function << 8 | character)
        elif number == 0x21 and function == 0x09 and not self.boot:
            self.string(uc.reg_read(x86.UC_X86_REG_DS) * 16, uc.reg_read(x86.UC_X86_REG_DX))
        elif number == 0x29 and not self.boot:
            self.teletype(ax & 255)
        elif number == 0x10 and function == 0x00:
            self.screen, self.drawn = {}, False
            self.width = 40 if ax & 255 in (0, 1) else 80
            if self.video:
                self.clear_screen()
        elif number == 0x10 and function == 0x02:
            dx = uc.reg_read(x86.UC_X86_REG_DX)
            self.cursor = (dx >> 8, dx & 255)
        elif number == 0x10 and function == 0x0E:
            self.write(bytes([ax & 255]))
            self.out.flush()
        elif number == 0x10 and function == 0x13 and ax & 255 <= 1:
            length = uc.reg_read(x86.UC_X86_REG_CX)
            dx = uc.reg_read(x86.UC_X86_REG_DX)
            row, column = dx >> 8, dx & 255
            at = uc.reg_read(x86.UC_X86_REG_ES) * 16 + uc.reg_read(x86.UC_X86_REG_BP)
            if row >= 25 or column + length > 40:
                raise Stop(f"a string outside the screen, row {row} column {column}")
            text = uc.mem_read(at, length).decode("latin-1")
            cells = self.screen.setdefault(row, [" "] * 40)
            cells[column:column + length] = text
            self.drawn = True
        elif number == 0x20 and not self.boot:
            self.show()
            raise Stop("the program ended")
        else:
            raise Stop(f"the program asks for int {number:02X}h AH={function:02X}h,"
                       " which is not provided")

    def port_in(self, port, size):
        if port != 0x40 or size != 1:
            raise Stop(f"the program reads port {port:X}h, which is not provided")
        # The high byte of a linear congruential generator (Numerical Recipes).
        self.random = (self.random * 1664525 + 1013904223) % (1 << 32)
        return self.random >> 24

    def port_out(self, port, size, value):
        raise Stop(f"the program writes port {port:X}h, which is not provided")

    def run(self):
        try:
            # The end address is never reached: a hook stops the machine.
            self.uc.emu_start(self.base + self.start, MEMORY)
        except UcError as error:
            ip = self.uc.reg_read(x86.UC_X86_REG_IP)
            raise Stop(f"{error} at {ip:04X}h") from None
        raise self.failed or Stop("the processor halted")


def main():
    settings = dict(word.split("=", 1) for word in sys.argv[1:])
    machine = None
    try:
        machine = Machine(settings)
        machine.run()
    except Stop as why:
        if str(why):
            machine.say(str(why)) if machine else print(f"emulator: {why}")
            sys.exit(1)
    finally:
        sys.stdout.flush()


if __name__ == "__main__":
    main()
