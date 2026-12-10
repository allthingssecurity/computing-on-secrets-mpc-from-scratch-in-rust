#!/bin/sh
# Reproduces chapter 12 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (the club's vote with everyone following the
# recipe, Lalit's 1,000,000 with the recipe's proof and with a forged one, a
# sum and a histogram, the sizes and times, the trials counted), checks
# huddle's proofs against the CFRG reference code, the tests and the
# exercise, and writes it all to results/raw/ch12-*.txt. About a minute,
# most of it building.
#   sh code/ch12-prio-proofs/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch12"
cd "$CODE"
# The surveys start up to eight processes; the two servers listen on 7500
# and 7502. Wait until the ports are free, and leave nothing listening,
# even on failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle prio' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch12: a port in 7500-7509 is busy" >&2; exit 1; fi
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
SEED=20261212
{ header "python3 code/ch12-prio-proofs/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } > "$RAW/ch12-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch12-version.txt"
{ header "cargo run -q --release -- prio count 1 1 0 1 1 1 --seed $SEED"
  "$HUDDLE" prio count 1 1 0 1 1 1 --seed $SEED; } > "$RAW/ch12-survey.txt"
{ header "cargo run -q --release -- prio count 1 1 0 1 1 1000000 --seed $SEED"
  "$HUDDLE" prio count 1 1 0 1 1 1000000 --seed $SEED; } > "$RAW/ch12-lalit.txt"
{ header "cargo run -q --release -- prio count 1 1 0 1 1 1000000 --seed $SEED --forge"
  "$HUDDLE" prio count 1 1 0 1 1 1000000 --seed $SEED --forge; } \
  > "$RAW/ch12-forge.txt"
{ header "cargo run -q --release -- prio sum --bits 8 29 31 27 34 26 300 --seed $SEED"
  "$HUDDLE" prio sum --bits 8 29 31 27 34 26 300 --seed $SEED; } \
  > "$RAW/ch12-sum.txt"
{ header "cargo run -q --release -- prio histogram --buckets 4 3 3 1 2 3 0,0,1,1 --seed $SEED"
  "$HUDDLE" prio histogram --buckets 4 3 3 1 2 3 0,0,1,1 --seed $SEED; } \
  > "$RAW/ch12-histogram.txt"
# Without --seed: every piece and spot changes; the verdicts and the
# count do not.
{ header "cargo run -q --release -- prio count 1 1 0 1 1 1000000 (random from the OS), twice: Ananya's server"
  for _ in 1 2; do
    "$HUDDLE" prio count 1 1 0 1 1 1000000 |
      sed -n "/^Ananya's server/,/^\$/p" | grep -E "Lalit  |spot t|check|answer|left out"
  done; } > "$RAW/ch12-survey-os.txt"
{ header "cargo run -q --release -- prio-speed (1001 runs each, one process)"
  "$HUDDLE" prio-speed; } > "$RAW/ch12-speed.txt"
{ header "cargo run -q --release -- prio-trials --seed $SEED"
  "$HUDDLE" prio-trials --seed $SEED; } > "$RAW/ch12-trials.txt"
# The referee: huddle's proofs, each server's opened pieces and the
# verdicts on Field64, checked by the CFRG reference code. referee.py
# exits 1 if any answer disagrees, and so does this script.
"$HUDDLE" prio --values 1000 --seed $SEED > "$OUT/ch12/values.txt"
{ header "cargo run -q --release -- prio --values 1000 --seed $SEED | head -4 (lines cut at 100 characters)"
  head -4 "$OUT/ch12/values.txt" | cut -c 1-100; } > "$RAW/ch12-values.txt"
{ header "cargo run -q --release -- prio --values 1000 --seed $SEED | lab/vdaf-venv/bin/python ch12-prio-proofs/referee.py ($VDAF_DRAFT, $("$VDAF_PYTHON" --version))"
  "$VDAF_PYTHON" "$HERE/referee.py" < "$OUT/ch12/values.txt"
} > "$RAW/ch12-referee.txt"
{ header "cargo run -q --release --example ch12_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch12_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch12_yourturn -- --answers 2>&1
} > "$RAW/ch12-yourturn.txt"
{ header "cargo test -p huddle --lib flp"
  nice -n 19 cargo test -q -j 2 -p huddle --lib flp 2>&1 |
    grep -E "^test result|running"
  nice -n 19 cargo test -j 2 -p huddle --lib flp 2>&1 | grep -E "^test "
} > "$RAW/ch12-flp-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch12-tests.txt"
{ header "cargo test -q --test ch12_flp in code/referee (CARGO_TARGET_DIR=code/target/referee, VDAF_VECTORS from env.sh)"
  cd "$CODE/referee"
  VDAF_VECTORS=$VDAF_VECTORS CARGO_TARGET_DIR=$REFEREE_TARGET \
    nice -n 19 cargo test -q -j 2 --test ch12_flp 2>&1 | grep -E "^test result|running"
  cd "$CODE"
} > "$RAW/ch12-referee-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.12.0" "$RAW/ch12-version.txt"
test "$(grep -c "  answer      5 yes of 6 valid votes" "$RAW/ch12-survey.txt")" = 2
test "$(grep -c "  answer      4 yes of 5 valid votes" "$RAW/ch12-lalit.txt")" = 2
test "$(grep -c "check   999999000000, not 0" "$RAW/ch12-lalit.txt")" = 2
test "$(grep -c "  answer      4 yes of 5 valid votes" "$RAW/ch12-forge.txt")" = 2
test "$(grep -c "is NOT u(t) · w(t)" "$RAW/ch12-forge.txt")" = 2
test "$(grep -c "  answer      147 from 5 valid scores" "$RAW/ch12-sum.txt")" = 2
test "$(grep -c "  answer      boxes 0 1 1 3 from 5 valid reports" "$RAW/ch12-histogram.txt")" = 2
test "$(grep -c "4 yes of 5 valid votes" "$RAW/ch12-survey-os.txt")" = 2
grep -q "  accepted    2178 of 2178" "$RAW/ch12-trials.txt"
grep -q "  accepted    0 of 9801" "$RAW/ch12-trials.txt"
grep -q "  all        1866   1800 of 8100" "$RAW/ch12-trials.txt"
grep -q "  accepted    0 (expected" "$RAW/ch12-trials.txt"
grep -q "yes, all 121 pairs" "$RAW/ch12-trials.txt"
grep -q "all 27000 answers agree" "$RAW/ch12-referee.txt"
grep -q "right: five valid scores add up to 46" "$RAW/ch12-yourturn.txt"
grep -q "not yet: Ananya's 12 gave 0 numbers" "$RAW/ch12-yourturn.txt"
if grep -q "FAILED" "$RAW/ch12-tests.txt" "$RAW/ch12-flp-tests.txt" \
  "$RAW/ch12-referee-tests.txt"; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch12-*; then
  echo "ch12: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch12: a party is still listening" >&2; exit 1; fi
echo "ch12: all runs match the book (results/raw/ch12-*.txt)"
