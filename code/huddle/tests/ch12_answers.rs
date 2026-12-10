//! Chapter 12, your turn: the answers in code/ch12-prio-proofs/answers/
//! are right.

use huddle::field::{Clock, FIELD64};
use huddle::flp::{self, Rule};

#[path = "../../ch12-prio-proofs/answers/bits.rs"]
mod bits;

const ANSWERS: &str = include_str!("../../ch12-prio-proofs/answers/README.md");

#[test]
fn exercise_1_x_times_x_minus_one() {
    let c = Clock::new(11).unwrap();
    let got: Vec<u64> = [0, 1, 2, 7]
        .iter()
        .map(|&x| c.mul(x, c.sub(x, 1)))
        .collect();
    assert_eq!(got, vec![0, 0, 2, 9]);
    assert!(ANSWERS.contains("42 = 3 × 11 + 9"));
}

#[test]
fn exercise_2_one_check_by_hand() {
    // Seeds 5 and 7, the spot 2, on the 11-hour clock.
    let c = Clock::new(11).unwrap();
    let one = flp::prove(&c, Rule::Count, &[1], &[5, 7]).unwrap();
    assert_eq!(one, vec![5, 7, 1, 6, 6]); // u = 3 + 2z, w = 4 + 3z
    let v = flp::query(&c, Rule::Count, &[1], &one, &[2], true).unwrap();
    assert_eq!(v, vec![0, 7, 10, 4]);
    assert!(flp::decide(&c, Rule::Count, &v));
    let three = flp::prove(&c, Rule::Count, &[3], &[5, 7]).unwrap();
    assert_eq!(three, vec![5, 7, 9, 2, 2]); // u = 4 + z, w = 5 + 2z
    let v = flp::query(&c, Rule::Count, &[3], &three, &[2], true).unwrap();
    assert_eq!(v, vec![6, 6, 9, 10]); // the product holds; the check is 6
    assert!(!flp::decide(&c, Rule::Count, &v));
    assert!(ANSWERS.contains("not 0"));
}

#[test]
fn exercise_3_the_bits_of_a_score() {
    for s in 0..16 {
        let b = bits::bits(s);
        assert_eq!(b, Rule::Sum { bits: 4 }.encode(s).unwrap());
        let f = FIELD64;
        assert_eq!(Rule::Sum { bits: 4 }.output(&f, &b), vec![s]);
    }
    assert_eq!(bits::bits(12), vec![0, 0, 1, 1]);
}

#[test]
fn exercise_4_the_spot_comes_after_the_proof() {
    assert!(ANSWERS.contains("after"));
    // Knowing the spot, Lalit makes his forged bend agree with the true
    // one there, and passes: lucky at 3 (the spot) and 4.
    let c = Clock::new(11).unwrap();
    let forged = flp::forge_count(&c, 5, &[3, 9], [3, 4]).unwrap();
    let v = flp::query(&c, Rule::Count, &[5], &forged, &[3], true).unwrap();
    assert!(flp::decide(&c, Rule::Count, &v));
}
