#!/bin/sh
# Builds arcelite.terse from math3d.S (RV32IMC assembly), universe.c, arcelite.c, and programs/lib.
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
elif [ -x "$here/../../target/debug/terse" ]; then
    terse() { "$here/../../target/debug/terse" "$@"; }
else
    terse() { "$here/../../scripts/cargo" run -q --manifest-path "$here/../../Cargo.toml" -p terse-cli --bin terse -- "$@"; }
fi

cd "$tmp"
cflags="--target=riscv32-unknown-elf -march=rv32imc -mabi=ilp32 -Os -ffreestanding -nostdlib -fno-builtin
    -ffunction-sections -fdata-sections -I $lib -I $here"
"${CLANG:-clang}" $cflags -c "$lib/crt0.S" -o 0.o
"${CLANG:-clang}" $cflags -c "$here/math3d.S" -o 1.o
"${CLANG:-clang}" $cflags -c "$here/universe.c" -o 2.o
"${CLANG:-clang}" $cflags -c "$here/arcelite.c" -o 3.o
"${CLANG:-clang}" $cflags -c "$lib/terse.c" -o 4.o
"${LLD:-ld.lld}" -T "$lib/terse.ld" --gc-sections 0.o 1.o 2.o 3.o 4.o -o out.elf
"${OBJCOPY:-llvm-objcopy}" -O binary out.elf arcelite.bin
terse pack --rom arcelite.bin --title arcelite --ram-pages 16 \
    --device 2:0 --device 3:0 --device 9:0 --optional 4:0 --optional 6:0 \
    -o "$out/arcelite.terse"
