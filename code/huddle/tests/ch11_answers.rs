//! Chapter 11, your turn: the answers in code/ch11-cheats/answers/ are
//! right.

use huddle::field::{Clock, FIELD64};
use huddle::mac::{Opening, as_is, product_at_one_table};
use huddle::random::Random;
use huddle::share::add_up;

#[path = "../../ch11-cheats/answers/bend.rs"]
mod bend;

const ANSWERS: &str = include_str!("../../ch11-cheats/answers/README.md");

#[test]
fn exercise_1_leos_plus_three_with_alpha_seven() {
    // α = 7 as 2, 1 and 4; the sum 6 as 1, 2 and 3; its stamp 9 as 3, 5
    // and 1 (Ananya, Bhuvan, Lalit). Lalit reads out 3 + 3 = 6.
    let c = Clock::new(11).unwrap();
    let (key, v, s) = ([2, 1, 4], [1, 2, 3], [3, 5, 1]);
    assert_eq!(add_up(&c, &key), 7);
    assert_eq!(add_up(&c, &v), 6);
    assert_eq!(add_up(&c, &s), c.mul(7, 6));
    let opened = add_up(&c, &[1, 2, 6]);
    assert_eq!(opened, 9);
    let checks: Vec<u64> =
        (0..3).map(|k| c.sub(s[k], c.mul(key[k], opened))).collect();
    assert_eq!(checks, vec![7, 7, 9]);
    assert_eq!(add_up(&c, &checks), 1);
    assert_eq!(c.mul(7, 3), 10); // the fix Lalit would need
    assert!(ANSWERS.contains("23 = 2 × 11 + 1"));
}

#[test]
fn exercise_2_three_of_four() {
    // One bent copy of four; Bhuvan keeps one at random: 1 in 4.
    let survive = (0..4).filter(|&keep| keep == 2).count();
    assert_eq!((survive, 4), (1, 4));
    assert!(ANSWERS.contains("1 in 4"));
}

#[test]
fn exercise_3_lalit_bends_d_and_is_caught() {
    let f = FIELD64;
    let read = |at: Opening, k: usize, v: u64| {
        if at == Opening::D && k == 3 {
            bend::bend(v)
        } else {
            v
        }
    };
    let mut coins = Random::Seeded(20261211);
    let o = product_at_one_table(&f, 3, 4, 4, &read, &mut coins);
    assert_ne!(o.check_de.0, 0);
    assert_eq!((o.product, o.answer), (None, None));
    let mut coins = Random::Seeded(20261211);
    let o = product_at_one_table(&f, 3, 4, 4, &as_is, &mut coins);
    assert_eq!(o.answer, Some(12));
}

#[test]
fn exercise_4_the_puzzle() {
    assert!(ANSWERS.contains("α × δ"));
    assert!(ANSWERS.contains("secret from everyone"));
}
