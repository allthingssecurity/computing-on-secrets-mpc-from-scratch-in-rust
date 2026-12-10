//! Chapter 3, your turn: the answers in code/ch03-clock/answers/ are right.

use huddle::field::{Clock, FIELD64};
use huddle::share::add_up;

#[path = "../../ch03-clock/answers/thirds.rs"]
mod thirds;

const ANSWERS: &str = include_str!("../../ch03-clock/answers/README.md");

#[test]
fn exercise_1_five_in_three_pieces() {
    let seven = Clock::new(7).unwrap();
    assert_eq!(seven.sub(seven.sub(5, 4), 6), 2);
    assert_eq!(add_up(&seven, &[4, 6, 2]), 5);
    assert!(ANSWERS.contains("4 + 6 + 2 = 12"));
}

#[test]
fn exercise_2_one_third_on_seven() {
    let seven = Clock::new(7).unwrap();
    assert_eq!(seven.inv(3), Some(5));
    assert_eq!(seven.pow(3, 5), 5);
    assert!(ANSWERS.contains("3 × 5 = 15"));
}

#[test]
fn exercise_3_the_thirds() {
    let totals = [
        18239245476553044349,
        10739401430558166530,
        7914841231717958021,
    ];
    let t = thirds::thirds(&totals);
    assert_eq!(add_up(&FIELD64, &t), 86);
    for (third, total) in t.iter().zip(totals) {
        assert_eq!(FIELD64.mul(*third, 3), total);
        assert!(ANSWERS.contains(&third.to_string()));
    }
}

#[test]
fn exercise_4_no_half_on_twelve() {
    let twelve = Clock::new(12).unwrap();
    assert!((0..12).all(|h| twelve.mul(2, h) != 1));
    let halves: Vec<u64> = (0..12).filter(|&h| twelve.mul(2, h) == 4).collect();
    assert_eq!(halves, [2, 8]);
    assert!(ANSWERS.contains("2 and 8"));
}
