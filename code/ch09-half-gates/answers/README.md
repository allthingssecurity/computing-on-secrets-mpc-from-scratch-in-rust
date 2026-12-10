# Chapter 9, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch09_answers.rs`
checks every answer here, and `python3 ch09-half-gates/byhand.py --answers | grep -F '§9.12'`
prints the by-hand ones. Keys are one byte (0 to 255); `^` is XOR, bit by
bit; a key's dot is 1 when it is odd and 0 when it is even.

## 1. XOR for free, by pencil

The offset is 105, x's 0-key is 66 and y's 0-key is 141.

- x's 1-key: 66 ^ 105 = 0100 0010 ^ 0110 1001 = 0010 1011 = 43.
- y's 1-key: 141 ^ 105 = 1000 1101 ^ 0110 1001 = 1110 0100 = 228.
- The output's 0-key is the XOR of the two 0-keys: 66 ^ 141 =
  0100 0010 ^ 1000 1101 = 1100 1111 = 207. Its 1-key: 207 ^ 105 =
  1100 1111 ^ 0110 1001 = 1010 0110 = 166.

Bhuvan holds 43 (x = 1) and 141 (y = 0): 43 ^ 141 = 0010 1011 ^ 1000 1101
= 1010 0110 = 166, the output's 1-key, and 1 XOR 0 = 1. The offset went
in once, with x's key, and came out once, in the output's key.

## 2. Ananya's half-gate, by pencil

Her coin r is 1 this time, so her half is x AND 1, which is x itself.
The hashes: H(37, 2) = 186 = 1011 1010 and H(200, 2) = 255 = 1111 1111.

- Her box: 186 ^ 255 ^ 237 = 1011 1010 ^ 1111 1111 ^ 1110 1101. First
  186 ^ 255 = 0100 0101 = 69, then 69 ^ 237 = 0100 0101 ^ 1110 1101 =
  1010 1000 = 168.
- 200 is even (dot 0), so Bhuvan holding 200 opens no box: he takes
  H(200, 2) = 255.
- 37 is odd (dot 1), so Bhuvan holding 37 opens the box: 186 ^ 168 =
  1011 1010 ^ 1010 1000 = 0001 0010 = 18.
- 18 ^ 255 = 0001 0010 ^ 1111 1111 = 1110 1101 = 237, the offset: so 18
  and 255 are the two keys of one wire. With x = 0 (key 37) he gets 18,
  the half's 0-key, and with x = 1 (key 200) he gets 255, its 1-key:
  0 AND 1 = 0 and 1 AND 1 = 1.

## 3. Count before you measure

`answers/count.rs`. The three friends' circuit has 193 AND, 509 XOR and 1
NOT gates and 2 answer wires (one byte of decoding dots). Chapter 8:
64 * (193 + 509) + 1 = 44,929 bytes. Half-gates: 32 * 193 + 1 = 6,177
bytes, about 7.3 times fewer. Garbled, 97, 89 and 88 give 0: Ananya earns
most.

## 4. Why must the offset stay secret from Bhuvan?

Because with it he holds both keys of every wire. He has one key per
wire; XOR the offset and he has the other one, for any wire he likes,
Ananya's input wires included. He could flip Ananya's top bit, open the
circuit again and see whether the answer changes; bit by bit he would
learn her salary (huddle's test `whoever_knows_the_offset_can_flip_any_wire`
does it for one AND gate). One secret number now guards every wire at
once, where chapter 8 had a separate pair per wire.
