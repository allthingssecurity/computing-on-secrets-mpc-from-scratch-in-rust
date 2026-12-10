#!/bin/sh
# The lab probe: runs every check setup.sh makes, in one go, plus a few the
# chapters quote, and records it all with the machine's versions in
# results/raw/lab-probe-mac.txt (or lab-probe-linux.txt on the Linux box):
#
#   sh code/lab/probe.sh
#
#   - the versions: system, Rust, Python, git, curl, the pins in env.sh
#   - the VDAF repository: the vectors at 888e4b1, and the Python
#     reference's unit tests (count and time)
#   - the Bristol circuits: hashes, gate counts, AND depth, and their answers
#     (FIPS-197 C.1, SHA-256("abc"), sums, "<")
#   - RFC 9861: the text's hash, the extract, and every TurboSHAKE vector
#     recomputed with pycryptodomex (the reference venv's)
#   - the prio smoke test (code/referee/tests/lab_smoke.rs)
#   - the party ports 7500 to 7509: nothing may be listening
#   - disk: code/lab and the referee's build
#
# Installs whatever is missing first (it calls setup.sh), so it needs the
# network the first time. Exits non-zero if any check fails.
set -e
LAB=$(cd "$(dirname "$0")" && pwd)
. "$LAB/env.sh"

case $(uname -s) in
  Darwin) host=mac ;;
  Linux) host=linux ;;
  *) echo "probe: macOS or Linux only" >&2; exit 1 ;;
esac
mkdir -p "$RESULTS/raw"
log=$RESULTS/raw/lab-probe-$host.txt
tmp=$log.part

ver() { "$@" 2>&1 | head -n 1 || echo "(none)"; }

body() {
  echo "# lab probe, $(date -u +%Y-%m-%dT%H:%MZ)"
  echo
  echo "## machine"
  echo "uname:    $(uname -srm)"
  if [ "$host" = mac ]; then
    echo "macOS:    $(sw_vers -productVersion) ($(sysctl -n machdep.cpu.brand_string), $(sysctl -n hw.ncpu) cores)"
  else
    echo "os:       $(. /etc/os-release && echo "$PRETTY_NAME") ($(nproc) cores)"
  fi
  echo "rustc:    $(cd "$CODE" && ver rustc --version)"
  echo "cargo:    $(cd "$CODE" && ver cargo --version)"
  echo "python3:  $(ver python3 --version) ($(command -v python3))"
  echo "git:      $(ver git --version)"
  echo "curl:     $(ver curl --version | cut -d ' ' -f 1-2)"
  echo "limactl:  $(ver limactl --version)"
  echo
  echo "## pins (code/lab/env.sh)"
  echo "RUST=$RUST  PRIO_VERSION=$PRIO_VERSION  PYCRYPTODOMEX_VERSION=$PYCRYPTODOMEX_VERSION"
  echo "VDAF_VECTORS_COMMIT=$VDAF_VECTORS_COMMIT"
  echo "VDAF_COMMIT=$VDAF_COMMIT ($VDAF_DRAFT)"
  echo "VDAF_VECTORS_MANIFEST_SHA256=$VDAF_VECTORS_MANIFEST_SHA256"
  echo "RFC9861_SHA256=$RFC9861_SHA256"
  echo "SWANKY_COMMIT=$SWANKY_COMMIT (optional)"
  echo "MPSPDZ_URL=$MPSPDZ_URL (optional, not downloaded)"
  echo "MPSPDZ_SHA256=$MPSPDZ_SHA256"
  echo
  echo "## setup.sh (every check it makes)"
  start=$(date +%s)
  sh "$LAB/setup.sh" 2>&1
  echo "(setup.sh took $(($(date +%s) - start)) s)"
  echo
  echo "## the VDAF clone"
  echo "HEAD: $(git -C "$VDAF_DIR" log -1 --format='%H %cs %s')"
  echo "test_vec/ at $VDAF_VECTORS_COMMIT: $(git -C "$VDAF_DIR" log -1 --format='%cs %s' "$VDAF_VECTORS_COMMIT")"
  echo "reference venv: $("$VDAF_PYTHON" -I --version), $("$VDAF_PYTHON" -I -c 'import Cryptodome; print("pycryptodomex", Cryptodome.__version__)')"
  "$VDAF_PYTHON" -I -c 'from vdaf_poc.field import Field64, Field128; print("Field64.MODULUS =", Field64.MODULUS, "= 2^64 - 2^32 + 1:", Field64.MODULUS == 2**64 - 2**32 + 1); print("Field128.MODULUS =", Field128.MODULUS)'
  echo "Prio3Count_0.json sha256: $(cd "$VDAF_VECTORS" && { sha256sum vdaf/Prio3Count_0.json 2>/dev/null || shasum -a 256 vdaf/Prio3Count_0.json; } | cut -d ' ' -f 1) (env.sh: $PRIO3_COUNT_0_SHA256)"
  echo
  echo "## TurboSHAKE: the RFC 9861 extract recomputed with pycryptodomex"
  "$VDAF_PYTHON" -I "$LAB/rfc9861.py" check "$RFC9861_VECTORS"
  echo
  echo "## party ports $PORT_FIRST-$PORT_LAST on $PARTY_HOST"
  busy=
  p=$PORT_FIRST
  while [ "$p" -le "$PORT_LAST" ]; do
    if command -v lsof >/dev/null 2>&1; then
      lsof -nP -iTCP:"$p" -sTCP:LISTEN >/dev/null 2>&1 && busy="$busy $p"
    elif ss -ltn "sport = :$p" 2>/dev/null | grep -q LISTEN; then
      busy="$busy $p"
    fi
    p=$((p + 1))
  done
  if [ -n "$busy" ]; then
    echo "BUSY:$busy"
  else
    echo "free: nothing listens on $PORT_FIRST-$PORT_LAST"
  fi
  echo
  echo "## disk"
  du -sh "$LAB" "$VDAF_DIR" "$VDAF_VENV" "$CIRCUITS_DIR" "$REFEREE_TARGET" 2>/dev/null |
    sed "s|$BOOK/||"
}

# The body runs with set -e in a subshell of its own, so the first failing
# check stops it; its output is kept either way.
set +e
(
  set -e
  body
) >"$tmp" 2>&1
rc=$?
set -e
if [ "$rc" != 0 ]; then
  cat "$tmp"
  rm -f "$tmp"
  echo "probe: a check failed (above)" >&2
  exit 1
fi
# No home folder in a results file: it reads ~ instead.
sed "s|$HOME|~|g" "$tmp" >"$log"
rm -f "$tmp"
cat "$log"
if grep -q '^BUSY:' "$log"; then
  echo "probe: a party port is in use (above)" >&2
  exit 1
fi
echo "probe: wrote ${log#"$BOOK"/}"
