#!/bin/sh
# Reproduces chapter 13 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (RFC 9861's TurboSHAKE vectors, one Prio3Count
# vector walked step by step, every Prio3Count, Prio3Sum and Prio3Histogram
# vector of the CFRG, the club's vote and the salaries in Prio3 bytes with
# reports made by the prio crate mixed in, the sizes and times), checks
# huddle against the draft's Python reference and the prio crate, runs the
# tests and the exercise, and writes it all to results/raw/ch13-*.txt.
# About two minutes the first time (building the referee's prio crate),
# under a minute after that.
#   sh code/ch13-prio3/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch13"
cd "$CODE"
if [ ! -f "$VDAF_VECTORS/vdaf/Prio3Count_0.json" ] || [ ! -x "$VDAF_PYTHON" ]; then
  sh "$CODE/lab/setup.sh" vdaf
fi
echo "$PRIO3_COUNT_0_SHA256  $VDAF_VECTORS/vdaf/Prio3Count_0.json" |
  shasum -a 256 -c - >/dev/null
# The runs start up to eight processes; the two servers listen on 7500 and
# 7502. Wait until the ports are free, and leave nothing listening, even on
# failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle prio3' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch13: a port in 7500-7509 is busy" >&2; exit 1; fi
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
SEED=20261213
LAB=lab/vdaf/test_vec        # as the chapter writes it, from the code folder
VEC="$VDAF_VECTORS"          # where it really is (a worktree: the main lab)
{ header "python3 code/ch13-prio3/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } > "$RAW/ch13-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch13-version.txt"
{ header "cargo run -q --release -- turboshake lab/rfc9861-turboshake.txt (RFC 9861, section 5)"
  "$HUDDLE" turboshake "$RFC9861_VECTORS" |
    sed "s#$RFC9861_VECTORS#lab/rfc9861-turboshake.txt#"; } \
  > "$RAW/ch13-turboshake.txt"
{ header "cargo run -q --release -- prio3-walk $LAB/vdaf/Prio3Count_0.json (vectors at commit 888e4b1)"
  "$HUDDLE" prio3-walk "$VEC/vdaf/Prio3Count_0.json"; } > "$RAW/ch13-walk.txt"
{ header "cargo run -q --release -- vdaf-vectors $LAB (vectors at commit 888e4b1, $VDAF_DRAFT)"
  "$HUDDLE" vdaf-vectors "$VEC" | sed "s#$VEC#$LAB#"; } > "$RAW/ch13-vectors.txt"
# The club's runs. Esha's and Lalit's phones send reports the prio crate
# made (ch13-prio3/prio-reports.txt, made once with the referee's example);
# Lalit's copy adds 1 to the Leader's piece of his.
{ header "cargo run -q --release -- prio3 count 1 1 0 1 --prio-reports ch13-prio3/prio-reports.txt --tamper --seed $SEED"
  "$HUDDLE" prio3 count 1 1 0 1 --prio-reports "$HERE/prio-reports.txt" \
    --tamper --seed $SEED; } > "$RAW/ch13-vote.txt"
{ header "cargo run -q --release -- prio3 sum --max 255 97 89 88 94 --seed $SEED"
  "$HUDDLE" prio3 sum --max 255 97 89 88 94 --seed $SEED; } > "$RAW/ch13-salaries.txt"
{ header "cargo run -q --release -- prio3 histogram --length 4 --chunk 2 0 2 2 1 3 2 --tamper --seed $SEED"
  "$HUDDLE" prio3 histogram --length 4 --chunk 2 0 2 2 1 3 2 --tamper --seed $SEED; } \
  > "$RAW/ch13-histogram.txt"
# Fresh reports from the prio crate, and no seed: every byte changes, the
# verdicts and the count do not.
cd "$CODE/referee"
CARGO_TARGET_DIR=$REFEREE_TARGET nice -n 19 cargo build -q -j 2 --example ch13_prio_client
"$REFEREE_TARGET/debug/examples/ch13_prio_client" count 1 0 > "$OUT/ch13/prio-count.txt"
"$REFEREE_TARGET/debug/examples/ch13_prio_client" histogram 3 1 > "$OUT/ch13/prio-histogram.txt"
cd "$CODE"
{ header "cargo run -q --release -- prio3 count 1 1 0 1 --prio-reports FILE --tamper (FILE: 2 fresh reports from ch13_prio_client, count 1 0; random from the OS), twice: Ananya's server"
  for _ in 1 2; do
    "$HUDDLE" prio3 count 1 1 0 1 --prio-reports "$OUT/ch13/prio-count.txt" --tamper |
      sed -n "/^Ananya's server/,/^\$/p" | grep -E "Esha|Lalit  |answer"
  done
  echo "# the same with prio3 histogram --length 4 --chunk 2 0 2 2 1 and FILE: histogram 3 1"
  "$HUDDLE" prio3 histogram --length 4 --chunk 2 0 2 2 1 \
    --prio-reports "$OUT/ch13/prio-histogram.txt" |
    sed -n "/^Ananya's server/,/^\$/p" | grep -E "Esha|Lalit  |answer"
} > "$RAW/ch13-vote-os.txt"
{ header "cargo run -q --release -- prio3-speed (1001 runs each, one process)"
  "$HUDDLE" prio3-speed; } > "$RAW/ch13-speed.txt"
# The third referee: the draft's Python reference, on 200 random reports
# of each kind that the vectors do not hold.
"$HUDDLE" prio3 --values 200 --seed $SEED > "$OUT/ch13/values.txt"
{ header "cargo run -q --release -- prio3 --values 200 --seed $SEED | lab/vdaf-venv/bin/python ch13-prio3/referee.py ($VDAF_DRAFT, $("$VDAF_PYTHON" --version))"
  "$VDAF_PYTHON" "$HERE/referee.py" < "$OUT/ch13/values.txt"
} > "$RAW/ch13-reference.txt"
{ header "cargo run -q --release --example ch13_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch13_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch13_yourturn -- --answers 2>&1
} > "$RAW/ch13-yourturn.txt"
{ header "cargo test -p huddle --lib turboshake field128 prio3 vectors json (VDAF_VECTORS from env.sh)"
  for m in turboshake field128 prio3:: vectors json; do
    VDAF_VECTORS=$VDAF_VECTORS nice -n 19 cargo test -j 2 -p huddle --lib $m 2>&1 |
      grep -E "^test "
  done
} > "$RAW/ch13-prio3-tests.txt"
{ header "cargo test -q -p huddle (VDAF_VECTORS from env.sh)"
  VDAF_VECTORS=$VDAF_VECTORS nice -n 19 cargo test -q -j 2 -p huddle 2>&1 |
    grep -E "^test result|running"
} > "$RAW/ch13-tests.txt"
{ header "cargo test -q --test ch13_prio -- --nocapture --test-threads 1 in code/referee (CARGO_TARGET_DIR=code/target/referee, prio $PRIO_VERSION)"
  cd "$CODE/referee"
  CARGO_TARGET_DIR=$REFEREE_TARGET nice -n 19 cargo test -q -j 2 --test ch13_prio \
    -- --nocapture --test-threads 1 2>&1 | grep -v '^$'
  cd "$CODE"
} > "$RAW/ch13-referee-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.13.0" "$RAW/ch13-version.txt"
grep -q "^31 of 31 agree" "$RAW/ch13-turboshake.txt"
test "$(grep -c "same as the file" "$RAW/ch13-walk.txt")" = 6
grep -q "answer         1" "$RAW/ch13-walk.txt"
grep -q "17 files: 9 match byte for byte (271 byte strings), 8 of 8 bad reports rejected" \
  "$RAW/ch13-vectors.txt"
grep -q "XofTurboShake128.json     2 of 2" "$RAW/ch13-vectors.txt"
test "$(grep -c "  answer      4 yes of 5 valid votes" "$RAW/ch13-vote.txt")" = 2
test "$(grep -c "Lalit       NOT valid: proof verifier check failed" "$RAW/ch13-vote.txt")" = 2
test "$(grep -c "  answer      368 from 4 valid reports" "$RAW/ch13-salaries.txt")" = 2
test "$(grep -c "  answer      boxes 1 1 2 1 from 5 valid reports" "$RAW/ch13-histogram.txt")" = 2
test "$(grep -c "answer      4 yes of 5 valid votes" "$RAW/ch13-vote-os.txt")" = 2
grep -q "answer      boxes 1 2 2 1 from 6 valid reports" "$RAW/ch13-vote-os.txt"
grep -q "all 8000 byte strings agree" "$RAW/ch13-reference.txt"
grep -q "right: classic 1, killer 2, jigsaw 1, samurai 1" "$RAW/ch13-yourturn.txt"
grep -q "not yet: Ananya's Leader share cut into 0 + 0 + 0 bytes" "$RAW/ch13-yourturn.txt"
grep -q "18 reports made by huddle, accepted by prio, same bytes" "$RAW/ch13-referee-tests.txt"
grep -q "18 reports made by prio, accepted by huddle, same bytes" "$RAW/ch13-referee-tests.txt"
grep -q "test result: ok. 4 passed" "$RAW/ch13-referee-tests.txt"
grep -q "every_count_sum_and_histogram_vector ... ok" "$RAW/ch13-prio3-tests.txt"
if grep -q "FAILED" "$RAW/ch13-tests.txt" "$RAW/ch13-prio3-tests.txt" \
  "$RAW/ch13-referee-tests.txt"; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch13-*; then
  echo "ch13: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch13: a server is still listening" >&2; exit 1; fi
echo "ch13: all runs match the book (results/raw/ch13-*.txt)"
