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
# To ask hosts to draw Low Bell in pencil (SPEC §image.hints, advice a host
# may ignore and the user overrides), add `--hint look=pencil` to the build
# line below. Not set: that is the owner's choice.
# The pictures' details (story.py writes them to blobs/), listed in the
# image (SPEC §image.blobs) so that a host gets them with it; to play from
# the file with them, put them in the store the host uses:
#   terse put lowbell.terse blobs/detail-*.bin --store <store> --relay none
set --
for f in "$here"/blobs/detail-*.bin; do
    [ -e "$f" ] && set -- "$@" --blob "$f"
done
terse build "$here/$name.c" --title "$name" -o "$out/$name.terse" --ram-pages 16 \
    --device 2:0 --device 3:0 --optional 4:0 --optional 6:0 "$@"
