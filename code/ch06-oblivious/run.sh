#!/bin/sh
# Reproduces chapter 6 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (one OT as two processes, for each choice,
# on the 23-hour clock and on RFC 7919's; 1,000 triples made by Ananya
# and Bhuvan with no Malini; what Ananya sees, counted; the timings), the
# tests that check what must always hold, and the exercise, and writes it
# all to results/raw/ch06-*.txt.
#   sh code/ch06-oblivious/run.sh      (about two minutes on the author's
#                                       Mac: the slow OTs take most of it)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch06"
cd "$CODE"
# Ananya listens on 7500. Wait until the ports are free, and leave nothing
# listening, even on failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle ot' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch06: a port in 7500-7509 is busy" >&2; exit 1; fi
# One line of progress per step: the slow OTs keep it quiet for a while.
step() { echo "ch06: $*"; }
step "building huddle"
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
step "byhand.py"
{ header "python3 code/ch06-oblivious/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch06-oblivious/byhand.py --answers | grep -F '§6.12 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§6.12 '; } > "$RAW/ch06-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch06-version.txt"
step "one OT on the 23-hour clock, both choices"
# Section 6.4 by hand, as two processes: seed 32 gives a = 3 and b = 4.
{ for c in 0 1; do
    header "cargo run -q --release -- ot 5 9 --choice $c --tiny --seed 32"
    "$HUDDLE" ot 5 9 --choice $c --tiny --seed 32
  done; } > "$RAW/ch06-ot-tiny.txt"
{ header "cargo run -q --release -- ot 5 9 --choice 1 --tiny --seed 32 --log"
  "$HUDDLE" ot 5 9 --choice 1 --tiny --seed 32 --log; } > "$RAW/ch06-ot-log.txt"
step "one OT on RFC 7919's clock"
{ header "cargo run -q --release -- ot 92 78 --choice 1 --seed 20261210"
  "$HUDDLE" ot 92 78 --choice 1 --seed 20261210; } > "$RAW/ch06-ot-rfc7919.txt"
step "what Ananya sees (ot-views)"
{ header "cargo run -q --release -- ot-views --seed 20261210"
  "$HUDDLE" ot-views --seed 20261210; } > "$RAW/ch06-views.txt"
step "timing slow and fast OTs (about 20 seconds)"
{ header "cargo run -q --release -- ot-speed --seed 1 (one core; timings vary)"
  nice -n 0 "$HUDDLE" ot-speed --seed 1; } > "$RAW/ch06-speed.txt"
step "1000 triples and the raise (about 20 seconds)"
{ header "cargo run -q --release -- ot-triples yes yes --seed 20261210"
  "$HUDDLE" ot-triples yes yes --seed 20261210; } > "$RAW/ch06-ot-triples.txt"
step "the other three pairs of answers (about a minute)"
# The other three pairs of answers: each product is 0 (100 triples each).
{ for pair in "yes no" "no yes" "no no"; do
    header "cargo run -q --release -- ot-triples $pair --count 100 --seed 20261210 (the answer lines)"
    # shellcheck disable=SC2086
    "$HUDDLE" ot-triples $pair --count 100 --seed 20261210 |
      grep -E "^(Ananya|Bhuvan)|x · y  "
  done; } > "$RAW/ch06-pairs.txt"
step "the raise with the OS's random numbers"
# Without --seed: every number comes from the OS; the answer does not
# change.
{ header "cargo run -q --release -- ot-triples yes yes --count 10 (random from the OS), the answer lines"
  "$HUDDLE" ot-triples yes yes --count 10 | grep -E "opened|x · y  |checked"
} > "$RAW/ch06-ot-triples-os.txt"
step "the exercise"
{ header "cargo run -q --release --example ch06_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch06_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch06_yourturn -- --answers 2>&1
} > "$RAW/ch06-yourturn.txt"
step "tests"
{ header "cargo test -q --release -p huddle --lib -- ot:: ot_ext:: ot_triples::"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- ot:: ot_ext:: \
    ot_triples:: 2>&1 | grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- ot:: ot_ext:: \
    ot_triples:: 2>&1 | grep -E "^test "
} > "$RAW/ch06-ot-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch06-tests.txt"
step "checking the book's numbers"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.6.0" "$RAW/ch06-version.txt"
grep -q "  key 1       (B / A)^a = 8" "$RAW/ch06-ot-tiny.txt"
grep -q "  opened      message 0 = 5" "$RAW/ch06-ot-tiny.txt"
grep -q "  opened      message 1 = 9" "$RAW/ch06-ot-tiny.txt"
grep -q "  sent        locked 0 = 76, locked 1 = 6f" "$RAW/ch06-ot-tiny.txt"
grep -q "  opened      message 1 = 78" "$RAW/ch06-ot-rfc7919.txt"
grep -q "every count from 945 to 1062" "$RAW/ch06-views.txt"
test "$(grep -c "  x · y       1 on the clock" "$RAW/ch06-ot-triples.txt")" = 2
test "$(grep -c "c = a · b in 999" "$RAW/ch06-ot-triples.txt")" = 2
grep -q "  opened      d = 2260594701258936499" "$RAW/ch06-ot-triples.txt"
grep -q "2109173 sent, 2109173 received" "$RAW/ch06-ot-triples.txt"
test "$(grep -c "  x · y       0 on the clock" "$RAW/ch06-pairs.txt")" = 6
test "$(grep -c "  x · y       1 on the clock" "$RAW/ch06-ot-triples-os.txt")" = 2
grep -q "opened: 1856" "$RAW/ch06-yourturn.txt"
if grep -q "FAILED" "$RAW/ch06-tests.txt" "$RAW/ch06-ot-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch06-*; then
  echo "ch06: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch06: a party is still listening" >&2; exit 1; fi
echo "ch06: all runs match the book (results/raw/ch06-*.txt)"
