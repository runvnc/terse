#!/bin/sh
# Builds conform-reading.terse, the conformance image of the machine's
# reading profile (devices 2, 4 and 7), from programs/conform's sources
# with -DREADING: crt0.S, conform.c and cpu.S, with `terse build`.
# conform.c's `terse build:` line gives the rest (no programs/lib,
# conform.ld, 16 RAM pages); the title and devices given here replace its
# own.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names a built terse; else cargo runs the workspace's (CARGO names
# cargo, default scripts/cargo). CLANG and LLD name the compiler and linker
# (default clang and ld.lld). crates/terse-cli/tests/conform_reading.rs
# runs this script and checks that conform-reading.terse is up to date.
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

terse build "$src/crt0.S" "$src/conform.c" "$src/cpu.S" --cflag -DREADING \
    --title conform-reading --device 2:0 --device 4:0 --device 7:0 -o "$out/conform-reading.terse"
