# Chapter 1: slips of paper

- `byhand.py`: every number the chapter works by hand, recomputed by python3
  (standard library only). Optional for the reader.
- `spot.txt`: Bhuvan's side of a two-friend run, for "Your turn" exercise 2.
- `answers/`: answers to the chapter's "Your turn" (section 1.10), checked
  by `huddle/tests/ch01_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py and every run
  the chapter quotes into `results/raw/ch01-*.txt`, checks the seeded
  numbers, and makes sure no friend is left listening on 7500-7509.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- slips 92 78 88 --seed 20261210
    cargo run -q --release -- slips 92 78 88 --seed 20261210 --log
    cargo run -q --release -- slips 92 78 --seed 20261210
    cargo run -q --release -- slips 92 78 88 --seed 20261210 --spread 9000000000000000000
    cargo run -q --release --example ch01_yourturn

Without `--seed`, the slips come from the operating system's random
numbers and change on every run; the average does not.

Each friend in a terminal of her own (start all three within 10 seconds):

    cargo run -q --release -- slips --me A --friends 3 92
    cargo run -q --release -- slips --me B --friends 3 78
    cargo run -q --release -- slips --me C --friends 3 88
