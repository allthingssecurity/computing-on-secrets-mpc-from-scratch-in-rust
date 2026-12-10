//! Private set intersection by double locking: two friends find the
//! contacts on both their lists, and nothing else.
//!
//! Chapter 6's clock trick, used on lists. The idea goes back to Meadows
//! (IEEE S&P 1986) and to Huberman, Franklin and Hogg (ACM EC 1999):
//!
//!   Each friend hashes every contact onto g's walk (hash, then square)
//!   and locks it with her own secret number of steps: h^c for Chitra,
//!   h^b for Bhuvan.
//!   They swap the locked lists, each in a shuffled order.
//!   Each locks the other's values again and sends them back in the order
//!   they came: (h^c)^b = (h^b)^c, so the same contact gives the same
//!   double-locked value on both sides, and different contacts do not.
//!
//! Each friend then knows which of her own contacts the other has, and
//! the size of the other's list. For friends who follow the recipe; for
//! learning only, never for real secrets.

use crate::dh::{BigClock, Setting};
use crate::random::Random;
use std::collections::HashSet;
use veil::bignum::Big;
use veil::sha256::sha256;

/// A clock of 63-bit hours, p = 2q + 1 with q prime (the largest such p
/// below 2^63, found by a search and checked by `small_clock_is_safe`).
/// Only for counting fast in tests and `huddle psi-views`: far too small
/// for a secret.
pub fn small_clock() -> Setting {
    Setting {
        hours: BigClock::new(Big::from_u64(9_223_372_036_854_771_239)),
        steps: BigClock::new(Big::from_u64(4_611_686_018_427_385_619)),
        g: Big::from_u64(4),
    }
}

/// The bytes of a contact's hash, as long as one hour of the clock: the
/// first 32 bytes are SHA-256(contact), the next SHA-256(1, contact), then
/// SHA-256(2, contact), and so on (8 blocks for RFC 7919's 256 bytes; on
/// the 23-hour clock, only the first byte of SHA-256(contact)).
pub fn hash_bytes(s: &Setting, contact: &[u8]) -> Vec<u8> {
    let len = s.hours.n.bits().div_ceil(8);
    let mut out = sha256(contact).to_vec();
    let mut k = 1u8;
    while out.len() < len {
        out.extend_from_slice(&sha256(&[&[k], contact].concat()));
        k += 1;
    }
    out.truncate(len);
    out
}

/// A contact as an hour on g's walk. The hash, read as a number, becomes
/// an hour from 1 to p - 1 (the remainder after dividing by p - 1, plus
/// 1, so never 0); squaring it lands on the walk, because g's walk is
/// exactly the squares (p = 2q + 1, and g = 2 or 4 visits q hours).
pub fn hash_to_walk(s: &Setting, contact: &[u8]) -> Big {
    let one = Big::from_u64(1);
    let below = s.hours.n.sub(&one).expect("a clock has hours");
    let h = Big::from_be_bytes(&hash_bytes(s, contact))
        .rem(&below)
        .expect("p - 1 is not 0")
        .add(&one);
    s.hours.mul(&h, &h)
}

/// A friend's secret number of steps: her key. On the 23-hour clock, 1 to
/// 10. On RFC 7919's clock, a random 256-bit number (top bit set): RFC
/// 7919, section 5.2 and appendix A.1, lets a key for ffdhe2048 be as
/// short as 225 bits with the same strength, and a short key makes every
/// lock about 8 times faster than a 2,048-bit one.
pub fn secret_key(s: &Setting, coins: &mut Random) -> Big {
    let q = &s.steps.n;
    if q.bits() <= 63 {
        return Big::from_u64(1 + coins.below(q.limbs()[0] - 1));
    }
    let mut limbs: Vec<u64> = (0..4).map(|_| coins.next_u64()).collect();
    limbs[3] |= 1 << 63;
    Big::from_limbs(limbs)
}

/// One lock: h raised to the key, key steps along h's walk.
pub fn lock(s: &Setting, key: &Big, h: &Big) -> Big {
    s.hours.pow(h, key)
}

/// A shuffled order of 0..n: Fisher and Yates's shuffle, every order
/// equally likely.
pub fn shuffled(n: usize, coins: &mut Random) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = coins.below(i as u64 + 1) as usize;
        order.swap(i, j);
    }
    order
}

/// One friend's side: her key, her contacts' hours on the walk, and the
/// order she sends them in (`order[i]` is the contact at place i).
pub struct Side {
    key: Big,
    hashes: Vec<Big>,
    pub order: Vec<usize>,
}

