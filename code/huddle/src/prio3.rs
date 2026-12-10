//! Prio3, byte for byte (chapter 13): Prio3Count, Prio3Sum and
//! Prio3Histogram exactly as draft-irtf-cfrg-vdaf-22 (2026-08-14), an
//! Internet-Draft and not yet an RFC, describes them, checked against its
//! test vectors (commit 888e4b1) and divviup's `prio` crate.
//!
//! Chapter 12's proofs on pieces, with five changes the draft makes so that
//! servers written by different people agree on every byte:
//!
//! 1. every number travels as 8 or 16 bytes, least significant first
//!    (`field128.rs`);
//! 2. the random numbers come from TurboSHAKE128 (`turboshake.rs`), fed a
//!    label (the dst) that says which draft, which Prio3 and which use;
//! 3. a helper's share is a 32-byte seed that TurboSHAKE stretches into
//!    its pieces; only the leader gets its pieces in full;
//! 4. the servers' random numbers (the weights and the spot) come from a
//!    verify key the servers share and the report's nonce, so the client
//!    cannot know them, and no round between the servers is needed;
//! 5. a curve is written as its heights at the spots (the draft's way),
//!    not as its numbers (chapter 12's), and a histogram's check uses
//!    random numbers made from the report itself (joint randomness).
//!
//! For learning: not constant-time, not audited, never for real secrets.

use crate::field128::{F64, F128, Field};
use crate::turboshake::TurboShake;

/// The draft's version byte. The draft raises it only when bytes change;
/// they have not changed since draft-18, so draft-22 still says 18.
pub const VERSION: u8 = 18;
/// A seed: TurboSHAKE128's seed size in the draft.
pub const SEED: usize = 32;
/// A report's nonce: 16 bytes, different for every report.
pub const NONCE: usize = 16;

// What each stretch of TurboSHAKE is for: the last two bytes of the dst
// (draft-22, section 7.2).
pub const USAGE_MEAS_SHARE: u16 = 1;
pub const USAGE_PROOF_SHARE: u16 = 2;
pub const USAGE_JOINT_RANDOMNESS: u16 = 3;
pub const USAGE_PROVE_RANDOMNESS: u16 = 4;
pub const USAGE_QUERY_RANDOMNESS: u16 = 5;
pub const USAGE_JOINT_RAND_SEED: u16 = 6;
pub const USAGE_JOINT_RAND_PART: u16 = 7;

/// The label fed to TurboSHAKE before anything else: the version, 0 for
/// "a VDAF", the algorithm's 4-byte number, the usage, then the
/// application's own context string. The numbers in it are big-endian.
pub fn dst(id: u32, usage: u16, ctx: &[u8]) -> Vec<u8> {
    let mut d = vec![VERSION, 0];
    d.extend(id.to_be_bytes());
    d.extend(usage.to_be_bytes());
    d.extend_from_slice(ctx);
    d
}

/// The draft's XOF: TurboSHAKE128 with D = 01, fed the dst's length (two
/// bytes, little-endian), the dst, the seed's length (one byte), the seed
/// and the binder (what this stretch is tied to: a server's number, a
/// nonce).
pub struct Xof(TurboShake);

impl Xof {
    pub fn new(seed: &[u8], dst: &[u8], binder: &[u8]) -> Xof {
        let mut t = TurboShake::new128(1);
        t.absorb(&(dst.len() as u16).to_le_bytes());
        t.absorb(dst);
        t.absorb(&[seed.len() as u8]);
        t.absorb(seed);
        t.absorb(binder);
        Xof(t)
    }

    pub fn next(&mut self, n: usize) -> Vec<u8> {
        self.0.squeeze(n)
    }

    /// n numbers on the clock: take `size` bytes, read them little-endian,
    /// and keep the number only if it is below p (so every hour is equally
    /// likely); otherwise take the next bytes.
    pub fn next_vec(&mut self, f: &Field, n: usize) -> Vec<u128> {
        let mut v = Vec::with_capacity(n);
        while v.len() < n {
            let mut w = [0u8; 16];
            w[..f.size].copy_from_slice(&self.next(f.size));
            let x = u128::from_le_bytes(w);
            if x < f.modulus() {
                v.push(x);
            }
        }
        v
    }

    /// A new 32-byte seed.
    pub fn derive_seed(seed: &[u8], dst: &[u8], binder: &[u8]) -> Vec<u8> {
        Xof::new(seed, dst, binder).next(SEED)
    }

