# Chapter 13: Prio3, byte for byte

Prio3Count, Prio3Sum and Prio3Histogram exactly as draft-irtf-cfrg-vdaf-22
(2026-08-14, an Internet-Draft, not an RFC) writes them, byte for byte:
TurboSHAKE128 (RFC 9861) on Keccak copied from the ZK book's mum, the
Helper's input share as a 32-byte seed, the labels (dst), the verify key and
the joint randomness. Checked against RFC 9861's 31 TurboSHAKE vectors, the
CFRG's VDAF test vectors at commit 888e4b1 (every Count, Sum and Histogram
file, every bad report rejected), the draft's Python reference, and the prio
crate 0.18.1 (released 25 September 2026; it implements draft-18, whose
test vectors are the same, and the lab checks all 35 vector files against
its pinned copy).
SumVec and MultihotCountVec are not built.

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only): `python3 ch13-prio3/byhand.py` from the
  `code` folder; the exercises' answers print with `--answers`.
- `referee.py`: checks every byte huddle makes for 1,000 random reports
  against the draft's Python reference (run with `lab/vdaf-venv/bin/python`
  after `sh lab/setup.sh vdaf`).
- `prio-reports.txt`: two Prio3Count reports (yes, yes) made once by the prio
  crate (`referee/examples/ch13_prio_client.rs`), for Esha's and Lalit's
  phones in the club's vote.
- `run.sh`: builds huddle and the referee and redoes every run and test the
  chapter quotes into `results/raw/ch13-*.txt` (about two minutes the first
  time, building the prio crate; under a minute after):
  `sh code/ch13-prio3/run.sh` from the top of your copy.
- `answers/`: the exercises' answers, checked by `huddle/tests/ch13_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- turboshake lab/rfc9861-turboshake.txt
    cargo run -q --release -- prio3-walk lab/vdaf/test_vec/vdaf/Prio3Count_0.json
    cargo run -q --release -- vdaf-vectors lab/vdaf/test_vec
    cargo run -q --release -- prio3 count 1 1 0 1 --prio-reports ch13-prio3/prio-reports.txt --tamper --seed 20261213
    cargo run -q --release -- prio3 sum --max 255 97 89 88 94 --seed 20261213
    cargo run -q --release -- prio3 histogram --length 4 --chunk 2 0 2 2 1 3 2 --tamper --seed 20261213
    cargo run -q --release -- prio3-speed
    cargo run -q --release -- prio3 --values 200 --seed 20261213 | lab/vdaf-venv/bin/python ch13-prio3/referee.py
    (cd referee && CARGO_TARGET_DIR=../target/referee cargo test -q --test ch13_prio -- --nocapture --test-threads 1)
    (cd referee && CARGO_TARGET_DIR=../target/referee cargo run -q --example ch13_prio_client -- count 1 0)
    cargo run -q --release --example ch13_yourturn

In the network runs Ananya's server is the Leader (127.0.0.1:7500) and
Chitra's the Helper (7502); every phone is its own process. `--tamper` makes
the last phone add 1 to the first number of the Leader's share after
splitting (the vectors' Prio3Count_bad_meas_share, on purpose).

huddle's own tests read the vectors from `VDAF_VECTORS`, or from
`lab/vdaf/test_vec` next to huddle; without either they skip the vector test
and say so. huddle is for learning: not constant-time, not audited, never
for real secrets.
