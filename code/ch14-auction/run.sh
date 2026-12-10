#!/bin/sh
# Reproduces chapter 14 for verifiers: builds huddle, reruns byhand.py
# (which also rebuilds the 1,229 synthetic bids in Python and clears them
# in the clear), the five farms' auction, the rebuilt sugar-beet auction
# (1,229 bidders, 4,000 price levels), the same with Chitra's server dying
# after 6 comparisons, five timed runs, the exercise and the tests, and
# writes it all to results/raw/ch14-*.txt. Under a minute.
#   sh code/ch14-auction/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch14"
cd "$CODE"
# Five processes; the servers listen on 7500 to 7502. Wait until the ports
# are free, and leave nothing listening, even on failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle auction' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch14: a port in 7500-7509 is busy" >&2; exit 1; fi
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
SEED=20261214
{ header "python3 code/ch14-auction/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } > "$RAW/ch14-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch14-version.txt"
{ header "cargo run -q --release -- auction --bids ch14-auction/farms.txt --seed $SEED --log"
  "$HUDDLE" auction --bids ch14-auction/farms.txt --seed $SEED --log; } \
  > "$RAW/ch14-farms.txt"
{ header "cargo run -q --release -- auction --seed $SEED"
  "$HUDDLE" auction --seed $SEED; } > "$RAW/ch14-auction.txt"
{ header "cargo run -q --release -- auction --seed $SEED --kill C"
  "$HUDDLE" auction --seed $SEED --kill C; } > "$RAW/ch14-kill.txt"
{ header "cargo run -q --release -- auction-speed --runs 5 (release build, five processes each run)"
  "$HUDDLE" auction-speed --runs 5; } > "$RAW/ch14-speed.txt"
{ header "cargo run -q --release --example ch14_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch14_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch14_yourturn -- --answers 2>&1
} > "$RAW/ch14-yourturn.txt"
{ header "cargo test -p huddle --lib auction"
  nice -n 19 cargo test -j 2 -p huddle --lib auction 2>&1 | grep -E "^test "
} > "$RAW/ch14-auction-tests.txt"
{ header "cargo test -q -p huddle (VDAF_VECTORS from env.sh)"
  VDAF_VECTORS=$VDAF_VECTORS nice -n 19 cargo test -q -j 2 -p huddle 2>&1 |
    grep -E "^test result|running"
} > "$RAW/ch14-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.14.0" "$RAW/ch14-version.txt"
grep -q "clears at level 2044, demand 16133, supply 16037" "$RAW/ch14-byhand.txt"
test "$(grep -c "clears at   level 3 (2 comparisons, 68 rounds)" "$RAW/ch14-farms.txt")" = 3
test "$(grep -c "clears at   level 2044 (12 comparisons, 408 rounds)" "$RAW/ch14-auction.txt")" = 3
grep -q "in the clear, the same bids: level 2044, demand 16133, supply 16037" \
  "$RAW/ch14-auction.txt"
test "$(grep -c "409 rounds, 818 messages and 56090 bytes sent" "$RAW/ch14-auction.txt")" = 3
test "$(grep -c "clears at   level 2044 (12 comparisons, 408 rounds)" "$RAW/ch14-kill.txt")" = 2
test "$(grep -c "finished    with A and B" "$RAW/ch14-kill.txt")" = 2
grep -q "her laptop dies here" "$RAW/ch14-kill.txt"
grep -q "right: the same points give the same guess" "$RAW/ch14-yourturn.txt"
grep -q "not yet: Lalit has no guess" "$RAW/ch14-yourturn.txt"
grep -q "same_answer_as_plain_on_random_auctions ... ok" "$RAW/ch14-auction-tests.txt"
if grep -q "FAILED" "$RAW/ch14-tests.txt" "$RAW/ch14-auction-tests.txt"; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch14-*; then
  echo "ch14: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch14: a server is still listening" >&2; exit 1; fi
echo "ch14: all runs match the book (results/raw/ch14-*.txt)"
