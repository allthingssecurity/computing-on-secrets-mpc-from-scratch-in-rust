//! Triples without a dealer: two friends make Beaver triples (chapter 5)
//! between themselves with oblivious transfer, and no Malini.
//!
//! The one product they cannot make alone is "my number times yours".
//! Gilboa's way ("Two Party RSA Key Generation", CRYPTO '99): Ananya
//! holds a, Bhuvan holds y. For each bit i of y, Ananya offers the pair
//! (r_i, r_i + a × 2^i) with a fresh random r_i, and Bhuvan takes the
//! one his bit names. He adds what he took; Ananya keeps -(r_0 + r_1 +
//! ...). The two add up to a × y, one OT per bit of y.
//!
//! A triple: Ananya draws her pieces a_A and b_A of the masks, Bhuvan his
//! a_B and b_B. Then c = (a_A + a_B) × (b_A + b_B) is four tiles: a_A ×
//! b_A (hers), a_B × b_B (his), and the two that mix them, each made
//! with Gilboa's product, once in each direction.

use crate::field::Clock;
use crate::net::Link;
use crate::ot;
use crate::ot_ext::{self, ExtChooser, ExtSender};
use crate::random::Random;
use crate::triples::Triple;

/// How many bits a number on the clock needs: 4 on the 11-hour clock
/// (10 is 1010), 64 on Field64.
pub fn bits(clock: &Clock) -> usize {
    (64 - (clock.hours() - 1).leading_zeros()) as usize
}

/// Ananya's side of a × y: one pair per bit of y, (r_i, r_i + a × 2^i),
/// and her piece of the product, -(r_0 + r_1 + ...).
pub fn offers(
    clock: &Clock,
    a: u64,
    coins: &mut Random,
) -> (Vec<[u64; 2]>, u64) {
    let mut pairs = Vec::new();
    let mut sum = 0;
    let mut a_times = clock.hour(a as u128); // a × 2^i, starting at i = 0
    for _ in 0..bits(clock) {
        let r = coins.below(clock.hours());
        pairs.push([r, clock.add(r, a_times)]);
        sum = clock.add(sum, r);
        a_times = clock.add(a_times, a_times);
    }
    (pairs, clock.sub(0, sum))
}

/// Bhuvan's choices: the bits of y, lowest first.
pub fn choices(clock: &Clock, y: u64) -> Vec<bool> {
    (0..bits(clock)).map(|i| (y >> i) & 1 == 1).collect()
}

/// Bhuvan's piece of a × y: what he took, added up.
pub fn collect(clock: &Clock, took: &[u64]) -> u64 {
    took.iter().fold(0, |s, &v| clock.add(s, v))
}

/// One friend's share of a triple: her own a and b, and c = a × b (her
/// own tile) plus her pieces of the two mixed tiles.
pub fn assemble(clock: &Clock, a: u64, b: u64, mixed: [u64; 2]) -> Triple {
    let c = clock.add(clock.mul(a, b), clock.add(mixed[0], mixed[1]));
    Triple { a, b, c }
}

fn to_bytes(v: u64) -> Vec<u8> {
    v.to_be_bytes().to_vec()
}

fn from_bytes(b: &[u8]) -> u64 {
    u64::from_be_bytes(b.try_into().expect("8 bytes"))
}

/// One direction: this friend offers Gilboa's pairs for her `mine`, the
/// other chooses with the bits of his. Returns her pieces.
fn offer_all(
    link: &mut Link,
    ext: &mut ExtSender,
    clock: &Clock,
    mine: &[u64],
    coins: &mut Random,
) -> Result<Vec<u64>, String> {
    let mut pairs = Vec::new();
    let mut pieces = Vec::new();
    for &a in mine {
        let (p, piece) = offers(clock, a, coins);
        pairs.extend(p.iter().map(|[x, y]| [to_bytes(*x), to_bytes(*y)]));
        pieces.push(piece);
    }
    ot_ext::send(link, ext, &pairs)?;
    Ok(pieces)
}

/// The other direction: this friend chooses with the bits of each of
/// `mine`. Returns his pieces.
fn choose_all(
    link: &mut Link,
    ext: &mut ExtChooser,
    clock: &Clock,
    mine: &[u64],
) -> Result<Vec<u64>, String> {
    let all: Vec<bool> = mine.iter().flat_map(|&y| choices(clock, y)).collect();
    let took = ot_ext::receive(link, ext, &all, 8)?;
    let took: Vec<u64> = took.iter().map(|t| from_bytes(t)).collect();
    Ok(took
        .chunks(bits(clock))
        .map(|t| collect(clock, t))
        .collect())
}

/// `count` triples between two friends over a link. Each draws her own
/// pieces of the masks; Ananya (`first`) offers for her a's while Bhuvan
/// chooses with his b's, then the other way round.
pub fn make(
    link: &mut Link,
    first: bool,
    clock: &Clock,
    count: usize,
    sender: &mut ExtSender,
    chooser: &mut ExtChooser,
    coins: &mut Random,
) -> Result<Vec<Triple>, String> {
    let a: Vec<u64> = (0..count).map(|_| coins.below(clock.hours())).collect();
    let b: Vec<u64> = (0..count).map(|_| coins.below(clock.hours())).collect();
    let (one, two) = if first {
        let one = offer_all(link, sender, clock, &a, coins)?;
        (one, choose_all(link, chooser, clock, &b)?)
    } else {
        let one = choose_all(link, chooser, clock, &b)?;
        (one, offer_all(link, sender, clock, &a, coins)?)
    };
    Ok((0..count)
        .map(|k| assemble(clock, a[k], b[k], [one[k], two[k]]))
        .collect())
}

