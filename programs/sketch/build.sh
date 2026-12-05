#!/bin/sh
# Builds sketch.terse from sketch.c with `terse build`, which compiles it
# with programs/lib (built into terse). The title, RAM and devices are on
# the `terse build:` line of sketch.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names the terse to run (default: terse on PATH; in the repository,
# TERSE=target/release/terse). CLANG and LLD name the compiler and linker
# (default clang and ld.lld).
# crates/terse-cli/tests/sketch.rs checks that sketch.terse is up to date.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
terse() { "${TERSE:-terse}" "$@"; }

terse build "$here/sketch.c" -o "$out/sketch.terse"
