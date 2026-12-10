# Chapter 1, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch01_answers.rs`
checks every answer here (`cargo test -p huddle`), and `byhand.py --answers`
prints the same numbers (its section 1.10 lines).

## 1. Four friends, by pencil

Any split works, as long as each friend's slips add up to her salary. Here
is one, with Dev joining at 70 (thousands of rupees a month). Each row is
one friend's four slips; slip 1 goes to Ananya, slip 2 to Bhuvan, slip 3 to
Chitra and slip 4 to Dev.

| writes the slips | to Ananya | to Bhuvan | to Chitra | to Dev | adds up to |
|---|---:|---:|---:|---:|---:|
| Ananya | 20 | 31 | 26 | 15 | 92 |
| Bhuvan | 12 | 19 | 24 | 23 | 78 |
| Chitra | 30 | 11 | 17 | 30 | 88 |
| Dev    |  9 | 22 | 14 | 25 | 70 |
| **total read out** | **71** | **83** | **81** | **93** | |

Rows: 20 + 31 = 51, 51 + 26 = 77, 77 + 15 = 92; 12 + 19 = 31, 31 + 24 = 55,
55 + 23 = 78; 30 + 11 = 41, 41 + 17 = 58, 58 + 30 = 88; 9 + 22 = 31,
31 + 14 = 45, 45 + 25 = 70.

Columns, the totals each friend reads out: 20 + 12 + 30 + 9 = 71;
31 + 19 + 11 + 22 = 83; 26 + 24 + 17 + 14 = 81; 15 + 23 + 30 + 25 = 93.

The check: 71 + 83 + 81 + 93 = 328, and 92 + 78 + 88 + 70 = 328. The average
is 328 / 4 = 82. Adding the columns and adding the rows must give the same
number, because both add up every slip on the table once.

## 2. Spot the leak

**Ananya earns 67**. Bhuvan heard the two totals, -239 and 387, so the two
salaries add up to -239 + 387 = 148, and the average is 148 / 2 = 74. He
knows his own, 81: 148 - 81 = 67. The slips themselves (-533 and -227) did
not help him at all; the answer did all the work.

## 3. The ages, in Rust

`ages.rs` in this folder is one answer: every friend splits her age into five
slips with `split(age, 5, 1000, coins)`, slip j goes to friend j, and each
friend adds the five slips she holds with `add_up`. The five totals add to
29 + 31 + 27 + 34 + 26 = 147, and the average is 147 / 5 = 29.4.
`cargo run -q --release --example ch01_yourturn -- --answers` runs it.

The same five friends as five processes:
`cargo run -q --release -- slips 29 31 27 34 26` (ports 7500 to 7504).