    /// A seed stretched into n numbers.
    pub fn expand(
        f: &Field,
        seed: &[u8],
        dst: &[u8],
        binder: &[u8],
        n: usize,
    ) -> Vec<u128> {
        Xof::new(seed, dst, binder).next_vec(f, n)
    }
}

/// Which Prio3, and its settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Prio3Count: a 0 or a 1.
    Count,
    /// Prio3Sum: a whole number from 0 to `max`.
    Sum { max: u64 },
    /// Prio3Histogram: one of `length` boxes; the check handles `chunk`
    /// boxes per use of its one multiplication.
    Histogram { length: usize, chunk: usize },
}

impl Kind {
    /// The algorithm's number in the draft's table: 1, 2 and 4.
    pub fn id(self) -> u32 {
        match self {
            Kind::Count => 1,
            Kind::Sum { .. } => 2,
            Kind::Histogram { .. } => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Count => "Prio3Count",
            Kind::Sum { .. } => "Prio3Sum",
            Kind::Histogram { .. } => "Prio3Histogram",
        }
    }

    pub fn field(self) -> Field {
        match self {
            Kind::Histogram { .. } => F128,
            _ => F64,
        }
    }

    /// Bits for a sum: as many as `max` has (255: 8, 1337: 11).
    fn bits(self) -> usize {
        match self {
            Kind::Sum { max } => 64 - max.leading_zeros() as usize,
            _ => 0,
        }
    }

    /// Inputs per use of the gadget: x and x for a count (the draft's
    /// Mul), one bit for a sum (b × b - b), two per box for a histogram.
    pub fn arity(self) -> usize {
        match self {
            Kind::Count => 2,
            Kind::Sum { .. } => 1,
            Kind::Histogram { chunk, .. } => 2 * chunk,
        }
    }

    /// How many times the gadget is used.
    pub fn calls(self) -> usize {
        match self {
            Kind::Count => 1,
            Kind::Sum { .. } => self.bits(),
            Kind::Histogram { length, chunk } => length.div_ceil(chunk),
        }
    }

    pub fn meas_len(self) -> usize {
        match self {
            Kind::Count => 1,
            Kind::Sum { .. } => self.bits(),
            Kind::Histogram { length, .. } => length,
        }
    }

    pub fn output_len(self) -> usize {
        match self {
            Kind::Histogram { length, .. } => length,
            _ => 1,
        }
    }

    /// Random numbers the check takes from the report itself.
    pub fn joint_rand_len(self) -> usize {
        match self {
            Kind::Histogram { .. } => self.calls(),
            _ => 0,
        }
    }

    /// Checks that must come out 0.
    fn checks(self) -> usize {
        match self {
            Kind::Count => 1,
            Kind::Sum { .. } => self.bits(),
            Kind::Histogram { .. } => 2,
        }
    }

    /// Spots per input curve: a seed and one per use, rounded up to a
    /// power of 2 (chapter 12).
    pub fn wire_len(self) -> usize {
        (1 + self.calls()).next_power_of_two()
    }

    /// Heights of the product curve in the proof: it has twice the input
    /// curves' degree, so 2 × (wire_len - 1) + 1 heights fix it.
    pub fn gadget_len(self) -> usize {
        2 * (self.wire_len() - 1) + 1
    }

    pub fn proof_len(self) -> usize {
        self.arity() + self.gadget_len()
    }

    pub fn query_rand_len(self) -> usize {
        match self.checks() {
            1 => 1,
            n => n + 1,
        }
    }

    pub fn verifier_len(self) -> usize {
        self.arity() + 2
    }

    /// The gadget on numbers.
    pub fn gadget(self, f: &Field, x: &[u128]) -> u128 {
        match self {
            Kind::Count => f.mul(x[0], x[1]),
            Kind::Sum { .. } => f.sub(f.mul(x[0], x[0]), x[0]),
            Kind::Histogram { .. } => {
                x.chunks(2).fold(0, |s, p| f.add(s, f.mul(p[0], p[1])))
            }
        }
    }

    /// The gadget on whole curves (their numbers): the same arithmetic.
    fn gadget_curve(self, f: &Field, w: &[Vec<u128>]) -> Vec<u128> {
        match self {
            Kind::Count => times(f, &w[0], &w[1]),
            Kind::Sum { .. } => {
                let mut g = times(f, &w[0], &w[0]);
                for (k, &a) in w[0].iter().enumerate() {
                    g[k] = f.sub(g[k], a);
                }
                g
            }
            Kind::Histogram { .. } => {
                let mut g = vec![0; 2 * w[0].len() - 1];
                for p in w.chunks(2) {
                    for (s, v) in g.iter_mut().zip(times(f, &p[0], &p[1])) {
                        *s = f.add(*s, v);
                    }
                }
                g
            }
        }
    }

