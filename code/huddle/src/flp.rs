//! Checking a number nobody can see (chapter 12): Prio's proofs.
//!
//! A client sends its number to two servers in pieces, with pieces of a
//! short proof that the number obeys a rule: 0 or 1 (a count), a few bits
//! (a sum), exactly one 1 among several boxes (a histogram). Each server
//! works on its own pieces only. Together they open a handful of numbers
//! that look random, and learn "valid" or "not valid".
//!
//! The rule is written as checks that are 0 when it holds, and each rule
//! needs one kind of multiplication, its gadget (x × x for a count,
//! b × b - b for each bit). The client, who knows the number, draws a curve
//! through each input of the gadget (a random seed first, then one input
//! per use), multiplies the curves, and sends the product curve. The
//! servers check, at one random spot, that the product curve really is
//! the product of the input curves: two different curves cross in few
//! places (Schwartz and Zippel), so a false one is caught at almost every
//! spot.
//!
//! This is the proof Boneh, Boyle, Corrigan-Gibbs, Gilboa and Ishai call
//! a fully linear PCP (CRYPTO 2019), in the shape draft-irtf-cfrg-vdaf-22
//! (2026-08-14), section 7, gives it, written the book's own way: a curve
//! is its list of numbers (7 + 3x is [7, 3]), not the draft's encoding.
//! The spots are the draft's, so that its reference code can check
//! huddle's answers number for number.
//!
//! For learning: not constant-time, not audited, never for real secrets.

use crate::field::{Clock, FIELD64};
use crate::shamir::height;

/// The one multiplication a rule needs, done by the client and checked by
/// the servers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gadget {
    /// a × b, two inputs (a count feeds it x and x).
    Mul,
    /// a × a - a, one input (each bit of a sum, each box of a histogram).
    SquareMinus,
}

impl Gadget {
    /// How many inputs it takes: one curve per input.
    pub fn arity(self) -> usize {
        match self {
            Gadget::Mul => 2,
            Gadget::SquareMinus => 1,
        }
    }

    /// The gadget on numbers.
    pub fn eval(self, c: &Clock, inp: &[u64]) -> u64 {
        match self {
            Gadget::Mul => c.mul(inp[0], inp[1]),
            Gadget::SquareMinus => c.sub(c.mul(inp[0], inp[0]), inp[0]),
        }
    }

    /// The gadget on curves: the same arithmetic, done on whole curves.
    /// Two lines multiply to a bend; in general the degree doubles.
    pub fn eval_curves(self, c: &Clock, w: &[Vec<u64>]) -> Vec<u64> {
        match self {
            Gadget::Mul => times(c, &w[0], &w[1]),
            Gadget::SquareMinus => {
                let mut g = times(c, &w[0], &w[0]);
                for (k, &a) in w[0].iter().enumerate() {
                    g[k] = c.sub(g[k], a);
                }
                g
            }
        }
    }
}

/// The rule a report must obey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// One number, 0 or 1: x × (x - 1) = 0, written x × x - x.
    Count,
    /// A number from 0 to 2^bits - 1, sent as its bits (lowest first):
    /// each bit b must have b × b - b = 0.
    Sum { bits: usize },
    /// One 1 among `buckets` numbers, the rest 0: each box is 0 or 1,
    /// and the boxes add up to 1.
    Histogram { buckets: usize },
}

impl Rule {
    pub fn gadget(self) -> Gadget {
        match self {
            Rule::Count => Gadget::Mul,
            _ => Gadget::SquareMinus,
        }
    }

    /// How many numbers a report carries for its value.
    pub fn meas_len(self) -> usize {
        match self {
            Rule::Count => 1,
            Rule::Sum { bits } => bits,
            Rule::Histogram { buckets } => buckets,
        }
    }

    /// How many times the gadget is used.
    pub fn calls(self) -> usize {
        self.meas_len()
    }

    /// How many checks must come out 0.
    pub fn checks(self) -> usize {
        match self {
            Rule::Count => 1,
            Rule::Sum { bits } => bits,
            Rule::Histogram { buckets } => buckets + 1,
        }
    }

    /// How many spots each input curve passes through: the seed and one
    /// per use of the gadget, rounded up to a power of 2 (the draft's
    /// spots are the powers of a root of 1, which come in powers of 2).
    pub fn spots_len(self) -> usize {
        (self.calls() + 1).next_power_of_two()
    }

