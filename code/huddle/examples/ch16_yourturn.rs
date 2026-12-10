//! Chapter 16, your turn (exercise 3): a mask used twice. Esha hides this
//! month's salary and last month's with the same random mask on Field64,
//! and hands Bhuvan both hidden numbers. Last month she told him her
//! salary was 74. Fill in `my_recover`, then run, in the code folder,
//!   cargo run -q --release --example ch16_yourturn
//! It makes fresh masks and salaries many times and checks that your
//! function finds this month's salary every time. `-- --answers` runs the
//! book's answer (code/ch16-what-goes-wrong/answers/reuse.rs) instead.

use huddle::field::FIELD64;
use huddle::random::Random;

#[path = "../../ch16-what-goes-wrong/answers/reuse.rs"]
mod answers;

/// YOUR TURN. `hidden_first` = this month's salary + mask, and
/// `hidden_second` = last month's + the same mask, on Field64; `second` is
/// last month's salary. Return this month's.
fn my_recover(hidden_first: u64, hidden_second: u64, second: u64) -> u64 {
    let _ = (hidden_first, hidden_second, second);
    0 // write your code here
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let recover: fn(u64, u64, u64) -> u64 = if answers {
        answers::recover
    } else {
        my_recover
    };
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} recovery: one mask, two salaries, on Field64");
    let mut coins = Random::Seeded(20261216);
    let (first, second) = (81, 74);
    let mask = coins.below(FIELD64.hours());
    let (h1, h2) = (FIELD64.add(first, mask), FIELD64.add(second, mask));
    println!("  Bhuvan sees  {h1}");
    println!("               {h2}");
    println!("  and knows    last month's salary, {second}");
    let got = recover(h1, h2, second);
    println!("  you found    {got}");
    let mut right = got == first;
    for _ in 0..1000 {
        let m = coins.below(FIELD64.hours());
        let (a, b) = (coins.below(200), coins.below(200));
        let (x, y) = (FIELD64.add(a, m), FIELD64.add(b, m));
        right &= recover(x, y, b) == a;
    }
    if right {
        println!("right: this month's salary, {first}, and 1000 more masks");
    } else {
        println!("not yet: the salary was {first} (and 1000 more tries)");
    }
}
