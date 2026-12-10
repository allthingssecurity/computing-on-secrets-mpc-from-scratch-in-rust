//! Chapter 2, your turn: 10,000 games of the five-card trick for each
//! pair of answers. Fill in `my_counts` below, then run, in the code
//! folder,
//!   cargo run -q --release --example ch02_yourturn
//! It tells you whether your counts are right. `-- --answers` runs the
//! book's answer (code/ch02-cards/answers/count.rs) instead.

use huddle::random::Random;

#[path = "../../ch02-cards/answers/count.rs"]
mod answers;

/// Games for each pair of answers.
const GAMES: u32 = 10_000;

/// YOUR TURN. Play `games` games for Ananya's answer `a` and Bhuvan's
/// answer `b`. In each: lay the row out with `huddle::cards::lay_out(a, b)`;
/// Ananya cuts it by `coins_a.between(0, 4) as usize` cards and Bhuvan
/// by `coins_b.between(0, 4) as usize`, each with `huddle::cards::cut`
/// (`between` gives an `i64`, `cut` wants a `usize`); then look at
/// the circle. Return two counts: the games in which the hearts were
/// together (`huddle::cards::hearts_together`), and the games in which
/// the first card of the circle was a heart (`huddle::cards::Card::Heart`).
fn my_counts(
    a: bool,
    b: bool,
    games: u32,
    coins_a: &mut Random,
    coins_b: &mut Random,
) -> (u32, u32) {
    let _ = (a, b, games, coins_a, coins_b); // write your code here
    (0, 0)
}

type Counts = fn(bool, bool, u32, &mut Random, &mut Random) -> (u32, u32);

fn check(name: &str, counts: Counts) {
    println!("{name}");
    println!("  Ananya,Bhuvan  hearts together  first card a heart");
    let mut right = true;
    let mut cut = false;
    let mut played = false;
    for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut ca, mut cb) =
            (Random::Seeded(20261210), Random::Seeded(20261211));
        let (together, first) = counts(a, b, GAMES, &mut ca, &mut cb);
        let yn = |x: bool| if x { "yes" } else { "no" };
        let pair = format!("{},{}", yn(a), yn(b));
        println!("  {pair:<15}{together:>15}{first:>20}");
        right &= together == if a && b { GAMES } else { 0 };
        // 2 hearts in 5 cards: the first is a heart about 4,000 times in
        // 10,000. Without cuts it is always or never a heart.
        right &= (3_700..=4_300).contains(&first);
        cut |= first != 0 && first != GAMES;
        played |= together != 0 || first != 0;
    }
    if !played {
        println!("  not yet: no games counted\n");
    } else if right {
        println!("  right: hearts together only for yes,yes, and the first");
        println!("  card a heart about 2 times in 5 for every pair\n");
    } else if !cut {
        println!("  not yet: the first card is always or never a heart;");
        println!("  did both friends cut?\n");
    } else {
        println!("  not yet: hearts together should be 10000 for yes,yes");
        println!("  and 0 otherwise, first card a heart about 4000 times\n");
    }
}

fn main() {
    if std::env::args().any(|a| a == "--answers") {
        check("The book's answer", answers::counts);
    } else {
        check("Your counts", my_counts);
    }
}
