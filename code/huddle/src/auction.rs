//! Chapter 14: a double auction on Shamir pieces, rebuilt in the shape of
//! the Danish sugar-beet auction of January 2008 (Bogetoft and others,
//! "Secure Multiparty Computation Goes Live", Financial Cryptography 2009).
//!
//! Each bidder says, at every price level, how much she would buy and how
//! much she would sell. Three servers hold every amount as a point on a
//! line (chapter 4), add them up for free, and find the clearing level by
//! binary search: about 12 comparisons for 4,000 levels, each opened as
//! one yes or no. A comparison opens the hidden difference under a big
//! random mask and finds one borrow with chapter 7's judge, one product
//! per bit, using triples Malini dealt as Shamir pieces (chapter 5).
//!
//! For learning: not constant-time, not audited, safe only against
//! servers that follow the recipe, and never for real bids.

use crate::field::FIELD64;
use crate::random::Random;

/// Price levels in the 2008 auction: "a set of 4000 possible values for
/// the price" (section 5 of the paper).
pub const LEVELS: usize = 4000;
/// Bidders in the 2008 auction: "A total of 1229 bidders" (section 5).
pub const BIDDERS: usize = 1229;
/// Bits a difference of demand and supply may have: the paper's l = 32.
pub const L: u32 = 32;
/// Extra random bits in each mask, so the opened number hides the
/// difference (the paper's kappa). Field64 has room for 30: a difference
/// below 2^33 plus a mask below 2^63 stays below p.
pub const KAPPA: u32 = 30;
/// The largest amount one bidder may name at one level: 4,000 bidders at
/// this much still add up to less than 2^32.
pub const MAX_AMOUNT: u64 = 1_000_000;

/// One bidder's sealed bid: at every price level (lowest price first),
/// how much she would buy and how much she would sell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bid {
    pub buy: Vec<u64>,
    pub sell: Vec<u64>,
}

/// The rules every bid must follow: buying wants fall as the price rises,
/// selling offers grow, and every amount is small enough to add up.
pub fn check_bid(b: &Bid, levels: usize) -> Result<(), String> {
    if b.buy.len() != levels || b.sell.len() != levels {
        return Err(format!("a bid needs {levels} levels to buy and sell"));
    }
    if b.buy.iter().chain(&b.sell).any(|&q| q > MAX_AMOUNT) {
        return Err(format!("an amount above {MAX_AMOUNT}"));
    }
    if b.buy.windows(2).any(|w| w[1] > w[0]) {
        return Err("a buy row that grows as the price rises".into());
    }
    if b.sell.windows(2).any(|w| w[1] < w[0]) {
        return Err("a sell row that shrinks as the price rises".into());
    }
    Ok(())
}

/// Demand and supply at every level: everyone's buy rows and sell rows
/// added up, in the clear. This is what Malini would compute.
pub fn totals(bids: &[Bid], levels: usize) -> (Vec<u64>, Vec<u64>) {
    let mut d = vec![0; levels];
    let mut s = vec![0; levels];
    for b in bids {
        for j in 0..levels {
            d[j] += b.buy[j];
            s[j] += b.sell[j];
        }
    }
    (d, s)
}

/// What a search found: the clearing level (the highest level where
/// demand is at least supply; None if there is none) and every question
/// asked on the way, with its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub level: Option<usize>,
    pub asked: Vec<(usize, bool)>,
}

/// Binary search for the highest level whose answer is yes, given that
/// the yeses come first and the noes after (demand falls and supply grows
/// as the price rises). `ask(j)` answers "is demand at least supply at
/// level j?". Levels are counted from 0 here; the book counts from 1.
pub fn search<E>(
    levels: usize,
    mut ask: impl FnMut(usize) -> Result<bool, E>,
) -> Result<Search, E> {
    // Everything at or below `yes` is a yes, at or above `no` a no;
    // -1 and `levels` stand just outside the table.
    let (mut yes, mut no) = (-1i64, levels as i64);
    let mut asked = Vec::new();
    while no - yes > 1 {
        let mid = (yes + no).div_euclid(2);
        let answer = ask(mid as usize)?;
        asked.push((mid as usize, answer));
        if answer {
            yes = mid;
        } else {
            no = mid;
        }
    }
    let level = (yes >= 0).then_some(yes as usize);
    Ok(Search { level, asked })
}

