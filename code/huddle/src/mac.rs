//! A stamp on every piece (chapter 11): the MACs of SPDZ, after Damgård,
//! Pastro, Smart and Zakarias, "Multiparty Computation from Somewhat
//! Homomorphic Encryption" (CRYPTO 2012), in the cleaner form of MASCOT
//! (Keller, Orsini and Scholl, CCS 2016): the stamp of x is α × x, with no
//! public offset.
//!
//! A secret number α, the stamp key, is held in pieces and never opened.
//! Every hidden number x is held as two sets of pieces: pieces of x, and
//! pieces of α × x, its stamp. Adding pieces adds stamps. Opening x is
//! checked: each friend works out her check piece, her stamp piece minus
//! her key piece times the opened value; the check pieces of a right
//! opening add up to 0. A friend who reads out a wrong piece would have to
//! fix her stamp piece by α times her change, and she does not know α.
//!
//! The friends seal their check pieces (a SHA-256 fingerprint of the
//! piece and 16 random bytes) before anyone shows one, so nobody can pick
//! hers to cancel the others'. They learn that someone bent the recipe,
//! not who, and stop.
//!
//! For learning: the stamped pieces come from a pretend dealer (Malini), who
//! knows α; real SPDZ makes them with oblivious transfer or encryption.
//! These stamps check sums and products of pieces; they do not make the
//! rest of huddle safe against cheaters.

use crate::field::Clock;
use crate::random::Random;
use crate::share;

/// One friend's half of a stamped number: her piece of x and her piece of
/// its stamp α × x.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stamped {
    pub v: u64,
    pub s: u64,
}

/// The dealer's job for one number: pieces of x and pieces of α × x.
pub fn stamp(
    clock: &Clock,
    x: u64,
    alpha: u64,
    n: usize,
    coins: &mut Random,
) -> Vec<Stamped> {
    let v = share::split(clock, x, n, coins).expect("an hour fits");
    let s = share::split(clock, clock.mul(alpha, x), n, coins)
        .expect("an hour fits");
    v.into_iter()
        .zip(s)
        .map(|(v, s)| Stamped { v, s })
        .collect()
}

/// [x] + [y]: each friend adds her pieces, and her stamp pieces.
pub fn add(clock: &Clock, p: Stamped, q: Stamped) -> Stamped {
    Stamped {
        v: clock.add(p.v, q.v),
        s: clock.add(p.s, q.s),
    }
}

/// [x] - [y], piece by piece and stamp by stamp.
pub fn sub(clock: &Clock, p: Stamped, q: Stamped) -> Stamped {
    Stamped {
        v: clock.sub(p.v, q.v),
        s: clock.sub(p.s, q.s),
    }
}

/// k × [x] for a number k everyone knows.
pub fn times(clock: &Clock, k: u64, p: Stamped) -> Stamped {
    Stamped {
        v: clock.mul(k, p.v),
        s: clock.mul(k, p.s),
    }
}

/// [x] + k for a number k everyone knows. Only the first friend adds k
/// to her piece (or k would be counted n times); every friend adds her
/// key piece times k to her stamp piece, so the stamps grow by α × k.
pub fn add_public(
    clock: &Clock,
    first: bool,
    key: u64,
    p: Stamped,
    k: u64,
) -> Stamped {
    Stamped {
        v: if first { clock.add(p.v, k) } else { p.v },
        s: clock.add(p.s, clock.mul(key, k)),
    }
}

/// Her check piece for an opened value: her stamp piece minus her key
/// piece times what was opened. Added up over the friends, it is
/// α × (x - opened): 0 when the opening was right.
pub fn check_piece(clock: &Clock, p: Stamped, key: u64, opened: u64) -> u64 {
    clock.sub(p.s, clock.mul(key, opened))
}

/// The seal on a check piece: SHA-256 of 16 random bytes and the piece.
/// Sent first; the piece and the bytes follow once every seal is in.
pub fn seal(check: u64, salt: &[u8; 16]) -> [u8; 32] {
    let mut b = salt.to_vec();
    b.extend_from_slice(&check.to_be_bytes());
    veil::sha256::sha256(&b)
}

