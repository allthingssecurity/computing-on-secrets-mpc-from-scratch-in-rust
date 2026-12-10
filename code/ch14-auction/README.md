# Chapter 14: The sugar-beet auction

A double auction in the shape of the Danish sugar-beet auction of January
2008 (Bogetoft and others, "Secure Multiparty Computation Goes Live",
Financial Cryptography 2009), rebuilt on huddle's Shamir pieces: three
servers (Ananya, Bhuvan and Chitra, ports 7500 to 7502) hold every bid as
points on lines, add them for free, and find the clearing level by binary
search, opening one yes or no per comparison. A comparison opens the
difference of demand and supply under a big random mask, then finds one
borrow with chapter 7's judge, one product per bit, with triples Malini deals
the day before as Shamir pieces. The bids are synthetic (the real ones
were never published): 1,229 bidders and 4,000 price levels, as in 2008.

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only), including the 1,229 synthetic bids
  rebuilt from the seed and cleared in the clear:
  `python3 ch14-auction/byhand.py` from the `code` folder; the exercises'
  answers print with `--answers`.
- `farms.txt`: section 14.2's five farms at five price levels.
- `run.sh`: builds huddle and redoes every run and test the chapter quotes
  into `results/raw/ch14-*.txt` (under a minute):
  `sh code/ch14-auction/run.sh` from the top of your copy.
- `answers/`: the exercises' answers, checked by
  `huddle/tests/ch14_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- auction --bids ch14-auction/farms.txt --seed 20261214 --log
    cargo run -q --release -- auction --seed 20261214
    cargo run -q --release -- auction --seed 20261214 --kill C
    cargo run -q --release -- auction-speed --runs 5
    cargo run -q --release --example ch14_yourturn

There is no encryption between the processes (they never leave
127.0.0.1); the 2008 system encrypted each server's pieces to its public
key. huddle is for learning: not constant-time, not audited, safe only
against servers that follow the recipe, never for real bids.
