#!/bin/sh
# Reproduces chapter 4 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (including the one where Chitra's process is
# killed), checks huddle's pieces on a line against the CFRG reference code,
# and writes it all to results/raw/ch04-*.txt.
#   sh code/ch04-shamir/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch04"
cd "$CODE"
# The runs start up to five processes on 7500 to 7504. Wait until the ports
# are free, and leave nothing listening, even when a run fails.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle shamir' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch04: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch04-shamir/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch04-shamir/byhand.py --answers | grep -F '§4.10 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§4.10 '; } > "$RAW/ch04-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch04-version.txt"
{ header "cargo run -q --release -- shamir 92 78 88 --seed 20261210"
  "$HUDDLE" shamir 92 78 88 --seed 20261210; } > "$RAW/ch04-shamir.txt"
{ header "cargo run -q --release -- shamir 92 78 88 --seed 20261210 --log"
  "$HUDDLE" shamir 92 78 88 --seed 20261210 --log; } > "$RAW/ch04-shamir-log.txt"
# The wall of chapter 3, gone: Chitra's process is killed (SIGKILL) as
# soon as her pieces are out, and Ananya and Bhuvan finish alone.
{ header "cargo run -q --release -- shamir 92 78 88 --seed 20261210 --kill C"
  "$HUDDLE" shamir 92 78 88 --seed 20261210 --kill C; } > "$RAW/ch04-laptop.txt"
{ header "cargo run -q --release -- shamir 92 78 88 70 81 --threshold 3 --seed 20261210 --kill D"
  "$HUDDLE" shamir 92 78 88 70 81 --threshold 3 --seed 20261210 --kill D
} > "$RAW/ch04-five.txt"
{ header "cargo run -q --release -- shamir 92 78 88 --threshold 3 --seed 20261210 --kill C (exit status 1)"
  "$HUDDLE" shamir 92 78 88 --threshold 3 --seed 20261210 --kill C 2>&1 ||
    echo "(exit status $?)"
} > "$RAW/ch04-three-of-three.txt"
{ header "cargo run -q --release -- shamir 7 0 0 --clock 11 --seed 1 (Ananya's block)"
  "$HUDDLE" shamir 7 0 0 --clock 11 --seed 1 | sed -n '1,22p'; } > "$RAW/ch04-eleven.txt"
# Without --seed: the pieces come from the OS and change; the sum does not.
{ header "cargo run -q --release -- shamir 92 78 88 (random from the OS), twice: Ananya's block"
  "$HUDDLE" shamir 92 78 88 | sed -n '5,25p'
  "$HUDDLE" shamir 92 78 88 | sed -n '5,25p'
} > "$RAW/ch04-shamir-os.txt"
# The referee: huddle's splits and read-backs on Field64, checked by the
# CFRG reference code. referee.py exits 1 if any answer disagrees, and so
# does this script.
"$HUDDLE" shamir --values 1000 --seed 20261210 > "$OUT/ch04/values.txt"
{ header "cargo run -q --release -- shamir --values 1000 --seed 20261210 | head -5 (lines cut at 100 characters)"
  head -5 "$OUT/ch04/values.txt" | cut -c 1-100; } > "$RAW/ch04-values.txt"
{ header "cargo run -q --release -- shamir --values 1000 --seed 20261210 | lab/vdaf-venv/bin/python ch04-shamir/referee.py ($VDAF_DRAFT, $("$VDAF_PYTHON" --version))"
  "$VDAF_PYTHON" "$HERE/referee.py" < "$OUT/ch04/values.txt"
} > "$RAW/ch04-referee.txt"
{ header "cargo run -q --release --example ch04_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch04_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch04_yourturn -- --answers 2>&1
} > "$RAW/ch04-yourturn.txt"
{ header "cargo test -q -p huddle shamir"
  nice -n 19 cargo test -q -j 2 -p huddle --lib shamir -- --format terse 2>&1 |
    grep -E "^test result|running|^test "
  nice -n 19 cargo test -j 2 -p huddle --lib shamir 2>&1 | grep -E "^test "
} > "$RAW/ch04-shamir-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch04-tests.txt"
{ header "cargo test -q --test ch04_shamir in code/referee (CARGO_TARGET_DIR=code/target/referee, VDAF_VECTORS from env.sh)"
  cd "$CODE/referee"
  VDAF_VECTORS=$VDAF_VECTORS CARGO_TARGET_DIR=$REFEREE_TARGET \
    nice -n 19 cargo test -q -j 2 --test ch04_shamir 2>&1 | grep -E "^test result|running"
  cd "$CODE"
} > "$RAW/ch04-referee-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.4.0" "$RAW/ch04-version.txt"
grep -q "16548333439187698966 kept (x = 1)" "$RAW/ch04-shamir.txt"
grep -q "  check       C's point lies on it" "$RAW/ch04-shamir.txt"
grep -q "  sum         258 on the clock" "$RAW/ch04-laptop.txt"
grep -q "C nothing: no total came" "$RAW/ch04-laptop.txt"
grep -q "her laptop dies here" "$RAW/ch04-laptop.txt"
grep -q "  sum         409 on the clock" "$RAW/ch04-five.txt"
grep -q "2 totals, and any 3 are needed" "$RAW/ch04-three-of-three.txt"
grep -q "all 12444 answers agree" "$RAW/ch04-referee.txt"
grep -q "10 of 10 groups find 92" "$RAW/ch04-yourturn.txt"
grep -q "0 of 10 pairs find 92" "$RAW/ch04-yourturn.txt"
if grep -q "FAILED" "$RAW/ch04-tests.txt" "$RAW/ch04-referee-tests.txt" \
  "$RAW/ch04-shamir-tests.txt"; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch04-*; then
  echo "ch04: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch04: a party is still listening" >&2; exit 1; fi
echo "ch04: all runs match the book (results/raw/ch04-*.txt)"
