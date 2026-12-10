# Chapter 10: common friends without showing the lists

- `byhand.py`: every number the chapter works by hand (chapter 9's count
  of boxes, the tiny phone book's fingerprints, hashing names onto the
  walk of the 23-hour clock and squaring, every lock and double lock,
  the bytes and the arithmetic on the measured times, the prefixes of the
  password checks), recomputed by python3 (standard library only;
  hashlib for SHA-256). Optional for the reader.
- `chitra-tiny.txt`, `bhuvan-tiny.txt`: the friends' four and three
  contacts of the by-hand example (section 10.4).
- `answers/`: answers to the chapter's "Your turn" (section 10.12),
  checked by `huddle/tests/ch10_answers.rs`. Try the exercises first.
- `run.sh`: for verifiers; rebuilds huddle, reruns byhand.py and every
  run the chapter quotes, the timings and the tests into
  `results/raw/ch10-*.txt`, and checks the seeded numbers. About 4
  minutes on the author's Mac, most of it the 10,000-contact runs.

The referees: there are no published test values for set intersection
by double locking on RFC 7919's clock (RFC 9497 publishes values for an
oblivious function on elliptic curves, which huddle does not build), so
huddle is checked by properties: the plain intersection on 300 random
pairs of lists, the order of the locks on every hour and key of the
23-hour clock, every hash on the walk, the same bytes whatever the
overlap, and the shuffle's places counted (`psi::tests`); plus byhand.py
for the tiny example and the made-up lists' own answer file
(`lab/out/ch10/*/shared.txt`), which run.sh compares with both friends'
output.

The reader runs the chapter from the `code` folder:

    cargo run -q --release -- psi-lists 1000 1000 --shared 25 --seed 20261210 --out lab/out/ch10/1000
    cargo run -q --release -- psi-crack lab/out/ch10/1000/bhuvan.txt --prefix 98
    cargo run -q --release -- psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38
    cargo run -q --release -- psi lab/out/ch10/1000/chitra.txt lab/out/ch10/1000/bhuvan.txt --seed 20261210
    cargo run -q --release -- psi-views --seed 20261210
    cargo test -q --release -p huddle --lib -- psi::
    cargo run -q --release --example ch10_yourturn

More to try:

    # 10,000 contacts each, 250 shared (about 51 seconds)
    cargo run -q --release -- psi-lists 10000 10000 --shared 250 --seed 20261210 --out lab/out/ch10/10000
    cargo run -q --release -- psi lab/out/ch10/10000/chitra.txt lab/out/ch10/10000/bhuvan.txt --seed 20261210
    # the puzzle of section 10.12: no shuffle
    cargo run -q --release -- psi ch10-psi/chitra-tiny.txt ch10-psi/bhuvan-tiny.txt --tiny --seed 38 --keep-order
    # one lock with a long key and a short one
    cargo run -q --release -- psi-speed

Each friend can also be started by hand, in a terminal of her own;
start Chitra first:

    cargo run -q --release -- psi --me C lab/out/ch10/1000/chitra.txt
    cargo run -q --release -- psi --me B lab/out/ch10/1000/bhuvan.txt