    /// The proof's length in numbers: one seed per input curve, then the
    /// product curve, whose degree is twice the input curves'.
    pub fn proof_len(self) -> usize {
        self.gadget().arity() + 2 * (self.spots_len() - 1) + 1
    }

    /// Random numbers the servers pick per report, after it arrives: one
    /// weight per check when there are several (to mix them into one),
    /// then the spot.
    pub fn rand_len(self) -> usize {
        match self.checks() {
            1 => 1,
            n => n + 1,
        }
    }

    /// What each server opens per report: the mixed check, each input
    /// curve at the spot, and the product curve at the spot.
    pub fn verifier_len(self) -> usize {
        1 + self.gadget().arity() + 1
    }

    /// A valid value, written as the numbers the rule checks.
    pub fn encode(self, value: u64) -> Result<Vec<u64>, String> {
        match self {
            Rule::Count if value <= 1 => Ok(vec![value]),
            Rule::Count => Err(format!("a vote is 0 or 1, not {value}")),
            Rule::Sum { bits } if bits < 64 && value >> bits == 0 => {
                Ok((0..bits).map(|i| (value >> i) & 1).collect())
            }
            Rule::Sum { bits } => {
                Err(format!("{value} does not fit in {bits} bits"))
            }
            Rule::Histogram { buckets } if (value as usize) < buckets => {
                let mut e = vec![0; buckets];
                e[value as usize] = 1;
                Ok(e)
            }
            Rule::Histogram { buckets } => {
                Err(format!("box {value}: the boxes are 0 to {}", buckets - 1))
            }
        }
    }

    /// What a report adds to the total, from its numbers (or a server's
    /// pieces of them: it is only additions and multiplications by
    /// numbers everyone knows). A count adds x, a sum adds the bits
    /// times 1, 2, 4, ..., a histogram adds its boxes.
    pub fn output(self, c: &Clock, meas: &[u64]) -> Vec<u64> {
        match self {
            Rule::Count | Rule::Histogram { .. } => meas.to_vec(),
            Rule::Sum { .. } => {
                let mut v = 0;
                let mut place = 1;
                for &b in meas {
                    v = c.add(v, c.mul(place, b));
                    place = c.add(place, place);
                }
                vec![v]
            }
        }
    }

    /// The inputs of the k-th use of the gadget (k from 0).
    fn call_inputs(self, meas: &[u64], k: usize) -> Vec<u64> {
        match self {
            Rule::Count => vec![meas[0], meas[0]],
            _ => vec![meas[k]],
        }
    }

    /// The checks, from the numbers and the gadget's outputs. Each is 0
    /// when the rule holds. Numbers everyone knows (the histogram's 1)
    /// are taken away by the first server only, as chapter 5's public
    /// tile was added by the first friend only.
    fn check_values(
        self,
        c: &Clock,
        meas: &[u64],
        outs: &[u64],
        first: bool,
    ) -> Vec<u64> {
        match self {
            // x × x - x
            Rule::Count => vec![c.sub(outs[0], meas[0])],
            // b × b - b, one per bit
            Rule::Sum { .. } => outs.to_vec(),
            // e × e - e, one per box, then the boxes added up, minus 1
            Rule::Histogram { .. } => {
                let mut v = outs.to_vec();
                let mut total = meas.iter().fold(0, |s, &e| c.add(s, e));
                if first {
                    total = c.sub(total, 1);
                }
                v.push(total);
                v
            }
        }
    }
}

/// The curve through the points (xs[k], ys[k]), as its list of numbers:
/// chapter 4's Lagrange weights, worked for every power of z at once.
pub fn curve_through(c: &Clock, xs: &[u64], ys: &[u64]) -> Vec<u64> {
    let mut curve = vec![0; xs.len()];
    for (k, &xk) in xs.iter().enumerate() {
        // The helper curve that is 1 at xk and 0 at every other x.
        let mut helper = vec![1];
        let mut bottom = 1;
        for (m, &xm) in xs.iter().enumerate() {
            if m != k {
                helper = times(c, &helper, &[c.sub(0, xm), 1]);
                bottom = c.mul(bottom, c.sub(xk, xm));
            }
        }
        let scale = c.mul(ys[k], c.inv(bottom).expect("different spots"));
        for (j, &h) in helper.iter().enumerate() {
            curve[j] = c.add(curve[j], c.mul(scale, h));
        }
    }
    curve
}

