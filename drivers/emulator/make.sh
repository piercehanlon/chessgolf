# Builds the emulator and the 6502 assembler from the sources in the folder of
# this script, into the current folder. No crates are used.
set -e
here=$(dirname "$0")
rustc -O --edition 2021 -C strip=symbols --crate-name emu -o emu "$here/main.rs"
rustc -O --edition 2021 -C strip=symbols --crate-name asm6502 -o asm6502 "$here/asm6502.rs"
