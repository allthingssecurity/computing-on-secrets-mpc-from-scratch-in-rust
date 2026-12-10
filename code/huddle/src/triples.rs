//! Multiplying pieces with a prepared triple (Beaver, 1991).
//!
//! The friends hold x and y in pieces and want x × y in pieces, without
//! anyone seeing x or y. The day before, a dealer (Malini) draws two random
//! masks a and b, works out c = a × b, and hands each friend one piece of
//! each: her share of the triple. On the night the friends open only the
//! disguised numbers d = x - a and e = y - b, which say nothing, because a
//! and b are fresh random hours. Then the school rectangle does the rest:
//!
//!   x × y = (d + a) × (e + b) = d × e + d × b + e × a + a × b
//!
//! d × e is public, d × b and e × a each friend makes from her own pieces
//! and the public d and e, and a × b is c, prepared the day before.
//!
//! Each triple is used once, ever: two numbers disguised with the same a
//! give away their difference (`reused_triple_gives_the_difference`).
//! The pieces here are chapter 3's additive pieces.

use crate::field::Clock;
use crate::random::Random;
use crate::share;

/// One friend's share of a triple: her pieces of a, b and c = a × b.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triple {
    pub a: u64,
    pub b: u64,
    pub c: u64,
}

/// What the dealer made: the whole masks and product, which only she
/// ever sees, and one share of them for each of `n` friends.
pub struct Dealt {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub shares: Vec<Triple>,
}

/// The dealer's job, done the day before: two random masks, their
/// product, and each of the three written as `n` pieces (chapter 3).
pub fn deal(clock: &Clock, n: usize, coins: &mut Random) -> Dealt {
    let a = coins.below(clock.hours());
    let b = coins.below(clock.hours());
    let c = clock.mul(a, b);
    let split = |v: u64, coins: &mut Random| {
        share::split(clock, v, n, coins).expect("an hour fits its clock")
    };
    let (pa, pb, pc) = (split(a, coins), split(b, coins), split(c, coins));
    let shares = (0..n)
        .map(|k| Triple {
            a: pa[k],
            b: pb[k],
            c: pc[k],
        })
        .collect();
    Dealt { a, b, c, shares }
}

/// Step 1 on the night: a friend's pieces of the disguised numbers,
/// d = x - a and e = y - b, from her pieces of x, y, a and b. She reads
/// them out; added up, they open d and e.
pub fn disguise(clock: &Clock, x: u64, y: u64, t: &Triple) -> (u64, u64) {
    (clock.sub(x, t.a), clock.sub(y, t.b))
}

/// Step 2: once d and e are open, her piece of x × y. Three tiles of
/// the rectangle come from her own pieces: d × (her b), e × (her a) and
/// (her c). The fourth tile, d × e, is public, and only the first
/// friend adds it, so that it is counted once in the sum.
pub fn product_piece(
    clock: &Clock,
    first: bool,
    d: u64,
    e: u64,
    t: &Triple,
) -> u64 {
    let mut z = t.c;
    z = clock.add(z, clock.mul(d, t.b));
    z = clock.add(z, clock.mul(e, t.a));
    if first {
        z = clock.add(z, clock.mul(d, e));
    }
    z
}