/// Two curves multiplied, every part by every part (school algebra).
pub fn times(c: &Clock, a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = c.add(out[i + j], c.mul(x, y));
        }
    }
    out
}

/// Lagrange's weights at the spot t: how much each point's height counts
/// in the curve's height at t (chapter 4 worked them at the wall, t = 0).
pub fn weights_at(c: &Clock, xs: &[u64], t: u64) -> Vec<u64> {
    xs.iter()
        .enumerate()
        .map(|(k, &xk)| {
            let (mut top, mut bottom) = (1, 1);
            for (m, &xm) in xs.iter().enumerate() {
                if m != k {
                    top = c.mul(top, c.sub(t, xm));
                    bottom = c.mul(bottom, c.sub(xk, xm));
                }
            }
            c.mul(top, c.inv(bottom).expect("different spots"))
        })
        .collect()
}

/// The n spots the input curves pass through: 1, r, r^2, ..., r^(n-1),
/// where r multiplied by itself n times gives 1 (a root of 1). The draft
/// takes r from the hour 7 on Field64; on a small clock, the first hour
/// that works. n must be a power of 2 that divides hours - 1.
pub fn spots(c: &Clock, n: usize) -> Result<Vec<u64>, String> {
    let p1 = c.hours() - 1;
    if !n.is_power_of_two() || !p1.is_multiple_of(n as u64) {
        return Err(format!(
            "no {n} spots with r^{n} = 1 on a clock of {} hours",
            c.hours()
        ));
    }
    let order_n = |r: u64| n == 1 || c.pow(r, n as u64 / 2) != 1;
    let r = if *c == FIELD64 {
        c.pow(7, p1 / n as u64)
    } else {
        (2..c.hours())
            .map(|g| c.pow(g, p1 / n as u64))
            .find(|&r| order_n(r))
            .ok_or("no root of 1 found")?
    };
    let mut s = vec![1];
    for k in 1..n {
        s.push(c.mul(s[k - 1], r));
    }
    Ok(s)
}

/// The numbers each input curve passes through: its seed, then the
/// gadget's input at each use, then 0 for the spots left over.
fn wire_values(rule: Rule, meas: &[u64], seeds: &[u64]) -> Vec<Vec<u64>> {
    let n = rule.spots_len();
    (0..rule.gadget().arity())
        .map(|j| {
            let mut w = vec![0; n];
            w[0] = seeds[j];
            for k in 0..rule.calls() {
                w[k + 1] = rule.call_inputs(meas, k)[j];
            }
            w
        })
        .collect()
}

/// The client's side: the proof for `meas`, the numbers the rule checks.
/// `seeds` are random hours, one per input curve; they make the curves'
/// heights at the servers' spot random. The proof is the seeds, then the
/// product curve.
pub fn prove(
    c: &Clock,
    rule: Rule,
    meas: &[u64],
    seeds: &[u64],
) -> Result<Vec<u64>, String> {
    let at = spots(c, rule.spots_len())?;
    let wires: Vec<Vec<u64>> = wire_values(rule, meas, seeds)
        .iter()
        .map(|w| curve_through(c, &at, w))
        .collect();
    let mut proof = seeds.to_vec();
    proof.extend(rule.gadget().eval_curves(c, &wires));
    Ok(proof)
}

/// One server's side, on its pieces of the numbers and the proof. `rand`
/// is the weights (if any), then the spot t, all picked after the report
/// arrived. Returns this server's pieces of what is opened: the mixed
/// check, each input curve at t, and the product curve at t. Only
/// additions and multiplications by numbers everyone knows: pieces in,
/// pieces out.
pub fn query(
    c: &Clock,
    rule: Rule,
    meas: &[u64],
    proof: &[u64],
    rand: &[u64],
    first: bool,
) -> Result<Vec<u64>, String> {
    if meas.len() != rule.meas_len() || proof.len() != rule.proof_len() {
        return Err(format!(
            "a report of {} and {} numbers; this rule wants {} and {}",
            meas.len(),
            proof.len(),
            rule.meas_len(),
            rule.proof_len()
        ));
    }
    let at = spots(c, rule.spots_len())?;
    let t = rand[rand.len() - 1];
    // At one of the client's own spots, an input curve's height is an
    // input: opening it would show the number. The draft refuses too.
    if at.contains(&t) {
        return Err(format!("the spot {t} is one of the client's spots"));
    }
    let arity = rule.gadget().arity();
    let (seeds, bend) = proof.split_at(arity);
    // The client's claimed outputs: the product curve at each use's spot.
    let outs: Vec<u64> = (0..rule.calls())
        .map(|k| height(c, bend, at[k + 1]))
        .collect();
    let checks = rule.check_values(c, meas, &outs, first);
    let mixed = if checks.len() == 1 {
        checks[0]
    } else {
        (0..checks.len()).fold(0, |s, i| c.add(s, c.mul(rand[i], checks[i])))
    };
    let w = weights_at(c, &at, t);
    let mut out = vec![mixed];
    for wire in wire_values(rule, meas, seeds) {
        let h = (0..at.len()).fold(0, |s, k| c.add(s, c.mul(w[k], wire[k])));
        out.push(h);
    }
    out.push(height(c, bend, t));
    Ok(out)
}

