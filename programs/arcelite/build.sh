#!/bin/sh
# Builds arcelite.terse from arcelite.c and universe.c with `terse build`,
# which compiles them with programs/lib (built into terse), and
# arcelite-mouse.terse, the same game flown and aimed with the mouse
# (arcelite_mouse.c: arcelite.c with ARC_MOUSE). The title, RAM
# and devices are on the `terse build:` lines of arcelite.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names the terse to run (default: terse on PATH; in the repository,
# TERSE=target/release/terse). CLANG and LLD name the compiler and linker
# (default clang and ld.lld).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
terse() { "${TERSE:-terse}" "$@"; }

terse build "$here/arcelite.c" "$here/universe.c" -o "$out/arcelite.terse"
terse build "$here/arcelite_mouse.c" "$here/universe.c" -o "$out/arcelite-mouse.terse"