impl Side {
    /// Hashes her contacts and picks her key; shuffles the order unless
    /// `keep_order` (chapter 10's puzzle: what does the order give away?).
    pub fn new(
        s: &Setting,
        contacts: &[Vec<u8>],
        coins: &mut Random,
        keep_order: bool,
    ) -> Side {
        let key = secret_key(s, coins);
        Side::with_key(s, contacts, key, coins, keep_order)
    }

    /// The same with a given key (the book's by-hand example).
    pub fn with_key(
        s: &Setting,
        contacts: &[Vec<u8>],
        key: Big,
        coins: &mut Random,
        keep_order: bool,
    ) -> Side {
        let hashes = contacts.iter().map(|c| hash_to_walk(s, c)).collect();
        let order = if keep_order {
            (0..contacts.len()).collect()
        } else {
            shuffled(contacts.len(), coins)
        };
        Side { key, hashes, order }
    }

    pub fn key(&self) -> &Big {
        &self.key
    }

    /// Message 1 (or 2): her contacts locked once, in her sending order.
    pub fn locked(&self, s: &Setting) -> Vec<Big> {
        self.order
            .iter()
            .map(|&i| lock(s, &self.key, &self.hashes[i]))
            .collect()
    }

    /// Message 3 (or 4): the other friend's values locked again, in the
    /// order they came, so that the other friend knows which is which.
    pub fn lock_again(&self, s: &Setting, theirs: &[Big]) -> Vec<Big> {
        theirs.iter().map(|v| lock(s, &self.key, v)).collect()
    }

    /// Which of her own contacts are shared (their numbers in her list),
    /// from her contacts double-locked by the other friend (in her sending
    /// order) and the other's contacts double-locked by her.
    pub fn shared(
        &self,
        s: &Setting,
        mine_twice: &[Big],
        theirs_twice: &[Big],
    ) -> Vec<usize> {
        let theirs: HashSet<Vec<u8>> =
            theirs_twice.iter().map(|v| s.hour_bytes(v)).collect();
        let mut found: Vec<usize> = mine_twice
            .iter()
            .zip(&self.order)
            .filter(|(v, _)| theirs.contains(&s.hour_bytes(v)))
            .map(|(_, &i)| i)
            .collect();
        found.sort();
        found
    }
}

/// A list of hours as bytes: each one the clock's width, biggest byte
/// first (256 bytes each on RFC 7919's clock).
pub fn to_bytes(s: &Setting, hours: &[Big]) -> Vec<u8> {
    hours.iter().flat_map(|h| s.hour_bytes(h)).collect()
}

/// The same, read back; says what is wrong if the length is not a whole
/// number of hours or an hour is off the clock.
pub fn from_bytes(s: &Setting, b: &[u8]) -> Result<Vec<Big>, String> {
    let w = s.hours.n.bits().div_ceil(8);
    if !b.len().is_multiple_of(w) {
        return Err(format!(
            "{} bytes is not a whole number of hours",
            b.len()
        ));
    }
    b.chunks(w)
        .map(|c| {
            let h = Big::from_be_bytes(c);
            if h.is_zero() || h >= s.hours.n {
                Err("a value that is not an hour of the clock".into())
            } else {
                Ok(h)
            }
        })
        .collect()
}

/// Message tags on a link (net::Link).
pub const TAG_LOCKED: u8 = 0x70;
pub const TAG_TWICE: u8 = 0x71;

/// What one friend ends with: the shared contacts (as places in her own
/// list), the size of the other's list, and the bytes of the four
/// messages in the order sent (1: Chitra's locked list, 2: Bhuvan's, 3:
/// Bhuvan's double-locked by Chitra, 4: Chitra's double-locked by Bhuvan).
pub struct Outcome {
    pub chitra_shared: Vec<usize>,
    pub bhuvan_shared: Vec<usize>,
    pub messages: [Vec<u8>; 4],
}

/// Both friends' work in one process, the same steps as `huddle psi`
/// (for tests and counting): Chitra's coins and Bhuvan's are separate.
pub fn both(
    s: &Setting,
    chitra: &[Vec<u8>],
    bhuvan: &[Vec<u8>],
    coins_c: &mut Random,
    coins_b: &mut Random,
    keep_order: bool,
) -> Result<Outcome, String> {
    let c = Side::new(s, chitra, coins_c, keep_order);
    let b = Side::new(s, bhuvan, coins_b, keep_order);
    let m1 = to_bytes(s, &c.locked(s));
    let m2 = to_bytes(s, &b.locked(s));
    let b_twice = c.lock_again(s, &from_bytes(s, &m2)?);
    let m3 = to_bytes(s, &b_twice);
    let c_twice = b.lock_again(s, &from_bytes(s, &m1)?);
    let m4 = to_bytes(s, &c_twice);
    let chitra_shared = c.shared(s, &from_bytes(s, &m4)?, &b_twice);
    let bhuvan_shared = b.shared(s, &from_bytes(s, &m3)?, &c_twice);
    Ok(Outcome {
        chitra_shared,
        bhuvan_shared,
        messages: [m1, m2, m3, m4],
    })
}

