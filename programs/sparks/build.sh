#!/bin/sh
# Builds sparks.terse from sparks.c with `terse build`, which compiles it
# with programs/lib (built into terse). The title, RAM and devices are on
# the `terse build:` line of sparks.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names the terse to run (default: terse on PATH; in the repository,
# TERSE=target/release/terse). CLANG and LLD name the compiler and linker
# (default clang and ld.lld).
# crates/terse-cli/tests/sparks.rs checks that sparks.terse is up to date.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
terse() { "${TERSE:-terse}" "$@"; }

terse build "$here/sparks.c" -o "$out/sparks.terse"
