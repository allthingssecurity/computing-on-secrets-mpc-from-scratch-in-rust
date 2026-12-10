# Chapter 7: circuits on shared bits

- `byhand.py`: every number the chapter works by hand (bits, the 2-bit
  comparator, one AND on shared bits, the comparator on shared bits, the
  counts of rounds and bytes, the round wall), recomputed by python3
  (standard library only). Optional for the reader.
- `circuits/`: huddle's own circuits as Bristol Fashion files, written by
  `huddle bristol own NAME` (the 2-bit and 64-bit comparators, and who
  earns most among three). These are ours, so the book prints them; the
  downloaded circuits (AES-128, SHA-256, adders, a comparator) carry no
  licence and are never committed: `sh lab/setup.sh circuits` fetches
  them into `code/lab/circuits/` and checks each file's SHA-256.
- `answers/`: answers to the chapter's "Your turn" (section 7.11),
  checked by `huddle/tests/ch07_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, the lab's
  circuit check, every run the chapter quotes, the timings and the tests
  into `results/raw/ch07-*.txt`, and checks the seeded numbers. About a
  minute on the author's Mac.

The referees: FIPS-197 Appendix C.1 (AES-128) and FIPS 180-4's
SHA-256("abc"), through the downloaded circuits run in the clear, both by
huddle and by the lab's own Python evaluator (`code/lab/bristol.py`), and
the same answers again under GMW.

The reader runs the chapter from the `code` folder:

    sh lab/setup.sh circuits
    cargo run -q --release -- bristol check lab/circuits
    cargo run -q --release -- gmw who-earns-most 97 89 --seed 20261210 --log
    cargo run -q --release -- gmw who-earns-most 97 89 88 --seed 20261210
    cargo run -q --release -- gmw-speed lab/circuits --seed 20261210
    cargo run -q --release --example ch07_yourturn

More to try:

    # the bit-order trap, and the right order
    cargo run -q --release -- bristol run lab/circuits/aes_128.txt \
      000102030405060708090a0b0c0d0e0f 00112233445566778899aabbccddeeff \
      --wrong-order
    # one AES-128 or SHA-256 on shared bits, with each friend's block
    cargo run -q --release -- gmw aes lab/circuits/aes_128.txt --seed 1
    cargo run -q --release -- gmw sha256 lab/circuits/sha256.txt --seed 1
    # huddle's own comparator, as a file
    cargo run -q --release -- bristol own greater-than-2

Each friend can also be started by hand, in a terminal of her own; start
the friends first, then Malini (`--me M`), who deals and leaves:

    cargo run -q --release -- gmw who-earns-most --friends 2 --me A 97
    cargo run -q --release -- gmw who-earns-most --friends 2 --me B 89
    cargo run -q --release -- gmw who-earns-most --friends 2 --me M
