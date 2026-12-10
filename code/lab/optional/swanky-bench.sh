#!/bin/sh
# Optional, never needed to follow a chapter: chapter 9's speed yardstick.
# Clones swanky (Galois, MIT, research software) at the commit env.sh pins,
# checks that its copy of the Bristol AES-128 circuit is the one the lab
# downloads, and runs its own Criterion benchmark of garbling and evaluating
# that circuit with half-gates on one core:
#
#   sh code/lab/optional/swanky-bench.sh
#
# Takes about 2 to 3 minutes on an M4 Pro (the build is most of it; rustup
# fetches the Rust 1.100.0 swanky pins, about 15 s, if it is missing). Needs
# about 40 MB for the clone (code/lab/cache/swanky) and about 300 MB for the
# build (code/lab/out/swanky-target), which is deleted at the end unless
# KEEP_TARGET=1. Writes results/raw/lab-swanky-mac.txt (or -linux.txt).
set -e
BOOK=${BOOK:-$(cd "$(dirname "$0")/../../.." && pwd)}
. "$BOOK/code/lab/env.sh"

say() { echo "swanky-bench: $*"; }
die() { echo "swanky-bench: error: $*" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || die "no cargo: install Rust through rustup"
command -v git >/dev/null 2>&1 || die "no git"

src=$CACHE/swanky
if [ "$(git -C "$src" rev-parse HEAD 2>/dev/null || true)" != "$SWANKY_COMMIT" ]; then
  say "clone   $SWANKY_REPO at ${SWANKY_COMMIT%"${SWANKY_COMMIT#???????}"}"
  rm -rf "$src"
  mkdir -p "$src"
  git -C "$src" init -q
  git -C "$src" fetch -q --depth 1 "$SWANKY_REPO" "$SWANKY_COMMIT"
  git -C "$src" -c advice.detachedHead=false checkout -q FETCH_HEAD
fi
[ "$(git -C "$src" rev-parse HEAD)" = "$SWANKY_COMMIT" ] || die "clone is not at $SWANKY_COMMIT"

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d ' ' -f 1
  else shasum -a 256 "$1" | cut -d ' ' -f 1; fi
}
aes=$src/edge/fancy-circuits/circuits/bristol-fashion/aes_128.txt
[ "$(sha256_of "$aes")" = "$BRISTOL_SHA256_aes_128" ] ||
  die "swanky's aes_128.txt is not the pinned Bristol file"
say "ok      swanky's aes_128.txt = the lab's (sha256 ${BRISTOL_SHA256_aes_128%"${BRISTOL_SHA256_aes_128#????????????}"}...)"

case $(uname -s) in Darwin) host=mac ;; *) host=linux ;; esac
mkdir -p "$RESULTS/raw"
log=$RESULTS/raw/lab-swanky-$host.txt
target=$OUT/swanky-target
say "bench   fancy-garbling circuits (aes128), niced, 2 build jobs"
start=$(date +%s)
(
  cd "$src"
  CARGO_TARGET_DIR=$target nice -n 19 cargo bench -q -j 2 -p fancy-garbling \
    --bench circuits -- aes128 2>&1
) | tee "$log.part"
end=$(date +%s)
{
  echo "# swanky $SWANKY_COMMIT, fancy-garbling bench 'circuits', filter aes128"
  echo "# $(date -u +%Y-%m-%dT%H:%MZ), $(uname -sm), $(cd "$src" && rustc --version)"
  echo "# build + bench wall time: $((end - start)) s"
  grep -E '^(new|garble|eval)::aes128|time:' "$log.part"
} >"$log"
rm -f "$log.part"
say "wrote   ${log#"$BOOK"/}"
cat "$log"
if [ "${KEEP_TARGET:-0}" != 1 ]; then
  rm -rf "$target"
  say "deleted ${target#"$BOOK"/}"
fi
