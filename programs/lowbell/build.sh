#!/bin/sh
# Builds <name>.terse, <name> being this directory's name (lowbell; to
# rename the program, rename the directory, <name>.c and the test file):
# story.py compiles the story (story/*.story) into story_data.h, then
# `terse build` compiles <name>.c with it.
#   ./build.sh [<out dir>]     default: this directory
# Set TERSE to a built `terse` binary to skip cargo, or CARGO if cargo is
# not on PATH; CLANG and LLD name the tools; PYTHON the Python 3 to run
# story.py with (default python3). STORY names another story directory.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "${1:-$here}" && pwd)
name=$(basename "$here")
if [ -n "${TERSE:-}" ]; then
    terse() { "$TERSE" "$@"; }
else
    terse() { "${CARGO:-cargo}" run -q --manifest-path "$here/../../Cargo.toml" -p terse-cli --bin terse -- "$@"; }
fi

"${PYTHON:-python3}" "$here/story.py" "${STORY:-$here/story}" -o "$here/story_data.h"
# Its title, RAM, devices and look are on the `terse build:` line of
# lowbell.c. Low Bell asks hosts to draw it in pencil (`--hint look=pencil`; SPEC
# §image.hints): advice a host may ignore and the user's own look overrides.
# The pictures' details (story.py writes them to blobs/), listed in the
# image (SPEC §image.blobs) so that a host gets them with it; to play from
# the file with them, put them in the store the host uses:
#   terse put lowbell.terse blobs/detail-*.bin --store <store> --relay none
set --
for f in "$here"/blobs/detail-*.bin; do
    [ -e "$f" ] && set -- "$@" --blob "$f"
done
terse build "$here/$name.c" -o "$out/$name.terse" "$@"
