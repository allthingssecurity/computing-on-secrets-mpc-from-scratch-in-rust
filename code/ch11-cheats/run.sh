#!/bin/sh
# Reproduces chapter 11 for verifiers: builds huddle, reruns byhand.py and
# every run the chapter quotes (the friends' average with a stamp on every
# piece, honest and with Lalit's process bending the recipe, its cost against
# chapter 3's pieces, cut-and-choose counted), the tests and the exercise,
# and writes it all to results/raw/ch11-*.txt. About a minute, most of it
# building and the cut-and-choose trials.
#   sh code/ch11-cheats/run.sh
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/../lab/env.sh"
RAW=$RESULTS/raw
mkdir -p "$RAW" "$OUT/ch11"
cd "$CODE"
# The runs start up to five processes; the friends listen on 7500 to 7503.
# Wait until the ports are free, and leave nothing listening, even on
# failure.
busy() { lsof -nP -iTCP:7500-7509 -sTCP:LISTEN >/dev/null 2>&1 ||
  { command -v ss >/dev/null && ss -ltn | grep -q ':750[0-9] '; }; }
cleanup() { pkill -f 'target/release/huddle (mac|pieces)' 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in 1 2 3 4 5 6 7 8 9 10; do busy || break; sleep 1; done
if busy; then echo "ch11: a port in 7500-7509 is busy" >&2; exit 1; fi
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
SEED=20261211
{ header "python3 code/ch11-cheats/byhand.py ($(python3 --version))"
  python3 "$HERE/byhand.py"
  header "python3 code/ch11-cheats/byhand.py --answers | grep -F '§11.12 ' (the Your turn answers)"
  python3 "$HERE/byhand.py" --answers | grep -F '§11.12 '; } > "$RAW/ch11-byhand.txt"
{ header "cargo run -q --release -- --version"; "$HUDDLE" --version; } \
  > "$RAW/ch11-version.txt"
{ header "cargo run -q --release -- mac average 97 89 88 94 --seed $SEED"
  "$HUDDLE" mac average 97 89 88 94 --seed $SEED; } > "$RAW/ch11-average.txt"
# Lalit's process bends the recipe: the friends stop, and the command says so
# on stderr and exits 1.
{ header "cargo run -q --release -- mac average 97 89 88 94 --seed $SEED --cheat add 5"
  if "$HUDDLE" mac average 97 89 88 94 --seed $SEED --cheat add 5 2>&1; then
    echo "ch11: the bent run was not stopped" >&2; exit 1
  fi; } > "$RAW/ch11-cheat.txt"
{ header "cargo run -q --release -- mac average 97 89 88 94 --seed $SEED --plain"
  "$HUDDLE" mac average 97 89 88 94 --seed $SEED --plain; } > "$RAW/ch11-plain.txt"
{ header "cargo run -q --release -- pieces 97 89 88 94 --seed $SEED (chapter 3's command, four friends)"
  "$HUDDLE" pieces 97 89 88 94 --seed $SEED; } > "$RAW/ch11-pieces4.txt"
# Without --seed: α, every mask and piece change; the average does not.
{ header "cargo run -q --release -- mac average 97 89 88 94 (random from the OS), twice"
  for _ in 1 2; do
    "$HUDDLE" mac average 97 89 88 94 | grep -E "stamp key|  average" | head -2
  done; } > "$RAW/ch11-average-os.txt"
{ header "cargo run -q --release -- mac-speed (11 runs of each command; 1100 in one process)"
  "$HUDDLE" mac-speed; } > "$RAW/ch11-speed.txt"
{ header "cargo run -q --release -- cut-and-choose --copies 4 --trials 1000 --seed $SEED"
  "$HUDDLE" cut-and-choose --copies 4 --trials 1000 --seed $SEED
  echo
  header "cargo run -q --release -- cut-and-choose --copies 10 --trials 1000 --seed $SEED"
  "$HUDDLE" cut-and-choose --copies 10 --trials 1000 --seed $SEED
} > "$RAW/ch11-cut.txt"
{ header "cargo run -q --release --example ch11_yourturn (as shipped, then --answers)"
  nice -n 19 cargo run -q --release -j 2 --example ch11_yourturn 2>&1
  nice -n 19 cargo run -q --release -j 2 --example ch11_yourturn -- --answers 2>&1
} > "$RAW/ch11-yourturn.txt"
{ header "cargo test -q --release -p huddle --lib -- mac cut"
  nice -n 19 cargo test -q --release -j 2 -p huddle --lib -- mac cut 2>&1 |
    grep -E "^test result|running"
  nice -n 19 cargo test --release -j 2 -p huddle --lib -- mac cut 2>&1 |
    grep -E "^test "
} > "$RAW/ch11-mac-tests.txt"
{ header "cargo test -q -p huddle"
  nice -n 19 cargo test -q -j 2 -p huddle 2>&1 | grep -E "^test result|running"
} > "$RAW/ch11-tests.txt"
# The runs are seeded: the book's numbers must come back.
grep -q "huddle 0.11.0" "$RAW/ch11-version.txt"
grep -q "  stamp key   α = 1280001909197735837" "$RAW/ch11-average.txt"
test "$(grep -c "  average     368 / 4 = 92" "$RAW/ch11-average.txt")" = 4
test "$(grep -c "add up to 0" "$RAW/ch11-average.txt")" = 4
test "$(grep -c "              12046734523425905136, not 0" "$RAW/ch11-cheat.txt")" = 4
test "$(grep -c "  stopped     someone bent the recipe" "$RAW/ch11-cheat.txt")" = 4
grep -q "the check failed: the friends stopped without an answer" "$RAW/ch11-cheat.txt"
test "$(grep -c "  average     368 / 4 = 92" "$RAW/ch11-plain.txt")" = 4
test "$(grep -c "  average     368 / 4 = 92" "$RAW/ch11-average-os.txt")" = 2
grep -q "  survived    245" "$RAW/ch11-cut.txt"
grep -q "  survived    85" "$RAW/ch11-cut.txt"
grep -q "right: Lalit was caught" "$RAW/ch11-yourturn.txt"
if grep -q "FAILED" "$RAW/ch11-tests.txt" "$RAW/ch11-mac-tests.txt"; then
  exit 1
fi
if grep -rn -E "/Users/|/home/" "$RAW"/ch11-*; then
  echo "ch11: a home path in results/raw" >&2; exit 1
fi
if busy; then echo "ch11: a party is still listening" >&2; exit 1; fi
echo "ch11: all runs match the book (results/raw/ch11-*.txt)"
