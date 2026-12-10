# Chapter 10, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch10_answers.rs`
checks every answer here, and `python3 ch10-psi/byhand.py --answers | grep -F '§10.12'`
prints the by-hand ones. Everything is on the 23-hour clock, whose walk of
2 visits the 11 hours 1, 2, 3, 4, 6, 8, 9, 12, 13, 16 and 18.

## 1. Double-lock two contacts, by pencil

Chitra's key is 7 and Bhuvan's is 2. Varun's hour on the walk is 8.

Chitra first, then Bhuvan:

- 8^2 = 64 = 2 × 23 + 18, so 18.
- 8^4 = 18 × 18 = 324 = 14 × 23 + 2, so 2.
- 8^6 = 8^4 × 8^2 = 2 × 18 = 36 = 1 × 23 + 13, so 13.
- 8^7 = 13 × 8 = 104 = 4 × 23 + 12, so 12. Locked once by Chitra: 12.
- Bhuvan's lock is a square: 12 × 12 = 144 = 6 × 23 + 6, so 6.

Bhuvan first, then Chitra:

- 8^2 = 18 (above). Locked once by Bhuvan: 18.
- 18^2 = 324, so 2; 18^4 = 2 × 2 = 4; 18^6 = 4 × 2 = 8.
- 18^7 = 8 × 18 = 144, so 6.

Both orders give 6: 7 steps then 2, or 2 then 7, are 14 steps, which is 3
steps on a walk of 11, and 8^3 = 8 × 18 = 144, so 6 again.

Nisha's hour is 4. Chitra first: 4^2 = 16, 4^4 = 16 × 16 = 256 = 11 × 23
+ 3, so 3; 4^6 = 3 × 16 = 48, so 2; 4^7 = 2 × 4 = 8. Then Bhuvan: 8^2 =
64, so 18. Bhuvan first: 4^2 = 16; then 16^7: 16^2 = 3, 16^4 = 9, 16^6 =
27, so 4, 16^7 = 4 × 16 = 64, so 18. Both orders give 18, and 18 is not
Varun's 6: different contacts, different double-locked hours.

## 2. The shortcut reversed, by pencil

The phone book is the ten numbers 970 to 979, and section 10.2's table of
fingerprints (the first four hex digits of SHA-256 of each number) for this
book is in the exercise. Bhuvan sent c24c and 759b. Look each one up:
c24c is 973 and 759b is 978. Ten fingerprints were enough to try the
whole book.

For real ten-digit numbers Chitra needs 10^10 = 10,000,000,000
fingerprints. At section 10.2's measured 3.32 million a second, that is
10,000,000,000 / 3,320,000 = 3,012 seconds, about 50 minutes on one core.

## 3. Only the count

`answers/count_only.rs`. Bhuvan does what the full recipe does, locks each
of Chitra's values again with his key, and then shuffles them before he
sends them back. The step he skips is keeping her order. Every
double-locked value is still in the reply, so Chitra counts 10 matches
with his list; but the reply's order is a fresh shuffle, so a match at
place 37 says nothing about which of her contacts it was.

## 4. The puzzle: no shuffle

Bhuvan learns where each shared contact sits in Chitra's list. Her phone
keeps its numbers in increasing order, so a match at place 412 tells him
that exactly 412 of her numbers are smaller than that contact's number:
for each shared contact, how many of her numbers are smaller. With 25
shared contacts that is 25 counts, and each one narrows down the rest of
her book (between two shared numbers he knows how many of hers lie). If
her list were in the order she added people, he would learn when she
added each shared friend. The shuffle costs nothing and hides all of it
(section 10.11's count: the shared contact lands in every place about
equally often).
