//! Chapter 4, your turn: the answers in code/ch04-shamir/answers/ are right.

use huddle::field::Clock;
use huddle::random::Random;
use huddle::shamir::{height, recover};

#[path = "../../ch04-shamir/answers/three_of_five.rs"]
mod three_of_five;

const ANSWERS: &str = include_str!("../../ch04-shamir/answers/README.md");

fn eleven() -> Clock {
    Clock::new(11).unwrap()
}

#[test]
fn exercise_1_a_line_by_hand() {
    // Secret 5, slope 4 on the 11-hour clock: (1, 9), (2, 2), (3, 6).
    let c = eleven();
    let pts: Vec<u64> = (1..=3).map(|x| height(&c, &[5, 4], x)).collect();
    assert_eq!(pts, [9, 2, 6]);
    assert_eq!(recover(&c, &[(1, 9), (2, 2)]), Ok(5));
    assert!(ANSWERS.contains("2 × 9 = 18"));
    assert!(ANSWERS.contains("16 = 1 × 11 + 5"));
}

#[test]
fn exercise_2_one_point_fits_every_secret() {
    // Bhuvan's point (2, 2): for every secret s exactly one slope fits,
    // (2 - s) × 6, and the eleven slopes are all different.
    let c = eleven();
    let mut slopes = Vec::new();
    for s in 0..11 {
        let fits: Vec<u64> =
            (0..11).filter(|&m| height(&c, &[s, m], 2) == 2).collect();
        assert_eq!(fits, [c.mul(c.sub(2, s), 6)]);
        slopes.push(fits[0]);
    }
    assert_eq!(slopes, [1, 6, 0, 5, 10, 4, 9, 3, 8, 2, 7]);
    assert!(ANSWERS.contains("| 7 | 3 |"));
}

#[test]
fn exercise_3_any_three_of_five() {
    let ys = three_of_five::pieces(92, &mut Random::Seeded(20261210));
    assert_eq!(ys.len(), 5);
    let pt = |k: usize| (k as u64 + 1, ys[k]);
    for a in 0..5 {
        for b in a + 1..5 {
            // Two points, read as a line: the wrong wall.
            assert_ne!(three_of_five::read_back(&[pt(a), pt(b)]), 92);
            for c in b + 1..5 {
                let got = three_of_five::read_back(&[pt(a), pt(b), pt(c)]);
                assert_eq!(got, 92);
            }
        }
    }
}

#[test]
fn exercise_4_the_same_x() {
    // Two friends at x = 1 hold the same point: as a pair they cannot read
    // the wall, and huddle says why.
    let c = eleven();
    assert!(recover(&c, &[(1, 10), (1, 10)]).is_err());
    assert!(ANSWERS.contains("the same point"));
}
