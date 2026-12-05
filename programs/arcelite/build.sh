#!/bin/sh
# Builds arcelite.terse from arcelite.c, universe.c and math3d.S (RV32IMC
# assembly) with `terse build`, which compiles them with programs/lib (built
# into terse). The title, RAM and devices are on the `terse build:` line of
# arcelite.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names a built terse; else cargo runs the workspace's (CARGO names
# cargo, default scripts/cargo). CLANG and LLD name the compiler and linker
# (default clang and ld.lld).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
terse() {
    if [ -n "${TERSE:-}" ]; then
        "$TERSE" "$@"
    else
        "${CARGO:-$here/../../scripts/cargo}" run -q --manifest-path "$here/../../Cargo.toml" -p terse-cli --bin terse -- "$@"
    fi
}

terse build "$here/arcelite.c" "$here/universe.c" "$here/math3d.S" -o "$out/arcelite.terse"
