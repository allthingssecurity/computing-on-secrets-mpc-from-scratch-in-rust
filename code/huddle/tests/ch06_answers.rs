//! Chapter 6, your turn: the answers in code/ch06-oblivious/answers/ are
//! right.

use huddle::dh::Setting;
use huddle::field::FIELD64;
use huddle::ot::{OtChooser, OtSender};
use huddle::ot_triples::mixed_local;
use huddle::random::Random;
use veil::bignum::Big;

#[path = "../../ch06-oblivious/answers/triple.rs"]
mod triple;

const ANSWERS: &str = include_str!("../../ch06-oblivious/answers/README.md");

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_one_ot_by_hand() {
    // a = 5, b = 2 on the 23-hour clock, both choices.
    let s = Setting::tiny();
    let ananya = OtSender::with_steps(&s, n(5));
    assert_eq!(ananya.big_a, n(9));
    let c0 = OtChooser::with_steps(&s, &n(9), false, n(2)).unwrap();
    assert_eq!((c0.big_b.clone(), c0.key.clone()), (n(4), n(12)));
    assert_eq!(ananya.keys(&s, &n(4)).unwrap(), [n(12), n(13)]);
    let c1 = OtChooser::with_steps(&s, &n(9), true, n(2)).unwrap();
    assert_eq!((c1.big_b.clone(), c1.key.clone()), (n(13), n(12)));
    assert_eq!(ananya.keys(&s, &n(13)).unwrap(), [n(4), n(12)]);
    assert!(ANSWERS.contains("Ananya's keys are 12 and 13"));
    assert!(ANSWERS.contains("Ananya's keys are 4 and 12"));
}

#[test]
fn exercise_2_same_hours_for_both_choices() {
    let s = Setting::tiny();
    let rows: Vec<Vec<u64>> = [false, true]
        .iter()
        .map(|&c| {
            (0..11)
                .map(|b| {
                    let o = OtChooser::with_steps(&s, &n(9), c, n(b)).unwrap();
                    o.big_b.limbs()[0]
                })
                .collect()
        })
        .collect();
    assert_eq!(rows[0], [1, 2, 4, 8, 16, 9, 18, 13, 3, 6, 12]);
    assert_eq!(rows[1], [9, 18, 13, 3, 6, 12, 1, 2, 4, 8, 16]);
    let mut a = rows[0].clone();
    let mut b = rows[1].clone();
    a.sort();
    b.sort();
    assert_eq!(a, b);
    assert!(ANSWERS.contains("9 18 13 3 6 12 1 2 4 8 16"));
}

#[test]
fn exercise_3_the_answer_makes_good_triples() {
    let f = FIELD64;
    let mut coins = Random::Seeded(5);
    let draw = |coins: &mut Random| -> Vec<u64> {
        (0..20).map(|_| coins.below(f.hours())).collect()
    };
    let (aa, ba, ab, bb) = (
        draw(&mut coins),
        draw(&mut coins),
        draw(&mut coins),
        draw(&mut coins),
    );
    let (one_a, one_b) = mixed_local(&f, &aa, &bb, &mut coins);
    let (two_b, two_a) = mixed_local(&f, &ab, &ba, &mut coins);
    for k in 0..20 {
        let ta = triple::triple(aa[k], ba[k], [one_a[k], two_a[k]]);
        let tb = triple::triple(ab[k], bb[k], [one_b[k], two_b[k]]);
        let (a, b) = (f.add(ta.a, tb.a), f.add(ta.b, tb.b));
        assert_eq!(f.add(ta.c, tb.c), f.mul(a, b));
    }
}

#[test]
fn exercise_4_a_reused_b() {
    // Same b = 4 in two OTs under A = 8: choices 0, 0 send 16 twice;
    // choices 0, 1 send 16 then 13, and 13 = 16 × 8 on the 23-hour clock.
    let s = Setting::tiny();
    let b = |c| OtChooser::with_steps(&s, &n(8), c, n(4)).unwrap().big_b;
    assert_eq!(b(false), b(false));
    assert_eq!((b(false), b(true)), (n(16), n(13)));
    assert_eq!(s.hours.mul(&n(16), &n(8)), n(13));
    assert!(ANSWERS.contains("16 × 8 = 128"));
}
