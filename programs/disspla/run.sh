#!/bin/sh
# Runs disspla.terse in terse-host with boosted MAME phosphor glow and persistence.
# Override any slider via env vars, or pass extra flags to terse-host as arguments.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)

if [ -n "${TERSE_HOST:-}" ]; then
    host="$TERSE_HOST"
elif [ -x "$root/target/release/terse-host" ]; then
    host="$root/target/release/terse-host"
elif [ -x "$root/target/debug/terse-host" ]; then
    host="$root/target/debug/terse-host"
else
    host="terse-host"
fi

exec env \
    TERSE_MAME_PERSISTENCE="${TERSE_MAME_PERSISTENCE:-27}" \
    TERSE_MAME_BLOOM_STRENGTH="${TERSE_MAME_BLOOM_STRENGTH:-1.22}" \
    TERSE_MAME_HALO="${TERSE_MAME_HALO:-0.18}" \
    "$host" "$here/disspla.terse" "$@"
