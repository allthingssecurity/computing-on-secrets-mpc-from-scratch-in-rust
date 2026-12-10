#!/bin/sh
# Reproduces chapter 5 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (the three friends and Malini as four
# processes), the tests that check what must always hold, and the
# exercise, and writes it all to results/raw/ch05-*.txt.
#   sh code/ch05-triples/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch05"
cd "$CODE"
# The runs start four processes; the friends listen on 7500 to 7502. Wait
# until the ports are free, and leave nothing listening, even on failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle triples' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch05: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch05-triples/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch05-triples/byhand.py --answers | grep -F '§5.11 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§5.11 '; } > "$RAW/ch05-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch05-version.txt"
{ header "cargo run -q --release -- triples yes yes --seed 20261210"
  "$HUDDLE" triples yes yes --seed 20261210; } > "$RAW/ch05-triples.txt"
{ header "cargo run -q --release -- triples yes yes --seed 20261210 --log"
  "$HUDDLE" triples yes yes --seed 20261210 --log; } > "$RAW/ch05-triples-log.txt"
# The other three pairs of answers: each product is 0.
{ for pair in "yes no" "no yes" "no no"; do
    header "cargo run -q --release -- triples $pair --seed 20261210 (the answer lines)"
    # shellcheck disable=SC2086
    "$HUDDLE" triples $pair --seed 20261210 | grep -E "^(Ananya|Bhuvan|Chitra)|x · y  "
  done; } > "$RAW/ch05-pairs.txt"
# Section 5.4 by hand, as four processes on the 11-hour clock.
{ header "cargo run -q --release -- triples 3 4 --clock 11 --seed 350"
  "$HUDDLE" triples 3 4 --clock 11 --seed 350; } > "$RAW/ch05-eleven.txt"
# Without --seed: Malini's masks and every piece come from the OS; x · y does not
# change.
{ header "cargo run -q --release -- triples yes yes (random from the OS), twice: Malini's masks and the answer"
  for _ in 1 2; do
    "$HUDDLE" triples yes yes | grep -E "masks|  b = |x · y  " | head -3
  done; } > "$RAW/ch05-triples-os.txt"
{ header "cargo run -q --release --example ch05_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch05_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch05_yourturn -- --answers 2>&1
} > "$RAW/ch05-yourturn.txt"
{ header "cargo test -q -p huddle triples"
  nice -n 19 cargo test -q -j 2 -p huddle --lib triples 2>&1 |
    grep -E "^test result|running"
  nice -n 19 cargo test -j 2 -p huddle --lib triples 2>&1 | grep -E "^test "
} > "$RAW/ch05-triples-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch05-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.5.0" "$RAW/ch05-version.txt"
grep -q "  masks       a = 12676541181996909684" "$RAW/ch05-triples.txt"
grep -q "  opened      d = 5770202887417674638" "$RAW/ch05-triples.txt"
test "$(grep -c "  x · y       1 on the clock" "$RAW/ch05-triples.txt")" = 3
test "$(grep -c "  x · y       0 on the clock" "$RAW/ch05-pairs.txt")" = 9
grep -q "  opened      d = 9" "$RAW/ch05-eleven.txt"
grep -q "              e = 2" "$RAW/ch05-eleven.txt"
grep -q "  read out    A 2" "$RAW/ch05-eleven.txt"
test "$(grep -c "  x · y       1 on the clock" "$RAW/ch05-eleven.txt")" = 3
test "$(grep -c "  x · y       1 on the clock" "$RAW/ch05-triples-os.txt")" = 2
grep -q "sum of salary × bonus%: 2560" "$RAW/ch05-yourturn.txt"
if grep -q "FAILED" "$RAW/ch05-tests.txt" "$RAW/ch05-triples-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch05-*; then
  echo "ch05: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch05: a party is still listening" >&2; exit 1; fi
echo "ch05: all runs match the book (results/raw/ch05-*.txt)"
