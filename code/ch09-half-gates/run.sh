#!/bin/sh
# Reproduces chapter 9 for verifiers: builds huddle, reruns byhand.py,
# works the book's one-byte XOR and AND gates with one offset, runs the
# garbled comparator (97 against 89) and the garbled AES-128 between two
# processes with free XOR and half-gates (Ananya garbles, Bhuvan opens,
# his keys by chapter 6's oblivious transfer), times garbling and opening
# AES-128 for chapter 8's boxes and this chapter's, runs the tests and
# the exercise, and writes it all to results/raw/ch09-*.txt.
#   sh code/ch09-half-gates/run.sh   (about a minute and a half on the
#                                     author's Mac, most of it chapter 6's
#                                     slow OTs)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch09"
cd "$CODE"
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle halfgates' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch09: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch09-half-gates/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch09-half-gates/byhand.py --answers | grep -F '§9.12 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§9.12 '; } > "$RAW/ch09-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch09-version.txt"
{ header "cargo run -q --release -- halfgates gate 1 1"
  "$HUDDLE" halfgates gate 1 1
  for xy in "0 0" "0 1" "1 0"; do
    header "cargo run -q --release -- halfgates gate $xy"
    # shellcheck disable=SC2086
    "$HUDDLE" halfgates gate $xy
  done
} > "$RAW/ch09-gate.txt"
# The circuits: downloaded and hash-checked by the lab (never committed).
# From a writer's worktree, the main checkout's copies are used.
CIRC=$(_lab circuits)/circuits
[ -f "$CIRC/aes_128.txt" ] || sh "$CODE/lab/setup.sh" circuits >/dev/null
mkdir -p "$OUT/ch09/lab"
ln -sfn "$CIRC" "$OUT/ch09/lab/circuits"
cd "$OUT/ch09"
{ header "cargo run -q --release -- halfgates who-earns-most 97 89 --seed 20261210 --log"
  "$HUDDLE" halfgates who-earns-most 97 89 --seed 20261210 --log
} > "$RAW/ch09-two.txt"
{ for s in "89 97" "97 97"; do
    header "cargo run -q --release -- halfgates who-earns-most $s --seed 20261210 (answer lines)"
    # shellcheck disable=SC2086
    "$HUDDLE" halfgates who-earns-most $s --seed 20261210 | grep -E "^(Ananya|Bhuvan)|  answer  "
  done
  header "cargo run -q --release -- halfgates who-earns-most 97 89 (random from the OS; answer lines)"
  "$HUDDLE" halfgates who-earns-most 97 89 | grep -E "  answer  "
} > "$RAW/ch09-others.txt"
{ header "cargo run -q --release -- halfgates aes lab/circuits/aes_128.txt --seed 20261210"
  "$HUDDLE" halfgates aes lab/circuits/aes_128.txt --seed 20261210
} > "$RAW/ch09-aes.txt"
{ header "cargo run -q --release -- halfgates aes lab/circuits/aes_128.txt (random from the OS; answer lines)"
  "$HUDDLE" halfgates aes lab/circuits/aes_128.txt | grep -E "FIPS-197|counted"
} > "$RAW/ch09-aes-os.txt"
{ header "cargo run -q --release -- halfgates-speed lab/circuits --runs 9 (timings vary)"
  nice -n 0 "$HUDDLE" halfgates-speed lab/circuits --runs 9
} > "$RAW/ch09-speed.txt"
cd "$CODE"
{ header "cargo run -q --release --example ch09_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch09_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch09_yourturn -- --answers 2>&1
} > "$RAW/ch09-yourturn.txt"
{ header "cargo test -q --release -p huddle --lib -- halfgates::"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- halfgates:: \
    2>&1 | grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- halfgates:: \
    2>&1 | grep -E "^test "
} > "$RAW/ch09-halfgates-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch09-tests.txt"
# The book's numbers must come back.
grep -q "huddle 0.9.0" "$RAW/ch09-version.txt"
grep -q "Bhuvan        200 XOR 159 = 87, which means 0" "$RAW/ch09-gate.txt"
grep -q "out           240 XOR 172 = 92" "$RAW/ch09-gate.txt"
grep -q "Ananya reads 92 as 1: x AND y = 1" "$RAW/ch09-gate.txt"
test "$(grep -c "Ananya's > Bhuvan's: 1, Ananya earns more" "$RAW/ch09-two.txt")" = 2
grep -q "counted     4 rounds, 4 messages sent, 5397 bytes" "$RAW/ch09-two.txt"
test "$(grep -c "Bhuvan earns at least as much" "$RAW/ch09-others.txt")" = 4
test "$(grep -c "FIPS-197 C.1: right" "$RAW/ch09-aes.txt")" = 2
grep -q "sent the garbled circuit      204821 bytes" "$RAW/ch09-aes.txt"
grep -q "counted     4 rounds, 4 messages sent, 211236 bytes" "$RAW/ch09-aes.txt"
test "$(grep -c "FIPS-197 C.1: right" "$RAW/ch09-aes-os.txt")" = 2
test "$(grep -c "FIPS-197 C.1: right" "$RAW/ch09-speed.txt")" = 4
grep -q "boxes and decoding dots  204816 bytes" "$RAW/ch09-speed.txt"
grep -q "right: both counts match" "$RAW/ch09-yourturn.txt"
if grep -q "FAILED" "$RAW/ch09-tests.txt" "$RAW/ch09-halfgates-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch09-*; then
  echo "ch09: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch09: a party is still listening" >&2; exit 1; fi
echo "ch09: all runs match the book (results/raw/ch09-*.txt)"
