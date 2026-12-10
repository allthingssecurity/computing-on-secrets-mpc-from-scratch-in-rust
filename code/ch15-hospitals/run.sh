#!/bin/sh
# Reproduces chapter 15 for verifiers: builds huddle, reruns byhand.py
# (which also rebuilds the three hospitals' synthetic November in Python
# and adds it up in the clear), the month as processes (three hospitals'
# Clients and Lalit's, the Leader, the Helper and Dr Seema, the
# Collector) with a seed and again with randomness from the OS, the
# timings of one report, the exercise and the tests, and writes it all to
# results/raw/ch15-*.txt. About a minute.
#   sh code/ch15-hospitals/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch15"
cd "$CODE"
# The Leader listens on 7500 and the Helper on 7502. Wait until the ports
# are free, and leave nothing listening, even on failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle dap' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch15: a port in 7500-7509 is busy" >&2; exit 1; fi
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
SEED=20261215
{ header "python3 code/ch15-hospitals/byhand.py --answers ($(python3 --version))"
  python3 "$HERE/byhand.py" --answers; } > "$RAW/ch15-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch15-version.txt"
{ header "cargo run -q --release -- dap --seed $SEED --lalit"
  "$HUDDLE" dap --seed $SEED --lalit; } > "$RAW/ch15-month.txt"
{ header "cargo run -q --release -- dap --lalit (random from the OS)"
  "$HUDDLE" dap --lalit; } > "$RAW/ch15-month-os.txt"
{ header "cargo run -q --release -- dap-speed --runs 1001"
  "$HUDDLE" dap-speed --runs 1001; } > "$RAW/ch15-speed.txt"
{ header "cargo run -q --release --example ch15_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch15_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch15_yourturn -- --answers 2>&1
} > "$RAW/ch15-yourturn.txt"
{ header "cargo test -p huddle --release --lib -- dap hpke --nocapture --test-threads 1"
  nice -n 19 cargo test -j 2 -p huddle --release --lib -- dap hpke --nocapture \
    --test-threads 1 2>&1 | grep -E "^test |random months|^test result|^running"
} > "$RAW/ch15-dap-tests.txt"
{ header "cargo test -p huddle --release --lib -- gcm hkdf x25519 --test-threads 1"
  nice -n 19 cargo test -j 2 -p huddle --release --lib -- gcm hkdf x25519 \
    --test-threads 1 2>&1 | grep -E "^test |^test result|^running"
} > "$RAW/ch15-seal-tests.txt"
{ header "cargo test -q -p huddle (VDAF_VECTORS from env.sh)"
  VDAF_VECTORS=$VDAF_VECTORS nice -n 19 cargo test -q -j 2 -p huddle 2>&1 |
    grep -E "^test result|running"
} > "$RAW/ch15-tests.txt"
# The seeded run must come back with the book's numbers.
grep -q "huddle 0.15.0" "$RAW/ch15-version.txt"
grep -q "in the clear: 1,272 patients, 241 with diabetes, sugar 149,714" \
  "$RAW/ch15-byhand.txt"
M="$RAW/ch15-month.txt"
grep -q "uploads     2545 reports from 4 Clients, 946859 bytes" "$M"
grep -q "2545 Helper shares held; its own key opens 0" "$M"
grep -q "f3bd02bca6778fecb2461fe647eadf5a: vdaf_verify_error" "$M"
grep -q "refused: invalidBatchSize, 37 reports, at least 100" "$M"
grep -q "refused: batchOverlap, already collected" "$M"
grep -q "answer      241 with diabetes" "$M"
grep -q "average     149714 / 1272 = 117.7 mg/dL" "$M"
grep -q "in the clear, the same patients: 1272, 241 with diabetes," "$M"
grep -q "^  sugar 149714, 37 on 30 November" "$M"
O="$RAW/ch15-month-os.txt"
grep -q "answer      241 with diabetes" "$O"
grep -q "average     149714 / 1272 = 117.7 mg/dL" "$O"
grep -q ": vdaf_verify_error" "$O"
grep -q "right: 18-39, 40-59, 60-74 and 75+ hold \[385, 344, 265, 278\]" \
  "$RAW/ch15-yourturn.txt"
grep -q "not yet:" "$RAW/ch15-yourturn.txt"
grep -q "same_answer_as_plain_on_random_months ... 40 random months: 19 answered, 21 refused" \
  "$RAW/ch15-dap-tests.txt"
grep -q "test result: ok. 11 passed; 0 failed; 0 ignored" "$RAW/ch15-dap-tests.txt"
grep -q "test result: ok. 19 passed; 0 failed; 1 ignored" "$RAW/ch15-seal-tests.txt"
grep -q "rfc9180_a_1_1_seal_and_open ... ok" "$RAW/ch15-dap-tests.txt"
if grep -q "FAILED" "$RAW"/ch15-*tests.txt; then exit 1; fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch15-*; then
  echo "ch15: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch15: a server is still listening" >&2; exit 1; fi
echo "ch15: all runs match the book (results/raw/ch15-*.txt)"
