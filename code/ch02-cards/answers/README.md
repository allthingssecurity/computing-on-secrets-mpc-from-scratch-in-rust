# Chapter 2, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch02_answers.rs`
checks every answer here (`cargo test -p huddle`), and `byhand.py --answers`
prints the same rows (its section 2.10 lines).

## 1. One game with real cards

Ananya says yes and Bhuvan says no. Ananya puts the heart on the outside of
her pair, so her two cards, left to right, are ♥ ♠. Bhuvan puts the heart on
the inside of his, next to the middle spade, so his are ♥ ♠ too. The row is

    ♥ ♠ | ♠ | ♥ ♠    that is    ♥ ♠ ♠ ♥ ♠

with the hearts in places 1 and 4. However the two of you cut, the circle you
turn up is one of these five, each as likely as the others:

| turned by, in all | the circle, read from the first card dealt |
|---:|---|
| 0 | ♥ ♠ ♠ ♥ ♠ |
| 1 | ♠ ♠ ♥ ♠ ♥ |
| 2 | ♠ ♥ ♠ ♥ ♠ |
| 3 | ♥ ♠ ♥ ♠ ♠ |
| 4 | ♠ ♥ ♠ ♠ ♥ |

In every one, going round the circle, there is one spade between the hearts
on one side and two on the other: **hearts apart, so not both yes**. If you
turned up two hearts side by side, a card went in the wrong place (or the
yes and no were swapped): lay the row out again face up and compare it with
the table in section 2.2.

## 2. Ten thousand games, in Rust

`count.rs` in this folder is one answer. With the coins the example uses
(seeds 20261210 for Ananya and 20261211 for Bhuvan) it prints:

    The book's answer
      Ananya,Bhuvan  hearts together  first card a heart
      yes,yes                  10000                4017
      yes,no                       0                3936
      no,yes                       0                3993
      no,no                        0                3912
      right: hearts together only for yes,yes, and the first
      card a heart about 2 times in 5 for every pair

The first column is the trick working: the hearts are together in all
10,000 yes,yes games and in none of the others. The second column is the
cuts working: two of the five cards are hearts, so after a random turn the
first card is a heart 2 times in 5, about 10,000 × 2 / 5 = 4,000 times, for
every pair of answers alike. Without the cuts it would be 10,000 for the
two pairs whose row starts with a heart (yes,yes and yes,no) and 0 for the
other two: the first card would say what Ananya answered.

## 3. The puzzle: why does one friend reverse her cards?

The rule is the same for both friends: **the heart on the outside, away
from the middle spade, means yes**. Ananya's pair is on the left, so her
outside is her left card; Bhuvan's is on the right, so his outside is his
right card. Read left to right, that makes Ananya's yes ♥ ♠ and Bhuvan's yes
♠ ♥: one order is the other's mirror. When both say yes, the two hearts sit
at the two ends of the row, places 1 and 5, and in a circle the two ends
are neighbours. That is the whole trick.

If neither reverses, both write yes as ♥ ♠ (heart first) and no as ♠ ♥:

| Ananya | Bhuvan | row | hearts |
|---|---|---|---|
| yes | yes | ♥ ♠ ♠ ♥ ♠ | apart |
| yes | no | ♥ ♠ ♠ ♠ ♥ | together |
| no | yes | ♠ ♥ ♠ ♥ ♠ | apart |
| no | no | ♠ ♥ ♠ ♠ ♥ | apart |

The hearts are now together exactly when **Ananya said yes and Bhuvan said
no**. The cards answer a different question, and a cruel one: "together"
tells everyone at the table that Bhuvan said no, the one thing the evening
was meant to hide, and "both yes" never shows at all. (If both reverse,
the hearts are together exactly when Ananya said no and Bhuvan yes: the
same mistake the other way round.)