/// The plain auction, with every bid in view: the answer huddle's
/// servers must reach without seeing any.
pub fn clear_plain(bids: &[Bid], levels: usize) -> Search {
    let (d, s) = totals(bids, levels);
    search(levels, |j| Ok::<bool, ()>(d[j] >= s[j])).expect("no errors")
}

/// The most comparisons a search over `levels` levels can need: the
/// number of halvings that bring levels + 1 gaps down to 1. 12 for 4,000.
pub fn max_comparisons(levels: usize) -> usize {
    let mut k = 0;
    while (1usize << k) < levels + 1 {
        k += 1;
    }
    k
}

/// Synthetic bids for a rebuilt auction (the real ones were never
/// published): about two in five bidders buy, two in five sell, one in
/// five both. A buyer wants an amount up to a price, and half again up
/// to a lower one; a seller offers an amount from a price upwards.
pub fn synthetic(
    bidders: usize,
    levels: usize,
    coins: &mut Random,
) -> Vec<Bid> {
    let lv = levels as u64;
    (0..bidders)
        .map(|_| {
            let mut b = Bid {
                buy: vec![0; levels],
                sell: vec![0; levels],
            };
            let kind = coins.below(5);
            if kind < 2 || kind == 4 {
                let q = 1 + coins.below(60);
                let span = (3 * lv / 4).max(1);
                let top = (lv / 4 + coins.below(span)) as usize;
                let low = coins.below(top as u64 + 1) as usize;
                for (j, x) in b.buy.iter_mut().enumerate().take(top + 1) {
                    *x = q + if j <= low { q / 2 } else { 0 };
                }
            }
            if kind >= 2 {
                let q = 1 + coins.below(60);
                let from = coins.below((3 * lv / 4).max(1)) as usize;
                b.sell[from..].iter_mut().for_each(|x| *x = q);
            }
            b
        })
        .collect()
}

// ---------------------------------------------------------------------
// Pieces on a line, Field64, any 2 of 3 (chapter 4).

/// Field64's hours.
pub const P: u64 = 0xffff_ffff_0000_0001;

/// a + b on Field64 without the u128 remainder: the hot loop splits
/// about 10 million amounts, and a sum of two hours is below 2p.
pub fn add(a: u64, b: u64) -> u64 {
    let (s, over) = a.overflowing_add(b);
    if over || s >= P { s.wrapping_sub(P) } else { s }
}

/// a - b on Field64.
pub fn sub(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a.wrapping_sub(b).wrapping_add(P)
    }
}

/// a × b on Field64.
pub fn mul(a: u64, b: u64) -> u64 {
    FIELD64.mul(a, b)
}

/// The three servers' points of `v` on a fresh line v + m x: at x = 1,
/// 2 and 3, each one slope further up (chapter 4).
pub fn split3(v: u64, coins: &mut Random) -> [u64; 3] {
    let m = coins.below(P);
    let a = add(v, m);
    let b = add(a, m);
    [a, b, add(b, m)]
}

/// Reads the wall from the points that came: any two finish (chapter 4's
/// weights); a third must lie on the same line, or something is wrong.
pub fn wall(points: &[(u64, u64)]) -> Result<u64, String> {
    if points.len() < 2 {
        return Err(format!(
            "{} point(s) of a line, and any 2 are needed",
            points.len()
        ));
    }
    let f = FIELD64;
    let w = crate::shamir::weights(&f, &[points[0].0, points[1].0])
        .map_err(|e| e.to_string())?;
    let v = add(mul(w[0], points[0].1), mul(w[1], points[1].1));
    for &(x, y) in &points[2..] {
        // The line through the first two, at the third's x.
        let climb = f
            .div(sub(points[1].1, points[0].1), sub(points[1].0, points[0].0))
            .ok_or("two points at the same x")?;
        let at = add(points[0].1, mul(climb, sub(x, points[0].0)));
        if at != y {
            return Err(format!("the point at x = {x} is off the line"));
        }
    }
    Ok(v)
}

