#!/bin/sh
# Reproduces chapter 7 for verifiers: builds huddle, reruns byhand.py,
# fetches and checks the Bristol circuits (the lab script), runs every
# circuit in the clear against its known answer (and the bit-order trap),
# checks huddle's own circuit files, runs "who earns most?" on shared bits
# among two and among three friends as processes, times AES-128 and
# SHA-256 under GMW, runs the tests and the exercise, and writes it all to
# results/raw/ch07-*.txt.
#   sh code/ch07-circuits/run.sh      (about a minute on the author's Mac)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch07"
cd "$CODE"
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle gmw' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch07: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch07-circuits/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch07-circuits/byhand.py --answers | grep -F '§7.11 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§7.11 '; } > "$RAW/ch07-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch07-version.txt"
# The circuits: downloaded and hash-checked by the lab (never committed).
# From a writer's worktree, the main checkout's copies are used.
CIRC=$(_lab circuits)/circuits
[ -f "$CIRC/aes_128.txt" ] || sh "$CODE/lab/setup.sh" circuits >/dev/null
{ header "sh lab/setup.sh circuits"
  sh "$CODE/lab/setup.sh" circuits | sed "s|$CODE/||g"; } > "$RAW/ch07-setup.txt"
# Run from a folder where lab/circuits names the circuits, as the reader's
# code folder does.
mkdir -p "$OUT/ch07/lab"
ln -sfn "$CIRC" "$OUT/ch07/lab/circuits"
cd "$OUT/ch07"
{ header "cargo run -q --release -- bristol check lab/circuits"
  "$HUDDLE" bristol check lab/circuits; } > "$RAW/ch07-check.txt"
KEY=000102030405060708090a0b0c0d0e0f
PT=00112233445566778899aabbccddeeff
{ header "cargo run -q --release -- bristol run lab/circuits/aes_128.txt $KEY $PT"
  "$HUDDLE" bristol run lab/circuits/aes_128.txt $KEY $PT
  header "cargo run -q --release -- bristol run lab/circuits/aes_128.txt $KEY $PT --wrong-order"
  "$HUDDLE" bristol run lab/circuits/aes_128.txt $KEY $PT --wrong-order
} > "$RAW/ch07-trap.txt"
# huddle's own circuit files are what huddle writes.
for n in greater-than-2 greater-than-64 who-earns-most-64; do
  "$HUDDLE" bristol own $n | cmp -s - "$HERE/circuits/$n.txt" ||
    { echo "ch07: circuits/$n.txt differs from huddle bristol own $n" >&2; exit 1; }
done
{ header "cargo run -q --release -- gmw who-earns-most 97 89 --seed 20261210 --log"
  "$HUDDLE" gmw who-earns-most 97 89 --seed 20261210 --log; } > "$RAW/ch07-two.txt"
{ header "cargo run -q --release -- gmw who-earns-most 97 89 88 --seed 20261210"
  "$HUDDLE" gmw who-earns-most 97 89 88 --seed 20261210; } > "$RAW/ch07-three.txt"
{ for s in "89 97" "97 97" "88 89 97" "89 97 88"; do
    header "cargo run -q --release -- gmw who-earns-most $s --seed 20261210 (answer lines)"
    # shellcheck disable=SC2086
    "$HUDDLE" gmw who-earns-most $s --seed 20261210 | grep -E "^(Ananya|Bhuvan|Chitra)|  answer  "
  done
  header "cargo run -q --release -- gmw who-earns-most 97 89 88 (random from the OS; answer lines)"
  "$HUDDLE" gmw who-earns-most 97 89 88 | grep -E "  answer  "
} > "$RAW/ch07-others.txt"
{ header "cargo run -q --release -- gmw-speed lab/circuits --runs 5 --seed 20261210 (timings vary)"
  nice -n 0 "$HUDDLE" gmw-speed lab/circuits --runs 5 --seed 20261210; } > "$RAW/ch07-speed.txt"
cd "$CODE"
{ header "cargo run -q --release --example ch07_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch07_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch07_yourturn -- --answers 2>&1
} > "$RAW/ch07-yourturn.txt"
{ header "cargo test -q --release -p huddle --lib -- bristol:: gmw::"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- bristol:: gmw:: \
    2>&1 | grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- bristol:: gmw:: \
    2>&1 | grep -E "^test "
} > "$RAW/ch07-gmw-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch07-tests.txt"
# The book's numbers must come back.
grep -q "huddle 0.7.0" "$RAW/ch07-version.txt"
grep -q "gives 69c4e0d86a7b0430d8cdb78070b4c55a  right" "$RAW/ch07-check.txt"
grep -q "SHA-256(\"abc\"), FIPS 180-4: right" "$RAW/ch07-check.txt"
grep -q "AND 6400, XOR 28176, INV 2087, AND depth 60" "$RAW/ch07-check.txt"
grep -q "AND 22573, XOR 110644, INV 1856, AND depth 1607" "$RAW/ch07-check.txt"
grep -q "^every answer right" "$RAW/ch07-check.txt"
grep -q "output 0    aa7c280633c9a87bbe4293d7161a02f8" "$RAW/ch07-trap.txt"
grep -q "output 0    69c4e0d86a7b0430d8cdb78070b4c55a" "$RAW/ch07-trap.txt"
test "$(grep -c "Ananya's > Bhuvan's: 1, Ananya earns more" "$RAW/ch07-two.txt")" = 2
test "$(grep -c "66 rounds, 66 messages and 403 bytes sent" "$RAW/ch07-two.txt")" = 2
test "$(grep -c "winner 0: Ananya earns most" "$RAW/ch07-three.txt")" = 3
test "$(grep -c "132 rounds, 264 messages and 1628 bytes sent" "$RAW/ch07-three.txt")" = 3
test "$(grep -c "FIPS-197 C.1: right" "$RAW/ch07-speed.txt")" = 1
grep -q "62 rounds, 62 messages and 1942 bytes sent" "$RAW/ch07-speed.txt"
grep -q "1609 rounds, 1609 messages and 14771 bytes sent" "$RAW/ch07-speed.txt"
grep -q "right: the same winner as the one circuit" "$RAW/ch07-yourturn.txt"
if grep -q "FAILED" "$RAW/ch07-tests.txt" "$RAW/ch07-gmw-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch07-*; then
  echo "ch07: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch07: a party is still listening" >&2; exit 1; fi
echo "ch07: all runs match the book (results/raw/ch07-*.txt)"
