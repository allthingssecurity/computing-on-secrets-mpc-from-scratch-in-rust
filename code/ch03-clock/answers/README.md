# Chapter 3, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch03_answers.rs`
checks every answer here, and `python3 ch03-clock/byhand.py --answers | grep -F '§3.12'`
prints the by-hand ones.

## 1. A salary in three pieces on the 7-hour clock

Any two hours you like will do for the pieces handed away; here is one
answer. The salary is 5. Ananya hands 4 to Bhuvan and 6 to Chitra, and
works out the piece she keeps:

1. 5 - 4 = 1.
2. 1 - 6 goes below 0, so add one lap first: 1 + 7 = 8, and 8 - 6 = 2.
   She keeps 2.
3. Check: 4 + 6 + 2 = 12, and 12 = 1 × 7 + 5, so the pieces add up to 5.

Whatever two hours you picked, the kept piece is "5 minus both of them",
walked back round the clock, and the check always lands on 5.

## 2. One third on the 7-hour clock

Try every hour times 3 until one lands on 1:

- 3 × 1 = 3
- 3 × 2 = 6
- 3 × 3 = 9, and 9 = 7 + 2, so 2
- 3 × 4 = 12, and 12 = 7 + 5, so 5
- 3 × 5 = 15, and 15 = 2 × 7 + 1, so 1

So one third on the 7-hour clock is 5: 3 × 5 = 15 lands on 1. Fermat's
shortcut agrees: 3^(7 - 2) = 3^5 = 243, and 243 = 34 × 7 + 5, so 5.

## 3. The average, divided on the clock (Rust)

`thirds.rs` in this folder: each friend multiplies her own total by one
third, `FIELD64.inv(3)`, which is 12297829379609722881. The three thirds:

    A 18377577871794070997
    B 9728715166657583617
    C 8787195100377514114

Each times 3 gives that friend's total back, and the three add up to 86 on
Field64: the average, although nobody added the totals up first. Each third
on its own is as random-looking as the total it came from.

`cargo run -q --release --example ch03_yourturn -- --answers` runs this
answer; add `| lab/vdaf-venv/bin/python ch03-clock/referee.py` and the
CFRG reference code checks its six lines of arithmetic.

This works because the average here is a whole number. If the sum were not
a multiple of 3, the clock would still answer "which hour times 3 gives
the sum?", and that hour would be a huge number, not a fraction: the clock
has no 85.67. The friends then divide the opened sum the school way.

## 4. Why not a 12-hour clock?

Halving on a clock means finding the hour that, doubled, lands where you
started. On the 12-hour clock doubling only ever lands on the even hours
0, 2, 4, 6, 8 and 10, each twice. So:

- half of 1 (or of any odd hour) does not exist: no hour doubles to 1;
- half of 4 is two different hours, 2 and 8 (2 × 8 = 16, which is 4), and
  the friends could not agree which one is meant.

The cause is that 12 = 2 × 6: 2 goes into the number of hours. On a prime
clock nothing but 1 and the prime goes in, so doubling (or multiplying by
any hour but 0) lands on every hour exactly once, and every division has
exactly one answer.
