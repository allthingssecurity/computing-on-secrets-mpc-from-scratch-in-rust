//! Chapter 2, your turn: the answers in code/ch02-cards/answers/ are right.

use huddle::cards::{Card, cut, hearts_together, lay_out, show};
use huddle::random::Random;

#[path = "../../ch02-cards/answers/count.rs"]
mod count;

const ANSWERS: &str = include_str!("../../ch02-cards/answers/README.md");

#[test]
fn exercise_1_the_five_circles_of_yes_no() {
    let row = lay_out(true, false);
    assert_eq!(show(&row), "♥ ♠ ♠ ♥ ♠");
    for k in 0..5 {
        let circle = cut(row, k);
        assert!(!hearts_together(&circle));
        assert!(ANSWERS.contains(&format!("| {k} | {} |", show(&circle))));
    }
}

#[test]
fn exercise_2_ten_thousand_games() {
    let mut printed = Vec::new();
    for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut ca, mut cb) =
            (Random::Seeded(20261210), Random::Seeded(20261211));
        let (together, first) = count::counts(a, b, 10_000, &mut ca, &mut cb);
        assert_eq!(together, if a && b { 10_000 } else { 0 });
        assert!((3_700..=4_300).contains(&first));
        printed.push(format!("{together:>15}{first:>20}"));
    }
    for line in printed {
        assert!(ANSWERS.contains(&line), "{line}");
    }
}

#[test]
fn exercise_3_without_the_mirror() {
    // Neither friend reverses: both write yes as heart then spade.
    let pair = |yes: bool| {
        if yes {
            [Card::Heart, Card::Spade]
        } else {
            [Card::Spade, Card::Heart]
        }
    };
    for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
        let [a1, a2] = pair(a);
        let [b1, b2] = pair(b);
        let row = [a1, a2, Card::Spade, b1, b2];
        // The hearts meet exactly when Ananya says yes and Bhuvan no.
        assert_eq!(hearts_together(&row), a && !b);
        assert!(ANSWERS.contains(&show(&row)));
    }
    assert!(ANSWERS.contains("**Ananya said yes and Bhuvan said\nno**"));
}
