//! Chapter 1, your turn: the answers in code/ch01-slips/answers/ are right.

use huddle::random::Random;
use huddle::slips::add_up;

#[path = "../../ch01-slips/answers/ages.rs"]
mod ages;

const ANSWERS: &str = include_str!("../../ch01-slips/answers/README.md");

#[test]
fn exercise_1_four_slips_and_four_totals() {
    // Dev joins: 92, 78, 88 and 70; each salary as four slips; slip j to
    // friend j. Rows: each friend's slips, by who ends up holding them.
    let slips = [
        [20, 31, 26, 15], // Ananya, 92
        [12, 19, 24, 23], // Bhuvan, 78
        [30, 11, 17, 30], // Chitra, 88
        [9, 22, 14, 25],  // Dev, 70
    ];
    let salaries = [92, 78, 88, 70];
    for (row, s) in slips.iter().zip(salaries) {
        assert_eq!(add_up(row), Ok(s));
    }
    let totals: Vec<i64> = (0..4)
        .map(|j| slips.iter().map(|row| row[j]).sum())
        .collect();
    assert_eq!(totals, [71, 83, 81, 93]);
    assert_eq!(add_up(&totals), Ok(328));
    assert_eq!(328 / 4, 82);
    assert!(ANSWERS.contains("71 + 83 + 81 + 93 = 328"));
}

#[test]
fn exercise_2_the_other_salary() {
    // Bhuvan's side of a two-friend run (code/ch01-slips/spot.txt):
    // his own number and the two totals read out.
    let text = include_str!("../../ch01-slips/spot.txt");
    let line = |key: &str| {
        let l = text.lines().find(|l| l.trim_start().starts_with(key));
        l.unwrap()
            .split_whitespace()
            .skip(1)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let own: i64 = line("own").trim_start_matches("number ").parse().unwrap();
    let totals: Vec<i64> = line("read")
        .trim_start_matches("out ")
        .split(", ")
        .map(|t| t.split(' ').nth(1).unwrap().parse().unwrap())
        .collect();
    let ananya = add_up(&totals).unwrap() - own;
    assert_eq!((own, ananya), (81, 67));
    assert!(ANSWERS.contains("**Ananya earns 67**"));
}

#[test]
fn exercise_3_the_ages() {
    let ages_ = [29, 31, 27, 34, 26];
    for seed in 0..50 {
        let t = ages::totals(&ages_, &mut Random::Seeded(seed));
        assert_eq!(t.len(), 5);
        assert_eq!(add_up(&t), Ok(147));
        assert_ne!(t, ages_);
    }
    assert!(ANSWERS.contains("147 / 5 = 29.4"));
}
