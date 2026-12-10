#!/bin/sh
# Reproduces chapter 1 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes, and writes them to results/raw/ch01-*.txt.
# The chapter's reader needs none of this: only Rust and a terminal.
#   sh code/ch01-slips/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
CODE=$(cd "$HERE/.." && pwd)
RAW=$(cd "$CODE/.." && pwd)/results/raw
mkdir -p "$RAW"
cd "$CODE"
# The friends listen on 127.0.0.1, ports 7500 to 7504. Wait until they are
# free, and make sure nothing is left listening when we stop, even on error.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle slips' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch01: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch01-slips/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch01-slips/byhand.py --answers | grep -F '§1.10 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§1.10 '; } > "$RAW/ch01-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch01-version.txt"
{ header "cargo run -q --release -- slips 92 78 88 --seed 20261210"
  "$HUDDLE" slips 92 78 88 --seed 20261210; } > "$RAW/ch01-slips.txt"
{ header "cargo run -q --release -- slips 92 78 88 --seed 20261210 --log"
  "$HUDDLE" slips 92 78 88 --seed 20261210 --log; } > "$RAW/ch01-slips-log.txt"
{ header "cargo run -q --release -- slips 92 78 88 (random from the OS), twice"
  "$HUDDLE" slips 92 78 88 | grep -E '^(Ananya|  slips|  average)' | head -3
  "$HUDDLE" slips 92 78 88 | grep -E '^(Ananya|  slips|  average)' | head -3
} > "$RAW/ch01-os.txt"
{ header "cargo run -q --release -- slips 92 78 --seed 20261210"
  "$HUDDLE" slips 92 78 --seed 20261210; } > "$RAW/ch01-two.txt"
{ header "cargo run -q --release -- slips 92 78 88 --seed 20261210 --spread 9000000000000000000"
  "$HUDDLE" slips 92 78 88 --seed 20261210 --spread 9000000000000000000 2>&1 ||
    echo "(exit status $?)"; } > "$RAW/ch01-overflow.txt"
{ header "cargo run -q --release -- slips 67 81 --seed 5 (Bhuvan's part: code/ch01-slips/spot.txt)"
  "$HUDDLE" slips 67 81 --seed 5; } > "$RAW/ch01-spot.txt"
{ header "cargo run -q --release -- slips 29 31 27 34 26 --seed 20261210"
  "$HUDDLE" slips 29 31 27 34 26 --seed 20261210; } > "$RAW/ch01-ages.txt"
{ header "cargo run -q --release --example ch01_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch01_yourturn
  nice -n 19 cargo run -q --release -j 2 --example ch01_yourturn -- --answers
} > "$RAW/ch01-yourturn.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch01-tests.txt"
# The runs are seeded: the book's numbers must come back exactly.
grep -q "  average     258 / 3 = 86" "$RAW/ch01-slips.txt"
grep -q "  total       -34 - 780 - 242 = -1056" "$RAW/ch01-slips.txt"
grep -q "  average     170 / 2 = 85" "$RAW/ch01-two.txt"
grep -q "a sum ran past the largest i64" "$RAW/ch01-overflow.txt"
grep -q "147 / 5 = 29.4" "$RAW/ch01-ages.txt"
grep -q "right: the average of the ages" "$RAW/ch01-yourturn.txt"
grep -q "average     258 / 3 = 86" "$RAW/ch01-os.txt"
"$HUDDLE" slips 67 81 --seed 5 | sed -n '/^Bhuvan/,$p' | cmp -s - "$HERE/spot.txt"
if busy; then echo "ch01: a party is still listening" >&2; exit 1; fi
echo "ch01: all runs match the book (results/raw/ch01-*.txt)"
