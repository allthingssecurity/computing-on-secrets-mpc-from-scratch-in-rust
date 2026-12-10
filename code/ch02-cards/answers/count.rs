// Chapter 2, your turn, exercise 2: one answer. Paste the body into
// `my_counts` in huddle/examples/ch02_yourturn.rs, or run the example with
// `-- --answers`. huddle/tests/ch02_answers.rs checks it.

use huddle::cards::{Card, cut, hearts_together, lay_out};
use huddle::random::Random;

/// Plays `games` games for one pair of answers. Returns how many showed
/// the hearts together, and how many turned up a heart as the first card.
pub fn counts(
    a: bool,
    b: bool,
    games: u32,
    coins_a: &mut Random,
    coins_b: &mut Random,
) -> (u32, u32) {
    let (mut together, mut first) = (0, 0);
    for _ in 0..games {
        let row = lay_out(a, b);
        let row = cut(row, coins_a.between(0, 4) as usize);
        let row = cut(row, coins_b.between(0, 4) as usize);
        if hearts_together(&row) {
            together += 1;
        }
        if row[0] == Card::Heart {
            first += 1;
        }
    }
    (together, first)
}
