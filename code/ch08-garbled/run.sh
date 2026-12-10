#!/bin/sh
# Reproduces chapter 8 for verifiers: builds huddle, reruns byhand.py,
# works the book's one-byte AND gate, runs the garbled comparator (97
# against 89) and the garbled AES-128 between two processes (Ananya
# locks, Bhuvan opens, his keys by oblivious transfer), times both, runs
# the tests and the exercise, and writes it all to results/raw/ch08-*.txt.
#   sh code/ch08-garbled/run.sh      (about 2 minutes on the author's Mac,
#                                     most of it chapter 6's slow OTs)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch08"
cd "$CODE"
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle garble' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch08: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch08-garbled/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch08-garbled/byhand.py --answers | grep -F '§8.11 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§8.11 '; } > "$RAW/ch08-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch08-version.txt"
{ header "cargo run -q --release -- garble gate 1 1"
  "$HUDDLE" garble gate 1 1
  for xy in "0 0" "0 1" "1 0"; do
    header "cargo run -q --release -- garble gate $xy"
    # shellcheck disable=SC2086
    "$HUDDLE" garble gate $xy
  done
} > "$RAW/ch08-gate.txt"
# The circuits: downloaded and hash-checked by the lab (never committed).
# From a writer's worktree, the main checkout's copies are used.
CIRC=$(_lab circuits)/circuits
[ -f "$CIRC/aes_128.txt" ] || sh "$CODE/lab/setup.sh" circuits >/dev/null
mkdir -p "$OUT/ch08/lab"
ln -sfn "$CIRC" "$OUT/ch08/lab/circuits"
cd "$OUT/ch08"
{ header "cargo run -q --release -- garble who-earns-most 97 89 --seed 20261210 --log"
  "$HUDDLE" garble who-earns-most 97 89 --seed 20261210 --log
} > "$RAW/ch08-two.txt"
{ for s in "89 97" "97 97"; do
    header "cargo run -q --release -- garble who-earns-most $s --seed 20261210 (answer lines)"
    # shellcheck disable=SC2086
    "$HUDDLE" garble who-earns-most $s --seed 20261210 | grep -E "^(Ananya|Bhuvan)|  answer  "
  done
  header "cargo run -q --release -- garble who-earns-most 97 89 (random from the OS; answer lines)"
  "$HUDDLE" garble who-earns-most 97 89 | grep -E "  answer  "
} > "$RAW/ch08-others.txt"
{ header "cargo run -q --release -- garble aes lab/circuits/aes_128.txt --seed 20261210"
  "$HUDDLE" garble aes lab/circuits/aes_128.txt --seed 20261210
} > "$RAW/ch08-aes.txt"
{ header "cargo run -q --release -- garble-speed lab/circuits --runs 3 --seed 20261210 (timings vary)"
  nice -n 0 "$HUDDLE" garble-speed lab/circuits --runs 3 --seed 20261210
} > "$RAW/ch08-speed.txt"
cd "$CODE"
{ header "cargo run -q --release --example ch08_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch08_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch08_yourturn -- --answers 2>&1
} > "$RAW/ch08-yourturn.txt"
{ header "cargo test -q --release -p huddle --lib -- garble::"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- garble:: \
    2>&1 | grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- garble:: \
    2>&1 | grep -E "^test "
} > "$RAW/ch08-garble-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch08-tests.txt"
# The book's numbers must come back.
grep -q "huddle 0.8.0" "$RAW/ch08-version.txt"
grep -q "Ananya reads 163 as 1: x AND y = 1" "$RAW/ch08-gate.txt"
grep -q "opens       115 XOR 208 = 163" "$RAW/ch08-gate.txt"
test "$(grep -c "Ananya's > Bhuvan's: 1, Ananya earns more" "$RAW/ch08-two.txt")" = 2
grep -q "counted     4 rounds, 4 messages sent, 19605 bytes" "$RAW/ch08-two.txt"
grep -q "counted     4 rounds, 2 messages sent, 16410 bytes" "$RAW/ch08-two.txt"
test "$(grep -c "Bhuvan earns at least as much" "$RAW/ch08-others.txt")" = 4
test "$(grep -c "FIPS-197 C.1: right" "$RAW/ch08-aes.txt")" = 2
grep -q "counted     4 rounds, 4 messages sent, 2219300 bytes" "$RAW/ch08-aes.txt"
grep -q "FIPS-197 C.1: right" "$RAW/ch08-speed.txt"
grep -q "right: the same answer as the clear" "$RAW/ch08-yourturn.txt"
if grep -q "FAILED" "$RAW/ch08-tests.txt" "$RAW/ch08-garble-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch08-*; then
  echo "ch08: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch08: a party is still listening" >&2; exit 1; fi
echo "ch08: all runs match the book (results/raw/ch08-*.txt)"
