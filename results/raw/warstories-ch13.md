# Chapter 13 war stories

## The 33-second sponge

The first `huddle turboshake` run took 33 s; the line for TurboSHAKE256 on
ptn(17**6), a 24,137,569-byte message, alone printed "(33348 ms)". All 31
vectors agreed, so the bytes were right and only the time was wrong.
Cause: `absorb` appended the input to its buffer and then drained one block at
a time from the front of the buffer, which moves every remaining byte on each
block: work proportional to the square of the input's length. Fix: mix full
blocks straight from the input slice and keep only the partial tail in the
buffer. The same run then took 0.41 s in all. The RFC's long patterned
vectors caught it; the short ones (and every VDAF vector, all under one
block) never would have.

## Chapter 12 talked big-endian

Chapter 12's `prio_cmd.rs` sends every number with `to_be_bytes` (lines 158
and 163 at tag ch12). Prio3 sends Field64 and Field128 numbers little-endian
(draft-22, section 6.1). Chapter 12's vote of 1, `00 00 00 00 00 00 00 01`,
is 2^56 = 72057594037927936 to a draft server, still below p and so not
refused. Both orders appear in one TurboSHAKE input: the dst's 2-byte length
prefix is little-endian, the algorithm id and usage inside the dst are
big-endian.

## A rejection that would have been an error

The first version of the vector replayer ran `verify_next` with `?`, so a
must-fail step returned early from `check_file` as an error instead of
counting as the expected rejection; Prio3Histogram_bad_verifier_message
would have stopped the whole run. Restructured into a `match` that records
the step's result before comparing it with the file's success flag.

## An exercise from memory

Exercise 1 first quoted the leader share of Prio3Sum_0.json as starting
`89 ad 9f 07 ...`, typed from memory. The answer test passed against those
invented bytes. Reading the file gave `6d cf c8 78 dd 3e ac ab`
(0xabac3edd78c8cf6d = 12370331397415030637). The test now uses the file's
bytes and byhand.py prints the same number.
