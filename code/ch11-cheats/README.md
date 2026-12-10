# Chapter 11: Lalit bends the recipe

A stamp on every piece (SPDZ's MACs) on Field64, the friends' average with
Lalit among them as processes on 127.0.0.1 (ports 7500 to 7503), and
cut-and-choose for locked boxes, counted.

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only): `python3 ch11-cheats/byhand.py` from the
  `code` folder.
- `run.sh`: builds huddle and redoes every run and test the chapter quotes
  into `results/raw/ch11-*.txt` (about a minute): `sh code/ch11-cheats/run.sh`
  from the top of your copy.
- `answers/`: the exercises' answers, checked by `huddle/tests/ch11_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- mac average 97 89 88 94 --seed 20261211
    cargo run -q --release -- mac average 97 89 88 94 --seed 20261211 --cheat add 5
    cargo run -q --release -- mac average 97 89 88 94 --seed 20261211 --plain
    cargo run -q --release -- mac-speed
    cargo run -q --release -- cut-and-choose --copies 4 --trials 1000 --seed 20261211
    cargo run -q --release --example ch11_yourturn

The stamped pieces come from Malini, a pretend dealer in a process of her own
who knows the stamp key; real SPDZ makes them without anyone who knows it
(MASCOT with oblivious transfer, Overdrive with encryption). huddle is for
learning: the stamps check sums and products of pieces, and nothing else in
huddle becomes safe against cheaters.

Optional, not needed for the chapter: MP-SPDZ (v0.4.4, BSD-3) runs SPDZ-family
protocols such as `mascot` and could act as an answer referee for the same sum.
Its single release asset holds source and Linux x86-64 binaries only, so on
Apple silicon and on an arm64 Linux machine it is a source build (`make setup`
fetches and builds its dependencies, tens of minutes). The book does not build
it.
