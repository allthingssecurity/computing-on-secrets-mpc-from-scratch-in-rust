# Chapter 5: multiplying pieces

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only), and the seeded Field64 run of section
  5.8 checked again from the numbers it printed. Optional for the reader.
- `answers/`: answers to the chapter's "Your turn" (section 5.11),
  checked by `huddle/tests/ch05_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes and the tests into `results/raw/ch05-*.txt`, and
  checks the seeded numbers.

There is no outside referee for this chapter: nobody publishes known
answers for a product made with a random triple, and the CFRG reference
code has no such step. The tests check what must always hold (every case
on the 11-hour clock, the opened d and e saying nothing, a thousand
products on Field64), and `byhand.py` redoes the run's arithmetic.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- triples yes yes --seed 20261210
    cargo run -q --release -- triples 3 4 --clock 11 --seed 350
    cargo test -q -p huddle triples
    cargo run -q --release --example ch05_yourturn

More to try:

    # the other answers: 0 each time
    cargo run -q --release -- triples yes no --seed 20261210
    # every message's bytes, as sent and received
    cargo run -q --release -- triples yes yes --seed 20261210 --log
    # any two numbers on Field64
    cargo run -q --release -- triples 92 78

Each friend and Malini can also be started by hand, each in a terminal of
her own; start the three friends first, then Malini:

    cargo run -q --release -- triples --me A --friends 3 1
    cargo run -q --release -- triples --me B --friends 3 1
    cargo run -q --release -- triples --me C --friends 3
    cargo run -q --release -- triples --malini --friends 3
