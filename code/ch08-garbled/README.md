# Chapter 8: locked boxes

- `byhand.py`: every number the chapter works by hand (the one-byte AND
  gate with Yao's zero byte and then with colour dots, Bhuvan's key by
  chapter 6's tiny OT, the 1-bit and 2-bit comparators garbled, the
  decoding dot, the counts of rounds and bytes), recomputed by python3
  (standard library only; hashlib for SHA-256). Optional for the reader.
- `answers/`: answers to the chapter's "Your turn" (section 8.11),
  checked by `huddle/tests/ch08_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes, the timings and the tests into
  `results/raw/ch08-*.txt`, and checks the seeded numbers. About two
  minutes on the author's Mac, most of it chapter 6's slow OTs.

The referees: FIPS-197 Appendix C.1, through the downloaded AES-128
circuit garbled by Ananya's process and opened by Bhuvan's, with his
plaintext keys delivered by oblivious transfer; and huddle's comparator
in the clear, which the garbled comparator must agree with on 1,000
pairs (`garble::tests`). There are no published test values for a
garbled circuit: its boxes are random by design.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- garble gate 1 1
    cargo run -q --release -- garble who-earns-most 97 89 --seed 20261210 --log
    cargo run -q --release -- garble aes lab/circuits/aes_128.txt --seed 20261210
    cargo test -q --release -p huddle --lib -- garble::
    cargo run -q --release --example ch08_yourturn

More to try:

    # the other three inputs of the book's gate
    cargo run -q --release -- garble gate 0 1
    # the timings, 3 runs each (about 45 seconds)
    cargo run -q --release -- garble-speed lab/circuits --seed 20261210

Each friend can also be started by hand, in a terminal of her own;
start Ananya first:

    cargo run -q --release -- garble who-earns-most --me A 97
    cargo run -q --release -- garble who-earns-most --me B 89
