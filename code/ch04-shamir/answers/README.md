# Chapter 4, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch04_answers.rs`
checks every answer here, and `python3 ch04-shamir/byhand.py --answers | grep -F '§4.10'`
prints the by-hand ones.

## 1. A secret on a line, by hand (the 11-hour clock)

Any secret and any slope will do; here is one answer. The secret is 5 and
the slope (how far the line climbs per step) is 4, so the line is 5 + 4x.

1. At x = 1: 5 + 4 × 1 = 9. Ananya's point is (1, 9).
2. At x = 2: 5 + 4 × 2 = 13, and 13 = 1 × 11 + 2, so 2. Bhuvan's point is
   (2, 2).
3. At x = 3: 5 + 4 × 3 = 17, and 17 = 1 × 11 + 6, so 6. Chitra's point is
   (3, 6).

Reading it back from Ananya's and Bhuvan's points, by walking:

4. From x = 1 to x = 2 the line climbs 2 - 9 = -7, which on the clock is
   -7 + 11 = 4: the slope.
5. One step back from Ananya's height: 9 - 4 = 5. The secret.

And by the weights for x = 1 and 2, which are 2 and -1:

6. 2 × 9 = 18, and 18 - 2 = 16, and 16 = 1 × 11 + 5, so 5.

## 2. One point fits every secret

Take Bhuvan's point from section 4.2, (2, 2). A line through it that meets
the wall at s climbs from s to 2 in two steps, so each step is (2 - s)
divided by 2: on the 11-hour clock, (2 - s) × 6, since 2 × 6 = 12 = 11 + 1
makes 6 "one half".

| secret s | slope (2 - s) × 6 | check: s + 2 × slope |
|---|---|---|
| 0 | 1 | 0 + 2 = 2 |
| 1 | 6 | 1 + 12 = 13, so 2 |
| 2 | 0 | 2 + 0 = 2 |
| 3 | 5 | 3 + 10 = 13, so 2 |
| 4 | 10 | 4 + 20 = 24, so 2 |
| 5 | 4 | 5 + 8 = 13, so 2 |
| 6 | 9 | 6 + 18 = 24, so 2 |
| 7 | 3 | 7 + 6 = 13, so 2 |
| 8 | 8 | 8 + 16 = 24, so 2 |
| 9 | 2 | 9 + 4 = 13, so 2 |
| 10 | 7 | 10 + 14 = 24, so 2 |

Every secret has exactly one slope, and the eleven slopes are all
different. Ananya drew the slope at random, every hour equally likely, so
each row was exactly as likely as every other: the point (2, 2) fits every
secret equally well, and says nothing about which. The row for 7 is the
line of section 4.2, 7 + 3x.

## 3. Any three of five, in Rust

`three_of_five.rs` in this folder: `split(&FIELD64, salary, 3, 5, coins)`
for the pieces (t = 3 friends needed, n = 5 friends in all, so the curve
is a bend, with an x^2), and `recover(&FIELD64, points)` to read it back.
`cargo run -q --release --example ch04_yourturn -- --answers` prints:

    any 3 of the 5: 10 of 10 groups find 92
    any 2 of the 5: 0 of 10 pairs find 92

There are 10 ways to pick three of five friends, and every one finds 92.
There are 10 ways to pick two, and none does: two points read as a line
meet the wall somewhere, but not at 92 (they could, by chance, 1 time in
about 18 billion billion).

## 4. Two friends at the same x

If Ananya and Dev were both given x = 1, they would hold the same point,
(1, 10): one height of one line at one place. Together they know no more
than Ananya alone, so the two of them can never find the secret, although
the plan promised that any two could. The weights say the same thing in
their own way: Lagrange's recipe divides by the difference of the two x's,
1 - 1 = 0, and 0 has no inverse on any clock. huddle refuses (`two points
at x = 1: every x must differ`). The draft's reference code, given the
same two points, quietly answers 10 instead, because its inverse of 0 is
0; huddle's own test (`mistakes_are_errors`) checks that it refuses.

And never give a friend x = 0: the height at x = 0 is the secret itself.