    /// A measurement as the numbers the check works on.
    pub fn encode(self, m: u128) -> Result<Vec<u128>, String> {
        match self {
            Kind::Count if m <= 1 => Ok(vec![m]),
            Kind::Count => Err(format!("a count is 0 or 1, not {m}")),
            Kind::Sum { max } if m <= max as u128 => {
                // The draft's range-checked encoding: bits - 1 ordinary
                // bits, then one last bit worth max - (2^(bits-1) - 1), so
                // that the bits can only ever add up to 0 to max.
                let b = self.bits();
                let ones = (1u128 << (b - 1)) - 1;
                let (rest, last) = if m <= ones {
                    (m, 0)
                } else {
                    (m - (max as u128 - ones), 1)
                };
                let mut v: Vec<u128> =
                    (0..b - 1).map(|l| (rest >> l) & 1).collect();
                v.push(last);
                Ok(v)
            }
            Kind::Sum { max } => Err(format!("{m} is more than {max}")),
            Kind::Histogram { length, .. } if m < length as u128 => {
                let mut v = vec![0; length];
                v[m as usize] = 1;
                Ok(v)
            }
            Kind::Histogram { length, .. } => {
                Err(format!("box {m}: the boxes are 0 to {}", length - 1))
            }
        }
    }

    /// What a report adds to the total, from its numbers or a server's
    /// pieces of them (only additions and known multipliers).
    pub fn truncate(self, f: &Field, meas: &[u128]) -> Vec<u128> {
        match self {
            Kind::Sum { max } => {
                let b = self.bits();
                let ones = (1u128 << (b - 1)) - 1;
                let mut v = 0;
                for (l, &bit) in meas[..b - 1].iter().enumerate() {
                    v = f.add(v, f.mul(1 << l, bit));
                }
                vec![f.add(v, f.mul(f.of(max as u128 - ones), meas[b - 1]))]
            }
            _ => meas.to_vec(),
        }
    }

    /// The check, run on a report or a server's pieces of one. `gadget`
    /// is called once per use: the client's side records the inputs and
    /// multiplies; a server's side records them and reads the product off
    /// the proof. `shares` is how many pieces there are: each piece takes
    /// away its share, 1/shares, of a number everyone knows.
    fn eval(
        self,
        f: &Field,
        meas: &[u128],
        joint_rand: &[u128],
        shares: usize,
        gadget: &mut dyn FnMut(&[u128]) -> u128,
    ) -> Vec<u128> {
        match self {
            // x × x - x
            Kind::Count => vec![f.sub(gadget(&[meas[0], meas[0]]), meas[0])],
            // b × b - b, one per bit
            Kind::Sum { .. } => meas.iter().map(|&b| gadget(&[b])).collect(),
            Kind::Histogram { chunk, .. } => {
                let part = f.inv(shares as u128).expect("shares > 0");
                let mut range = 0;
                for (i, &r) in joint_rand.iter().enumerate() {
                    // r × e and e - 1 for each box e in this chunk, with
                    // r's powers keeping the boxes' checks apart.
                    let mut inp = Vec::with_capacity(2 * chunk);
                    let mut rp = r;
                    for j in 0..chunk {
                        let e = meas.get(i * chunk + j).copied().unwrap_or(0);
                        inp.push(f.mul(rp, e));
                        inp.push(f.sub(e, part));
                        rp = f.mul(rp, r);
                    }
                    range = f.add(range, gadget(&inp));
                }
                // The boxes add up to 1.
                let total = meas.iter().fold(f.neg(part), |s, &e| f.add(s, e));
                vec![range, total]
            }
        }
    }
}

/// Two curves multiplied, every part by every part.
fn times(f: &Field, a: &[u128], b: &[u128]) -> Vec<u128> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = f.add(out[i + j], f.mul(x, y));
        }
    }
    out
}

/// A curve's height at x, from its numbers.
fn height(f: &Field, c: &[u128], x: u128) -> u128 {
    c.iter().rev().fold(0, |h, &a| f.add(f.mul(h, x), a))
}

/// The n spots 1, r, r^2, ..., r^(n-1), r an n-th root of 1.
pub fn spots(f: &Field, n: usize) -> Vec<u128> {
    let r = f.root(n);
    let mut s = vec![1];
    for k in 1..n {
        s.push(f.mul(s[k - 1], r));
    }
    s
}

