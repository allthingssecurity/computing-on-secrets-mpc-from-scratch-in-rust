# Chapter 4: two points make a line

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only). Optional for the reader.
- `referee.py`: the chapter's referee. It reads huddle's splits and
  read-backs on Field64, one per line, and works each one out again with
  the CFRG reference code of draft-irtf-cfrg-vdaf-22: `poly_eval` and
  `poly_interp` from `vdaf_poc.field`, and `shamir_unshard` from the draft
  authors' own Shamir example, `poc/example_flp_shamir.py`. Run it with the
  lab's Python, `lab/vdaf-venv/bin/python`, after `sh lab/setup.sh vdaf`.
- `answers/`: answers to the chapter's "Your turn" (section 4.10), checked
  by `huddle/tests/ch04_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes and the referee into `results/raw/ch04-*.txt`, and
  checks the seeded numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- shamir 92 78 88 --seed 20261210
    cargo run -q --release -- shamir 92 78 88 --seed 20261210 --kill C
    cargo run -q --release -- shamir --values 1000 --seed 20261210 \
        | lab/vdaf-venv/bin/python ch04-shamir/referee.py
    cargo test -q -p huddle shamir
    cargo run -q --release --example ch04_yourturn

More to try:

    # any 3 of 5, and Dev's laptop dies: still finishes
    cargo run -q --release -- shamir 92 78 88 70 81 --threshold 3 \
        --seed 20261210 --kill D
    # any 3 of 3, and Chitra's laptop dies: it cannot finish
    cargo run -q --release -- shamir 92 78 88 --threshold 3 \
        --seed 20261210 --kill C
    # section 4.2's line by hand: the 11-hour clock
    cargo run -q --release -- shamir 7 0 0 --clock 11 --seed 1

Each friend can also be started by hand in a terminal of her own; to play
the laptop that dies, stop Chitra's with Ctrl-C after her pieces are sent:

    cargo run -q --release -- shamir --me A --friends 3 92
    cargo run -q --release -- shamir --me B --friends 3 78
    cargo run -q --release -- shamir --me C --friends 3 88 --dies-after-pieces

`code/referee/tests/ch04_shamir.rs` runs the same referee on 300 splits from
inside cargo, and checks that it rejects wrong answers
(`sh tools/huddle-check.sh --referee`).
