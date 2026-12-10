//! Chapter 1, your turn: the average age of five friends, with slips.
//! Fill in `my_totals` below, then run, in the code folder,
//!   cargo run -q --release --example ch01_yourturn
//! It tells you whether the five totals give the right average and
//! whether they really came from random slips. `-- --answers` runs the
//! book's answer (code/ch01-slips/answers/ages.rs) instead.

use huddle::friend::{NAMES, average};
use huddle::random::Random;
use huddle::slips::add_up;

#[path = "../../ch01-slips/answers/ages.rs"]
mod answers;

/// Ananya, Bhuvan, Chitra, Dev and Esha, in years.
const AGES: [i64; 5] = [29, 31, 27, 34, 26];

/// YOUR TURN. Each of the five friends writes her age as five slips that
/// add up to it, with `huddle::slips::split(age, 5, 1000, coins)`, and
/// slip j goes to friend j. Then each friend adds up the five slips she
/// holds, with `huddle::slips::add_up`. Return the five totals, in order
/// A to E: the numbers the friends read out.
fn my_totals(ages: &[i64], coins: &mut Random) -> Vec<i64> {
    let _ = (ages, coins); // write your code here
    vec![]
}

fn check(name: &str, totals: fn(&[i64], &mut Random) -> Vec<i64>) {
    println!("{name}");
    let first = totals(&AGES, &mut Random::Seeded(20261210));
    let again = totals(&AGES, &mut Random::Seeded(1));
    if first.len() != AGES.len() {
        println!("  not yet: {} totals, one per friend wanted\n", first.len());
        return;
    }
    for (k, t) in first.iter().enumerate() {
        println!("  {:<6} reads out {t}", NAMES[k]);
    }
    let Ok(sum) = add_up(&first) else {
        println!("  not yet: the totals do not fit in an i64\n");
        return;
    };
    println!("  average {}", average(sum, AGES.len()));
    let right = add_up(&AGES).unwrap();
    if sum != right {
        println!("  not yet: the totals add to {sum}, the ages to {right}\n");
    } else if first == AGES || first == again {
        println!("  not yet: the average is right, but the totals are the");
        println!("  same with other coins: were the slips random?\n");
    } else {
        println!("  right: the average of the ages, and no age read out\n");
    }
}

fn main() {
    if std::env::args().any(|a| a == "--answers") {
        check("The book's answer", answers::totals);
    } else {
        check("Your totals", my_totals);
    }
}
