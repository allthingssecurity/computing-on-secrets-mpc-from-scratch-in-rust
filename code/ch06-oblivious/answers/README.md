# Chapter 6, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch06_answers.rs`
checks every answer here, and `python3 ch06-oblivious/byhand.py --answers | grep -F '§6.12'`
prints the by-hand ones. All on the 23-hour clock, where 2's walk is
2, 4, 8, 16, 9, 18, 13, 3, 6, 12, 1.

## 1. One OT by hand, for each choice

Ananya's a = 5, Bhuvan's b = 2.

- A = 2^5 = 32, and 32 = 1 × 23 + 9, so A = 9.
- Bhuvan's key is A^b = 9^2 = 81, and 81 = 3 × 23 + 12, so 12, whatever
  he chooses.
- One over 9 on the 23-hour clock is 18: 9 × 18 = 162 = 7 × 23 + 1.

Choice 0: B = 2^2 = 4.

- Key 0 = B^5 = 4^5 = 1024, and 1024 = 44 × 23 + 12, so 12.
- B / A = 4 × 18 = 72 = 3 × 23 + 3, so 3; key 1 = 3^5 = 243 =
  10 × 23 + 13, so 13.
- Ananya's keys are 12 and 13. Bhuvan's 12 is key 0.

Choice 1: B = A × 2^2 = 9 × 4 = 36 = 1 × 23 + 13, so 13.

- Key 0 = 13^5: 13 × 13 = 169 = 7 × 23 + 8, so 8; 8 × 8 = 64 =
  2 × 23 + 18, so 18 (that is 13^4); 18 × 13 = 234 = 10 × 23 + 4, so 4.
- B / A = 13 × 18 = 234, which is 4; key 1 = 4^5 = 12, as above.
- Ananya's keys are 4 and 12. Bhuvan's 12 is key 1.

## 2. The same B for both choices

With A = 9, Bhuvan's B for b = 0, 1, ..., 10:

    choice 0: 1 2 4 8 16 9 18 13 3 6 12
    choice 1: 9 18 13 3 6 12 1 2 4 8 16

Each row holds every hour of 2's walk exactly once. Bhuvan's b is any of
the 11 steps, equally likely, so Ananya sees any hour of the walk, 1 time
in 11, whichever envelope he wants: B = 13, say, is choice 0 with b = 7
or choice 1 with b = 2.

## 3. 100 triples and two salaries (Rust)

`answers/triple.rs`: a friend's c is her own tile a × b plus her pieces
of the two mixed tiles, all on Field64:

    c = a × b + mixed[0] + mixed[1]

`cargo run -q --release --example ch06_yourturn -- --answers` checks all
100 triples and prints 1856 = 92 × 10 + 78 × 12.

## 4. The puzzle: Bhuvan reuses his b

Take A = 8 and b = 4 in two OTs.

- Same choice both times: he sends B = 16 twice (or 13 twice). Ananya
  sees the same B and knows his two choices were equal.
- Choices 0 then 1: he sends 16, then 8 × 16 = 128, which is 13 on the
  23-hour clock. Ananya divides: 13 / 16 = 8 = A. "The second B is the
  first times A" means "0 then 1": she knows both choices. (16 × 8 = 128
  is the check.) Choices 1 then 0 give 13 then 16, and 16 / 13 is one over
  A.

A fresh b in every OT is what makes each B any hour of the walk. With one
b for two OTs, the second B is tied to the first, and the tie says how
his choices relate. In OT extension, where one OT per bit of a number is
made, that would hand Ananya the pattern of Bhuvan's bits.
