# Chapter 5, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch05_answers.rs`
checks every answer here, and `python3 ch05-triples/byhand.py --answers | grep -F '§5.11'`
prints the by-hand ones.

## 1. 5 × 7 with a prepared triple (the 11-hour clock)

Malini's triple is a = 8, b = 3 and c = 2. First check it: 8 × 3 = 24, and
24 = 2 × 11 + 2, so c = 2 is right.

1. d = x - a = 5 - 8 = -3, and -3 + 11 = 8. So d = 8.
2. e = y - b = 7 - 3 = 4. So e = 4.
3. The four tiles: d × e = 8 × 4 = 32; d × b = 8 × 3 = 24;
   e × a = 4 × 8 = 32; and c = 2.
4. Add them: 32 + 24 = 56, 56 + 32 = 88, 88 + 2 = 90, and
   90 = 8 × 11 + 2, so 2.
5. Check: 5 × 7 = 35, and 35 = 3 × 11 + 2, so 2. The same.

## 2. A triple used twice

Ananya used the same mask a = 6 on Monday (for her 4) and on Tuesday (for
her 9). Chitra heard d = 9 on Monday and d = 3 on Tuesday.

- Monday: d = 4 - 6 = -2, and -2 + 11 = 9.
- Tuesday: d = 9 - 6 = 3.
- Chitra subtracts what she heard: 9 - 3 = 6.
- And 4 - 9 = -5, and -5 + 11 = 6: the same 6. The mask has dropped
  out, and Chitra holds the difference of Ananya's two numbers.

If Chitra ever learns one of them (Monday's 4, say), she has the other:
4 - 6 = -2, and -2 + 11 = 9. With yes and no (1 and 0) it is worse still:
a difference of 0 says "the same answer both days", and anything else says
"different", and which way round.

## 3. The bonuses, in Rust

`bonus.rs` in this folder. Step 1 is two subtractions on the clock,
`FIELD64.sub(x, t.a)` and `FIELD64.sub(y, t.b)`. Step 2 adds the tiles a
friend can make, c + d × b + e × a, and Ananya alone adds d × e.
`cargo run -q --release --example ch05_yourturn -- --answers` prints:

    3 products, 3 triples, 1 round of d and e
    sum of salary × bonus%: 2560

92 × 10 = 920, 78 × 12 = 936 and 88 × 8 = 704; 920 + 936 + 704 = 2560,
which is ₹25,600 a month of bonus among the three of them. The three
products wait for nothing from each other, so all their d and e pieces go
out together: three products, one round.

## 4. The puzzle: why open d and e, and why is it safe?

Why they must be opened: the friends can multiply their pieces by a number
everyone knows (each multiplies her own piece, and the pieces still add up
to the right thing), but not by a number that is itself in pieces. The
tiles d × b and e × a need d and e as plain numbers, and the tile d × e
needs both. So d and e must be out in the open.

Why it is safe: d = x - a, and a is a fresh random hour that nobody holds
whole except Malini, who is not at the table. Whatever x is, every d is
equally likely, exactly as a piece in chapter 3 was: d is x under a
one-time pad. The same holds for e and b, and for the pair: on the 11-hour
clock, the 121 pairs of masks give each pair (d, e) exactly once, for every
x and y. Hearing d and e, a friend is no better off than before. The pad
must be fresh, which is exercise 2.