/// The curve through heights `h` at the spots 1, r, ..., as its numbers.
/// On these spots Lagrange's recipe (chapter 4) has a short form: number
/// k is the average of h_i × r^(-ik).
fn curve_from_heights(f: &Field, h: &[u128]) -> Vec<u128> {
    let n = h.len();
    let back = f.inv(f.root(n)).expect("a root is not 0");
    let one_nth = f.inv(n as u128).expect("n is not 0");
    (0..n)
        .map(|k| {
            let step = f.pow(back, k as u128);
            let (mut s, mut x) = (0, 1);
            for &hi in h {
                s = f.add(s, f.mul(hi, x));
                x = f.mul(x, step);
            }
            f.mul(s, one_nth)
        })
        .collect()
}

/// Lagrange's weights at t (chapter 12): each spot's say in the height
/// at t of the curve through the spots `xs`.
fn weights_at(f: &Field, xs: &[u128], t: u128) -> Vec<u128> {
    xs.iter()
        .enumerate()
        .map(|(k, &xk)| {
            let (mut top, mut bottom) = (1, 1);
            for (m, &xm) in xs.iter().enumerate() {
                if m != k {
                    top = f.mul(top, f.sub(t, xm));
                    bottom = f.mul(bottom, f.sub(xk, xm));
                }
            }
            f.mul(top, f.inv(bottom).expect("different spots"))
        })
        .collect()
}

fn at_t(f: &Field, xs: &[u128], heights: &[u128], t: u128) -> u128 {
    weights_at(f, xs, t)
        .iter()
        .zip(heights)
        .fold(0, |s, (&w, &h)| f.add(s, f.mul(w, h)))
}

/// The client's proof: the seed of each input curve, then the product
/// curve's heights at the first gadget_len spots of twice as many spots
/// (the input curves' spots and the ones halfway between them).
pub fn prove(
    kind: Kind,
    meas: &[u128],
    prove_rand: &[u128],
    joint_rand: &[u128],
) -> Vec<u128> {
    let f = kind.field();
    let (a, n) = (kind.arity(), kind.wire_len());
    let mut wires = vec![vec![0; n]; a];
    for (j, w) in wires.iter_mut().enumerate() {
        w[0] = prove_rand[j];
    }
    let mut k = 0;
    kind.eval(&f, meas, joint_rand, 1, &mut |inp| {
        k += 1;
        for (j, &x) in inp.iter().enumerate() {
            wires[j][k] = x;
        }
        kind.gadget(&f, inp)
    });
    let curves: Vec<Vec<u128>> =
        wires.iter().map(|w| curve_from_heights(&f, w)).collect();
    let g = kind.gadget_curve(&f, &curves);
    let mut proof = prove_rand.to_vec();
    proof.extend(
        spots(&f, 2 * n)[..kind.gadget_len()]
            .iter()
            .map(|&x| height(&f, &g, x)),
    );
    proof
}

/// One server's side of the check, on its pieces: its pieces of the mixed
/// check, of each input curve at the spot t, and of the product curve
/// at t.
pub fn query(
    kind: Kind,
    meas: &[u128],
    proof: &[u128],
    query_rand: &[u128],
    joint_rand: &[u128],
    shares: usize,
) -> Result<Vec<u128>, String> {
    let f = kind.field();
    let (a, n) = (kind.arity(), kind.wire_len());
    let (seeds, g) = proof.split_at(a);
    let mut wires = vec![vec![0; n]; a];
    for (j, w) in wires.iter_mut().enumerate() {
        w[0] = seeds[j];
    }
    // Use k's product is the product curve's height at the input curves'
    // k-th spot, which is spot 2k of the proof's twice-as-many spots.
    let mut k = 0;
    let out = kind.eval(&f, meas, joint_rand, shares, &mut |inp| {
        k += 1;
        for (j, &x) in inp.iter().enumerate() {
            wires[j][k] = x;
        }
        g[2 * k]
    });
    let (mixed, t) = if out.len() == 1 {
        (out[0], query_rand[0])
    } else {
        let m = out
            .iter()
            .zip(query_rand)
            .fold(0, |s, (&o, &r)| f.add(s, f.mul(r, o)));
        (m, query_rand[out.len()])
    };
    // At one of the input curves' spots an input curve's height is an
    // input or a seed: the draft refuses such a t.
    if f.pow(t, n as u128) == 1 {
        return Err("the test point is one of the client's spots".into());
    }
    let xs = spots(&f, n);
    let mut v = vec![mixed];
    for w in &wires {
        v.push(at_t(&f, &xs, w, t));
    }
    let gx = &spots(&f, 2 * n)[..kind.gadget_len()];
    v.push(at_t(&f, gx, g, t));
    Ok(v)
}

