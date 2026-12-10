# Chapter 12: what went wrong while writing it

## The by-hand pieces were wrong first

The test `tiny_clock` (huddle/src/flp.rs) first expected Ananya's server to
open 5, 10, 1, 7 and Chitra's 6, 6, 8, 5 at the spot 3. Worked again by hand,
step by step (the check piece 9 - 1 + 10 - 4, the line weights 2 and 10 at the
spot 3), they are 3, 8, 0, 3 and 8, 8, 9, 9; huddle had been right and the
pencil wrong. The same numbers are now in byhand.py, the chapter and figure
12.5.

## "honest" in the referee's lines

The referee's lines first named their kinds honest, invalid and forged.
check-chapter.py bans "honest" outside chapter 11's technical names, and the
chapter quotes the referee's output, so the kinds became valid, invalid and
forged, and huddle's verdict column accept or reject (so that "valid" is not
both what was sent and what was decided).

## The referee test's count

`code/referee/tests/ch12_flp.rs` first expected "all 1050 answers agree" for
50 reports of each of seven kinds. The referee checks prove for six kinds (not
the forged one), query twice per report and decide once: 300 + 700 + 350 =
1,350.

## A wrong speed ratio in the draft text

A first draft said the 8-bit sum was "about ten times slower" than the 4-bit
one. The measured medians (results/raw/ch12-speed.txt) are 9.3 µs and 53.5 µs
for the phone, almost six times, and 6.6 µs and 29.6 µs for a server; the
text says "almost six times" and quotes the numbers.

## clippy

`Rule::len` without `is_empty` (renamed `meas_len`), a doc comment that wrapped
"b × b - b" so that a line began with "- b" (read as a list item), and
`p1 % n != 0` (now `is_multiple_of`).
