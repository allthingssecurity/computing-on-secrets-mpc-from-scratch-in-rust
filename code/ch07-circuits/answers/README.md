# Chapter 7, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch07_answers.rs`
checks every answer here, and `python3 ch07-circuits/byhand.py --answers | grep -F '§7.11'`
prints the by-hand ones. Bits are 0 and 1; `^` is XOR, `&` is AND.

## 1. The 2-bit comparator for one pair

a = 1, which is 01 (a1 = 0, a0 = 1); b = 2, which is 10 (b1 = 1, b0 = 0).

- Wire 4 = a0 XOR b0 = 1 ^ 0 = 1: bit 0 differs.
- Wire 5 = wire 4 AND a0 = 1 & 1 = 1: after bit 0 the verdict is
  "a is bigger so far".
- Wire 6 = a1 XOR b1 = 0 ^ 1 = 1: bit 1 differs too.
- Wire 7 = a1 XOR wire 5 = 0 ^ 1 = 1: a's bit is not the verdict.
- Wire 8 = wire 6 AND wire 7 = 1 & 1 = 1: flip the verdict.
- Wire 9 = wire 5 XOR wire 8 = 1 ^ 1 = 0.

Wires 4 to 9 are 1 1 1 1 1 0, and the answer is 0: 1 > 2 is false. The
top bit had the last word and overturned the verdict of bit 0, as the top
digit does at school.

## 2. One shared AND with a given triple

x = 1 as pieces 1 (Ananya) and 0 (Bhuvan); y = 0 as 1 and 1. Malini's triple:
a = 0 as 1 and 1, b = 1 as 0 and 1, c = 0 as 1 and 1.

- d pieces: Ananya 1 ^ 1 = 0, Bhuvan 0 ^ 1 = 1; d = 0 ^ 1 = 1.
  (Check: x ^ a = 1 ^ 0 = 1.)
- e pieces: Ananya 1 ^ 0 = 1, Bhuvan 1 ^ 1 = 0; e = 1 ^ 0 = 1.
  (Check: y ^ b = 0 ^ 1 = 1.)
- Ananya: c ^ (d & b) ^ (e & a) ^ (d & e) = 1 ^ (1 & 0) ^ (1 & 1) ^ (1 & 1)
  = 1 ^ 0 ^ 1 ^ 1 = 1.
- Bhuvan: c ^ (d & b) ^ (e & a) = 1 ^ (1 & 1) ^ (1 & 1) = 1 ^ 1 ^ 1 = 1.
- Together: 1 ^ 1 = 0, and 1 AND 0 = 0.

## 3. Who earns most among three, with the comparator twice

`answers/winner.rs`: compare Ananya with Bhuvan, open the answer, then
compare whoever won with Chitra. Two comparisons of 64 bits: 2 × 66 = 132
rounds, the same as the one circuit, because the second comparison waits
for the first.

What it gives away: the first answer is opened, so everyone learns the
order of Ananya and Bhuvan even when Chitra earns most. With 88, 89 and 97
the run opens "Ananya > Bhuvan: 0", and then "Bhuvan > Chitra: 0": the
friends learn that Bhuvan earns at least as much as Ananya, which the
answer "Chitra earns most" alone would not tell them. huddle's
one-circuit version (`huddle gmw who-earns-most`) picks the larger of the
first two inside the circuit, on shared bits, and opens only the winner.

## 4. Why is XOR free but AND not?

XOR adds on the 2-hour clock, and adding pieces adds the bits: (x pieces
XORed) XOR (y pieces XORed) is the same as XORing each friend's x piece
with her y piece. So each friend works on her own pieces and nobody needs
to hear anything. AND multiplies, and a product of two sums is a
rectangle of tiles, most of which mix two friends' pieces (chapter 5): x_A
& y_B needs Ananya's piece and Bhuvan's in one place. The triple supplies
those tiles in disguise, at the price of opening d and e, one round of
messages per layer.
