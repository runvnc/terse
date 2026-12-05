#!/bin/sh
# Builds conform-program.terse, the conformance image of the machine's
# program profile (devices 2 and 3), from programs/conform's sources with
# -DPROGRAM: crt0.S, conform.c and cpu.S, with `terse build`. conform.c's
# `terse build:` line gives the rest (no programs/lib, conform.ld, 16 RAM
# pages); the title and devices given here replace its own.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names a built terse; else cargo runs the workspace's (CARGO names
# cargo, default scripts/cargo). CLANG and LLD name the compiler and linker
# (default clang and ld.lld). crates/terse-cli/tests/conform_program.rs
# runs this script and checks that conform-program.terse is up to date.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
src="$here/../conform"
out=$(cd "${1:-$here}" && pwd)
terse() {
    if [ -n "${TERSE:-}" ]; then
        "$TERSE" "$@"
    else
        "${CARGO:-$here/../../scripts/cargo}" run -q --manifest-path "$here/../../Cargo.toml" -p terse-cli --bin terse -- "$@"
    fi
}

terse build "$src/crt0.S" "$src/conform.c" "$src/cpu.S" --cflag -DPROGRAM \
    --title conform-program --device 2:0 --device 3:0 -o "$out/conform-program.terse"
