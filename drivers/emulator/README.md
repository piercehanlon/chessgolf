# Emulator

Runs one machine program and turns its screen, serial port or joystick into
plain lines on standard input and output. The driver then talks to it over its
`text` connection, as to any typed program. It knows no chess. It knows squares
of a grid, memory addresses, keys, and whose turn it is by counting lines.

MIT licensed. No crates are used. `make.sh` builds `emu` and `asm6502` with
`rustc`.

## Why the text connection

A separate connection would have to repeat what the text connection does: type a
move, read a move line or a printed board, and see that a move was not taken. So
the emulator does the machine work and speaks lines.

## Lines

| In | Meaning |
| --- | --- |
| a move such as `e2e4` | Enter it, as keys or by moving a cursor |
| `+` and a move | For typed keys: enter it, with another entry of the same turn to follow |
| the `--go-line` word (`go`) | Make the program move. Only for typed keys |

| Out | Meaning |
| --- | --- |
| whatever the program sends over its serial port | Unchanged |
| the board, one line for each row | When the picture has stood still, and after a line that changed nothing |
| `move e2e4` | Added after the program's own line with its answer |
| `emulator: cycles <n>` | Machine cycles so far, each time it waits for a line |
| `emulator: <text>` | Why it stops, such as an undocumented instruction |

A program for another processor or machine, such as one on an emulation library,
can take this place when it speaks the same lines.

The machine runs only between two lines of input, and nothing that it sees
depends on the host's clock. So the same input gives the same output. It runs as
fast as the host allows: the cycle counts and `--clock` say how long the real
machine would have taken. It gives the program memory and the devices below, and
no files, network or processes.

## Processors and machines

- `--cpu 6502`: the 151 documented instructions, with their cycle counts and the
  decimal mode of the NMOS chip. Every other code stops the emulator with a
  message.
- `--cpu 65c02`: the same, and PHX, PHY, PLX and PLY. Nothing else of the 65C02.
- `--machine flat`: 64 KB of memory and, with `--serial`, a serial chip.
- `--machine atari2600`: 128 bytes of memory, a cartridge, the timer, the wait
  for the end of a picture line, and input registers. It draws nothing.

A new processor is a module with the `Cpu` trait of `cpu.rs`, and a new machine
goes into `machine.rs`.

## 16-bit x86 programs

`pc16.py` runs a DOS .com file or a boot sector on Unicorn's processor with the
few BIOS and DOS calls that these programs use. It speaks the same kind of lines.
The head of the file lists the calls and the settings: `first=`, `zero=` and
`compact=` for a board written character by character, `board=` for a board drawn
into the text screen, `cursor=` with `files=` and `ranks=` for squares picked with
the arrow keys, and `answer=` with `mirror=` for a program that writes only its
moves. `tasm.inc` is a file of nasm macros for the directives of the TASM
assembler. It adds no code to a program. The test of `pc16.py` needs Unicorn's
Python package:

    python3 -B tests/pc16_calls.py pc16.py

## Options

| Option | Meaning |
| --- | --- |
| `--load <address>=<file>` | Put a file into memory |
| `--rom <file>` | The cartridge of `atari2600` |
| `--start <address>` | Where to start, in place of the reset vector |
| `--clock <Hz>` | The machine's clock, only printed |
| `--limit <cycles>` | Stop a program that asks for no input for this long |
| `--serial data=..,status=..,ready=..,empty=..` | The serial chip's two addresses and two status bits |
| `--boot <keys>` | Keys typed before the first line. `\r` is Enter |
| `--ranks`, `--files <8 characters>` | What names row 0 to 7 and column 0 to 7 (`87654321`, `abcdefgh`) |

For a program that takes typed keys:

| Option | Meaning |
| --- | --- |
| `--type <keys>` | A move, with `{from}` and `{to}` as two digits: row, then column |
| `--go-line <word>`, `--go-keys <keys>` | The line that asks for a move, and its keys |
| `--flip-keys <keys>`, `--flip-ranks`, `--flip-files` | How to swap the sides, typed before `go` when Black is to move, and the names of rows and columns afterwards |
| `--answer <pattern>` | The line of hex bytes with the answer, such as `?? {from} {to}` |

For a typed program that cannot put the opponent's new piece on its own board,
and whose author says to do it with the machine's monitor. A move with a letter,
such as `e7e8q`, is typed as usual. Once the program waits again, the pawn on
the new square gets the value of a removed piece, and the square goes to a free
place of the new kind in the same side's list. Without a free one, nothing
changes, and a line `emulator: q: no piece is free for the new one` says so.

| Option | Meaning |
| --- | --- |
| `--piece-lists <addresses>` | Where each side's list of squares starts, one byte for a piece, the row in the high digit and the column in the low one. A digit above 7 is off the board |
| `--pawn-places <places>` | The places in a list that are pawns |
| `--new-piece <letter>=<places>` | The places of the kind that a letter names. It can be repeated |
| `--removed <value>` | What the pawn's place gets |

Addresses, places and values are in hex and separated by commas.

For a program with a picture and a joystick:

| Option | Meaning |
| --- | --- |
| `--screen <address>,<rows>,<columns>,<stride>` | The memory that the picture is drawn from |
| `--glyphs <characters>` | The sign for each value, from 0 |
| `--frame <address>:<mask>` | A write that ends a frame |
| `--settle <frames>`, `--quiet <frames>` | Print after so many unchanged frames (30), and wait for input after so many (100) |
| `--cursor <column address>,<row address>` | Where the cursor is |
| `--pad right=..,down=..,press=..` | Input bits as `address:mask`. A held bit reads as 0 |
| `--hold <frames>` | How long a key is held and then released (2) |

## Tests

    rustc -O --edition 2021 -o emu main.rs
    python3 -I -B tests/cpu_reference.py ./emu
    rustc --test --edition 2021 -o emu-test main.rs && ./emu-test
    rustc --test --edition 2021 -o asm-test asm6502.rs && ./asm-test

`cpu_reference.py` compares single instructions with a second reading of the
documented behaviour. The family checks are in
[tests/families/6502](../tests/families/6502/README.md).