/// 16 random bytes for a seal.
pub fn salt(coins: &mut Random) -> [u8; 16] {
    let mut s = [0u8; 16];
    s[..8].copy_from_slice(&coins.next_u64().to_be_bytes());
    s[8..].copy_from_slice(&coins.next_u64().to_be_bytes());
    s
}

/// One friend's pieces of a stamped triple: a, b and c = a × b, each
/// with its stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StampedTriple {
    pub a: Stamped,
    pub b: Stamped,
    pub c: Stamped,
}

/// The dealer's triple (chapter 5), every number stamped.
pub fn deal_triple(
    clock: &Clock,
    alpha: u64,
    n: usize,
    coins: &mut Random,
) -> Vec<StampedTriple> {
    let a = coins.below(clock.hours());
    let b = coins.below(clock.hours());
    let c = clock.mul(a, b);
    let (pa, pb, pc) = (
        stamp(clock, a, alpha, n, coins),
        stamp(clock, b, alpha, n, coins),
        stamp(clock, c, alpha, n, coins),
    );
    (0..n)
        .map(|k| StampedTriple {
            a: pa[k],
            b: pb[k],
            c: pc[k],
        })
        .collect()
}

/// Her piece of x × y once d and e are open: chapter 5's tiles,
/// c + d × b + e × a + d × e, stamps and all. The public tile d × e goes
/// into the first friend's piece and, through `add_public`, into every
/// friend's stamp piece.
pub fn product_piece(
    clock: &Clock,
    first: bool,
    key: u64,
    d: u64,
    e: u64,
    t: &StampedTriple,
) -> Stamped {
    let z = add(clock, t.c, times(clock, d, t.b));
    let z = add(clock, z, times(clock, e, t.a));
    add_public(clock, first, key, z, clock.mul(d, e))
}

/// The stamp key α in pieces, and the dealer's whole α (Malini's alone).
pub fn deal_key(
    clock: &Clock,
    n: usize,
    coins: &mut Random,
) -> (u64, Vec<u64>) {
    let alpha = coins.below(clock.hours());
    let pieces = share::split(clock, alpha, n, coins).expect("an hour fits");
    (alpha, pieces)
}

/// Which opening a cheat bends, for the one-table runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    D,
    E,
    Product,
}

/// A friend who adds `add` to the piece she reads out at one opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cheat {
    pub who: usize,
    pub at: Opening,
    pub add: u64,
}

impl Cheat {
    /// The piece friend `k` reads out at `at`, bent if she is the cheat.
    pub fn read(&self, clock: &Clock, at: Opening, k: usize, v: u64) -> u64 {
        if self.at == at && self.who == k {
            clock.add(v, self.add)
        } else {
            v
        }
    }
}

/// Everyone reads out her piece as it is.
pub fn as_is(_: Opening, _: usize, v: u64) -> u64 {
    v
}

/// What a product at one table came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The opened d and e (as read out, bent or not).
    pub d: u64,
    pub e: u64,
    /// The check pieces of d and of e added up: 0 and 0 when right.
    pub check_de: (u64, u64),
    /// The product, if d and e passed and the product was opened.
    pub product: Option<u64>,
    /// The product's check pieces added up, if it was opened.
    pub check_product: Option<u64>,
    /// The answer, only if every check came to 0.
    pub answer: Option<u64>,
}

