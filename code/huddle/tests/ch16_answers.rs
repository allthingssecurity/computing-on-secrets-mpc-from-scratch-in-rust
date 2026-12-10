//! Chapter 16, your turn: the answers in code/ch16-what-goes-wrong/answers/
//! are right.

use huddle::field::{Clock, FIELD64};
use huddle::head;
use huddle::random::Random;

#[path = "../../ch16-what-goes-wrong/answers/reuse.rs"]
mod reuse;

const ANSWERS: &str =
    include_str!("../../ch16-what-goes-wrong/answers/README.md");

#[test]
fn exercise_1_open_chitra_and_ananya() {
    let c = Clock::new(11).unwrap();
    // Chitra: piece 1, random 6; Ananya, the next: piece 3, random 7
    assert_eq!(head::result(&c, (1, 6), (3, 7)), 6);
    assert_eq!(c.add(c.add(0, 9), 6), 4);
    assert!(ANSWERS.contains("1 · 1 + 2 · 1 · 3 + 6 - 7 = 6"));
}

#[test]
fn exercise_2_four_rounds() {
    assert_eq!(2u64.pow(4), 16);
    assert_eq!(3u64.pow(4), 81);
    assert!(ANSWERS.contains("16/81"));
}

#[test]
fn exercise_3_a_mask_used_twice() {
    let mut coins = Random::Seeded(1);
    for _ in 0..500 {
        let m = coins.below(FIELD64.hours());
        let (a, b) = (coins.below(1000), coins.below(1000));
        let (x, y) = (FIELD64.add(a, m), FIELD64.add(b, m));
        assert_eq!(reuse::recover(x, y, b), a);
    }
}

#[test]
fn exercise_4_the_puzzle() {
    assert!(ANSWERS.contains("two friends"));
}
