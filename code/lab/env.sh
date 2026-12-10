# Settings shared by the lab scripts and the chapters' run.sh files. Every
# value can be overridden from the environment, so you never need to edit this
# file:
#   BOX_MEMORY=6 ./linux-box.sh create
# Nothing here is secret. Chapter 1 needs none of this (WRITERS.md): a reader
# there has only Rust and a terminal.
#
# Scripts source this file; a reader never does. Every command the book shows
# the reader names its tool by its full path in the checkout
# (code/lab/vdaf-venv/bin/python, not a bare `python` that this file put on
# PATH): WRITERS.md, "Commands in the text".

# The book's root, whichever folder a script is called from (code/lab/,
# code/tools/ or code/chNN-slug/: all two levels below the root).
# bash sets BASH_SOURCE when sourced; zsh sets $0 to the sourced file.
_env_here=${BASH_SOURCE:-$0}
BOOK=${BOOK:-$(cd "$(dirname "$_env_here")/../.." && pwd)}
CODE=${CODE:-$BOOK/code}
RESULTS=${RESULTS:-$BOOK/results}
CACHE=${CACHE:-$BOOK/code/lab/cache}     # other downloads (not in git)
OUT=${OUT:-$BOOK/code/lab/out}           # scratch files made by run.sh (not in git)
# A writer's git worktree has no downloads of its own (circuits/, vdaf/,
# vdaf-venv/): _lab NAME then names the main checkout's lab folder. In a
# normal checkout it always answers $BOOK/code/lab.
_lab() {
  if [ ! -e "$BOOK/code/lab/$1" ]; then
    _git_common=$(git -C "$BOOK" rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)
    _main_lab=${_git_common%/.git}/code/lab
    if [ -n "$_git_common" ] && [ -e "$_main_lab/$1" ]; then echo "$_main_lab"; return; fi
  fi
  echo "$BOOK/code/lab"
}

# --- Pinned versions ---
# Mac values from research/facts.md (§5.1) until the lab probe writes
# results/raw/lab-probe-mac.txt; then fill them in from that file, never from
# memory, and quote the same versions in "Tested on". Empty means "not probed
# yet".
RUST=${RUST:-1.100.1}                    # same as code/rust-toolchain.toml (stable)
LIMA_VERSION=${LIMA_VERSION:-2.2.0}      # limactl --version on the Mac (2026-12-10)
PYTHON_MIN=${PYTHON_MIN:-3.10}           # python3 for byhand.py (standard library only)

# --- The network: every party is a separate process on this machine ---
# Ananya, Bhuvan and Chitra (and later the Leader, Helper, Client and
# Collector) listen on 127.0.0.1 only, one port each from this block. It
# avoids the TLS book's 7400/7401, EMP's default 12345 and MP-SPDZ's ports
# around 5000 (research/facts.md §5.3).
PARTY_HOST=${PARTY_HOST:-127.0.0.1}       # never 0.0.0.0: nothing listens beyond this machine
PORT_FIRST=${PORT_FIRST:-7500}
PORT_LAST=${PORT_LAST:-7509}
PORT_A=${PORT_A:-7500}                   # Ananya, party A (and the Leader in chapter 15)
PORT_B=${PORT_B:-7501}                   # Bhuvan, party B (the Helper)
PORT_C=${PORT_C:-7502}                   # Chitra, party C (the Collector)

# --- The referees ---
# Downloaded by the lab script into code/lab/ only (never globally), each
# download checked by SHA-256 or pinned by git commit; versions from
# research/facts.md (§2, §5, §6).

