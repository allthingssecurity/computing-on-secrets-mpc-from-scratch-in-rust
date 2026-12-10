//! Chapter 5, your turn: the answers in code/ch05-triples/answers/ are right.

use huddle::field::{Clock, FIELD64};
use huddle::random::Random;
use huddle::share::{add_up, split};
use huddle::triples::deal;

#[path = "../../ch05-triples/answers/bonus.rs"]
mod bonus;

const ANSWERS: &str = include_str!("../../ch05-triples/answers/README.md");

#[test]
fn exercise_1_five_times_seven() {
    let c = Clock::new(11).unwrap();
    let (a, b) = (8, 3);
    assert_eq!(c.mul(a, b), 2);
    let (d, e) = (c.sub(5, a), c.sub(7, b));
    assert_eq!((d, e), (8, 4));
    let tiles = [d * e, d * b, e * a, 2]; // 32, 24, 32 and 2
    assert_eq!(tiles.iter().sum::<u64>(), 90);
    assert_eq!(add_up(&c, &tiles), c.mul(5, 7));
    assert!(ANSWERS.contains("90 = 8 × 11 + 2"));
}

#[test]
fn exercise_2_a_triple_used_twice() {
    let c = Clock::new(11).unwrap();
    let (monday, tuesday) = (c.sub(4, 6), c.sub(9, 6));
    assert_eq!((monday, tuesday), (9, 3));
    assert_eq!(c.sub(monday, tuesday), c.sub(4, 9));
    assert_eq!(c.sub(4, 9), 6);
    assert!(ANSWERS.contains("9 - 3 = 6"));
}

#[test]
fn exercise_3_the_bonuses() {
    // The answer's two steps, on three products in pieces on Field64.
    let f = FIELD64;
    let mut coins = Random::Seeded(1);
    let (salary, bonus) = ([92, 78, 88], [10, 12, 8]);
    let mut total = [0u64; 3];
    for k in 0..3 {
        let xs = split(&f, salary[k], 3, &mut coins).unwrap();
        let ys = split(&f, bonus[k], 3, &mut coins).unwrap();
        let t = deal(&f, 3, &mut coins).shares;
        let m: Vec<(u64, u64)> = (0..3)
            .map(|j| bonus::disguise(xs[j], ys[j], &t[j]))
            .collect();
        let d = add_up(&f, &m.iter().map(|p| p.0).collect::<Vec<_>>());
        let e = add_up(&f, &m.iter().map(|p| p.1).collect::<Vec<_>>());
        for j in 0..3 {
            let z = bonus::product_piece(j == 0, d, e, &t[j]);
            total[j] = f.add(total[j], z);
        }
    }
    assert_eq!(add_up(&f, &total), 2560);
}

#[test]
fn exercise_4_the_puzzle() {
    assert!(ANSWERS.contains("one-time pad"));
    assert!(ANSWERS.contains("exactly once"));
}
