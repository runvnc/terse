#!/bin/sh
# Builds conform.terse from crt0.S, conform.c and cpu.S with `terse build`.
# The image is self-contained: its own start code (crt0.S) and linker
# script (conform.ld), no programs/lib (--no-lib), so that library changes
# do not change it. The title, RAM (16 pages: RAM_PAGES in conform.c) and
# devices are on the `terse build:` line of conform.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names the terse to run (default: terse on PATH; in the repository,
# TERSE=target/release/terse). CLANG and LLD name the compiler and linker
# (default clang and ld.lld). crates/terse-cli/tests/conform.rs runs this
# script and checks that conform.terse is up to date.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
terse() { "${TERSE:-terse}" "$@"; }

terse build "$here/crt0.S" "$here/conform.c" "$here/cpu.S" -o "$out/conform.terse"