/// Both friends in one process, for exercises and tests: the mixed tile
/// "my a times your b" for each pair (mine[k], theirs[k]), made with real
/// fast OTs whose seeds are handed over directly instead of by the slow
/// OTs. Returns the offering friend's pieces and the choosing friend's.
pub fn mixed_local(
    clock: &Clock,
    mine: &[u64],
    theirs: &[u64],
    coins: &mut Random,
) -> (Vec<u64>, Vec<u64>) {
    let (mut sender, mut chooser) = ot_ext::local_pair(coins);
    let mut pairs = Vec::new();
    let mut offered = Vec::new();
    for &a in mine {
        let (p, piece) = offers(clock, a, coins);
        pairs.extend(p);
        offered.push(piece);
    }
    let all: Vec<bool> =
        theirs.iter().flat_map(|&y| choices(clock, y)).collect();
    let (t, u) = chooser.grid(&all);
    let q = sender.rows(&u, all.len());
    let both = sender.pads(&q, 8);
    let his = chooser.pads(&t, 8);
    let took: Vec<u64> = (0..all.len())
        .map(|j| {
            let c = all[j] as usize;
            let locked = ot::xor(&to_bytes(pairs[j][c]), &both[j][c]);
            from_bytes(&ot::xor(&locked, &his[j]))
        })
        .collect();
    let chosen = took
        .chunks(bits(clock))
        .map(|t| collect(clock, t))
        .collect();
    (offered, chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_clock() {
        // Section 6.6, by hand: Ananya's 5 times Bhuvan's 6 on the
        // 11-hour clock. 6 is 0110, so he takes r_0, r_1 + 10, r_2 + 9
        // and r_3: with r = 3, 7, 2, 8 that is 3, 6, 0 and 8.
        let c = Clock::new(11).unwrap();
        assert_eq!(bits(&c), 4);
        assert_eq!(choices(&c, 6), [false, true, true, false]);
        let r = [3, 7, 2, 8];
        let pairs: Vec<[u64; 2]> = (0..4)
            .map(|i| [r[i], c.add(r[i], c.mul(5, 1 << i))])
            .collect();
        assert_eq!(pairs, [[3, 8], [7, 6], [2, 0], [8, 4]]);
        let took: Vec<u64> = (0..4).map(|i| pairs[i][(6 >> i) & 1]).collect();
        assert_eq!(took, [3, 6, 0, 8]);
        let his = collect(&c, &took);
        let hers = c.sub(0, 3 + 7 + 2 + 8);
        assert_eq!((his, hers), (6, 2));
        assert_eq!(c.add(his, hers), c.mul(5, 6));
    }

    #[test]
    fn every_product_on_eleven() {
        // Every a and y on the 11-hour clock, fresh r's each time.
        let c = Clock::new(11).unwrap();
        let mut coins = Random::Seeded(11);
        for a in 0..11 {
            for y in 0..11 {
                let (pairs, hers) = offers(&c, a, &mut coins);
                let took: Vec<u64> = choices(&c, y)
                    .iter()
                    .zip(&pairs)
                    .map(|(&bit, p)| p[bit as usize])
                    .collect();
                assert_eq!(c.add(hers, collect(&c, &took)), c.mul(a, y));
            }
        }
    }

    #[test]
    fn triples_on_field64_without_a_link() {
        // 200 triples, the OTs done by handing each the chosen message.
        let f = crate::field::FIELD64;
        assert_eq!(bits(&f), 64);
        let mut coins = Random::Seeded(64);
        let gilboa = |a: u64, y: u64, coins: &mut Random| {
            let (pairs, hers) = offers(&f, a, coins);
            let took: Vec<u64> = choices(&f, y)
                .iter()
                .zip(&pairs)
                .map(|(&bit, p)| p[bit as usize])
                .collect();
            (hers, collect(&f, &took))
        };
        for _ in 0..200 {
            let [aa, ba, ab, bb] = [0; 4].map(|_| coins.below(f.hours()));
            let (one_a, one_b) = gilboa(aa, bb, &mut coins);
            let (two_b, two_a) = gilboa(ab, ba, &mut coins);
            let ta = assemble(&f, aa, ba, [one_a, two_a]);
            let tb = assemble(&f, ab, bb, [one_b, two_b]);
            let (a, b) = (f.add(ta.a, tb.a), f.add(ta.b, tb.b));
            assert_eq!(f.add(ta.c, tb.c), f.mul(a, b));
        }
    }

    #[test]
    fn three_friends_pair_up() {
        // Three friends: each pair makes its two mixed tiles, so each
        // friend's c is her own tile plus her pieces of four mixed ones.
        let f = crate::field::FIELD64;
        let mut coins = Random::Seeded(3);
        for _ in 0..50 {
            let a: Vec<u64> = (0..3).map(|_| coins.below(f.hours())).collect();
            let b: Vec<u64> = (0..3).map(|_| coins.below(f.hours())).collect();
            let mut c: Vec<u64> = (0..3).map(|k| f.mul(a[k], b[k])).collect();
            for i in 0..3 {
                for j in 0..3 {
                    if i == j {
                        continue;
                    }
                    // i offers for her a, j chooses with his b
                    let (pairs, hers) = offers(&f, a[i], &mut coins);
                    let took: Vec<u64> = choices(&f, b[j])
                        .iter()
                        .zip(&pairs)
                        .map(|(&bit, p)| p[bit as usize])
                        .collect();
                    c[i] = f.add(c[i], hers);
                    c[j] = f.add(c[j], collect(&f, &took));
                }
            }
            let sum = |v: &[u64]| v.iter().fold(0, |s, &x| f.add(s, x));
            assert_eq!(sum(&c), f.mul(sum(&a), sum(&b)));
        }
    }
}
