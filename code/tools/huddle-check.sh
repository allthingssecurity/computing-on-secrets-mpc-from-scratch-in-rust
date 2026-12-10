#!/bin/sh
# Builds huddle the way every chapter must leave it: formatted, no warnings,
# clippy clean, tests passing, and no dependency but the vendored veil.
# Niced, 2 jobs, so the Mac stays responsive.
#   sh code/tools/huddle-check.sh            # the workspace: veil and huddle
#   sh code/tools/huddle-check.sh --referee  # also the referee's tests
#                                            # against the prio crate
#                                            # (fetches its pinned crates
#                                            # once)
# veil is vendored and read only: it is built and tested, never reformatted.
set -e
CODE=$(cd "$(dirname "$0")/.." && pwd)
. "$CODE/lab/env.sh"
cd "$CODE"
nice -n 19 cargo fmt --check -p huddle
RUSTFLAGS="-D warnings" nice -n 19 cargo build -q -j 2
nice -n 19 cargo clippy -q -j 2 -p huddle --all-targets -- -D warnings
nice -n 19 cargo test -q -j 2
# From scratch (WRITERS.md): huddle's normal dependencies are veil or
# nothing. prio and every other crate stay in the referee.
DEPS=$(nice -n 19 cargo tree -q -p huddle -e normal --prefix none |
  sed 's/ .*//' | sort -u | grep -v -x -e huddle -e veil || true)
if [ -n "$DEPS" ]; then
  echo "huddle-check: huddle depends on crates other than veil: $DEPS" >&2
  exit 1
fi
grep -q '^#!\[forbid(unsafe_code)\]' huddle/src/lib.rs || {
  echo "huddle-check: huddle/src/lib.rs lost #![forbid(unsafe_code)]" >&2
  exit 1
}
echo "huddle: builds clean, no dependency but veil ($(rustc --version))"
if [ "$1" = "--referee" ]; then
  cd "$CODE/referee"
  export CARGO_TARGET_DIR="$REFEREE_TARGET"
  # The lab's VDAF vectors (from a worktree, the main checkout's: env.sh)
  export VDAF_VECTORS
  nice -n 19 cargo fmt --check
  nice -n 19 cargo clippy -q -j 2 --all-targets -- -D warnings
  nice -n 19 cargo test -q -j 2
  echo "referee: tests pass (prio pin in env.sh: ${PRIO_VERSION:-none yet})"
fi
