# Chapter 13, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch13_answers.rs`
checks every answer here, and `python3 ch13-prio3/byhand.py --answers`
prints the by-hand ones (its §13.yourturn lines).

## 1. The first number of Prio3Sum_0's leader share

The file's leader share starts with these eight bytes:

    6d cf c8 78 dd 3e ac ab

A Field64 number travels least significant byte first, so read the bytes
from the right: `ab ac 3e dd 78 c8 cf 6d`, the hex number
0xabac3edd78c8cf6d. In decimal, that is 12370331397415030637.

It is below p = 18446744069414584321, so a server accepts it. The leader
holds this piece of the first bit of 100. Nothing about it says 0 or 1:
the helper's matching piece, stretched from its seed, makes up the rest.

Read the wrong way round, as chapter 7's big-endian habit would, the same
bytes give 0x6dcfc878dd3eacab. That is also below p, and also accepted,
and it is wrong. A server that read the wrong way would not crash. It
would add up nonsense.

## 2. The dst bytes that change between Count and Sum

For the measurement share (usage 1) and an empty context:

    byte     1   2   3  4  5  6   7  8
    Count   12  00  00 00 00 01  00 01
    Sum     12  00  00 00 00 02  00 01

Only byte 6 changes (counting from 1, as section 13.6's table does): the
last byte of the algorithm id, 1 for Prio3Count and 2 for Prio3Sum. The version (0x12 = 18), the class (0) and the usage
(00 01) are the same. Because the id sits inside every stretch, a Count
seed and a Sum seed never stretch into the same bytes, even when the seed
is the same.

## 3. The leader's share, cut in three

See `split.rs`. Prio3Histogram with 4 boxes in chunks of 2 works on
Field128, 16 bytes a number:

    boxes   4 numbers                   64 bytes
    proof   4 seeds + 7 heights = 11   176 bytes
    blind                               32 bytes
    total                              272 bytes

The proof has 4 seeds because each call of the gadget takes 2 boxes, and
each box gives the gadget 2 inputs. Two calls need a wire of 4 spots
(the seed plus 2 calls, rounded up to a power of 2), so the product curve
has degree 2 × (4 - 1) = 6 and 7 heights fix it.

## 4. A helper seed used twice

The helper's piece of a vote is stretched from its seed, the dst and the
helper's number. Nothing else goes in: no nonce. So two reports with the
same helper seed give the helper the same piece, call it h, both times.

The leader's pieces are then m1 - h and m2 - h. Their difference is
m1 - m2: the difference of the two votes. For a count, a difference of 0
says the two votes were the same, and a difference of 1 or -1 gives away
both votes. With one leader piece and one helper piece the
secret was safe; with two leader pieces over the same h, the h cancels.

This is chapter 4's rule, "fresh coins for every secret", in its byte form.
A client must draw a fresh seed for every report. The recipe does not
check this; nothing a server sees can tell a reused seed from a fresh one
until it compares two leader pieces.