/// The verdict on the opened numbers.
pub fn decide(kind: Kind, v: &[u128]) -> bool {
    let a = kind.arity();
    v.len() == kind.verifier_len()
        && v[0] == 0
        && kind.gadget(&kind.field(), &v[1..1 + a]) == v[1 + a]
}

/// A server's input share: the leader's pieces in full, or a helper's seed.
/// `blind` is there when the check uses joint randomness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputShare {
    Leader {
        meas: Vec<u128>,
        proof: Vec<u128>,
        blind: Option<Vec<u8>>,
    },
    Helper {
        seed: Vec<u8>,
        blind: Option<Vec<u8>>,
    },
}

/// What a server keeps between its two steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyState {
    pub out: Vec<u128>,
    pub joint_seed: Option<Vec<u8>>,
}

/// What a server sends the other servers: its pieces of the opened
/// numbers, and its part of the joint randomness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifierShare {
    pub verifiers: Vec<u128>,
    pub part: Option<Vec<u8>>,
}

/// Prio3 for `shares` servers (2 to 255; server 0 is the leader).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prio3 {
    pub kind: Kind,
    pub shares: usize,
}

impl Prio3 {
    pub fn new(kind: Kind, shares: usize) -> Result<Prio3, String> {
        if !(2..256).contains(&shares) {
            return Err(format!("{shares} servers: 2 to 255"));
        }
        match kind {
            Kind::Sum { max } if max == 0 || max >= 1 << 62 => {
                return Err("a sum's max: 1 to 2^62 - 1".into());
            }
            Kind::Histogram { length, chunk } if length == 0 || chunk == 0 => {
                return Err("a histogram needs boxes and a chunk".into());
            }
            _ => {}
        }
        Ok(Prio3 { kind, shares })
    }

    pub fn field(&self) -> Field {
        self.kind.field()
    }

    fn dst(&self, usage: u16, ctx: &[u8]) -> Vec<u8> {
        dst(self.kind.id(), usage, ctx)
    }

    fn jr(&self) -> bool {
        self.kind.joint_rand_len() > 0
    }

    /// Random bytes a client needs per report: one seed per helper and
    /// one to make the proof's seeds, and with joint randomness one blind
    /// per server more.
    pub fn rand_size(&self) -> usize {
        let n = self.shares * SEED;
        if self.jr() { 2 * n } else { n }
    }

    /// A helper's pieces of the numbers, from its seed.
    pub fn helper_meas(&self, ctx: &[u8], id: u8, seed: &[u8]) -> Vec<u128> {
        let d = self.dst(USAGE_MEAS_SHARE, ctx);
        Xof::expand(&self.field(), seed, &d, &[id], self.kind.meas_len())
    }

    /// A helper's pieces of the proof, from the same seed.
    pub fn helper_proof(&self, ctx: &[u8], id: u8, seed: &[u8]) -> Vec<u128> {
        let d = self.dst(USAGE_PROOF_SHARE, ctx);
        Xof::expand(&self.field(), seed, &d, &[1, id], self.kind.proof_len())
    }

    fn joint_rand_part(
        &self,
        ctx: &[u8],
        id: u8,
        blind: &[u8],
        meas: &[u128],
        nonce: &[u8],
    ) -> Vec<u8> {
        let mut binder = vec![id];
        binder.extend_from_slice(nonce);
        binder.extend(self.field().encode_vec(meas));
        Xof::derive_seed(blind, &self.dst(USAGE_JOINT_RAND_PART, ctx), &binder)
    }

    fn joint_rand_seed(&self, ctx: &[u8], parts: &[Vec<u8>]) -> Vec<u8> {
        Xof::derive_seed(
            &[0; SEED],
            &self.dst(USAGE_JOINT_RAND_SEED, ctx),
            &parts.concat(),
        )
    }

    fn joint_rands(&self, ctx: &[u8], seed: &[u8]) -> Vec<u128> {
        let d = self.dst(USAGE_JOINT_RANDOMNESS, ctx);
        let n = self.kind.joint_rand_len();
        Xof::expand(&self.field(), seed, &d, &[1], n)
    }

    /// The servers' weights and spot: from the verify key, which only the
    /// servers hold, and the report's nonce.
    pub fn query_rands(
        &self,
        key: &[u8],
        ctx: &[u8],
        nonce: &[u8],
    ) -> Vec<u128> {
        let mut binder = vec![1];
        binder.extend_from_slice(nonce);
        let d = self.dst(USAGE_QUERY_RANDOMNESS, ctx);
        let n = self.kind.query_rand_len();
        Xof::expand(&self.field(), key, &d, &binder, n)
    }

