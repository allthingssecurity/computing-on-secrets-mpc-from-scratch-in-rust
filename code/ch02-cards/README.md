# Chapter 2: five cards on a table

- `byhand.py`: every row of cards and every count the chapter works by
  hand, recomputed by python3 (standard library only). Optional for the
  reader.
- `answers/`: answers to the chapter's "Your turn" (section 2.10), checked
  by `huddle/tests/ch02_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py and every run
  the chapter quotes into `results/raw/ch02-*.txt`, and checks the seeded
  and exhaustive numbers.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- slips 1 0 --seed 20261210
    cargo run -q --release -- cards yes yes --seed 20261210
    cargo run -q --release -- cards --games 10000 --seed 20261210
    cargo run -q --release -- cards --every-cut
    cargo run -q --release -- cards no yes --seed 20261210 --one-cut
    cargo run -q --release --example ch02_yourturn

Without `--seed`, the cuts come from the operating system's random numbers
and change on every run; the answers do not.

`huddle cards` is one program that plays all three friends and the table:
it sees every card. It shows what the cards do, not how to hide them on a
computer (section 2.11).
