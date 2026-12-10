# Chapter 12, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch12_answers.rs`
checks every answer here, and `python3 ch12-prio-proofs/byhand.py --answers`
prints the by-hand ones (its §12.13 lines).

## 1. x × (x - 1) on the 11-hour clock

- x = 0: 0 × (0 - 1) = 0 × 10 = 0. Zero: a valid vote.
- x = 1: 1 × (1 - 1) = 1 × 0 = 0. Zero: a valid vote.
- x = 2: 2 × (2 - 1) = 2 × 1 = 2. Not 0.
- x = 7: 7 × (7 - 1) = 7 × 6 = 42, and 42 = 3 × 11 + 9, so 9. Not 0.

Only 0 and 1 give 0: on a prime clock a product is 0 only when one of its
two numbers is 0, and x or x - 1 is 0 only for x = 0 or x = 1.

## 2. One check at the spot 2, seeds 5 and 7

The client's spots are 1 and 10 (that is, -1), which sit two steps either
side of the wall: a line through them has its wall height halfway between
its two heights, and its slope is half the difference. One half on the
11-hour clock is 6.

**x = 1.**

1. u through (1, 5) and (10, 1): wall (5 + 1) / 2 = 3, slope (5 - 1) / 2 = 2:
   u = 3 + 2z. Check: at 10, 3 + 20 = 23 = 2 × 11 + 1, so 1.
2. w through (1, 7) and (10, 1): wall (7 + 1) / 2 = 4, slope (7 - 1) / 2 = 3:
   w = 4 + 3z. Check: at 10, 4 + 30 = 34 = 3 × 11 + 1, so 1.
3. g = u × w = (3 + 2z)(4 + 3z) = 12 + 9z + 8z + 6z^2 = 12 + 17z + 6z^2,
   which on the clock is 1 + 6z + 6z^2. The proof: 5, 7, then 1, 6, 6.
4. The check: g at -1 is 1 - 6 + 6 = 1, and 1 - x = 1 - 1 = 0.
5. At the spot 2: u(2) = 3 + 4 = 7, w(2) = 4 + 6 = 10, and 7 × 10 = 70 =
   6 × 11 + 4, so 4. g(2) = 1 + 12 + 24 = 37 = 3 × 11 + 4, so 4. Equal:
   valid.

**x = 3.**

1. u through (1, 5) and (10, 3): wall (5 + 3) / 2 = 4, slope (5 - 3) / 2 = 1:
   u = 4 + z.
2. w through (1, 7) and (10, 3): wall (7 + 3) / 2 = 5, slope (7 - 3) / 2 = 2:
   w = 5 + 2z.
3. g = (4 + z)(5 + 2z) = 20 + 8z + 5z + 2z^2 = 20 + 13z + 2z^2, which on the
   clock is 9 + 2z + 2z^2.
4. The check: g at -1 is 9 - 2 + 2 = 9 (that is 3 × 3), and 9 - 3 = 6: not 0.
   Rejected, before the spot is even looked at.
5. At the spot 2 the curves still agree: u(2) = 6, w(2) = 9, 6 × 9 = 54 =
   4 × 11 + 10, so 10; g(2) = 9 + 4 + 8 = 21 = 1 × 11 + 10, so 10. The
   proof is a true product; the number it proves things about is not a vote.

## 3. A happiness survey, in Rust

`bits.rs` in this folder: `(0..4).map(|i| (score >> i) & 1)`, the four bits,
lowest first. The five valid scores 12, 7, 15, 9 and 3 add up to 46. Lalit's
99 does not fit in 4 bits; his copy of the program sends 1, 1, 0 and 12
(1 + 2 + 8 × 12 = 99), and the check on the top "bit", 12 × 12 - 12 = 132,
is not 0, so the mixed check is not 0 except by a fluke of 1 in p, and his
report is left out.

## 4. Why must the spot be picked after the proof?

Because a cheat who knows the spot before he draws his curves can make his
false bend agree with the true product exactly there. Two different bends
can share two spots, and Lalit chooses which two: put one of them on the
servers' spot, and the one comparison the servers make comes out equal. So
the servers pick the spot only after every report is in (huddle's round 1),
from random numbers the phones never see. The draft gets the same effect
with a key the two servers share and the phones do not know.
