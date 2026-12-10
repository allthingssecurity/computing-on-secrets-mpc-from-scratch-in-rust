# Chapter 6: choosing without being seen

- `byhand.py`: every number the chapter works by hand, recomputed by
  python3 (standard library only; SHA-256 from hashlib), and the bytes
  and the answer of the seeded run of section 6.10. Optional for the
  reader.
- `answers/`: answers to the chapter's "Your turn" (section 6.12),
  checked by `huddle/tests/ch06_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes, the timings and the tests into
  `results/raw/ch06-*.txt`, and checks the seeded numbers. About two
  minutes on the author's Mac, one line of progress per step. It
  rewrites the book's copies of those files (only the timings and dates
  change); `git checkout results` puts them back.

There is no outside referee for oblivious transfer: nobody publishes
known answers for it (research/facts.md, section 2.6). huddle checks
what must always hold: the chooser gets exactly the message he chose,
for every choice and every random number on the 23-hour clock; his key
does not open the other; what the sender sees is the same for both
choices (counted by `huddle ot-views`); and every triple has c = a · b.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- ot 5 9 --choice 1 --tiny --seed 32
    cargo run -q --release -- ot-speed --seed 1
    cargo run -q --release -- ot-triples yes yes --seed 20261210
    cargo run -q --release -- ot-views --seed 20261210
    cargo test -q --release -p huddle --lib -- ot:: ot_ext:: ot_triples::
    cargo run -q --release --example ch06_yourturn

More to try:

    # the other choice, and the real clock
    cargo run -q --release -- ot 5 9 --choice 0 --tiny --seed 32
    cargo run -q --release -- ot 92 78 --choice 1
    # every message's size, as sent and received
    cargo run -q --release -- ot 5 9 --choice 1 --tiny --seed 32 --log
    # the other answers to the raise question: 0 each time
    cargo run -q --release -- ot-triples yes no --count 100

Ananya and Bhuvan can also be started by hand, each in a terminal of her
own; start Ananya first (she listens on 127.0.0.1:7500):

    cargo run -q --release -- ot 5 9 --choice 1 --tiny --me A
    cargo run -q --release -- ot 5 9 --choice 1 --tiny --me B