    /// The client: a measurement in, a public share and one input share
    /// per server out. `rand` is rand_size() random bytes.
    pub fn shard(
        &self,
        ctx: &[u8],
        measurement: u128,
        nonce: &[u8],
        rand: &[u8],
    ) -> Result<(Vec<Vec<u8>>, Vec<InputShare>), String> {
        if nonce.len() != NONCE || rand.len() != self.rand_size() {
            return Err("shard: a 16-byte nonce and rand_size() bytes".into());
        }
        let f = self.field();
        let meas = self.kind.encode(measurement)?;
        let seeds: Vec<&[u8]> = rand.chunks(SEED).collect();
        let h = self.shares - 1;
        let jr = self.jr();
        // Helper j's seed (and blind), then the leader's blind and the
        // seed for the proof's own random numbers.
        let step = if jr { 2 } else { 1 };
        let helper = |j: usize| seeds[step * j];
        let helper_blind = |j: usize| seeds[step * j + 1];
        let rest = &seeds[step * h..];
        let (leader_blind, prove_seed) = if jr {
            (Some(rest[0]), rest[1])
        } else {
            (None, rest[0])
        };
        // The leader's pieces: the numbers minus every helper's pieces.
        let mut leader_meas = meas.clone();
        let mut parts = Vec::new();
        for j in 0..h {
            let hm = self.helper_meas(ctx, (j + 1) as u8, helper(j));
            for (l, x) in leader_meas.iter_mut().zip(&hm) {
                *l = f.sub(*l, *x);
            }
            if jr {
                let id = (j + 1) as u8;
                parts.push(self.joint_rand_part(
                    ctx,
                    id,
                    helper_blind(j),
                    &hm,
                    nonce,
                ));
            }
        }
        let mut joint_rand = Vec::new();
        if let Some(b) = leader_blind {
            parts.insert(
                0,
                self.joint_rand_part(ctx, 0, b, &leader_meas, nonce),
            );
            let seed = self.joint_rand_seed(ctx, &parts);
            joint_rand = self.joint_rands(ctx, &seed);
        }
        let d = self.dst(USAGE_PROVE_RANDOMNESS, ctx);
        let prove_rand =
            Xof::expand(&f, prove_seed, &d, &[1], self.kind.arity());
        let mut leader_proof =
            prove(self.kind, &meas, &prove_rand, &joint_rand);
        for j in 0..h {
            let hp = self.helper_proof(ctx, (j + 1) as u8, helper(j));
            for (l, x) in leader_proof.iter_mut().zip(&hp) {
                *l = f.sub(*l, *x);
            }
        }
        let mut out = vec![InputShare::Leader {
            meas: leader_meas,
            proof: leader_proof,
            blind: leader_blind.map(<[u8]>::to_vec),
        }];
        for j in 0..h {
            out.push(InputShare::Helper {
                seed: helper(j).to_vec(),
                blind: jr.then(|| helper_blind(j).to_vec()),
            });
        }
        Ok((parts, out))
    }

    /// A server's first step: its pieces of the opened numbers, from its
    /// input share, the report's nonce and public share, and the verify
    /// key.
    pub fn verify_init(
        &self,
        key: &[u8],
        ctx: &[u8],
        id: usize,
        nonce: &[u8],
        public: &[Vec<u8>],
        share: &InputShare,
    ) -> Result<(VerifyState, VerifierShare), String> {
        let (meas, proof, blind) = match (id, share) {
            (0, InputShare::Leader { meas, proof, blind }) => {
                (meas.clone(), proof.clone(), blind.clone())
            }
            (1.., InputShare::Helper { seed, blind }) => (
                self.helper_meas(ctx, id as u8, seed),
                self.helper_proof(ctx, id as u8, seed),
                blind.clone(),
            ),
            _ => return Err("the leader's share went to a helper".into()),
        };
        let out = self.kind.truncate(&self.field(), &meas);
        let (mut joint_rand, mut joint_seed, mut part) = (vec![], None, None);
        if self.jr() {
            let blind = blind.ok_or("no blind in a histogram's share")?;
            let mine =
                self.joint_rand_part(ctx, id as u8, &blind, &meas, nonce);
            if public.len() != self.shares {
                return Err("the public share has the wrong length".into());
            }
            // The client's claimed parts, with this server's own part
            // worked out again from its own pieces.
            let mut parts = public.to_vec();
            parts[id] = mine.clone();
            let seed = self.joint_rand_seed(ctx, &parts);
            joint_rand = self.joint_rands(ctx, &seed);
            joint_seed = Some(seed);
            part = Some(mine);
        }
        let qr = self.query_rands(key, ctx, nonce);
        let verifiers =
            query(self.kind, &meas, &proof, &qr, &joint_rand, self.shares)?;
        Ok((
            VerifyState { out, joint_seed },
            VerifierShare { verifiers, part },
        ))
    }