/// The whole product on one machine, for tests and the exercises: each
/// friend's pieces of x and y, and one share of a triple each. Returns
/// the opened d and e and the friends' pieces of x × y.
pub fn multiply(
    clock: &Clock,
    xs: &[u64],
    ys: &[u64],
    triple: &[Triple],
) -> (u64, u64, Vec<u64>) {
    let masked: Vec<(u64, u64)> = (0..xs.len())
        .map(|k| disguise(clock, xs[k], ys[k], &triple[k]))
        .collect();
    let d =
        share::add_up(clock, &masked.iter().map(|m| m.0).collect::<Vec<_>>());
    let e =
        share::add_up(clock, &masked.iter().map(|m| m.1).collect::<Vec<_>>());
    let z = (0..xs.len())
        .map(|k| product_piece(clock, k == 0, d, e, &triple[k]))
        .collect();
    (d, e, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;
    use crate::share::add_up;

    fn eleven() -> Clock {
        Clock::new(11).unwrap()
    }

    #[test]
    fn tiny_clock() {
        // Section 5.3 by hand: 3 × 4 on the 11-hour clock, with Malini's
        // masks a = 5 and b = 2, and c = 10. Pieces in the order A, B, C,
        // the ones `huddle triples 3 4 --clock 11 --seed 350` makes.
        let c = eleven();
        let xs = [9, 10, 6]; // 3: 9 + 10 + 6 = 25, which is 3
        let ys = [1, 7, 7]; // 4: 1 + 7 + 7 = 15, which is 4
        let triple = [
            Triple { a: 8, b: 9, c: 8 },
            Triple { a: 7, b: 1, c: 9 },
            Triple { a: 1, b: 3, c: 4 },
        ];
        assert_eq!(add_up(&c, &triple.map(|t| t.a)), 5);
        assert_eq!(add_up(&c, &triple.map(|t| t.b)), 2);
        assert_eq!(add_up(&c, &triple.map(|t| t.c)), 10);
        let masked = [0, 1, 2].map(|k| disguise(&c, xs[k], ys[k], &triple[k]));
        assert_eq!(masked, [(1, 3), (3, 6), (5, 4)]);
        let (d, e, z) = multiply(&c, &xs, &ys, &triple);
        assert_eq!((d, e), (9, 2));
        assert_eq!(z, [2, 10, 0]);
        assert_eq!(add_up(&c, &z), 1); // 3 × 4 = 12, which is 1
    }

    #[test]
    fn every_case_on_eleven() {
        // Every x, y and every pair of masks on the 11-hour clock, with
        // fresh pieces each time: 11^4 = 14,641 products, all right.
        let c = eleven();
        let mut coins = Random::Seeded(20261210);
        let mut count = 0;
        for x in 0..11 {
            for y in 0..11 {
                for a in 0..11 {
                    for b in 0..11 {
                        let s = |v, coins: &mut Random| {
                            share::split(&c, v, 3, coins).unwrap()
                        };
                        let (xs, ys) = (s(x, &mut coins), s(y, &mut coins));
                        let (pa, pb) = (s(a, &mut coins), s(b, &mut coins));
                        let pc = s(c.mul(a, b), &mut coins);
                        let t: Vec<Triple> = (0..3)
                            .map(|k| Triple {
                                a: pa[k],
                                b: pb[k],
                                c: pc[k],
                            })
                            .collect();
                        let (d, e, z) = multiply(&c, &xs, &ys, &t);
                        assert_eq!((d, e), (c.sub(x, a), c.sub(y, b)));
                        assert_eq!(add_up(&c, &z), c.mul(x, y));
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 14_641);
    }

    #[test]
    fn opened_numbers_say_nothing() {
        // Chitra's question about d and e: for every x and y on the
        // 11-hour clock, the 121 equally likely pairs of masks (a, b)
        // open every pair (d, e) exactly once. Whatever x and y are,
        // the opened pair is any pair, 1 time in 121.
        let c = eleven();
        for x in 0..11 {
            for y in 0..11 {
                let mut seen = vec![0u32; 121];
                for a in 0..11 {
                    for b in 0..11 {
                        let (d, e) = (c.sub(x, a), c.sub(y, b));
                        seen[(d * 11 + e) as usize] += 1;
                    }
                }
                assert!(seen.iter().all(|&k| k == 1));
            }
        }
    }

    #[test]
    fn reused_triple_gives_the_difference() {
        // Bhuvan's shortcut: Malini's mask a = 5 used twice, for 3 and for
        // 7. Chitra hears d = 9 and then d = 2; 9 - 2 = 7, which is
        // 3 - 7 on the 11-hour clock. The mask has dropped out.
        let c = eleven();
        let (d1, d2) = (c.sub(3, 5), c.sub(7, 5));
        assert_eq!((d1, d2), (9, 2));
        assert_eq!(c.sub(d1, d2), c.sub(3, 7));
        // And for every mask and every pair of numbers, the same.
        for a in 0..11 {
            for x in 0..11 {
                for x2 in 0..11 {
                    let gap = c.sub(c.sub(x, a), c.sub(x2, a));
                    assert_eq!(gap, c.sub(x, x2));
                }
            }
        }
    }

    #[test]
    fn products_on_field64() {
        // A thousand products on Field64, the edge hours first, each with
        // a triple dealt for it: every one equals x × y on the clock.
        let f = FIELD64;
        let p = f.hours();
        let mut coins = Random::Seeded(20261210);
        let edges = [0, 1, 2, p - 1, 1 << 32, 1 << 63];
        let mut pairs: Vec<(u64, u64)> = Vec::new();
        for &x in &edges {
            pairs.extend(edges.iter().map(|&y| (x, y)));
        }
        for _ in 0..1000 {
            pairs.push((coins.below(p), coins.below(p)));
        }
        for (x, y) in pairs {
            let xs = share::split(&f, x, 3, &mut coins).unwrap();
            let ys = share::split(&f, y, 3, &mut coins).unwrap();
            let dealt = deal(&f, 3, &mut coins);
            assert_eq!(dealt.c, f.mul(dealt.a, dealt.b));
            let (_, _, z) = multiply(&f, &xs, &ys, &dealt.shares);
            assert_eq!(add_up(&f, &z), f.mul(x, y));
        }
    }

    #[test]
    fn a_dealt_triple_adds_up() {
        // Malini's pieces add up to her a, b and c, and c = a × b.
        let mut coins = Random::Seeded(20261210);
        for n in 2..=10 {
            let t = deal(&FIELD64, n, &mut coins);
            assert_eq!(t.shares.len(), n);
            let sum = |g: fn(&Triple) -> u64| {
                add_up(&FIELD64, &t.shares.iter().map(g).collect::<Vec<_>>())
            };
            assert_eq!(sum(|s| s.a), t.a);
            assert_eq!(sum(|s| s.b), t.b);
            assert_eq!(sum(|s| s.c), t.c);
            assert_eq!(t.c, FIELD64.mul(t.a, t.b));
        }
    }
}