/// A contact list file: one contact per line (a phone number, or a name
/// on the 23-hour clock), blank lines and lines starting with # skipped.
pub fn read_list(text: &str) -> Vec<Vec<u8>> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.as_bytes().to_vec())
        .collect()
}

/// Made-up ten-digit phone numbers for two lists with exactly `shared`
/// numbers in common, each list in increasing order (like a phone book).
pub fn make_lists(
    n_c: usize,
    n_b: usize,
    shared: usize,
    coins: &mut Random,
) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    assert!(shared <= n_c.min(n_b), "more shared than contacts");
    let mut seen = HashSet::new();
    let mut fresh = |coins: &mut Random| loop {
        let n = 6_000_000_000 + coins.below(4_000_000_000);
        if seen.insert(n) {
            return n;
        }
    };
    let both: Vec<u64> = (0..shared).map(|_| fresh(coins)).collect();
    let mut c = both.clone();
    c.extend((shared..n_c).map(|_| fresh(coins)));
    let mut b = both.clone();
    b.extend((shared..n_b).map(|_| fresh(coins)));
    let (mut both, mut c, mut b) = (both, c, b);
    both.sort();
    c.sort();
    b.sort();
    (c, b, both)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    fn names(v: &[&str]) -> Vec<Vec<u8>> {
        v.iter().map(|s| s.as_bytes().to_vec()).collect()
    }

    #[test]
    fn tiny_clock() {
        // Section 10.4, on the 23-hour clock: hash, square, lock.
        let s = Setting::tiny();
        let hours: Vec<Big> = ["Deepa", "Isha", "Kabir", "Meera", "Sanjay"]
            .iter()
            .map(|c| hash_to_walk(&s, c.as_bytes()))
            .collect();
        assert_eq!(hours, [6, 18, 9, 4, 16].map(n).to_vec());
        // Chitra's key 3, Bhuvan's 5.
        let once: Vec<Big> = hours.iter().map(|h| lock(&s, &n(3), h)).collect();
        assert_eq!(once, [9, 13, 16, 18, 2].map(n).to_vec());
        let isha_b = lock(&s, &n(5), &n(18));
        assert_eq!(lock(&s, &n(3), &isha_b), lock(&s, &n(5), &n(13)));
        // Double-locked is raised to 3 × 5 = 15, which is 4 on a walk of 11.
        for h in &hours {
            let twice = lock(&s, &n(5), &lock(&s, &n(3), h));
            assert_eq!(twice, lock(&s, &n(4), h));
        }
    }

    #[test]
    fn the_order_of_the_locks_does_not_matter() {
        // Every hour of the walk, every pair of keys, on the 23-hour clock.
        let s = Setting::tiny();
        for h in [1, 2, 3, 4, 6, 8, 9, 12, 13, 16, 18] {
            for c in 1..11 {
                for b in 1..11 {
                    let cb = lock(&s, &n(b), &lock(&s, &n(c), &n(h)));
                    let bc = lock(&s, &n(c), &lock(&s, &n(b), &n(h)));
                    assert_eq!(cb, bc);
                }
            }
        }
    }

    #[test]
    fn small_clock_is_safe() {
        // p = 2q + 1, and the walk of 4 comes back to 1 after q steps.
        let s = small_clock();
        let q = &s.steps.n;
        assert_eq!(q.add(q).add(&n(1)), s.hours.n);
        assert_eq!(s.g_to(q), n(1));
        // p and q are prime: 2 raised to (p - 1) is 1 on a prime clock
        // (Fermat), a quick check that a composite fails almost always.
        for m in [&s.hours.n, q] {
            let c = BigClock::new(m.clone());
            let up = m.sub(&n(1)).unwrap();
            for a in [2, 3, 5, 7, 11, 13] {
                assert_eq!(c.pow(&n(a), &up), n(1));
            }
        }
    }

    #[test]
    fn every_hash_lands_on_the_walk() {
        for s in [Setting::tiny(), small_clock(), Setting::ffdhe2048()] {
            for k in 0..20u64 {
                let h = hash_to_walk(&s, format!("98450{k:05}").as_bytes());
                assert!(s.on_walk(&h));
            }
        }
    }

    #[test]
    fn the_intersection_is_right_on_random_lists() {
        // 300 random pairs of lists on the 63-bit clock: sizes 0 to 40,
        // any overlap. The answer must be the plain intersection.
        let s = small_clock();
        let mut coins = Random::Seeded(20261210);
        for run in 0..300u64 {
            let n_c = coins.below(41) as usize;
            let n_b = coins.below(41) as usize;
            let k = coins.below(n_c.min(n_b) as u64 + 1) as usize;
            let (c, b, both) = make_lists(n_c, n_b, k, &mut coins);
            let text = |v: &[u64]| -> Vec<Vec<u8>> {
                v.iter().map(|x| x.to_string().into_bytes()).collect()
            };
            let mut cc = Random::Seeded(run);
            let mut cb = Random::Seeded(run + 1_000_000);
            let out =
                both_lists(&s, &text(&c), &text(&b), &mut cc, &mut cb, false);
            let got_c: Vec<u64> = out.0.iter().map(|&i| c[i]).collect();
            let got_b: Vec<u64> = out.1.iter().map(|&i| b[i]).collect();
            assert_eq!(got_c, both);
            assert_eq!(got_b, both);
        }
    }

    fn both_lists(
        s: &Setting,
        c: &[Vec<u8>],
        b: &[Vec<u8>],
        cc: &mut Random,
        cb: &mut Random,
        keep: bool,
    ) -> (Vec<usize>, Vec<usize>) {
        let o = both(s, c, b, cc, cb, keep).unwrap();
        (o.chitra_shared, o.bhuvan_shared)
    }

    #[test]
    fn the_intersection_is_right_on_rfc_7919s_clock() {
        let s = Setting::ffdhe2048();
        let c =
            names(&["9845012345", "9900011122", "7012345678", "8123456789"]);
        let b = names(&["7012345678", "6000000001", "9845012345"]);
        let mut cc = Random::Seeded(1);
        let mut cb = Random::Seeded(2);
        let (gc, gb) = both_lists(&s, &c, &b, &mut cc, &mut cb, false);
        assert_eq!(gc, vec![0, 2]);
        assert_eq!(gb, vec![0, 2]);
    }

    #[test]
    fn the_shuffle_hides_where_a_shared_contact_sits() {
        // Chitra's first contact is the only one Bhuvan has. Over 10,000
        // runs, where does it sit in what she sends? Shuffled: in every
        // place about equally often. Kept in order: always place 0.
        let s = small_clock();
        let c: Vec<Vec<u8>> = (0..10)
            .map(|k| format!("98450{k:05}").into_bytes())
            .collect();
        let b = names(&["9845000000", "7000000001", "7000000002"]);
        let mut coins = Random::Seeded(7);
        for keep in [false, true] {
            let mut count = [0u32; 10];
            for _ in 0..10_000 {
                let side = Side::new(&s, &c, &mut coins, keep);
                let place = side.order.iter().position(|&i| i == 0).unwrap();
                count[place] += 1;
            }
            if keep {
                assert_eq!(count[0], 10_000);
            } else {
                assert!(count.iter().all(|&k| (900..=1100).contains(&k)));
            }
        }
        // And the matching really finds it at that place.
        let mut cc = Random::Seeded(3);
        let mut cb = Random::Seeded(4);
        let (gc, _) = both_lists(&s, &c, &b, &mut cc, &mut cb, false);
        assert_eq!(gc, vec![0]);
    }

    #[test]
    fn the_counts_do_not_depend_on_the_overlap() {
        // Lists of 30 and 20 with 0, 5, 10 or 20 shared: every message has
        // the same length, so the bytes say nothing about the overlap.
        let s = small_clock();
        let mut sizes = Vec::new();
        for k in [0, 5, 10, 20] {
            let mut coins = Random::Seeded(k as u64);
            let (c, b, _) = make_lists(30, 20, k, &mut coins);
            let text = |v: &[u64]| -> Vec<Vec<u8>> {
                v.iter().map(|x| x.to_string().into_bytes()).collect()
            };
            let mut cc = Random::Seeded(10);
            let mut cb = Random::Seeded(11);
            let o = both(&s, &text(&c), &text(&b), &mut cc, &mut cb, false)
                .unwrap();
            assert_eq!(o.chitra_shared.len(), k);
            sizes.push(o.messages.map(|m| m.len()));
        }
        assert!(sizes.iter().all(|m| *m == [240, 160, 160, 240]));
    }

    #[test]
    fn bad_bytes_are_an_error_not_a_crash() {
        let s = Setting::tiny();
        assert!(from_bytes(&s, &[0]).is_err());
        assert!(from_bytes(&s, &[23]).is_err());
        assert_eq!(from_bytes(&s, &[4, 18]).unwrap(), vec![n(4), n(18)]);
        let s = small_clock();
        assert!(from_bytes(&s, &[1, 2, 3]).is_err());
    }
}