# 1. The main referee: the CFRG VDAF test vectors (draft-irtf-cfrg-vdaf),
# JSON known answers for TurboSHAKE128, Prio3Count, Prio3Sum,
# Prio3Histogram and the rest, including the "bad report" vectors a verifier
# must reject. The vectors last changed in commit 888e4b1 (2025-12-12), the
# commit draft-22 cites; they are byte-identical at the draft-22 tag, whose
# Python reference (poc/) passed its 88 tests on the Mac (facts.md §2.1).
# The lab clones the repository at VDAF_COMMIT and checks with `git diff
# --quiet $VDAF_VECTORS_COMMIT HEAD -- test_vec` that the vectors are the
# pinned ones. IETF Trust; code components Simplified BSD: downloaded, never
# copied into huddle. Neither VDAF nor DAP is an RFC yet: the chapters give
# the draft number and its date.
VDAF_REPO=${VDAF_REPO:-https://github.com/cfrg/draft-irtf-cfrg-vdaf}
VDAF_VECTORS_COMMIT=${VDAF_VECTORS_COMMIT:-888e4b127b5ba453a010c522c49a178941064919}   # test_vec/, 2025-12-12
VDAF_DRAFT=${VDAF_DRAFT:-draft-irtf-cfrg-vdaf-22}                          # 2026-08-14, "In IRSG Poll"
VDAF_COMMIT=${VDAF_COMMIT:-e1d1e1c3854a34589c0c2d9b899a48533cac9004}       # the tag $VDAF_DRAFT
VDAF_DIR=${VDAF_DIR:-$(_lab vdaf)/vdaf}                                    # the clone (not in git)
VDAF_VECTORS=${VDAF_VECTORS:-$VDAF_DIR/test_vec}
# Every file's SHA-256, sorted by path, is in code/lab/vdaf-test-vec.sha256
# (35 files, in git); setup.sh checks the clone against it, and that list
# against this hash. One file's hash, for a quick check in a run.sh:
VDAF_VECTORS_MANIFEST_SHA256=${VDAF_VECTORS_MANIFEST_SHA256:-23765c60183499a2413a4d721bcef0004e040dd8639b536e459f1e188048396d}
PRIO3_COUNT_0_SHA256=${PRIO3_COUNT_0_SHA256:-0701925266d136d90df37dc7e447d91c885ecf2e26ba62ec98811283fd56a4d3}
# 2. The VDAF Python reference (poc/vdaf_poc): the answer referee for the
# values the JSON does not print (field arithmetic, polynomial
# interpolation, one proof's gadgets). Its own venv in code/lab/vdaf-venv/,
# one dependency (pycryptodomex, wheels pinned by SHA-256 in
# code/lab/vdaf-requirements.txt); poc/ itself goes on the venv's path by a
# .pth file, so nothing is built. No Sage: the reference dropped it (its
# field.py says so). Python 3.12 or newer (Ubuntu 24.04 has 3.12.3; the Mac
# has 3.15.2). Its 88 unit tests take about 2 s (lab probe: results/raw/
# lab-probe-mac.txt).
VDAF_PYTHON_MIN=${VDAF_PYTHON_MIN:-3.12}
PYCRYPTODOMEX_VERSION=${PYCRYPTODOMEX_VERSION:-3.23.0}
VDAF_VENV=${VDAF_VENV:-$(_lab vdaf-venv)/vdaf-venv}
VDAF_PYTHON=${VDAF_PYTHON:-$VDAF_VENV/bin/python}    # the reader types this full path
# 3. divviup's prio crate (libprio-rs): a second Rust implementation of
# Prio3, a dev-dependency of code/referee only, never of huddle, pinned
# exactly (=0.18.1, implements VDAF-18; MPL-2.0). code/referee/Cargo.lock
# pins its crates.io checksum. Its smoke test (code/referee/tests/
# lab_smoke.rs) counts three yes/no answers with two aggregators and checks
# that its own 35 vector files are byte-identical to $VDAF_VECTORS.
PRIO_VERSION=${PRIO_VERSION:-0.18.1}
# The referee builds into the project's ignored target folder.
REFEREE_TARGET=${REFEREE_TARGET:-$BOOK/code/target/referee}
# 4. TurboSHAKE128, Prio3's XOF: RFC 9861 (October 2025), section 5 test
# vectors, e.g. TurboSHAKE128(M = FF FF FF, D = 01, 32 bytes).
RFC9861_URL=${RFC9861_URL:-https://www.rfc-editor.org/rfc/rfc9861.txt}
RFC9861_SHA256=${RFC9861_SHA256:-ce6d2bc42c4f69e435fec1c3f237e100181c35c188fc672736c92d764e65899d}   # 2026-12-10, 1,313 lines
RFC9861_TXT=${RFC9861_TXT:-$(_lab cache)/cache/rfc9861.txt}               # the download (not in git)
# The 31 TurboSHAKE128/256 vectors of section 5, extracted by
# code/lab/rfc9861.py into code/lab/rfc9861-turboshake.txt (in git: short
# IETF test values), one per line: function, message, D, length, output.
RFC9861_VECTORS=${RFC9861_VECTORS:-$BOOK/code/lab/rfc9861-turboshake.txt}
# 5. Bristol Fashion circuits (Nigel Smart's page, which credits SCALE-MAMBA):
# AES-128, SHA-256's compression function, 64-bit adder, subtractor,
# multiplier and "equals zero", and one comparator in the older "Bristol
# Format". NO LICENCE is stated for them, so they are downloaded into
# code/lab/circuits/ (not in git), checked against these hashes, and never
# committed or printed in full (a few lines quoted to show the format is the
# most a chapter shows). Hashes and gate counts: facts.md §2.4.
BRISTOL_URL=${BRISTOL_URL:-https://nigelsmart.github.io/MPC-Circuits}
CIRCUITS_DIR=${CIRCUITS_DIR:-$(_lab circuits)/circuits}
BRISTOL_FILES=${BRISTOL_FILES:-aes_128.txt sha256.txt adder64.txt sub64.txt mult64.txt zero_equal.txt comparator_32bit_unsigned_lt.txt}
BRISTOL_SHA256_aes_128=${BRISTOL_SHA256_aes_128:-40423a0cdaf5d4d34aba872c12660f115dc25c12eea6e24a9304578e79df6d04}         # 6,400 AND
BRISTOL_SHA256_sha256=${BRISTOL_SHA256_sha256:-bd0a91bb7e97bb60c1468fe8caecc546af3f832bd4152d9c8c4e7527412dd11d}           # 22,573 AND
BRISTOL_SHA256_adder64=${BRISTOL_SHA256_adder64:-2af215910deb16674a9c0c9fc08b70dc27a210c3eb678dd9419d98e9154dd5e3}         # 63 AND
BRISTOL_SHA256_sub64=${BRISTOL_SHA256_sub64:-101ddefa1df1d6557684de24bf6599d4a578dc53eeba18554d0715f7d7c0f625}             # 63 AND
BRISTOL_SHA256_mult64=${BRISTOL_SHA256_mult64:-f8de307ac23757225d300a5a65db12e72d4eaef2ce0bd307b8c44f24ae007eda}           # 4,033 AND
BRISTOL_SHA256_zero_equal=${BRISTOL_SHA256_zero_equal:-e942f8054c30b3bc8396383a838404c1597d80f5d1ba2d2e28cb212eda4d239f}   # 63 AND
# the old "Bristol Format" (different header), linked from the page's
# old-circuits.html and served from the same folder (checked 2026-12-10:
# $BRISTOL_URL/comparator_32bit_unsigned_lt.txt, 5,201 bytes): 150 AND for
# 32-bit unsigned "<", AND depth 22. The Bristol Fashion page has no
# comparator; sub64's borrow is the other way to get "<" (facts.md §2.4).
BRISTOL_SHA256_comparator_32bit_unsigned_lt=${BRISTOL_SHA256_comparator_32bit_unsigned_lt:-0d2e8e466adb52527891ac24032f520f6feb5d6115870f4cedf4b78aec03a43d}
# Known answers the circuits are checked against (facts.md §2.4):
# FIPS-197 Appendix C.1 (key 000102...0f, plaintext 00112233...ff ->
# 69c4e0d86a7b0430d8cdb78070b4c55a; first input = key) and FIPS 180-4's
# SHA-256("abc") = ba7816bf...f20015ad (one padded block and the IV).
# code/lab/bristol.py runs every circuit in plaintext against these, and
# prints gate counts and AND depth (AES-128 60, SHA-256 1,607).
FIPS197_C1_CIPHERTEXT=${FIPS197_C1_CIPHERTEXT:-69c4e0d86a7b0430d8cdb78070b4c55a}

# --- Optional yardsticks (never needed to follow a chapter) ---
# swanky (Galois, MIT): a research garbler, the speed yardstick of chapter 9
# (about 130 us to garble one AES-128 on the author's Mac). Not on crates.io:
# cloned at this commit into $CACHE/swanky and built into $OUT only when
# asked: sh code/lab/optional/swanky-bench.sh (74 s on the M4 Pro; lab probe
# 2026-12-10: garble 128.5 us, evaluate 104.8 us, results/raw/
# lab-swanky-mac.txt). It pins Rust 1.100.0, which rustup fetches on its own.
SWANKY_REPO=${SWANKY_REPO:-https://github.com/GaloisInc/swanky}
SWANKY_COMMIT=${SWANKY_COMMIT:-753061ec30811bc318b0a93b0cead1f21dc6a2fe}   # dev, 2026-12-09
# MP-SPDZ (CSIRO Data61, BSD-3-Clause): an answer referee for chapter 11
# (same program, same inputs, compare outputs). A long build; optional.
# v0.4.4 (2026-10-16) has ONE release asset, mp-spdz-0.4.4.tar.xz (checked
# 2026-12-10 with the GitHub API; digest and size below): the source plus
# 49 ready-made *.x binaries for Linux x86-64 only (bin/Linux-adx/, ELF
# x86-64). There is no macOS arm64 or Linux arm64 asset: on the Mac and on
# the arm64 Linux box MP-SPDZ is built from this same tarball's source (make
# setup, then only the protocols a chapter names). Not downloaded by setup.sh.
MPSPDZ_VERSION=${MPSPDZ_VERSION:-0.4.4}
MPSPDZ_ASSET=${MPSPDZ_ASSET:-mp-spdz-$MPSPDZ_VERSION.tar.xz}   # the same file for macOS arm64 and Linux arm64 (source build)
MPSPDZ_URL=${MPSPDZ_URL:-https://github.com/data61/MP-SPDZ/releases/download/v$MPSPDZ_VERSION/$MPSPDZ_ASSET}
MPSPDZ_SHA256=${MPSPDZ_SHA256:-73d6473526101b4433999fc4f7521fdfdc53ddf018e5f64480518d6293f62760}   # 78,428,724 bytes
MPSPDZ_DIR=${MPSPDZ_DIR:-$CACHE/mp-spdz}

# --- Fixed values: every run.sh uses these, so every byte in the book repeats
# on any machine (WRITERS.md, huddle: the design). Test values only. ---
FIXED_SEED=${FIXED_SEED:-20261210}       # seeds huddle's test random source (pieces, masks, labels)
FIXED_NOW=${FIXED_NOW:-1796860800}       # "now" where a timestamp is printed: 2026-12-10 00:00:00 UTC

# --- The Linux box: a small Lima VM standing in for a reader's Linux machine.
# Created only at verify time (VERIFY.md). ---
LIMACTL=${LIMACTL:-$(command -v limactl || echo limactl)}
BOX=${BOX:-huddle-linux}
BOX_CPUS=${BOX_CPUS:-2}
BOX_MEMORY=${BOX_MEMORY:-4}              # GiB
BOX_DISK=${BOX_DISK:-10}                 # GiB: Rust, the referee's build, the VDAF clone and venv, the circuits
BOX_TEMPLATE=${BOX_TEMPLATE:-template:ubuntu-24.04}