// ---------------------------------------------------------------------
// What Malini deals, the day before: for each comparison, a mask r with its
// low L + 1 bits in pieces, r itself in pieces, and L triples.

/// One server's pieces for one comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dealt {
    /// Pieces of the mask's bits r_0 ... r_L, each 0 or 1.
    pub bits: Vec<u64>,
    /// A piece of the whole mask r = bits + 2^(L+1) × a random top part.
    pub r: u64,
    /// L triples (a, b, c = a × b), as in chapter 5, on lines.
    pub triples: Vec<[u64; 3]>,
}

/// Malini's dealing for `k` comparisons: what each of the three servers
/// gets. She knows every mask; nobody else does.
pub fn deal(k: usize, coins: &mut Random) -> [Vec<Dealt>; 3] {
    let mut out: [Vec<Dealt>; 3] = Default::default();
    for _ in 0..k {
        let bits: Vec<u64> = (0..=L).map(|_| coins.below(2)).collect();
        let low = bits.iter().rev().fold(0, |v, &b| 2 * v + b);
        let r = low + (coins.below(1 << KAPPA) << (L + 1));
        let bit_pieces: Vec<[u64; 3]> =
            bits.iter().map(|&b| split3(b, coins)).collect();
        let r_pieces = split3(r, coins);
        let triples: Vec<[[u64; 3]; 3]> = (0..L)
            .map(|_| {
                let (a, b) = (coins.below(P), coins.below(P));
                let (a3, b3) = (split3(a, coins), split3(b, coins));
                let c3 = split3(mul(a, b), coins);
                [a3, b3, c3]
            })
            .collect();
        for (s, dealt) in out.iter_mut().enumerate() {
            dealt.push(Dealt {
                bits: bit_pieces.iter().map(|p| p[s]).collect(),
                r: r_pieces[s],
                triples: triples
                    .iter()
                    .map(|t| [t[0][s], t[1][s], t[2][s]])
                    .collect(),
            });
        }
    }
    out
}

/// Dealt pieces as bytes: per comparison, L + 1 bits, r, then L triples.
pub fn dealt_bytes(d: &[Dealt]) -> Vec<u8> {
    let mut b = Vec::new();
    for one in d {
        let tr = one.triples.iter().flatten();
        for v in one.bits.iter().chain([&one.r]).chain(tr) {
            b.extend_from_slice(&v.to_be_bytes());
        }
    }
    b
}

/// The other way; says what is wrong with bytes that do not fit.
pub fn dealt_from(b: &[u8]) -> Result<Vec<Dealt>, String> {
    let each = (L as usize + 2 + 3 * L as usize) * 8;
    if b.is_empty() || !b.len().is_multiple_of(each) {
        return Err(format!("Malini's pieces: {} bytes", b.len()));
    }
    let v = hours(b);
    let n = L as usize;
    Ok(v.chunks(each / 8)
        .map(|c| Dealt {
            bits: c[..=n].to_vec(),
            r: c[n + 1],
            triples: c[n + 2..].chunks(3).map(|t| [t[0], t[1], t[2]]).collect(),
        })
        .collect())
}

/// Bytes, 8 to an hour, biggest byte first.
pub fn hours(b: &[u8]) -> Vec<u64> {
    b.chunks(8)
        .map(|c| {
            let mut w = [0u8; 8];
            w[8 - c.len()..].copy_from_slice(c);
            u64::from_be_bytes(w)
        })
        .collect()
}

/// Hours as bytes.
pub fn bytes(v: &[u64]) -> Vec<u8> {
    v.iter().flat_map(|h| h.to_be_bytes()).collect()
}

// ---------------------------------------------------------------------
// The servers' side: openings over some network, products, comparisons.

/// What a server needs from the network: one round, in which it sends
/// its points of some hidden numbers to the other servers and gets
/// theirs. A server that has died sends nothing (None).
pub trait Net {
    /// 0, 1 or 2: Ananya, Bhuvan or Chitra, at x = 1, 2, 3.
    fn me(&self) -> usize;
    fn round(
        &mut self,
        what: &str,
        mine: &[u64],
    ) -> Result<[Option<Vec<u64>>; 3], String>;
}