    /// Every server's verifier shares added up and judged; the verifier
    /// message is the joint randomness seed (or nothing for a count or a
    /// sum).
    pub fn verifier_shares_to_message(
        &self,
        ctx: &[u8],
        shares: &[VerifierShare],
    ) -> Result<Option<Vec<u8>>, String> {
        let f = self.field();
        let mut v = vec![0; self.kind.verifier_len()];
        for s in shares {
            if s.verifiers.len() != v.len() {
                return Err("a verifier share of the wrong length".into());
            }
            for (a, &b) in v.iter_mut().zip(&s.verifiers) {
                *a = f.add(*a, b);
            }
        }
        if !decide(self.kind, &v) {
            return Err("proof verifier check failed".into());
        }
        if !self.jr() {
            return Ok(None);
        }
        let parts: Option<Vec<Vec<u8>>> =
            shares.iter().map(|s| s.part.clone()).collect();
        let parts = parts.ok_or("a verifier share without its part")?;
        Ok(Some(self.joint_rand_seed(ctx, &parts)))
    }

    /// A server's last step: the joint randomness it used must be the one
    /// everyone's parts give; then its output share is ready.
    pub fn verify_next(
        &self,
        state: &VerifyState,
        message: &Option<Vec<u8>>,
    ) -> Result<Vec<u128>, String> {
        if *message != state.joint_seed {
            return Err("joint randomness check failed".into());
        }
        Ok(state.out.clone())
    }

    /// Output shares added up: a server's aggregate share.
    pub fn aggregate(&self, outs: &[Vec<u128>]) -> Vec<u128> {
        let f = self.field();
        let mut agg = vec![0; self.kind.output_len()];
        for o in outs {
            for (a, &x) in agg.iter_mut().zip(o) {
                *a = f.add(*a, x);
            }
        }
        agg
    }

    /// Every server's aggregate share added up: the answer.
    pub fn unshard(&self, aggs: &[Vec<u128>]) -> Vec<u128> {
        self.aggregate(aggs)
    }

    // --- Bytes on the wire (draft-22, section 7.2.7) ---

    pub fn encode_input_share(&self, s: &InputShare) -> Vec<u8> {
        let f = self.field();
        let (mut b, blind) = match s {
            InputShare::Leader { meas, proof, blind } => {
                let mut b = f.encode_vec(meas);
                b.extend(f.encode_vec(proof));
                (b, blind)
            }
            InputShare::Helper { seed, blind } => (seed.clone(), blind),
        };
        if let Some(x) = blind {
            b.extend_from_slice(x);
        }
        b
    }

    pub fn decode_input_share(
        &self,
        id: usize,
        b: &[u8],
    ) -> Result<InputShare, String> {
        let f = self.field();
        let blind_len = if self.jr() { SEED } else { 0 };
        if id == 0 {
            let m = f.size * self.kind.meas_len();
            let p = f.size * self.kind.proof_len();
            if b.len() != m + p + blind_len {
                return Err(format!(
                    "the leader's share is {} bytes; {} wanted",
                    b.len(),
                    m + p + blind_len
                ));
            }
            Ok(InputShare::Leader {
                meas: f.decode_vec(&b[..m])?,
                proof: f.decode_vec(&b[m..m + p])?,
                blind: self.jr().then(|| b[m + p..].to_vec()),
            })
        } else {
            if b.len() != SEED + blind_len {
                return Err(format!(
                    "a helper's share is {} bytes; {} wanted",
                    b.len(),
                    SEED + blind_len
                ));
            }
            Ok(InputShare::Helper {
                seed: b[..SEED].to_vec(),
                blind: self.jr().then(|| b[SEED..].to_vec()),
            })
        }
    }

    pub fn encode_public_share(&self, parts: &[Vec<u8>]) -> Vec<u8> {
        parts.concat()
    }

    pub fn decode_public_share(
        &self,
        b: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let want = if self.jr() { self.shares * SEED } else { 0 };
        if b.len() != want {
            return Err(format!(
                "the public share is {} bytes; {want} wanted",
                b.len()
            ));
        }
        Ok(b.chunks(SEED).map(<[u8]>::to_vec).collect())
    }

    pub fn encode_verifier_share(&self, s: &VerifierShare) -> Vec<u8> {
        let mut b = self.field().encode_vec(&s.verifiers);
        if let Some(p) = &s.part {
            b.extend_from_slice(p);
        }
        b
    }

