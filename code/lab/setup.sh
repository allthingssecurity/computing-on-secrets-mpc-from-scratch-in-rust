#!/bin/sh
# Installs the book's referees at their pinned versions, into code/lab/ only
# (never globally), and checks every download (a git commit or a SHA-256):
#
#   vdaf      the CFRG VDAF repository (draft-irtf-cfrg-vdaf) into
#             code/lab/vdaf/: the test vectors (test_vec/, last changed in
#             commit 888e4b1) and the Python reference (poc/, tag
#             draft-irtf-cfrg-vdaf-22), with its own venv in
#             code/lab/vdaf-venv/; then runs the reference's own tests
#   circuits  the Bristol circuits into code/lab/circuits/ (no licence:
#             downloaded, never committed), then runs each in plaintext
#             against FIPS-197 C.1, SHA-256("abc") and simple sums
#   rfc9861   RFC 9861 (TurboSHAKE) into code/lab/cache/, and checks that
#             code/lab/rfc9861-turboshake.txt is exactly its section 5
#   referee   divviup's prio crate (=0.18.1, Cargo.lock pins its checksum)
#             for code/referee/, and its smoke test (into code/target/referee)
#
# Every version, URL and hash comes from env.sh (research/facts.md). Safe to
# repeat: whatever is already there and checks out is left alone.
#
#   sh code/lab/setup.sh                  # vdaf circuits rfc9861 referee
#   sh code/lab/setup.sh vdaf circuits    # only some parts
#   sh code/lab/setup.sh swanky           # optional (never needed to follow a
#                                         # chapter): code/lab/optional/
#
# Needs: git, curl, python3 3.12 or newer with venv (Ubuntu 24.04:
# sudo apt install python3-venv), and for the referee Rust through rustup.
# About 40 MB in code/lab/ and 1 minute on a fast link, plus about 100 MB of
# build in code/target/referee for the referee part.
set -e
LAB=$(cd "$(dirname "$0")" && pwd)
. "$LAB/env.sh"

