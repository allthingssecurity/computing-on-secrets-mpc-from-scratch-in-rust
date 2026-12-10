# Chapter 8, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch08_answers.rs`
checks every answer here, and `python3 ch08-garbled/byhand.py --answers | grep -F '§8.11'`
prints the by-hand ones. Keys are one byte (0 to 255); `^` is XOR, bit by
bit; a key's dot is 1 when it is odd and 0 when it is even.

## 1. Garble one AND, and open the right box

The keys: x 13 (meaning 0) and 90 (meaning 1); y 8 (0) and 251 (1); the
output 146 (0) and 61 (1). The pads, first bytes of SHA-256 of the two
keys and the gate's number 0, are 49 (13, 8), 136 (13, 251), 102 (90, 8)
and 221 (90, 251).

- x = 0, y = 0: keys 13 and 8, dots 1 and 0, so box 2 × 1 + 0 = 2. It
  holds the 0-key: 146 ^ 49 = 1001 0010 ^ 0011 0001 = 1010 0011 = 163.
- x = 0, y = 1: keys 13 and 251, dots 1 and 1, box 3: 146 ^ 136 =
  1001 0010 ^ 1000 1000 = 0001 1010 = 26.
- x = 1, y = 0: keys 90 and 8, dots 0 and 0, box 0: 146 ^ 102 =
  1001 0010 ^ 0110 0110 = 1111 0100 = 244.
- x = 1, y = 1: keys 90 and 251, dots 0 and 1, box 1: 61 ^ 221 =
  0011 1101 ^ 1101 1101 = 1110 0000 = 224 (the only box with the 1-key).

The tray, box 0 to box 3: 244, 224, 163, 26.

Bhuvan holds 13 (Ananya's x = 0) and 251 (his y = 1). Both are odd, so
dots 1 and 1: box 3. His pad is 136, and 26 ^ 136 = 146, the 0-key. Ananya
reads 146 as 0: 0 AND 1 = 0.

## 2. What Bhuvan can tell from his one box

Nothing about x or y. He holds two keys and one output key, three
strings of random bits; the box he opened was the one his two dots named,
and Ananya's coins decided which dot each meaning got, so every box is the
one he opens for some coin tosses, whatever the bits. The other three
boxes stay locked: his one pad, laid on them, gives bytes that are not
keys at all. He does not know whether 146 means 0 or 1; only Ananya's
decoding dot, given for the answer wire alone, would tell him.

## 3. Is Bhuvan's salary above ₹90,000?

`answers/threshold.rs`: chapter 7's comparator with the inputs the other
way round, `c.greater_than(salary, line)`. 64 AND and 190 XOR gates, 254
trays; for 89 and 90 the answer is 0, for 91 and 97 it is 1. Ananya
learns the one bit and nothing else about 89; Bhuvan learns the bit and
already knew the line.

## 4. Why must Ananya shuffle the tray?

Unshuffled, the tray is in the order of the gate's table: box 0 for
(0, 0), box 1 for (0, 1), box 2 for (1, 0) and box 3 for (1, 1). The
key inside says nothing, but where the box sits does: if Bhuvan's keys
open box 3, box 3 can only be (1, 1), and he knows both input bits of the
gate, Ananya's included. Each gate would leak its inputs, and soon her
salary. The dots do the shuffling: each wire's 0-key gets dot 0 or dot 1
by a coin toss, so the box he opens is any box, whatever the bits.
