#!/bin/sh
# Reproduces chapter 10 for verifiers: builds huddle, reruns byhand.py,
# makes the made-up contact lists, reverses Bhuvan's hash shortcut over
# every number starting 98, runs private set intersection between Chitra's
# and Bhuvan's processes (the 23-hour clock by hand, then RFC 7919's clock
# with 1,000 and 10,000 contacts, timed), counts what the bytes and the
# order say, times one lock, runs the tests and the exercise, and writes
# it all to results/raw/ch10-*.txt.
#   sh code/ch10-psi/run.sh   (about 4 minutes on the author's Mac: the
#                              10,000-contact runs take about 51 s each)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch10"
cd "$CODE"
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle psi' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch10: a port in 7500-7509 is busy" >&2; exit 1; fi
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
{ header "python3 code/ch10-psi/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch10-psi/byhand.py --answers | grep -F '§10.12 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§10.12 '; } > "$RAW/ch10-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch10-version.txt"
# The made-up lists, in code/lab/out/ch10/ (not in git), named from the
# code folder as the chapter names them (lab/out/ch10/...).
L1=lab/out/ch10/1000
L2=lab/out/ch10/10000
{ header "cargo run -q --release -- psi-lists 1000 1000 --shared 25 --seed 20261210 --out $L1"
  "$HUDDLE" psi-lists 1000 1000 --shared 25 --seed 20261210 --out $L1
  header "cargo run -q --release -- psi-lists 10000 10000 --shared 250 --seed 20261210 --out $L2"
  "$HUDDLE" psi-lists 10000 10000 --shared 250 --seed 20261210 --out $L2
  echo "# first lines of $L1/chitra.txt and $L1/shared.txt"
  head -3 $L1/chitra.txt
  sed -n 2,4p $L1/shared.txt
} > "$RAW/ch10-lists.txt"
{ header "cargo run -q --release -- psi-crack $L1/bhuvan.txt --prefix 98 (timings vary)"
  nice -n 0 "$HUDDLE" psi-crack $L1/bhuvan.txt --prefix 98
} > "$RAW/ch10-crack.txt"
{ header "cargo run -q --release -- psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38"
  "$HUDDLE" psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38
  header "cargo run -q --release -- psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38 --keep-order (locked lines)"
  "$HUDDLE" psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38 --keep-order |
    grep -E "^(Chitra|Bhuvan)|  locked  |  shared  "
} > "$RAW/ch10-tiny.txt"
{ header "cargo run -q --release -- psi $L1/chitra.txt $L1/bhuvan.txt --seed 20261210 (timings vary)"
  "$HUDDLE" psi $L1/chitra.txt $L1/bhuvan.txt --seed 20261210
} > "$RAW/ch10-psi-1000.txt"
{ header "cargo run -q --release -- psi $L1/chitra.txt $L1/bhuvan.txt --seed 20261210, 5 runs (counted lines; timings vary)"
  for _ in 1 2 3 4 5; do
    "$HUDDLE" psi $L1/chitra.txt $L1/bhuvan.txt --seed 20261210 |
      grep -E "^(Chitra|Bhuvan)|  counted  "
  done
  header "cargo run -q --release -- psi $L1/chitra.txt $L1/bhuvan.txt (random from the OS; shared and counted lines)"
  "$HUDDLE" psi $L1/chitra.txt $L1/bhuvan.txt | grep -E "  shared  |  counted  "
} > "$RAW/ch10-psi-1000-runs.txt"
{ header "cargo run -q --release -- psi $L2/chitra.txt $L2/bhuvan.txt --seed 20261210, 3 runs (timings vary)"
  "$HUDDLE" psi $L2/chitra.txt $L2/bhuvan.txt --seed 20261210
  for _ in 2 3; do
    "$HUDDLE" psi $L2/chitra.txt $L2/bhuvan.txt --seed 20261210 |
      grep -E "^(Chitra|Bhuvan)|  counted  "
  done
} > "$RAW/ch10-psi-10000.txt"
{ header "cargo run -q --release -- psi-views --seed 20261210"
  "$HUDDLE" psi-views --seed 20261210
} > "$RAW/ch10-views.txt"
{ header "cargo run -q --release -- psi-speed (timings vary)"
  nice -n 0 "$HUDDLE" psi-speed
} > "$RAW/ch10-speed.txt"
{ header "cargo run -q --release --example ch10_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch10_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch10_yourturn -- --answers 2>&1
} > "$RAW/ch10-yourturn.txt"
{ header "cargo test -q --release -p huddle --lib -- psi::"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- psi:: \
    2>&1 | grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- psi:: \
    2>&1 | grep -E "^test "
  header "cargo test -q --release -p huddle --test ch10_answers"
  nice -n 19 cargo test -q --release -j 2 -p huddle --test ch10_answers \
    2>&1 | grep -E "^test result|running"
} > "$RAW/ch10-psi-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch10-tests.txt"
# The book's numbers must come back.
grep -q "huddle 0.10.0" "$RAW/ch10-version.txt"
grep -q "his list    has 25 numbers starting 98: every one found" "$RAW/ch10-crack.txt"
grep -q "  hashed      Deepa 6, Isha 18, Kabir 9, Meera 4" "$RAW/ch10-tiny.txt"
grep -q "  locked      Deepa Isha Meera Kabir: 9 13 18 16" "$RAW/ch10-tiny.txt"
grep -q "  received    her own, double-locked: 8 4 3 6" "$RAW/ch10-tiny.txt"
grep -q "  received    his own, double-locked: 3 4 9" "$RAW/ch10-tiny.txt"
test "$(grep -c "  shared      2 of h.. contacts: Isha, Meera" "$RAW/ch10-tiny.txt")" = 4
FIRST3=$(sed -n 2,4p $L1/shared.txt | tr '\n' ' ' | sed 's/ $//; s/ /, /g')
test "$(grep -c "  shared      25 of h.. contacts: $FIRST3, ..." "$RAW/ch10-psi-1000.txt")" = 2
test "$(grep -c "4 messages, 512010 bytes sent, 512010 received" "$RAW/ch10-psi-1000-runs.txt")" = 12
test "$(grep -c "  shared      25 of h.. contacts" "$RAW/ch10-psi-1000-runs.txt")" = 2
FIRST3=$(sed -n 2,4p $L2/shared.txt | tr '\n' ' ' | sed 's/ $//; s/ /, /g')
test "$(grep -c "  shared      250 of h.. contacts: $FIRST3, ..." "$RAW/ch10-psi-10000.txt")" = 2
test "$(grep -c "4 messages, 5120010 bytes sent, 5120010 received" "$RAW/ch10-psi-10000.txt")" = 6
grep -q "     100       25600      25600      25600      25600    100" "$RAW/ch10-views.txt"
grep -q "  in order     10000     0     0" "$RAW/ch10-views.txt"
grep -q "right: she counts 10, and the order says nothing" "$RAW/ch10-yourturn.txt"
if grep -q "FAILED" "$RAW/ch10-tests.txt" "$RAW/ch10-psi-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch10-*; then
  echo "ch10: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch10: a party is still listening" >&2; exit 1; fi
echo "ch10: all runs match the book (results/raw/ch10-*.txt)"
