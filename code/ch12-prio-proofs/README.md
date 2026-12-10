# Chapter 12: Checking a number nobody can see

Prio's proofs on pieces (the fully linear proofs of draft-irtf-cfrg-vdaf-22,
section 7) for a count, a sum and a histogram on Field64, and a survey run as
processes on 127.0.0.1: six phones send their answers and proofs in pieces to
two servers (ports 7500 and 7502), which leave out every answer that breaks the
rule without seeing any.

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only): `python3 ch12-prio-proofs/byhand.py` from
  the `code` folder; the exercises' answers print with `--answers`.
- `referee.py`: checks huddle's proofs, each server's opened pieces and the
  verdicts against the CFRG reference code (run with `lab/vdaf-venv/bin/python`
  after `sh lab/setup.sh vdaf`).
- `run.sh`: builds huddle and redoes every run and test the chapter quotes
  into `results/raw/ch12-*.txt` (about a minute): `sh code/ch12-prio-proofs/run.sh`
  from the top of your copy.
- `answers/`: the exercises' answers, checked by `huddle/tests/ch12_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- prio count 1 1 0 1 1 1 --seed 20261212
    cargo run -q --release -- prio count 1 1 0 1 1 1000000 --seed 20261212
    cargo run -q --release -- prio count 1 1 0 1 1 1000000 --seed 20261212 --forge
    cargo run -q --release -- prio sum --bits 8 29 31 27 34 26 300 --seed 20261212
    cargo run -q --release -- prio histogram --buckets 4 3 3 1 2 3 0,0,1,1 --seed 20261212
    cargo run -q --release -- prio-speed
    cargo run -q --release -- prio-trials --seed 20261212
    cargo run -q --release -- prio --values 1000 --seed 20261212 | lab/vdaf-venv/bin/python ch12-prio-proofs/referee.py
    cargo run -q --release --example ch12_yourturn

The sixth phone is Lalit's: its copy of the program sends values the rule
refuses (a count as it is; a sum with what does not fit put in the top "bit";
a histogram's boxes as written, `0,0,1,1`), and with `--forge` a forged proof
for a count.

How huddle differs from the draft: huddle writes a curve as its numbers (the
reference writes its heights at the draft's spots; `referee.py` converts), uses
Field64 for all three rules (the draft uses Field128 for histograms), and has
the two servers pick the random weights and the spot in a round of messages
after every report is in (the draft derives some of them from the report
itself). Chapter 13 follows the draft byte for byte. huddle is for learning:
not constant-time, not audited, never for real secrets.