/// One stamped product x × y at one table, in one process: for tests and
/// the exercises. Malini (seeded by `coins`) stamps x, y and a triple; the
/// friends open d and e and check them before they open the product, and
/// check the product before anyone believes it. `read(at, k, piece)` is
/// what friend k reads out at each opening (`as_is` for everyone who
/// follows the recipe). Seals are left out here (every friend keeps to
/// the order of the recipe), so this checks the stamps alone.
pub fn product_at_one_table(
    clock: &Clock,
    x: u64,
    y: u64,
    n: usize,
    read: &dyn Fn(Opening, usize, u64) -> u64,
    coins: &mut Random,
) -> Outcome {
    let (alpha, key) = deal_key(clock, n, coins);
    let xs = stamp(clock, x, alpha, n, coins);
    let ys = stamp(clock, y, alpha, n, coins);
    let t = deal_triple(clock, alpha, n, coins);
    let dp: Vec<Stamped> = (0..n).map(|k| sub(clock, xs[k], t[k].a)).collect();
    let ep: Vec<Stamped> = (0..n).map(|k| sub(clock, ys[k], t[k].b)).collect();
    let open = |at: Opening, p: &[Stamped]| {
        let said: Vec<u64> = (0..n).map(|k| read(at, k, p[k].v)).collect();
        share::add_up(clock, &said)
    };
    let (d, e) = (open(Opening::D, &dp), open(Opening::E, &ep));
    let check = |p: &[Stamped], opened: u64| {
        let c: Vec<u64> = (0..n)
            .map(|k| check_piece(clock, p[k], key[k], opened))
            .collect();
        share::add_up(clock, &c)
    };
    let check_de = (check(&dp, d), check(&ep, e));
    let mut out = Outcome {
        d,
        e,
        check_de,
        product: None,
        check_product: None,
        answer: None,
    };
    if check_de != (0, 0) {
        return out;
    }
    let zp: Vec<Stamped> = (0..n)
        .map(|k| product_piece(clock, k == 0, key[k], d, e, &t[k]))
        .collect();
    let z = open(Opening::Product, &zp);
    let cz = check(&zp, z);
    out.product = Some(z);
    out.check_product = Some(cz);
    out.answer = (cz == 0).then_some(z);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;

    fn eleven() -> Clock {
        Clock::new(11).unwrap()
    }

    fn st(v: u64, s: u64) -> Stamped {
        Stamped { v, s }
    }

    #[test]
    fn tiny_clock() {
        // Section 11.3 by hand on the 11-hour clock: α = 4 as the pieces
        // 7, 9 and 10 (Ananya, Bhuvan, Lalit); x = 3 and y = 5.
        let c = eleven();
        let key = [7, 9, 10];
        assert_eq!(share::add_up(&c, &key), 4);
        let x = [st(7, 3), st(5, 1), st(2, 8)];
        let y = [st(2, 5), st(1, 3), st(2, 1)];
        let sum: Vec<Stamped> = (0..3).map(|k| add(&c, x[k], y[k])).collect();
        assert_eq!(sum, vec![st(9, 8), st(6, 4), st(4, 9)]);
        let vs: Vec<u64> = sum.iter().map(|p| p.v).collect();
        let ss: Vec<u64> = sum.iter().map(|p| p.s).collect();
        assert_eq!(share::add_up(&c, &vs), 8);
        assert_eq!(share::add_up(&c, &ss), c.mul(4, 8));
        // Read out right: check pieces 7, 9, 6, adding up to 0.
        let ok: Vec<u64> =
            (0..3).map(|k| check_piece(&c, sum[k], key[k], 8)).collect();
        assert_eq!(ok, vec![7, 9, 6]);
        assert_eq!(share::add_up(&c, &ok), 0);
        // Lalit adds 2 to his 4: 10 is opened, and the check is 4 + 2 + 8.
        let bent: Vec<u64> = (0..3)
            .map(|k| check_piece(&c, sum[k], key[k], 10))
            .collect();
        assert_eq!(bent, vec![4, 2, 8]);
        assert_eq!(share::add_up(&c, &bent), 3);
        // Had Lalit heard 4 and 2 first, 5 would have cancelled them.
        assert_eq!(share::add_up(&c, &[4, 2, 5]), 0);
    }

    #[test]
    fn tiny_product() {
        // Section 11.5: chapter 5's 3 × 4 with a = 5, b = 2, c = 10, and
        // α = 4, worked on whole numbers (pieces add up to these).
        let c = eleven();
        let alpha = 4;
        let s = |v: u64| c.mul(alpha, v);
        assert_eq!([s(3), s(4), s(5), s(2), s(10)], [1, 5, 9, 8, 7]);
        let (d, e) = (c.sub(3, 5), c.sub(4, 2));
        assert_eq!((d, e), (9, 2));
        assert_eq!(c.sub(s(3), s(5)), 3); // the stamp of d
        assert_eq!(c.sub(3, c.mul(alpha, 9)), 0); // d checked: 0
        assert_eq!(c.sub(3, c.mul(alpha, 10)), 7); // Lalit's +1: caught
        // Unchecked, Lalit's +1 on d moves the product by y = 4: 1 to 5.
        let z = |d: u64| {
            let t = c.add(c.add(10, c.mul(d, 2)), c.mul(e, 5));
            c.add(t, c.mul(d, e))
        };
        assert_eq!((z(9), z(10)), (1, 5));
        // The product's stamp: 7 + 9 × 8 + 2 × 9 + 4 × 9 × 2 = 169 = 4.
        let zs = c.add(c.add(7, c.mul(9, 8)), c.mul(2, 9));
        assert_eq!(c.add(zs, c.mul(alpha, c.mul(9, 2))), s(1));
    }

    #[test]
    fn one_key_in_eleven_lets_a_cheat_through() {
        // For every change δ Lalit makes to a piece he reads out, and every
        // fix f he adds to his check piece, the check passes for exactly
        // one stamp key α of the eleven: the one with α × δ = f.
        let c = eleven();
        for delta in 1..11 {
            for fix in 0..11 {
                let pass = (0..11)
                    .filter(|&alpha| c.sub(fix, c.mul(alpha, delta)) == 0)
                    .count();
                assert_eq!(pass, 1);
            }
        }
    }

    #[test]
    fn right_products_pass_on_field64() {
        let f = FIELD64;
        let mut coins = Random::Seeded(20261211);
        for _ in 0..300 {
            let (x, y) = (coins.below(f.hours()), coins.below(f.hours()));
            let n = 2 + (coins.below(4) as usize);
            let o = product_at_one_table(&f, x, y, n, &as_is, &mut coins);
            assert_eq!(o.check_de, (0, 0));
            assert_eq!(o.answer, Some(f.mul(x, y)));
        }
    }

    #[test]
    fn every_bent_piece_is_caught_on_field64() {
        // 3,000 random cheats: any friend, any of the three openings, any
        // change but 0. Each is caught; the answer is never announced.
        let f = FIELD64;
        let mut coins = Random::Seeded(20261212);
        let at = [Opening::D, Opening::E, Opening::Product];
        for _ in 0..3000 {
            let (x, y) = (coins.below(f.hours()), coins.below(f.hours()));
            let n = 2 + (coins.below(4) as usize);
            let cheat = Cheat {
                who: coins.below(n as u64) as usize,
                at: at[coins.below(3) as usize],
                add: 1 + coins.below(f.hours() - 1),
            };
            let read = |at, k, v| cheat.read(&f, at, k, v);
            let o = product_at_one_table(&f, x, y, n, &read, &mut coins);
            assert_eq!(o.answer, None);
            let caught =
                o.check_de != (0, 0) || o.check_product.is_some_and(|z| z != 0);
            assert!(caught);
        }
    }

    #[test]
    fn a_changed_check_piece_breaks_its_seal() {
        let mut coins = Random::Seeded(7);
        let s = salt(&mut coins);
        assert_eq!(seal(6, &s), seal(6, &s));
        assert_ne!(seal(6, &s), seal(5, &s));
        assert_ne!(seal(6, &s), seal(6, &salt(&mut coins)));
    }

    #[test]
    fn a_public_number_moves_the_stamp_by_alpha_times_it() {
        let f = FIELD64;
        let mut coins = Random::Seeded(3);
        let (alpha, key) = deal_key(&f, 4, &mut coins);
        let xs = stamp(&f, 97, alpha, 4, &mut coins);
        let moved: Vec<Stamped> = (0..4)
            .map(|k| add_public(&f, k == 0, key[k], xs[k], 5))
            .collect();
        let v: Vec<u64> = moved.iter().map(|p| p.v).collect();
        let s: Vec<u64> = moved.iter().map(|p| p.s).collect();
        assert_eq!(share::add_up(&f, &v), 102);
        assert_eq!(share::add_up(&f, &s), f.mul(alpha, 102));
    }
}