/// Opens hidden numbers: everyone reads out her points, and each number
/// is read off its line from any two of them.
pub fn open<N: Net>(
    net: &mut N,
    what: &str,
    mine: &[u64],
) -> Result<Vec<u64>, String> {
    let mut got = net.round(what, mine)?;
    got[net.me()] = Some(mine.to_vec());
    (0..mine.len())
        .map(|i| {
            let pts: Vec<(u64, u64)> = got
                .iter()
                .enumerate()
                .filter_map(|(s, g)| g.as_ref().map(|v| (s as u64 + 1, v[i])))
                .collect();
            wall(&pts).map_err(|e| format!("opening {what}: {e}"))
        })
        .collect()
}

/// Products [x × y] for several pairs at once, in one round, with
/// chapter 5's triples on lines: open d = x - a and e = y - b, then
/// c + d × b + e × a + d × e. On lines every server adds d × e.
pub fn products<N: Net>(
    net: &mut N,
    pairs: &[(u64, u64)],
    ts: &[[u64; 3]],
) -> Result<Vec<u64>, String> {
    let mut de: Vec<u64> =
        pairs.iter().zip(ts).map(|(p, t)| sub(p.0, t[0])).collect();
    de.extend(pairs.iter().zip(ts).map(|(p, t)| sub(p.1, t[1])));
    let opened = open(net, "d and e", &de)?;
    let (d, e) = opened.split_at(pairs.len());
    Ok(ts[..pairs.len()]
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let z = add(t[2], add(mul(d[i], t[1]), mul(e[i], t[0])));
            add(z, mul(d[i], e[i]))
        })
        .collect())
}

/// What one comparison showed a server, for the book's ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    /// The opened c = u + r: the difference under its mask.
    pub c: u64,
    /// The answer, opened: is demand at least supply?
    pub yes: bool,
    pub rounds: usize,
}

/// Is the hidden z = demand - supply at least 0? `z` is this server's
/// point. The difference fits in L bits either way, so u = z + 2^L is
/// between 0 and 2^(L+1) - 1, and demand >= supply exactly when u holds
/// the 2^L note: when bit L of u is 1.
pub fn compare<N: Net>(
    net: &mut N,
    z: u64,
    m: &Dealt,
) -> Result<Compared, String> {
    let u = add(z, 1 << L);
    // Open u under the mask r: chapter 5's disguise, with a mask 2^30
    // times bigger than anything u can be.
    let c = open(net, "c = u + r", &[add(u, m.r)])?[0];
    // u = c - r. Bit L of a subtraction is c's bit, minus r's bit, minus
    // the borrow from below, on the 2-hour clock. The borrow is chapter
    // 7's judge: are r's last L bits bigger than c's? Walk up the bits.
    let bit = |i: u32| (c >> i) & 1;
    let mut note = if bit(0) == 0 { m.bits[0] } else { 0 };
    for i in 1..L {
        let r_i = m.bits[i as usize];
        let both =
            products(net, &[(note, r_i)], &m.triples[i as usize - 1..])?[0];
        note = if bit(i) == 0 {
            // note OR r_i: note + r_i - note × r_i
            sub(add(note, r_i), both)
        } else {
            // note AND r_i
            both
        };
    }
    // r_L XOR borrow = r_L + borrow - 2 × r_L × borrow.
    let r_l = m.bits[L as usize];
    let both = products(net, &[(r_l, note)], &m.triples[L as usize - 1..])?[0];
    let t = sub(add(r_l, note), add(both, both));
    // XOR with c's public bit L: 1 - t if it is 1.
    let answer = if bit(L) == 1 { sub(1, t) } else { t };
    let yes = open(net, "the answer", &[answer])?[0];
    if yes > 1 {
        return Err(format!("a comparison opened {yes}, not 0 or 1"));
    }
    Ok(Compared {
        c,
        yes: yes == 1,
        rounds: L as usize + 2,
    })
}

