# Chapter 11, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch11_answers.rs`
checks every answer here, and `python3 ch11-cheats/byhand.py --answers | grep -F '§11.12'`
prints the by-hand ones.

## 1. Catch Lalit's +3 with α = 7 (the 11-hour clock)

The stamp key α = 7 is held as the pieces 2 (Ananya), 1 (Bhuvan) and 4 (Lalit):
2 + 1 + 4 = 7. The sum is 6, held as 1, 2 and 3; its stamp is 7 × 6 = 42, and
42 = 3 × 11 + 9, so 9, held as 3, 5 and 1 (3 + 5 + 1 = 9).

1. Lalit reads out 3 + 3 = 6 instead of his 3. Opened: 1 + 2 + 6 = 9, not 6.
2. Ananya's check piece: her stamp piece minus her key piece times 9:
   3 - 2 × 9 = 3 - 18 = -15, and -15 + 22 = 7.
3. Bhuvan's: 5 - 1 × 9 = -4, and -4 + 11 = 7.
4. Lalit's: 1 - 4 × 9 = 1 - 36 = -35, and -35 + 44 = 9.
5. Added: 7 + 7 + 9 = 23, and 23 = 2 × 11 + 1, so 1. Not 0: caught.

Check it another way: the check pieces add up to α × (the right sum - the
opened one) = 7 × (6 - 9) = -21, and -21 + 22 = 1. To get through, Lalit would
have had to add 7 × 3 = 21, which is 10 on the clock, to his check piece, and
for that he needs α.

## 2. Three of four, cut and choose

Ananya garbles four copies and bends one. Bhuvan keeps one copy, chosen at
random after all four are on the table, and opens the other three. The bent
copy gets through only if it is the one he keeps: 1 in 4. Bending two copies
is worse for her: with one kept and three opened, at least one bent copy is
always opened, so she is caught every time. Her best is one bent copy, and a
chance of 1 in 4 (3 in 4 that she is caught).

## 3. Lalit bends a product, in Rust

`bend.rs` in this folder: Lalit reads out his piece of d plus 1. The opened d is
1 too big, its check pieces add up to -α × 1 instead of 0, and the friends stop
before the product is opened. Any change but 0 is caught the same way, except
with chance 1 in p if he also guesses α × δ for his check piece. Bending e
instead is caught by e's check; bending his piece of the product, by the
product's check.

## 4. The puzzle: why must α stay secret from everyone?

The check pieces of a wrong opening add up to α × (right - opened). To cheat
unseen, Lalit changes the piece he reads out by some δ and his check piece by
α × δ: the two changes cancel and the check comes out 0. Every other step is
the same as before. So the stamps hold exactly as long as nobody at the table
knows α: it is held in pieces, and secret from everyone, Malini aside (she made
it, and must leave before the evening). If Lalit learns α, from Malini or by putting
together the other friends' key pieces, he can bend any opening by any amount
and fix his check piece to match: the stamps then catch nothing.
