#!/bin/sh
# Reproduces chapter 3 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes, checks huddle's clock against the CFRG
# reference code, and writes it all to results/raw/ch03-*.txt.
#   sh code/ch03-clock/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch03"
cd "$CODE"
# The runs start three processes on 7500 to 7502. Wait until the ports are
# free, and leave nothing listening, even when a run fails.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle (slips|pieces)' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch03: a port in 7500-7509 is busy" >&2; exit 1; fi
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
# The referee needs the lab's VDAF reference (sh code/lab/setup.sh vdaf).
{ header "sh lab/setup.sh vdaf"
  sh "$CODE/lab/setup.sh" vdaf 2>&1 | sed -E 's|/[^ ]*/code/lab|code/lab|g'
} > "$RAW/ch03-setup.txt"
{ header "python3 code/ch03-clock/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch03-clock/byhand.py --answers | grep -F '§3.12 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§3.12 '; } > "$RAW/ch03-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch03-version.txt"
{ header "cargo run -q --release -- slips 92 78 88 --seed 20261210 --spread 10 (the wall)"
  "$HUDDLE" slips 92 78 88 --seed 20261210 --spread 10; } > "$RAW/ch03-spread10.txt"
{ header "cargo run -q --release -- pieces 92 78 88 --seed 20261210"
  "$HUDDLE" pieces 92 78 88 --seed 20261210; } > "$RAW/ch03-pieces.txt"
{ header "cargo run -q --release -- pieces 92 78 88 --seed 20261210 --log"
  "$HUDDLE" pieces 92 78 88 --seed 20261210 --log; } > "$RAW/ch03-pieces-log.txt"
{ header "cargo run -q --release -- pieces 92 78 88 (random from the OS), twice: Ananya's block"
  "$HUDDLE" pieces 92 78 88 | sed -n '4,22p'
  "$HUDDLE" pieces 92 78 88 | sed -n '4,22p'
} > "$RAW/ch03-pieces-os.txt"
{ header "cargo run -q --release -- pieces 92 78 88 --clock 101 --seed 20261210"
  "$HUDDLE" pieces 92 78 88 --clock 101 --seed 20261210; } > "$RAW/ch03-clock101.txt"
{ header "cargo run -q --release -- pieces 92 78 105 --clock 101 --seed 20261210 (exit status 1)"
  "$HUDDLE" pieces 92 78 105 --clock 101 --seed 20261210 2>&1 || echo "(exit status $?)"
} > "$RAW/ch03-too-big.txt"
# The wall: Chitra's laptop is off. Ananya and Bhuvan start; nobody
# listens on 7502, and after 10 s each gives up (exit status 1 each).
{ header "pieces --me A --friends 3 92 and --me B --friends 3 78, seed 20261210, no Chitra"
  "$HUDDLE" pieces --me A --friends 3 92 --seed 20261210 > "$OUT/ch03/a.txt" 2>&1 &
  A=$!
  "$HUDDLE" pieces --me B --friends 3 78 --seed 20261210 > "$OUT/ch03/b.txt" 2>&1 || true
  wait $A || true
  cat "$OUT/ch03/a.txt" "$OUT/ch03/b.txt"
} > "$RAW/ch03-laptop.txt"
# The referee: huddle's answers on Field64, checked by the CFRG reference
# code. referee.py exits 1 if any answer disagrees, and so does this script.
{ header "cargo run -q --release -- clock --values 10000 --seed 20261210 | lab/vdaf-venv/bin/python ch03-clock/referee.py ($VDAF_DRAFT, $("$VDAF_PYTHON" --version))"
  "$HUDDLE" clock --values 10000 --seed 20261210 | "$VDAF_PYTHON" "$HERE/referee.py"
} > "$RAW/ch03-referee.txt"
"$HUDDLE" clock --values 10000 --seed 20261210 > "$OUT/ch03/values.txt"
{ header "cargo run -q --release -- clock --values 10000 --seed 20261210 | head -6"
  head -6 "$OUT/ch03/values.txt"; } > "$RAW/ch03-values.txt"
{ header "cargo run -q --release --example ch03_yourturn (as shipped, then --answers piped to the referee)"
  nice -n 19 cargo run -q --release -j 2 --example ch03_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch03_yourturn -- --answers 2>&1 \
    >"$OUT/ch03/yourturn.txt"
  "$VDAF_PYTHON" "$HERE/referee.py" < "$OUT/ch03/yourturn.txt"
} > "$RAW/ch03-yourturn.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch03-tests.txt"
{ header "cargo test -q --test ch03_field in code/referee (CARGO_TARGET_DIR=code/target/referee, VDAF_VECTORS from env.sh)"
  cd "$CODE/referee"
  VDAF_VECTORS=$VDAF_VECTORS CARGO_TARGET_DIR=$REFEREE_TARGET \
    nice -n 19 cargo test -q -j 2 --test ch03_field 2>&1 | grep -E "^test result|running"
  cd "$CODE"
} > "$RAW/ch03-referee-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "sum         99 + 67 + 92 = 258" "$RAW/ch03-spread10.txt"
grep -q "13019734774948203290 kept" "$RAW/ch03-pieces.txt"
grep -q "  sum         258 on the clock" "$RAW/ch03-pieces.txt"
grep -q "  sum         56 on the clock" "$RAW/ch03-clock101.txt"
grep -q "105 does not fit on a clock of 101 hours" "$RAW/ch03-too-big.txt"
grep -q "Ran 88 tests" "$RAW/ch03-setup.txt"
grep -q "Bhuvan (B): nobody answers on port 7502" "$RAW/ch03-laptop.txt"
grep -q "all 40324 answers agree" "$RAW/ch03-referee.txt"
grep -q "all 6 answers agree" "$RAW/ch03-yourturn.txt"
if grep -q "FAILED" "$RAW/ch03-tests.txt" "$RAW/ch03-referee-tests.txt"; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch03-*; then
  echo "ch03: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch03: a party is still listening" >&2; exit 1; fi
echo "ch03: all runs match the book (results/raw/ch03-*.txt)"