/// One server's whole search: the differences' points at every level,
/// Malini's pieces, and a network. `dies_after` stops this server (its
/// laptop dies) after that many comparisons.
pub fn serve<N: Net>(
    net: &mut N,
    z: &[u64],
    dealt: &[Dealt],
    mut seen: impl FnMut(usize, &Compared),
) -> Result<Search, String> {
    let mut k = 0;
    search(z.len(), |j| {
        let m = dealt.get(k).ok_or("Malini dealt too few masks")?;
        let got = compare(net, z[j], m)?;
        seen(j, &got);
        k += 1;
        Ok(got.yes)
    })
}

/// Each server's points of demand - supply at every level, from its
/// points of every bid: adding is free (chapter 4).
pub fn differences(rows: &[(Vec<u64>, Vec<u64>)], levels: usize) -> Vec<u64> {
    let mut z = vec![0; levels];
    for (buy, sell) in rows {
        for j in 0..levels {
            z[j] = sub(add(z[j], buy[j]), sell[j]);
        }
    }
    z
}

/// Every bid as the three servers' points: rows[s][i] is server s's
/// (buy, sell) points of bidder i's bid.
pub type Rows = Vec<(Vec<u64>, Vec<u64>)>;

pub fn split_bids(bids: &[Bid], coins: &mut Random) -> [Rows; 3] {
    let mut out: [Rows; 3] = Default::default();
    for b in bids {
        let mut rows: [(Vec<u64>, Vec<u64>); 3] = Default::default();
        for (q, sell) in b
            .buy
            .iter()
            .map(|&q| (q, false))
            .chain(b.sell.iter().map(|&q| (q, true)))
        {
            let p = split3(q, coins);
            for s in 0..3 {
                if sell {
                    rows[s].1.push(p[s]);
                } else {
                    rows[s].0.push(p[s]);
                }
            }
        }
        for (s, r) in rows.into_iter().enumerate() {
            out[s].push(r);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread;

    /// Three servers in three threads, joined by channels. A server whose
    /// thread ends drops its senders, and the others see it as dead.
    struct ChanNet {
        me: usize,
        to: Vec<Option<Sender<Vec<u64>>>>,
        from: Vec<Option<Receiver<Vec<u64>>>>,
    }

    impl Net for ChanNet {
        fn me(&self) -> usize {
            self.me
        }
        fn round(
            &mut self,
            _what: &str,
            mine: &[u64],
        ) -> Result<[Option<Vec<u64>>; 3], String> {
            for t in self.to.iter_mut() {
                if let Some(s) = t
                    && s.send(mine.to_vec()).is_err()
                {
                    *t = None;
                }
            }
            let mut got: [Option<Vec<u64>>; 3] = Default::default();
            for (j, f) in self.from.iter_mut().enumerate() {
                if let Some(r) = f {
                    match r.recv() {
                        Ok(v) => got[j] = Some(v),
                        Err(_) => *f = None,
                    }
                }
            }
            Ok(got)
        }
    }

    fn nets() -> Vec<ChanNet> {
        let mut nets: Vec<ChanNet> = (0..3)
            .map(|me| ChanNet {
                me,
                to: vec![None, None, None],
                from: vec![None, None, None],
            })
            .collect();
        for i in 0..3 {
            for j in 0..3 {
                if i != j {
                    let (s, r) = channel();
                    nets[i].to[j] = Some(s);
                    nets[j].from[i] = Some(r);
                }
            }
        }
        nets
    }

    /// The whole auction on pieces, three servers in threads; `dies`
    /// stops one server after that many comparisons.
    fn run(
        bids: &[Bid],
        levels: usize,
        seed: u64,
        dies: Option<(usize, usize)>,
    ) -> Vec<Option<Search>> {
        let rows = split_bids(bids, &mut Random::Seeded(seed));
        let dealt =
            deal(max_comparisons(levels), &mut Random::Seeded(seed + 1));
        let mut handles = Vec::new();
        for ((mut net, rows), dealt) in nets().into_iter().zip(rows).zip(dealt)
        {
            let me = net.me;
            handles.push(thread::spawn(move || {
                let z = differences(&rows, levels);
                let short = match dies {
                    Some((who, after)) if who == me => &dealt[..after],
                    _ => &dealt[..],
                };
                let got = serve(&mut net, &z, short, |_, _| {});
                // A server that ran out of masks is the dead one.
                if dies.is_some_and(|(who, _)| who == me) {
                    return None;
                }
                Some(got.expect("the search"))
            }));
        }
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    }

    /// Section 14.2's five farms, at five levels.
    fn farms() -> Vec<Bid> {
        let b = |buy: [u64; 5], sell: [u64; 5]| Bid {
            buy: buy.to_vec(),
            sell: sell.to_vec(),
        };
        vec![
            b([4, 4, 2, 2, 0], [0; 5]),
            b([3, 3, 3, 1, 1], [0; 5]),
            b([0; 5], [0, 1, 2, 3, 4]),
            b([0; 5], [1, 1, 2, 2, 3]),
            b([2, 2, 0, 0, 0], [0, 0, 1, 2, 2]),
        ]
    }

    #[test]
    fn tiny_auction() {
        let bids = farms();
        bids.iter().for_each(|b| check_bid(b, 5).unwrap());
        let (d, s) = totals(&bids, 5);
        assert_eq!(d, vec![9, 9, 5, 3, 1]);
        assert_eq!(s, vec![1, 2, 5, 7, 9]);
        let plain = clear_plain(&bids, 5);
        // Levels from 0 here: the book's level 3 is index 2.
        assert_eq!(plain.level, Some(2));
        assert_eq!(plain.asked, vec![(2, true), (3, false)]);
        for got in run(&bids, 5, 14, None) {
            assert_eq!(got.unwrap(), plain);
        }
    }

    #[test]
    fn search_counts() {
        assert_eq!(max_comparisons(4000), 12);
        assert_eq!(max_comparisons(5), 3);
        // Every possible clearing level of 4,000, found in 11 or 12.
        for k in 0..=4000 {
            let s = search(4000, |j| Ok::<bool, ()>(j < k)).unwrap();
            assert_eq!(s.level, k.checked_sub(1));
            assert!((11..=12).contains(&s.asked.len()));
        }
    }

    #[test]
    fn same_answer_as_plain_on_random_auctions() {
        // The referee: random auctions, every size from tiny to small,
        // with nobody clearing, everybody clearing and all between.
        let mut coins = Random::Seeded(20261214);
        for round in 0..60u64 {
            let levels = 1 + coins.below(300) as usize;
            let bidders = 1 + coins.below(20) as usize;
            let bids = synthetic(bidders, levels, &mut coins);
            let plain = clear_plain(&bids, levels);
            for got in run(&bids, levels, round, None) {
                // Same level, and the same yes and no at every step.
                assert_eq!(got.unwrap(), plain);
            }
        }
    }

    #[test]
    fn two_servers_finish_when_one_dies() {
        let mut coins = Random::Seeded(7);
        let bids = synthetic(30, 400, &mut coins);
        let plain = clear_plain(&bids, 400);
        for who in 0..3 {
            let got = run(&bids, 400, 9, Some((who, 4)));
            for (s, g) in got.into_iter().enumerate() {
                assert_eq!(g.is_some(), s != who);
                if let Some(g) = g {
                    assert_eq!(g, plain);
                }
            }
        }
    }

    #[test]
    fn compare_at_the_edges() {
        // Differences at the ends of the range, and 0 and -1, which
        // differ in every bit of u's low part.
        for z in [0i64, -1, 1, (1 << L) - 1, -(1 << L), 12345, -54321] {
            let bids = [Bid {
                buy: vec![z.max(0) as u64],
                sell: vec![(-z).max(0) as u64],
            }];
            let rows = split_bids(&bids, &mut Random::Seeded(1));
            let dealt = deal(1, &mut Random::Seeded(z as u64));
            let mut hs = Vec::new();
            for ((mut net, rows), dealt) in
                nets().into_iter().zip(rows).zip(dealt)
            {
                hs.push(thread::spawn(move || {
                    let zz = differences(&rows, 1);
                    compare(&mut net, zz[0], &dealt[0]).unwrap().yes
                }));
            }
            for h in hs {
                assert_eq!(h.join().unwrap(), z >= 0, "z = {z}");
            }
        }
    }

    #[test]
    fn subtraction_bit_by_hand() {
        // Section 14.5 on whole numbers, l = 4: u = z + 16, r = 183.
        let l = 4;
        for (z, want) in [(0i64, 1), (-4, 0)] {
            let u = (z + 16) as u64;
            let r = 183u64;
            let c = u + r;
            let borrow = ((c % 16) < (r % 16)) as u64;
            let bit = ((c >> l) & 1) ^ ((r >> l) & 1) ^ borrow;
            assert_eq!(bit, want);
            assert_eq!((c - r) >> l & 1, want);
        }
    }

    #[test]
    fn one_server_cannot_tell_two_books_apart() {
        // Chitra's pieces of two different books, one clearing at level
        // 3 and one at level 5, made the same bytes: for each amount,
        // the slope that takes the line through her point exists.
        let a = farms();
        let mut b = farms();
        b[0].buy = vec![9, 9, 9, 9, 9];
        assert_eq!(clear_plain(&a, 5).level, Some(2));
        assert_eq!(clear_plain(&b, 5).level, Some(4));
        let f = FIELD64;
        let mut coins = Random::Seeded(3);
        for (x, y) in a.iter().zip(&b) {
            for (&qa, &qb) in
                x.buy.iter().chain(&x.sell).zip(y.buy.iter().chain(&y.sell))
            {
                let her = coins.below(P);
                // her = q + 3m, so m = (her - q) / 3.
                let ma = f.div(sub(her, qa), 3).unwrap();
                let mb = f.div(sub(her, qb), 3).unwrap();
                assert_eq!(add(qa, mul(3, ma)), her);
                assert_eq!(add(qb, mul(3, mb)), her);
            }
        }
    }

    #[test]
    fn the_mask_hides_u_on_a_tiny_clock() {
        // l = 3, kappa = 3: u from 0 to 15, r from 0 to 127. Count how
        // often each c comes up for each u; any two u's differ in at most
        // 16 of 128 masks' worth of c: 1 in 2^kappa = 1 in 8.
        let (l, k) = (3u32, 3u32);
        let masks = 1u64 << (l + 1 + k);
        let hist = |u: u64| {
            let mut h = vec![0i64; 256];
            for r in 0..masks {
                h[(u + r) as usize] += 1;
            }
            h
        };
        let mut worst = 0;
        for u in 0..16 {
            for v in 0..16 {
                let (hu, hv) = (hist(u), hist(v));
                let diff: i64 =
                    hu.iter().zip(&hv).map(|(a, b)| (a - b).abs()).sum();
                worst = worst.max(diff / 2);
            }
        }
        assert_eq!(worst, 15);
        assert!(worst as u64 * (1 << k) <= masks);
    }

    #[test]
    fn bad_bids_are_errors() {
        let mut b = farms()[0].clone();
        assert!(check_bid(&b, 5).is_ok());
        assert!(check_bid(&b, 4).is_err());
        b.buy[4] = 3;
        assert!(check_bid(&b, 5).is_err());
        let mut s = farms()[2].clone();
        s.sell[0] = 9;
        assert!(check_bid(&s, 5).is_err());
        s.sell = vec![MAX_AMOUNT + 1; 5];
        assert!(check_bid(&s, 5).is_err());
        assert!(dealt_from(&[1, 2, 3]).is_err());
        assert!(wall(&[(1, 5)]).is_err());
        assert!(wall(&[(1, 5), (2, 6), (3, 9)]).is_err());
    }

    #[test]
    fn dealt_round_trips() {
        let d = deal(2, &mut Random::Seeded(5));
        for s in &d {
            assert_eq!(&dealt_from(&dealt_bytes(s)).unwrap(), s);
        }
    }

    #[test]
    fn synthetic_bids_follow_the_rules() {
        let bids = synthetic(BIDDERS, LEVELS, &mut Random::Seeded(1));
        assert_eq!(bids.len(), BIDDERS);
        bids.iter().for_each(|b| check_bid(b, LEVELS).unwrap());
        let (d, s) = totals(&bids, LEVELS);
        assert!(d[0] > s[0] && d[LEVELS - 1] < s[LEVELS - 1]);
    }
}
