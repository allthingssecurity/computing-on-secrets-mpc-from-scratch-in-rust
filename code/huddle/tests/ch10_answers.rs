//! Chapter 10, your turn: the answers in code/ch10-psi/answers/ are
//! right.

use huddle::dh::Setting;
use huddle::psi::{self, Side};
use huddle::random::Random;
use std::collections::HashSet;
use veil::bignum::Big;
use veil::sha256::sha256;

#[path = "../../ch10-psi/answers/count_only.rs"]
mod count_only;

const ANSWERS: &str = include_str!("../../ch10-psi/answers/README.md");

fn n(v: u64) -> Big {
    Big::from_u64(v)
}

#[test]
fn exercise_1_double_lock_by_hand() {
    let s = Setting::tiny();
    // Varun's hour is 8 and Nisha's is 4; Chitra's key 7, Bhuvan's 2.
    assert_eq!(psi::hash_to_walk(&s, b"Varun"), n(8));
    assert_eq!(psi::hash_to_walk(&s, b"Nisha"), n(4));
    let lock = |k: u64, h: &Big| psi::lock(&s, &n(k), h);
    assert_eq!(lock(7, &n(8)), n(12));
    assert_eq!(lock(2, &n(12)), n(6));
    assert_eq!(lock(2, &n(8)), n(18));
    assert_eq!(lock(7, &n(18)), n(6));
    assert_eq!(lock(2, &lock(7, &n(4))), n(18));
    assert_eq!(lock(7, &lock(2, &n(4))), n(18));
    assert!(ANSWERS.contains("12 × 12 = 144 = 6 × 23 + 6, so 6"));
}

#[test]
fn exercise_2_the_shortcut_reversed_by_hand() {
    // Bhuvan's two fingerprints are those of 973 and 978.
    let hex = |s: &str| {
        let h = sha256(s.as_bytes());
        format!("{:02x}{:02x}", h[0], h[1])
    };
    let book: Vec<String> = (970..980).map(|k| k.to_string()).collect();
    let sent = [hex("973"), hex("978")];
    let found: Vec<&String> =
        book.iter().filter(|k| sent.contains(&hex(k))).collect();
    assert_eq!(found, ["973", "978"]);
    assert!(ANSWERS.contains(&format!("{} is 973", sent[0])));
    assert!(ANSWERS.contains(&format!("{} is 978", sent[1])));
}

#[test]
fn exercise_3_only_the_count() {
    let s = Setting::tiny();
    let c: Vec<Vec<u8>> = ["Deepa", "Isha", "Kabir", "Meera"]
        .iter()
        .map(|x| x.as_bytes().to_vec())
        .collect();
    let b: Vec<Vec<u8>> = ["Isha", "Meera", "Sanjay"]
        .iter()
        .map(|x| x.as_bytes().to_vec())
        .collect();
    let mut cc = Random::Seeded(38);
    let mut cb = Random::Seeded(39);
    let chitra = Side::new(&s, &c, &mut cc, false);
    let bhuvan = Side::new(&s, &b, &mut cb, false);
    let back =
        count_only::reply(&s, &bhuvan, &chitra.locked(&s), &mut cb).unwrap();
    let bytes = |v: &[Big]| -> Vec<Vec<u8>> {
        v.iter().map(|h| s.hour_bytes(h)).collect()
    };
    let his: HashSet<Vec<u8>> =
        bytes(&chitra.lock_again(&s, &bhuvan.locked(&s)))
            .into_iter()
            .collect();
    assert_eq!(bytes(&back).iter().filter(|v| his.contains(*v)).count(), 2);
    let mut want = bytes(&bhuvan.lock_again(&s, &chitra.locked(&s)));
    let mut got = bytes(&back);
    want.sort();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn exercise_4_the_order_gives_places_away() {
    // Kept in her phone's order (sorted), the place of each match tells
    // Bhuvan how many of Chitra's numbers are smaller than that contact.
    let s = psi::small_clock();
    let mut coins = Random::Seeded(4);
    let (c, b, both) = psi::make_lists(50, 20, 3, &mut coins);
    let text = |v: &[u64]| -> Vec<Vec<u8>> {
        v.iter().map(|x| x.to_string().into_bytes()).collect()
    };
    let mut cc = Random::Seeded(5);
    let mut cb = Random::Seeded(6);
    let chitra = Side::new(&s, &text(&c), &mut cc, true);
    let bhuvan = Side::new(&s, &text(&b), &mut cb, false);
    let twice = bhuvan.lock_again(&s, &chitra.locked(&s));
    let his: HashSet<Vec<u8>> = chitra
        .lock_again(&s, &bhuvan.locked(&s))
        .iter()
        .map(|v| s.hour_bytes(v))
        .collect();
    let places: Vec<usize> = twice
        .iter()
        .enumerate()
        .filter(|(_, v)| his.contains(&s.hour_bytes(v)))
        .map(|(k, _)| k)
        .collect();
    let below: Vec<usize> = both
        .iter()
        .map(|x| c.iter().filter(|y| *y < x).count())
        .collect();
    assert_eq!(places, below);
    assert!(ANSWERS.contains("how many of her numbers are smaller"));
}
