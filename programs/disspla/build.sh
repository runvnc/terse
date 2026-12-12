#!/bin/sh
# Builds disspla.terse from disspla.c and programs/lib with
# clang (riscv32 target), ld.lld, llvm-objcopy and the workspace's `terse pack`.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
lib="$here/../lib"
out=$(cd "${1:-$here}" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [ -n "${TERSE:-}" ]; then
    terse() { "$TERSE" "$@"; }
elif [ -x "$here/../../target/release/terse" ]; then
    terse() { "$here/../../target/release/terse" "$@"; }
else
    terse() { "${CARGO:-cargo}" run -q --manifest-path "$here/../../Cargo.toml" -p terse-cli --bin terse -- "$@"; }
fi

cd "$tmp"
cflags="--target=riscv32-unknown-elf -march=rv32imc -mabi=ilp32 -Os -ffreestanding -nostdlib -fno-builtin
    -ffunction-sections -fdata-sections -I $lib"
"${CLANG:-clang}" $cflags -c "$lib/crt0.S" -o 0.o
"${CLANG:-clang}" $cflags -c "$here/disspla.c" -o 1.o
"${CLANG:-clang}" $cflags -c "$lib/terse.c" -o 2.o
"${LLD:-ld.lld}" -T "$lib/terse.ld" --gc-sections 0.o 1.o 2.o -o out.elf
"${OBJCOPY:-llvm-objcopy}" -O binary out.elf disspla.bin
terse pack --rom disspla.bin --title disspla --ram-pages 16 --device 2:0 --device 3:0 --device 9:0 -o "$out/disspla.terse"