say() { echo "setup: $*"; }
die() { echo "setup: error: $*" >&2; exit 1; }
short() { echo "${1%"${1#???????????????}"}..."; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

# fetch URL FILE SHA256: download unless FILE is there with the right hash;
# a file that does not match is never kept.
fetch() {
  if [ -f "$2" ] && [ "$(sha256_of "$2")" = "$3" ]; then
    say "ok      ${2#"$BOOK"/} (sha256 $(short "$3"))"
    return
  fi
  command -v curl >/dev/null 2>&1 || die "no curl"
  mkdir -p "$(dirname "$2")"
  say "fetch   $1"
  curl -fsSL --retry 3 -o "$2.part" "$1" || {
    rm -f "$2.part"
    die "download failed: $1"
  }
  got=$(sha256_of "$2.part")
  if [ "$got" != "$3" ]; then
    rm -f "$2.part"
    die "$1: sha256 is $got, expected $3"
  fi
  mv "$2.part" "$2"
  say "ok      ${2#"$BOOK"/} (sha256 checked)"
}

# A python3 for the VDAF reference: 3.12 or newer (poc/pyproject.toml).
# PYTHON3=/path/to/python3.12 picks one by hand.
find_python() {
  for p in ${PYTHON3:-} python3 python3.15 python3.14 python3.13 python3.12; do
    if command -v "$p" >/dev/null 2>&1 &&
      "$p" -I -c 'import sys; sys.exit(sys.version_info < (3, 12))' 2>/dev/null; then
      command -v "$p"
      return
    fi
  done
}

# The SHA-256 of every JSON file under test_vec/, sorted, in the format of
# code/lab/vdaf-test-vec.sha256.
vector_manifest() {
  (cd "$1" && find test_vec -type f -name '*.json' | LC_ALL=C sort |
    while read -r f; do printf '%s  %s\n' "$(sha256_of "$f")" "$f"; done)
}

# --- the CFRG VDAF repository: vectors at 888e4b1, reference at draft-22 ---
setup_vdaf() {
  command -v git >/dev/null 2>&1 || die "no git"
  # Only a folder with its own .git counts: git -C on a plain folder would
  # find the book's own repository above it.
  if [ -d "$VDAF_DIR/.git" ] &&
    [ "$(git -C "$VDAF_DIR" rev-parse HEAD 2>/dev/null)" = "$VDAF_COMMIT" ] &&
    git -C "$VDAF_DIR" cat-file -e "$VDAF_VECTORS_COMMIT^{commit}" 2>/dev/null &&
    [ -z "$(git -C "$VDAF_DIR" status --porcelain --untracked-files=no)" ]; then
    say "ok      ${VDAF_DIR#"$BOOK"/} at $VDAF_DRAFT ($(short "$VDAF_COMMIT"))"
  else
    say "clone   $VDAF_REPO at $(short "$VDAF_VECTORS_COMMIT") and $VDAF_DRAFT (shallow)"
    rm -rf "$VDAF_DIR"
    mkdir -p "$VDAF_DIR"
    git -C "$VDAF_DIR" init -q
    git -C "$VDAF_DIR" fetch -q --depth 1 "$VDAF_REPO" \
      "$VDAF_VECTORS_COMMIT" "$VDAF_COMMIT" || {
      rm -rf "$VDAF_DIR"
      die "could not fetch $VDAF_REPO"
    }
    git -C "$VDAF_DIR" -c advice.detachedHead=false checkout -q "$VDAF_COMMIT"
  fi
  # The vectors are the ones commit 888e4b1 made (draft-22 cites it), and
  # every file has the SHA-256 recorded in code/lab/vdaf-test-vec.sha256.
  git -C "$VDAF_DIR" diff --quiet "$VDAF_VECTORS_COMMIT" HEAD -- test_vec ||
    die "test_vec/ at $VDAF_DRAFT differs from commit $VDAF_VECTORS_COMMIT"
  [ "$(sha256_of "$LAB/vdaf-test-vec.sha256")" = "$VDAF_VECTORS_MANIFEST_SHA256" ] ||
    die "code/lab/vdaf-test-vec.sha256 is not the list env.sh pins"
  vector_manifest "$VDAF_DIR" | cmp -s - "$LAB/vdaf-test-vec.sha256" ||
    die "test_vec/ files differ from code/lab/vdaf-test-vec.sha256"
  n=$(wc -l <"$LAB/vdaf-test-vec.sha256" | tr -d ' ')
  say "ok      test_vec/: same as $(short "$VDAF_VECTORS_COMMIT"), $n files, every sha256 checked"

  # The reference's venv: pycryptodomex from hash-pinned wheels, and poc/ put
  # on the venv's path by a .pth file (no build step, so no unpinned build
  # tools are downloaded).
  if [ -x "$VDAF_PYTHON" ] &&
    [ "$("$VDAF_PYTHON" -I -c 'import Cryptodome, vdaf_poc; print(Cryptodome.__version__, vdaf_poc.__path__[0])' 2>/dev/null)" = \
      "$PYCRYPTODOMEX_VERSION $VDAF_DIR/poc/vdaf_poc" ]; then
    say "ok      ${VDAF_VENV#"$BOOK"/}: $("$VDAF_PYTHON" -I --version), pycryptodomex $PYCRYPTODOMEX_VERSION"
  else
    py=$(find_python)
    [ -n "$py" ] || die "no python3 3.12 or newer (the VDAF reference needs it; PYTHON3=... picks one)"
    say "venv    ${VDAF_VENV#"$BOOK"/} with $("$py" -I --version) ($py)"
    rm -rf "$VDAF_VENV"
    "$py" -m venv "$VDAF_VENV" ||
      die "python3 -m venv failed (Ubuntu: sudo apt install python3-venv)"
    "$VDAF_PYTHON" -m pip install -q --disable-pip-version-check --no-input --no-cache-dir \
      --require-hashes --only-binary :all: -r "$LAB/vdaf-requirements.txt"
    site=$("$VDAF_PYTHON" -I -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
    echo "$VDAF_DIR/poc" >"$site/vdaf_poc.pth"
    "$VDAF_PYTHON" -I -c 'import vdaf_poc.field' || die "vdaf_poc does not import"
  fi
  # The reference's own tests (88, about 2 s on an M4 Pro): they run its
  # code, so cd into poc/ as its README says, and write no .pyc files.
  say "test    the VDAF reference's unit tests"
  out=$(cd "$VDAF_DIR/poc" && PYTHONDONTWRITEBYTECODE=1 "$VDAF_PYTHON" \
    -m unittest discover -s tests -t . 2>&1) || {
    echo "$out" | tail -n 20 >&2
    die "the VDAF reference's tests failed"
  }
  say "ok      $(echo "$out" | grep '^Ran ') ($(echo "$out" | tail -n 1))"
}

# --- the Bristol circuits: download, check, run in plaintext ---
setup_circuits() {
  for f in $BRISTOL_FILES; do
    eval "sum=\${BRISTOL_SHA256_${f%.txt}:-}"
    [ -n "$sum" ] || die "no BRISTOL_SHA256_${f%.txt} in env.sh"
    fetch "$BRISTOL_URL/$f" "$CIRCUITS_DIR/$f" "$sum"
  done
  command -v python3 >/dev/null 2>&1 || die "no python3"
  python3 -I "$LAB/bristol.py" "$CIRCUITS_DIR"
}

# --- RFC 9861: pinned text, and the committed extract of its vectors ---
setup_rfc9861() {
  fetch "$RFC9861_URL" "$RFC9861_TXT" "$RFC9861_SHA256"
  command -v python3 >/dev/null 2>&1 || die "no python3"
  python3 -I "$LAB/rfc9861.py" extract "$RFC9861_TXT" |
    cmp -s - "$LAB/rfc9861-turboshake.txt" ||
    die "code/lab/rfc9861-turboshake.txt is not what RFC 9861 section 5 says"
  n=$(grep -c '^TurboSHAKE' "$LAB/rfc9861-turboshake.txt")
  say "ok      code/lab/rfc9861-turboshake.txt: $n vectors, the same as the RFC's section 5"
}

# --- the prio crate: fetched by cargo (Cargo.lock pins its checksum) ---
setup_referee() {
  command -v cargo >/dev/null 2>&1 || die "no cargo: install Rust through rustup"
  [ -d "$VDAF_VECTORS" ] || die "no $VDAF_VECTORS: run setup.sh vdaf first"
  export VDAF_VECTORS
  say "test    code/referee: prio $PRIO_VERSION smoke test (niced, 2 jobs)"
  (cd "$CODE/referee" && CARGO_TARGET_DIR=$REFEREE_TARGET nice -n 19 \
    cargo test --locked -q -j 2 --test lab_smoke -- --nocapture)
}

ALL="vdaf circuits rfc9861 referee"
PARTS=${*:-$ALL}
for part in $PARTS; do
  case $part in
    vdaf | circuits | rfc9861 | referee) "setup_$part" ;;
    swanky) sh "$LAB/optional/swanky-bench.sh" ;;
    *) die "unknown part '$part' ($ALL; optional: swanky)" ;;
  esac
done
say "done: $(du -sh "$LAB" | cut -f 1) in code/lab"
