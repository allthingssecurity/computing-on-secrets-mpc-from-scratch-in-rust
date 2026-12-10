# Chapter 9: fewer, smaller boxes

- `byhand.py`: every number the chapter works by hand (where chapter 8's
  2.2 MB goes, the one offset and the XOR gate for free, the AND gate as
  two half-gates with one-byte keys, the sizes table, the bytes on the
  wire, the arithmetic on the measured times), recomputed by python3
  (standard library only; hashlib for the one-byte hash). Optional for
  the reader.
- `answers/`: answers to the chapter's "Your turn" (section 9.12),
  checked by `huddle/tests/ch09_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py, every run
  the chapter quotes, the timings and the tests into
  `results/raw/ch09-*.txt`, and checks the seeded numbers. About a
  minute on the author's Mac, most of it chapter 6's slow OTs.

The referees: FIPS-197 Appendix C.1, through the downloaded AES-128
circuit garbled with free XOR and half-gates by Ananya's process and
opened by Bhuvan's, with his plaintext keys delivered by chapter 6's
oblivious transfer; huddle's comparator in the clear, which the garbled
comparator must agree with on 1,000 pairs (`halfgates::tests`); and, for
speed only, swanky's own benchmark (results/raw/lab-swanky-mac.txt, made
by the optional `code/lab/optional/swanky-bench.sh`, about 75 seconds).

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- halfgates gate 1 1
    cargo run -q --release -- halfgates who-earns-most 97 89 --seed 20261210 --log
    cargo run -q --release -- halfgates aes lab/circuits/aes_128.txt --seed 20261210
    cargo run -q --release -- halfgates-speed lab/circuits --runs 9
    cargo test -q --release -p huddle --lib -- halfgates::
    cargo run -q --release --example ch09_yourturn

More to try:

    # the other three inputs of the book's gates
    cargo run -q --release -- halfgates gate 0 1
    # the garbled AES with keys from the OS instead of a seed
    cargo run -q --release -- halfgates aes lab/circuits/aes_128.txt

Each friend can also be started by hand, in a terminal of her own;
start Ananya first:

    cargo run -q --release -- halfgates who-earns-most --me A 97
    cargo run -q --release -- halfgates who-earns-most --me B 89
