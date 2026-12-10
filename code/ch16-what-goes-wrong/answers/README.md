# Chapter 16, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch16_answers.rs`
checks every answer here, and `python3 ch16-what-goes-wrong/byhand.py
--answers` prints the by-hand ones (its §16.12 lines).

## 1. One round, opened by hand

Pallavi showed the results A 0, B 9, C 6 and three seals. Vikram picked
Chitra and Ananya, so she opened Chitra's view (piece 1, random 6, result
6) and Ananya's (piece 3, random 7, result 0); both seals match.

Vikram works Chitra's result again from her slips and the next friend's,
Ananya's, on the 11-hour clock:
1 · 1 + 2 · 1 · 3 + 6 - 7 = 6. 1 + 6 = 7, 7 + 6 = 13, 13 - 7 = 6, and 6 is
less than 11, so 6: the result Chitra's seal holds. Then the three shown
results: 0 + 9 = 9, 9 + 6 = 15, and 15 - 11 = 4, the public answer. Every
check passes.

What he learns about Bhuvan's piece: nothing he did not know. Bhuvan's
piece is 9 - 3 - 1 = 5 if x is 9, and 2 - 3 - 1 = -2, which is 9 on the
clock, if x is 2. The statement already told him x is 2 or 9; the two
views fit both equally well.

## 2. Four rounds

Each round, a Pallavi who does not know x has exactly one wrong result,
and Vikram's pair checks it with chance 1 in 3, so she gets through with
chance 2/3. Four rounds in a row: 2/3 × 2/3 × 2/3 × 2/3 = (2 × 2 × 2 × 2)
/ (3 × 3 × 3 × 3) = 16/81, about 0.198: about 1 in 5 (81 / 16 = 5.1).
Out of 100,000 cheating Pallavis, about 100,000 × 16/81 = 19,753.1
should get through. The run

    cargo run -q --release -- head --cheat --trials 100000 --rounds 4 --seed 20261216

lets 19,800 through: 47 more than the count, well inside the 126 or so
that chance moves such a count from run to run.

## 3. A mask used twice

`reuse.rs`: take one hidden number from the other. (81 + mask) - (74 +
mask) = 81 - 74 = 7: the mask drops out, exactly as Ananya's 412 dropped
out in chapter 3. Then add the salary Bhuvan knows: 7 + 74 = 81. On
Field64 the subtraction wraps round the clock, which `FIELD64.sub` does,
and the answer is the same.

## 4. The parting puzzle: why not two friends?

With two friends in her head, x = a + b, and each friend's result needs
the other's piece. Vikram could open one view, which checks nothing,
because the one result he could check needs the other friend's slips; or
both, which adds a + b and shows him x. Three is the smallest number of
friends for which two views can be opened, checked against each other,
and still leave one piece sealed. (With more friends, say n, Pallavi
opens n - 1, and a cheat is caught with chance 1 in n per round; the
rounds get bigger and fewer: one of the trades the field's later work
makes.)