    pub fn decode_verifier_share(
        &self,
        b: &[u8],
    ) -> Result<VerifierShare, String> {
        let f = self.field();
        let v = f.size * self.kind.verifier_len();
        let want = v + if self.jr() { SEED } else { 0 };
        if b.len() != want {
            return Err(format!(
                "a verifier share is {} bytes; {want} wanted",
                b.len()
            ));
        }
        Ok(VerifierShare {
            verifiers: f.decode_vec(&b[..v])?,
            part: self.jr().then(|| b[v..].to_vec()),
        })
    }

    pub fn decode_verifier_message(
        &self,
        b: &[u8],
    ) -> Result<Option<Vec<u8>>, String> {
        match (self.jr(), b.len()) {
            (false, 0) => Ok(None),
            (true, SEED) => Ok(Some(b.to_vec())),
            _ => Err(format!("a verifier message of {} bytes", b.len())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_the_draft() {
        // Prio3Count: a proof of 2 seeds and 3 heights; the leader's share
        // 6 numbers of 8 bytes, a helper's 32 bytes.
        let c = Prio3::new(Kind::Count, 2).unwrap();
        assert_eq!(c.kind.proof_len(), 5);
        assert_eq!(c.kind.verifier_len(), 4);
        // Prio3Sum with max 255: 8 bits, 8 uses, 16 spots, a proof of
        // 1 + 31 numbers.
        let s = Kind::Sum { max: 255 };
        assert_eq!((s.meas_len(), s.wire_len(), s.proof_len()), (8, 16, 32));
        // Prio3Histogram, 4 boxes in chunks of 2: 2 uses, 4 spots,
        // 4 seeds and 7 heights; 16-byte numbers.
        let h = Kind::Histogram {
            length: 4,
            chunk: 2,
        };
        assert_eq!((h.arity(), h.calls(), h.proof_len()), (4, 2, 11));
        assert_eq!(h.joint_rand_len(), 2);
    }

    #[test]
    fn the_range_checked_sum() {
        // max 1337: 11 bits; 10 ordinary ones worth 1 to 512 (1023 in
        // all) and a last one worth 1337 - 1023 = 314.
        let k = Kind::Sum { max: 1337 };
        let f = F64;
        for m in [0, 1, 1023, 1024, 1337] {
            let e = k.encode(m).unwrap();
            assert!(e.iter().all(|&b| b <= 1));
            assert_eq!(k.truncate(&f, &e), vec![m]);
        }
        assert!(k.encode(1338).is_err());
    }

    #[test]
    fn dst_bytes() {
        // version 18, class 0, Prio3Count (1), usage 1, then the context.
        assert_eq!(
            dst(1, USAGE_MEAS_SHARE, b"ctx"),
            [18, 0, 0, 0, 0, 1, 0, 1, b'c', b't', b'x']
        );
    }

    #[test]
    fn every_kind_round_trips_with_two_and_three_servers() {
        let ctx = b"huddle test";
        let key = [7u8; SEED];
        for kind in [
            Kind::Count,
            Kind::Sum { max: 1337 },
            Kind::Histogram {
                length: 5,
                chunk: 2,
            },
        ] {
            for n in [2, 3] {
                let v = Prio3::new(kind, n).unwrap();
                let rand: Vec<u8> =
                    (0..v.rand_size()).map(|i| (i * 7) as u8).collect();
                let nonce = [9u8; NONCE];
                let (public, shares) = v.shard(ctx, 1, &nonce, &rand).unwrap();
                let mut states = Vec::new();
                let mut vs = Vec::new();
                for (id, s) in shares.iter().enumerate() {
                    let b = v.encode_input_share(s);
                    let back = v.decode_input_share(id, &b).unwrap();
                    assert_eq!(&back, s);
                    let (st, vsh) = v
                        .verify_init(&key, ctx, id, &nonce, &public, s)
                        .unwrap();
                    states.push(st);
                    vs.push(vsh);
                }
                let msg = v.verifier_shares_to_message(ctx, &vs).unwrap();
                let outs: Vec<Vec<u128>> = states
                    .iter()
                    .map(|st| v.verify_next(st, &msg).unwrap())
                    .collect();
                let want = match kind {
                    Kind::Histogram { length, .. } => {
                        let mut h = vec![0; length];
                        h[1] = 1;
                        h
                    }
                    _ => vec![1],
                };
                assert_eq!(v.unshard(&outs), want, "{kind:?} {n}");
            }
        }
    }
}
