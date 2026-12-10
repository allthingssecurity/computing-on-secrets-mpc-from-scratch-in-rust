#!/bin/sh
# Reproduces chapter 2 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes, and writes them to results/raw/ch02-*.txt.
# The chapter's reader needs none of this: only Rust and a terminal.
#   sh code/ch02-cards/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
CODE=$(cd "$HERE/.." && pwd)
RAW=$(cd "$CODE/.." && pwd)/results/raw
mkdir -p "$RAW"
cd "$CODE"
# Only the wall's slips run starts processes (Ananya and Bhuvan on 7500 and
# 7501). Wait until the ports are free, and leave nothing listening.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle slips' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch02: a port in 7500-7509 is busy" >&2; exit 1; fi
nice -n 19 cargo build -q --release -j 2
HUDDLE="$CODE/target/release/huddle"
header() {
  echo "# $1"
  if command -v sw_vers >/dev/null; then
    OS="macOS $(sw_vers -productVersion), $(sysctl -n machdep.cpu.brand_string)"
  else
    OS="$(. /etc/os-release && echo "$PRETTY_NAME"), $(uname -m)"
  fi
  echo "# $OS, $(rustc --version), $(date -u +%Y-%m-%d)"
}
{ header "python3 code/ch02-cards/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch02-cards/byhand.py --answers | grep -F '§2.10 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§2.10 '; } > "$RAW/ch02-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch02-version.txt"
{ header "cargo run -q --release -- slips 1 0 --seed 20261210 (the wall from chapter 1)"
  "$HUDDLE" slips 1 0 --seed 20261210; } > "$RAW/ch02-slips-yes-no.txt"
for pair in "yes yes" "yes no" "no yes" "no no"; do
  { header "cargo run -q --release -- cards $pair --seed 20261210"
    "$HUDDLE" cards $pair --seed 20261210; } \
    > "$RAW/ch02-cards-$(echo "$pair" | tr ' ' '-').txt"
done
{ header "cargo run -q --release -- cards no yes --seed 20261210 --one-cut"
  "$HUDDLE" cards no yes --seed 20261210 --one-cut; } > "$RAW/ch02-one-cut.txt"
{ header "cargo run -q --release -- cards --games 10000 --seed 20261210"
  "$HUDDLE" cards --games 10000 --seed 20261210; } > "$RAW/ch02-games.txt"
{ header "cargo run -q --release -- cards --every-cut"
  "$HUDDLE" cards --every-cut; } > "$RAW/ch02-every-cut.txt"
{ header "cargo run -q --release -- cards --games 10000 (random from the OS), twice: the counts only"
  "$HUDDLE" cards --games 10000 | sed -n '3,8p'
  "$HUDDLE" cards --games 10000 | sed -n '3,8p'
} > "$RAW/ch02-games-os.txt"
{ header "cargo run -q --release --example ch02_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch02_yourturn
  nice -n 19 cargo run -q --release -j 2 --example ch02_yourturn -- --answers
} > "$RAW/ch02-yourturn.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch02-tests.txt"
# The runs are seeded or exhaustive: the book's numbers must come back.
grep -q "sum         -675 + 676 = 1" "$RAW/ch02-slips-yes-no.txt"
grep -q "hearts together?  yes: both said yes" "$RAW/ch02-cards-yes-yes.txt"
for p in yes-no no-yes no-no; do
  grep -q "hearts together?  no: not both said yes" "$RAW/ch02-cards-$p.txt"
done
grep -q "Bhuvan's pair, heart outside (yes) *♠ ♥" "$RAW/ch02-one-cut.txt"
grep -q "  yes,yes                   10000              0" "$RAW/ch02-games.txt"
grep -q "         0       5       5       5   ♠ ♥ ♠ ♥ ♠" "$RAW/ch02-every-cut.txt"
grep -q "right: hearts together only for yes,yes" "$RAW/ch02-yourturn.txt"
if grep -q "FAILED" "$RAW/ch02-tests.txt"; then exit 1; fi
if busy; then echo "ch02: a party is still listening" >&2; exit 1; fi
echo "ch02: all runs match the book (results/raw/ch02-*.txt)"
