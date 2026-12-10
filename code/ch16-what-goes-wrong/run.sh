#!/bin/sh
# Reproduces chapter 16 for verifiers: builds huddle, reruns byhand.py,
# the four leaks (a lock's time, a guessable seed, two servers that add
# their pieces, Lalit's 99 made-up reports), MPC in the head (Pallavi who
# knows x, Pallavi who does not, 100,000 cheating Pallavis, and one run on
# Field64), the exercise and the tests, and writes it all to
# results/raw/ch16-*.txt. About half a minute; nothing listens on a port.
#   sh code/ch16-what-goes-wrong/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch16"
cd "$CODE"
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
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch16-version.txt"
{ header "cargo run -q --release -- leaks timing (timings vary)"
  "$HUDDLE" leaks timing; } > "$RAW/ch16-timing.txt"
{ header "python3 code/ch16-what-goes-wrong/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } > "$RAW/ch16-byhand.txt"
for w in seed collude padding; do
  { header "cargo run -q --release -- leaks $w"
    "$HUDDLE" leaks $w; } > "$RAW/ch16-$w.txt"
done
{ header "cargo run -q --release -- head --seed 20261216"
  "$HUDDLE" head --seed 20261216; } > "$RAW/ch16-head.txt"
{ header "cargo run -q --release -- head --seed 19 --cheat"
  "$HUDDLE" head --seed 19 --cheat; } > "$RAW/ch16-cheat.txt"
{ header "cargo run -q --release -- head --cheat --trials 100000 --rounds 5 --seed 20261216"
  "$HUDDLE" head --cheat --trials 100000 --rounds 5 --seed 20261216
  echo "# exercise 2: cargo run -q --release -- head --cheat --trials 100000 --rounds 4 --seed 20261216"
  "$HUDDLE" head --cheat --trials 100000 --rounds 4 --seed 20261216; } \
  > "$RAW/ch16-trials.txt"
{ header "cargo run -q --release -- head --field64 --rounds 137 --seed 20261216"
  "$HUDDLE" head --field64 --rounds 137 --seed 20261216; } \
  > "$RAW/ch16-field64.txt"
{ header "cargo run -q --release -- head (coins from the OS)"
  "$HUDDLE" head; } > "$RAW/ch16-head-os.txt"
{ header "cargo run -q --release --example ch16_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch16_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch16_yourturn -- --answers 2>&1
} > "$RAW/ch16-yourturn.txt"
{ header "cargo test -p huddle --release --lib -- head leaks --test-threads 1"
  nice -n 19 cargo test -j 2 -p huddle --release --lib -- head leaks \
    --test-threads 1 2>&1 | grep -E "^test |^test result|^running"
} > "$RAW/ch16-head-tests.txt"
{ header "cargo test -q -p huddle (VDAF_VECTORS from env.sh)"
  VDAF_VECTORS=$VDAF_VECTORS nice -n 19 cargo test -q -j 2 -p huddle 2>&1 |
    grep -E "^test result|running"
} > "$RAW/ch16-tests.txt"
# The seeded runs must come back with the book's numbers.
grep -q "huddle 0.16.0" "$RAW/ch16-version.txt"
grep -q "§16.9 results 0 + 9 + 6 = 15 = 11 + 4, so 4" "$RAW/ch16-byhand.txt"
grep -q "seed 23117 gives the same id" "$RAW/ch16-seed.txt"
grep -q "0 differs, 1 matches byte for byte" "$RAW/ch16-seed.txt"
grep -q "any Client accepted: 100 reports, sum 10112" "$RAW/ch16-padding.txt"
grep -q "refused, invalidBatchSize, 1 reports, at least 100" "$RAW/ch16-padding.txt"
grep -q "pieces of x     A 8, B 8, C 4  (they add up to 9)" "$RAW/ch16-head.txt"
grep -q "Vikram accepts after 20 rounds: 4020 bytes, 201 per round" "$RAW/ch16-head.txt"
grep -q "Vikram refuses after 7 rounds" "$RAW/ch16-cheat.txt"
grep -q "survived 13304; expected 100000 · (2/3)^5 = 13168.7" "$RAW/ch16-trials.txt"
grep -q "survived 19800; expected 100000 · (2/3)^4 = 19753.1" "$RAW/ch16-trials.txt"
grep -q "Vikram accepts after 137 rounds: 27537 bytes" "$RAW/ch16-field64.txt"
grep -q "Vikram accepts after 20 rounds" "$RAW/ch16-head-os.txt"
grep -q "right: this month's salary, 81" "$RAW/ch16-yourturn.txt"
grep -q "not yet:" "$RAW/ch16-yourturn.txt"
if grep -q "FAILED" "$RAW"/ch16-*tests.txt; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch16-*; then
  echo "ch16: a home path in results/raw" >&2; exit 1
fi
echo "ch16: all runs match the book (results/raw/ch16-*.txt)"
