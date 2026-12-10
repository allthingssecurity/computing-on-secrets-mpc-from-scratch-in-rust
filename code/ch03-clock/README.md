# Chapter 3: pieces on a clock

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). Optional for the reader.
- `referee.py`: the chapter's referee. It reads huddle's sums, differences,
  products and inverses on Field64, one per line, and works each one out
  again with the CFRG reference code (`vdaf_poc.field.Field64`, from the
  lab's download of draft-irtf-cfrg-vdaf-22). Run it with the lab's
  Python, `lab/vdaf-venv/bin/python`, after `sh lab/setup.sh vdaf`.
- `answers/`: answers to the chapter's "Your turn" (section 3.12), checked
  by `huddle/tests/ch03_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes and the referee into `results/raw/ch03-*.txt`, and
  checks the seeded numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- slips 92 78 88 --seed 20261210 --spread 10
    cargo run -q --release -- pieces 92 78 88 --seed 20261210
    cargo run -q --release -- pieces 92 78 88 --seed 20261210 --log
    cargo run -q --release -- pieces 92 78 88 --clock 101 --seed 20261210
    cargo run -q --release -- pieces 92 78 105 --clock 101
    sh lab/setup.sh vdaf
    cargo run -q --release -- clock --values 10000 --seed 20261210 \
        | lab/vdaf-venv/bin/python ch03-clock/referee.py
    cargo run -q --release --example ch03_yourturn

Without `--seed`, the pieces come from the operating system's random
numbers and change on every run; the sum does not. Each friend can also be
started by hand in a terminal of her own, as in chapter 1:

    cargo run -q --release -- pieces --me A --friends 3 92
    cargo run -q --release -- pieces --me B --friends 3 78
    cargo run -q --release -- pieces --me C --friends 3 88

`code/referee/tests/ch03_field.rs` runs the same referee on 10,004 pairs
from inside cargo (`sh tools/huddle-check.sh --referee`).