/// The verdict, from the opened numbers (both servers' pieces added up):
/// the mixed check is 0, and the gadget on the input curves' heights at t
/// gives the product curve's height at t.
pub fn decide(c: &Clock, rule: Rule, opened: &[u64]) -> bool {
    let arity = rule.gadget().arity();
    opened.len() == rule.verifier_len()
        && opened[0] == 0
        && rule.gadget().eval(c, &opened[1..1 + arity]) == opened[1 + arity]
}

/// The servers' pieces added up, number by number.
pub fn open(c: &Clock, pieces: &[Vec<u64>]) -> Vec<u64> {
    let mut sum = vec![0; pieces[0].len()];
    for p in pieces {
        for (s, &v) in sum.iter_mut().zip(p) {
            *s = c.add(*s, v);
        }
    }
    sum
}

/// Lalit's forgery: a product curve that claims the gadget's outputs are
/// whatever makes every check 0, for a count. It adds to the true product
/// curve a bend that is 0 at the spots `lucky` (where it will agree with
/// the true one) and moves the height at the use's spot to x, so that
/// x × x - x comes out 0. Two lucky spots is the most a bend allows.
pub fn forge_count(
    c: &Clock,
    x: u64,
    seeds: &[u64],
    lucky: [u64; 2],
) -> Result<Vec<u64>, String> {
    let mut proof = prove(c, Rule::Count, &[x], seeds)?;
    let at = spots(c, 2)?;
    let wrong = c.sub(x, c.mul(x, x)); // what the use's height must move by
    let shape = times(c, &[c.sub(0, lucky[0]), 1], &[c.sub(0, lucky[1]), 1]);
    let k = c
        .div(wrong, height(c, &shape, at[1]))
        .ok_or("a lucky spot")?;
    for (j, &s) in shape.iter().enumerate() {
        proof[2 + j] = c.add(proof[2 + j], c.mul(k, s));
    }
    Ok(proof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;
    use crate::share;

    fn eleven() -> Clock {
        Clock::new(11).unwrap()
    }

    #[test]
    fn tiny_clock() {
        // Section 12.4, by hand on the 11-hour clock: Ananya's vote 1,
        // seeds 3 and 5. The spots are 1 and 10 (10 × 10 = 100 = 1).
        let c = eleven();
        assert_eq!(spots(&c, 2).unwrap(), vec![1, 10]);
        let a = curve_through(&c, &[1, 10], &[3, 1]);
        let b = curve_through(&c, &[1, 10], &[5, 1]);
        assert_eq!((a.clone(), b.clone()), (vec![2, 1], vec![3, 2]));
        let proof = prove(&c, Rule::Count, &[1], &[3, 5]).unwrap();
        assert_eq!(proof, vec![3, 5, 6, 7, 2]); // 6 + 7z + 2z^2
        // At the spot 3: a(3) = 5, b(3) = 9, g(3) = 45 = 1; check 0.
        let v = query(&c, Rule::Count, &[1], &proof, &[3], true).unwrap();
        assert_eq!(v, vec![0, 5, 9, 1]);
        assert!(decide(&c, Rule::Count, &v));
        // In pieces: two servers, each with its own pieces, open the same.
        let (x, s0, s1) = ([4, 8], [6, 8], [2, 3]);
        let (g0, g1, g2) = ([9, 8], [1, 6], [10, 3]);
        let piece = |k: usize| {
            let pr = [s0[k], s1[k], g0[k], g1[k], g2[k]];
            query(&c, Rule::Count, &[x[k]], &pr, &[3], k == 0).unwrap()
        };
        let (pa, pc) = (piece(0), piece(1));
        assert_eq!(pa, vec![3, 8, 0, 3]);
        assert_eq!(pc, vec![8, 8, 9, 9]);
        assert_eq!(open(&c, &[pa, pc]), vec![0, 5, 9, 1]);
        // Lalit's 5 with the recipe's proof: the check is 25 - 5 = 20 = 9.
        let lalit = prove(&c, Rule::Count, &[5], &[3, 5]).unwrap();
        let v = query(&c, Rule::Count, &[5], &lalit, &[3], true).unwrap();
        assert_eq!(v[0], 9);
        assert!(!decide(&c, Rule::Count, &v));
    }

    #[test]
    fn leos_forgery_gets_through_only_at_his_two_spots() {
        // Section 12.5's table: Lalit's 5, seeds 3 and 9, with a forged
        // bend that is lucky at 4 and 6: the true bend 6 + z + 9z^2 plus
        // (z - 4)(z - 6) = 2 + z + z^2. Of the 9 spots the servers may
        // pick (not 1 or 10), exactly those two let it through.
        let c = eleven();
        assert_eq!(
            prove(&c, Rule::Count, &[5], &[3, 9]).unwrap()[2..],
            [6, 1, 9]
        );
        let proof = forge_count(&c, 5, &[3, 9], [4, 6]).unwrap();
        assert_eq!(proof, vec![3, 9, 8, 2, 10]);
        let passed: Vec<u64> = (0..11)
            .filter(|&t| t != 1 && t != 10)
            .filter(|&t| {
                let v =
                    query(&c, Rule::Count, &[5], &proof, &[t], true).unwrap();
                assert_eq!(v[0], 0); // the forged bend hides the 9
                decide(&c, Rule::Count, &v)
            })
            .collect();
        assert_eq!(passed, vec![4, 6]);
    }

    #[test]
    fn x_times_x_minus_one_is_zero_only_for_0_and_1() {
        let c = eleven();
        let zeros: Vec<u64> =
            (0..11).filter(|&x| c.mul(x, c.sub(x, 1)) == 0).collect();
        assert_eq!(zeros, vec![0, 1]);
        // And on Field64, for some awkward hours.
        let f = FIELD64;
        for x in [2, 3, 1_000_000, 1 << 32, f.hours() - 1] {
            assert_ne!(f.mul(x, f.sub(x, 1)), 0);
        }
    }

    #[test]
    fn every_valid_count_is_accepted_on_eleven() {
        // Every vote, every pair of seeds, every allowed spot: 2 × 121 ×
        // 9 = 2,178 checks, all valid.
        let c = eleven();
        for x in 0..2 {
            for s0 in 0..11 {
                for s1 in 0..11 {
                    let proof =
                        prove(&c, Rule::Count, &[x], &[s0, s1]).unwrap();
                    for t in (0..11).filter(|&t| t != 1 && t != 10) {
                        let v =
                            query(&c, Rule::Count, &[x], &proof, &[t], true)
                                .unwrap();
                        assert!(decide(&c, Rule::Count, &v));
                    }
                }
            }
        }
    }

    #[test]
    fn what_is_opened_does_not_depend_on_the_vote() {
        // At the spot 3, over all 121 pairs of seeds, the opened pair
        // (a(t), b(t)) is every pair exactly once, for x = 0 and x = 1.
        let c = eleven();
        for x in 0..2 {
            let mut seen = vec![0u32; 121];
            for s0 in 0..11 {
                for s1 in 0..11 {
                    let proof =
                        prove(&c, Rule::Count, &[x], &[s0, s1]).unwrap();
                    let v = query(&c, Rule::Count, &[x], &proof, &[3], true)
                        .unwrap();
                    assert_eq!(v[3], c.mul(v[1], v[2]));
                    seen[(v[1] * 11 + v[2]) as usize] += 1;
                }
            }
            assert!(seen.iter().all(|&k| k == 1));
        }
    }

    #[test]
    fn sums_and_histograms_on_field64() {
        let f = FIELD64;
        let mut coins = Random::Seeded(20261212);
        let mut draw = |n: usize| -> Vec<u64> {
            (0..n).map(|_| coins.below(f.hours())).collect()
        };
        let rules = [
            Rule::Count,
            Rule::Sum { bits: 4 },
            Rule::Sum { bits: 8 },
            Rule::Histogram { buckets: 4 },
            Rule::Histogram { buckets: 10 },
        ];
        for rule in rules {
            let top = match rule {
                Rule::Count => 2,
                Rule::Sum { bits } => 1 << bits,
                Rule::Histogram { buckets } => buckets as u64,
            };
            for value in (0..top).step_by(1 + top as usize / 16) {
                let meas = rule.encode(value).unwrap();
                let seeds = draw(rule.gadget().arity());
                let proof = prove(&f, rule, &meas, &seeds).unwrap();
                let rand = draw(rule.rand_len());
                let v = query(&f, rule, &meas, &proof, &rand, true).unwrap();
                assert!(decide(&f, rule, &v), "{rule:?} {value}");
            }
            assert!(rule.encode(top).is_err());
        }
        // Bits that are not bits, boxes that add up to 2: refused.
        let sum = Rule::Sum { bits: 4 };
        let hist = Rule::Histogram { buckets: 4 };
        for (rule, meas) in [
            (sum, vec![1, 1, 0, 12]),
            (sum, vec![2, 5, 0, 0]),
            (hist, vec![0, 0, 1, 1]),
            (hist, vec![0, 0, 0, 0]),
            (hist, vec![2, f.hours() - 1, 0, 0]),
        ] {
            let seeds = draw(1);
            let proof = prove(&f, rule, &meas, &seeds).unwrap();
            let rand = draw(rule.rand_len());
            let v = query(&f, rule, &meas, &proof, &rand, true).unwrap();
            assert!(!decide(&f, rule, &v), "{rule:?} {meas:?}");
        }
    }

    #[test]
    fn two_servers_on_pieces_open_what_one_would() {
        // Pieces in, pieces out: the two servers' pieces of the opened
        // numbers add up to what one server with the whole report gets.
        let f = FIELD64;
        let mut coins = Random::Seeded(7);
        for rule in [
            Rule::Count,
            Rule::Sum { bits: 4 },
            Rule::Histogram { buckets: 4 },
        ] {
            let meas = rule.encode(1).unwrap();
            let seeds: Vec<u64> = (0..rule.gadget().arity())
                .map(|_| coins.below(f.hours()))
                .collect();
            let proof = prove(&f, rule, &meas, &seeds).unwrap();
            let rand: Vec<u64> = (0..rule.rand_len())
                .map(|_| coins.below(f.hours()))
                .collect();
            let whole = query(&f, rule, &meas, &proof, &rand, true).unwrap();
            let split = |v: &[u64], coins: &mut Random| -> [Vec<u64>; 2] {
                let ps: Vec<Vec<u64>> = v
                    .iter()
                    .map(|&x| share::split(&f, x, 2, coins).unwrap())
                    .collect();
                [
                    ps.iter().map(|p| p[0]).collect(),
                    ps.iter().map(|p| p[1]).collect(),
                ]
            };
            let (m, p) = (split(&meas, &mut coins), split(&proof, &mut coins));
            let a = query(&f, rule, &m[0], &p[0], &rand, true).unwrap();
            let c = query(&f, rule, &m[1], &p[1], &rand, false).unwrap();
            assert_eq!(open(&f, &[a, c]), whole);
        }
    }

    #[test]
    fn sizes() {
        // A count's proof is 5 numbers (40 bytes on Field64), as in the
        // draft; a 4-bit sum's 16, an 8-bit sum's 32.
        assert_eq!(Rule::Count.proof_len(), 5);
        assert_eq!(Rule::Sum { bits: 4 }.proof_len(), 16);
        assert_eq!(Rule::Sum { bits: 8 }.proof_len(), 32);
        assert_eq!(Rule::Histogram { buckets: 4 }.proof_len(), 16);
        assert_eq!(Rule::Count.verifier_len(), 4);
        assert_eq!(Rule::Sum { bits: 4 }.rand_len(), 5);
        // The draft's spots on Field64: 1 and the last hour for a count.
        let f = FIELD64;
        assert_eq!(spots(&f, 2).unwrap(), vec![1, f.hours() - 1]);
        let s8 = spots(&f, 8).unwrap();
        assert_eq!(f.pow(s8[1], 8), 1);
        assert_ne!(f.pow(s8[1], 4), 1);
    }
}
