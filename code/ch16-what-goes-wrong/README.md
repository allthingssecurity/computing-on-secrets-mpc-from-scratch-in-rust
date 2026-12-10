# Chapter 16: What goes wrong, and the close

Leaks around the maths, each shown on huddle's own code, and MPC in the
head: Pallavi convinces Vikram that she knows x with x × x = y by running
three imagined friends in her head and letting him open two of their
three sealed views.

- `huddle leaks timing`: chapter 10's lock takes about twice as long for
  a 256-bit key of all 1 bits as for one with two, and a lock that does
  the same work for every key closes the gap (timings vary by machine).
- `huddle leaks seed`: a Client that seeds its random numbers with a
  process ID (1 to 32,768) is undone from its report and the servers'
  public keys alone.
- `huddle leaks collude`: one company running both DAP servers adds each
  report's two pieces and has every patient's reading.
- `huddle leaks padding`: Lalit's 99 made-up reports and one patient's
  (chapter 15's wall), and the same day with only the hospitals' Clients
  accepted.
- `huddle head`: MPC in the head on the 11-hour clock; `--cheat` for a
  Pallavi who does not know x; `--trials T --rounds K` to count how many
  cheats get through; `--field64` for the 64-bit clock.

The files:

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only): `python3 ch16-what-goes-wrong/byhand.py`
  from the `code` folder; the exercises' answers print with `--answers`.
- `run.sh`: builds huddle and redoes every run and test the chapter quotes
  into `results/raw/ch16-*.txt` (about half a minute):
  `sh code/ch16-what-goes-wrong/run.sh` from the top of your copy.
- `answers/`: the exercises' answers, checked by
  `huddle/tests/ch16_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- leaks timing
    cargo run -q --release -- leaks seed
    cargo run -q --release -- leaks collude
    cargo run -q --release -- leaks padding
    cargo run -q --release -- head --seed 20261216
    cargo run -q --release -- head --seed 19 --cheat
    cargo run -q --release -- head --cheat --trials 100000 --rounds 5 --seed 20261216
    cargo run -q --release -- head --field64 --rounds 137 --seed 20261216
    cargo run -q --release --example ch16_yourturn

The new modules in huddle: `leaks.rs` and `head.rs` (with `head_cmd.rs`).
huddle is for learning: not constant-time, not audited, never for real
secrets.
