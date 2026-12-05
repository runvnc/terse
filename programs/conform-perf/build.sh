#!/bin/sh
# Builds conform-perf.terse from conform-perf.c with `terse build`, which
# compiles it with programs/lib (built into terse). The title, RAM and
# devices are on the `terse build:` line of conform-perf.c.
#   ./build.sh [<out dir>]     default: this directory
# TERSE names a built terse; else cargo runs the workspace's (CARGO names
# cargo, default scripts/cargo). CLANG and LLD name the compiler and linker
# (default clang and ld.lld).
# crates/terse-cli/tests/conform_perf.rs checks that conform-perf.terse is up to date.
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

terse build "$here/conform-perf.c" -o "$out/conform-perf.terse"
