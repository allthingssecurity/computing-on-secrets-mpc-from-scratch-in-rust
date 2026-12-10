//! Fewer, smaller boxes (chapter 9): free XOR and half-gates.
//!
//! Chapter 8 gave every wire two unrelated keys and every XOR and AND gate
//! a tray of four boxes. Here Ananya picks one secret offset, and every
//! wire's 1-key is its 0-key XOR that offset (Kolesnikov and Schneider,
//! ICALP 2008). Then the XOR of two keys is a key: an XOR gate needs no
//! box at all, and a NOT gate none either.
//!
//! An AND gate is cut into two halves (Zahur, Rosulek and Evans,
//! EUROCRYPT 2015, "Two Halves Make a Whole"): an AND with a bit Ananya
//! knows, and an AND with a bit Bhuvan knows. Each half is a tray of two
//! boxes whose first box is all zeros and is not sent, so an AND costs two
//! 16-byte boxes, 32 bytes.
//!
//! - The boxes are locked with a hash of one key and a tweak (the gate's
//!   number). By default it is fixed-key AES (veil's AES-128 under a key
//!   everyone knows), in the shape Guo, Katz, Wang and Yu (IEEE S&P 2020,
//!   section 7.4) give: H(k, t) = AES(AES(k) XOR t) XOR AES(k). SHA-256
//!   of the key and the tweak, cut to 16 bytes, is the other choice.
//! - Point-and-permute as in chapter 8: a key's last bit is its dot. The
//!   offset ends in a 1, so a wire's two keys always have opposite dots.
//!
//! For learning: friends who follow the recipe, nothing constant-time.

use crate::bristol::{Circuit, Op};
use crate::garble::{self, Key, Tray, dot, lock_tray, random_key, xor};
use crate::random::Random;
use veil::aes::Aes128;
use veil::sha256::Sha256;

/// The fixed AES key: anyone may know it; sixteen 0 bytes.
pub const FIXED_KEY: Key = [0; 16];

/// Which hash locks the boxes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hash {
    /// Fixed-key AES, two AES blocks per hash.
    Aes,
    /// SHA-256 of the key and the tweak, cut to 16 bytes.
    Sha256,
}

/// A hash, ready to use (the AES round keys are made once).
pub struct Hasher {
    kind: Hash,
    aes: Aes128,
}

impl Hasher {
    pub fn new(kind: Hash) -> Hasher {
        Hasher {
            kind,
            aes: Aes128::new(&FIXED_KEY),
        }
    }

    /// H(k, t): 16 bytes that look random, from one key and a tweak.
    pub fn hash(&self, k: &Key, tweak: u64) -> Key {
        let mut t = [0u8; 16];
        t[8..].copy_from_slice(&tweak.to_be_bytes());
        match self.kind {
            Hash::Aes => {
                // Guo, Katz, Wang and Yu (2020), 7.4: AES(AES(k) ^ t)
                // ^ AES(k), AES under the fixed, public key.
                let p = self.aes.encrypt_block(k);
                xor(&self.aes.encrypt_block(&xor(&p, &t)), &p)
            }
            Hash::Sha256 => {
                let mut h = Sha256::new();
                h.update(k);
                h.update(&t);
                let mut out = [0u8; 16];
                out.copy_from_slice(&h.finish()[..16]);
                out
            }
        }
    }
}

/// What only Ananya keeps: the offset, and the 0-key of every wire. The
/// 1-key of wire w is `zero[w] ^ offset`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notebook {
    pub offset: Key,
    pub zero: Vec<Key>,
}

impl Notebook {
    /// Wire w's key for the bit `b`.
    pub fn key(&self, w: usize, b: bool) -> Key {
        if b {
            xor(&self.zero[w], &self.offset)
        } else {
            self.zero[w]
        }
    }

    /// Wire w's two keys, [0-key, 1-key].
    pub fn pair(&self, w: usize) -> [Key; 2] {
        [self.key(w, false), self.key(w, true)]
    }
}

/// A fresh secret offset: 16 random bytes whose last bit is 1, so that
/// the two keys of every wire have opposite dots.
pub fn fresh_offset(coins: &mut Random) -> Key {
    let mut d = random_key(coins);
    d[15] |= 1;
    d
}

/// The answer wires' decoding dots: the dot of each one's 0-key.
fn decoding_dots(c: &Circuit, zero: &[Key]) -> Vec<bool> {
    c.read_outputs(zero).concat().iter().map(dot).collect()
}

/// Gives the input wires their 0-keys, and walks the gates the free-XOR
/// way: XOR and NOT cost no box, `and` is called for each AND gate with
/// the gate's number and the notebook so far, and returns the new
/// wire's 0-key.
fn walk_garbler(
    c: &Circuit,
    coins: &mut Random,
    mut and: impl FnMut(usize, usize, usize, &Notebook) -> Key,
) -> Result<Notebook, String> {
    let offset = fresh_offset(coins);
    let mut nb = Notebook {
        offset,
        zero: vec![[0; 16]; c.wires],
    };
    let inputs: usize = c.inputs.iter().sum();
    for k in nb.zero.iter_mut().take(inputs) {
        *k = random_key(coins);
    }
    for (n, g) in c.gates.iter().enumerate() {
        nb.zero[g.out] = match g.op {
            // Free XOR: the 0-keys XOR to the output's 0-key, and since
            // both 1-keys carry one offset, any pair XORs right.
            Op::Xor => xor(&nb.zero[g.a], &nb.zero[g.b]),
            // NOT: the output's 0-key is the input's 1-key.
            Op::Inv => xor(&nb.zero[g.a], &offset),
            Op::Eqw => nb.zero[g.a],
            Op::And => and(n, g.a, g.b, &nb),
            Op::Eq(_) => return Err("EQ gates are not supported".into()),
        };
    }
    Ok(nb)
}

// ---- Step 1: free XOR, with chapter 8's trays for AND --------------------

/// A free-XOR garbled circuit: one tray of four boxes per AND gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeXor {
    pub trays: Vec<Tray>,
    pub decode: Vec<bool>,
}

/// Ananya's work with free XOR: XOR and NOT cost nothing; each AND gate
/// is chapter 8's tray (SHA-256 pads), locked with keys that share one
/// offset.
pub fn garble_free_xor(
    c: &Circuit,
    coins: &mut Random,
) -> Result<(FreeXor, Notebook), String> {
    let mut trays = Vec::new();
    let mut fresh = Vec::new();
    for _ in 0..c.count(Op::And) {
        fresh.push(random_key(coins));
    }
    let mut next = fresh.into_iter();
    let nb = walk_garbler(c, coins, |n, a, b, nb| {
        let z = next.next().unwrap_or_default();
        let out = [z, xor(&z, &nb.offset)];
        let tray =
            lock_tray(&nb.pair(a), &nb.pair(b), &out, n as u64, |x, y| x & y);
        trays.push(tray);
        z
    })?;
    let decode = decoding_dots(c, &nb.zero);
    Ok((FreeXor { trays, decode }, nb))
}

/// Bhuvan's work with free XOR: XOR his two keys; open one box per AND.
pub fn evaluate_free_xor(
    c: &Circuit,
    g: &FreeXor,
    inputs: &[Key],
) -> Result<Vec<Key>, String> {
    let mut trays = g.trays.iter();
    walk_evaluator(c, inputs, |n, l, r| {
        let tray = trays.next().ok_or("too few trays")?;
        let at = 2 * dot(l) as usize + dot(r) as usize;
        Ok(xor(&tray[at], &garble::pad(l, r, n as u64)))
    })
}

/// Bhuvan's walk: a key per wire; XOR keys for XOR, the same key for NOT,
/// and `and` for each AND gate (the gate's number and his two keys).
fn walk_evaluator(
    c: &Circuit,
    inputs: &[Key],
    mut and: impl FnMut(usize, &Key, &Key) -> Result<Key, String>,
) -> Result<Vec<Key>, String> {
    let n: usize = c.inputs.iter().sum();
    if inputs.len() != n {
        return Err(format!("{} input keys, not {n}", inputs.len()));
    }
    let mut w = vec![[0u8; 16]; c.wires];
    w[..n].copy_from_slice(inputs);
    for (k, g) in c.gates.iter().enumerate() {
        w[g.out] = match g.op {
            Op::Xor => xor(&w[g.a], &w[g.b]),
            Op::Inv | Op::Eqw => w[g.a],
            Op::And => and(k, &w[g.a], &w[g.b])?,
            Op::Eq(_) => return Err("EQ gates are not supported".into()),
        };
    }
    Ok(c.read_outputs(&w).concat())
}

// ---- Step 2: half-gates --------------------------------------------------

/// A half-gates garbled circuit: two boxes per AND gate (Ananya's half,
/// Bhuvan's half), and the decoding dots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HalfGates {
    pub boxes: Vec<[Key; 2]>,
    pub decode: Vec<bool>,
}

/// Ananya's two boxes for one AND gate, number n, inputs a and b, and
/// the output's 0-key. Zahur, Rosulek and Evans (2015), figure 2.
pub fn and_boxes(
    h: &Hasher,
    nb: &Notebook,
    n: usize,
    a: usize,
    b: usize,
) -> ([Key; 2], Key) {
    let (j, k) = (2 * n as u64, 2 * n as u64 + 1);
    let (a0, a1) = (nb.key(a, false), nb.key(a, true));
    let (b0, b1) = (nb.key(b, false), nb.key(b, true));
    // Her coin r is the dot of b's 0-key: she knows r, and Bhuvan's dot
    // on b is b XOR r. So a AND b = (a AND r) XOR (a AND his dot).
    let r = dot(&b0);
    // Ananya's half, a AND r: two boxes opened by a's key; the one for
    // dot 0 is all zeros, so only the other is sent.
    let (ha0, ha1) = (h.hash(&a0, j), h.hash(&a1, j));
    let mut her_box = xor(&ha0, &ha1);
    if r {
        her_box = xor(&her_box, &nb.offset);
    }
    let mut her_zero = ha0;
    if dot(&a0) {
        her_zero = xor(&her_zero, &her_box);
    }
    // Bhuvan's half, a AND (his dot): two boxes opened by b's key; the
    // one he opens with dot 1 holds his half's 0-key XOR a's 0-key.
    let (hb0, hb1) = (h.hash(&b0, k), h.hash(&b1, k));
    let his_box = xor(&xor(&hb0, &hb1), &a0);
    let mut his_zero = hb0;
    if r {
        his_zero = xor(&his_zero, &xor(&his_box, &a0));
    }
    ([her_box, his_box], xor(&her_zero, &his_zero))
}

/// Bhuvan opens one AND gate: two hashes, at most two boxes.
pub fn open_and(
    h: &Hasher,
    boxes: &[Key; 2],
    n: usize,
    ka: &Key,
    kb: &Key,
) -> Key {
    let (j, k) = (2 * n as u64, 2 * n as u64 + 1);
    // Ananya's half: a's dot names the box (box 0 is zeros, not sent).
    let mut first = h.hash(ka, j);
    if dot(ka) {
        first = xor(&first, &boxes[0]);
    }
    // His half: with dot 1 on b, the box and his own a-key add a's part.
    let mut second = h.hash(kb, k);
    if dot(kb) {
        second = xor(&second, &xor(&boxes[1], ka));
    }
    xor(&first, &second)
}

/// Ananya's work with half-gates: XOR and NOT free, two boxes per AND.
pub fn garble(
    c: &Circuit,
    h: &Hasher,
    coins: &mut Random,
) -> Result<(HalfGates, Notebook), String> {
    let mut boxes = Vec::with_capacity(c.count(Op::And));
    let nb = walk_garbler(c, coins, |n, a, b, nb| {
        let (two, zero) = and_boxes(h, nb, n, a, b);
        boxes.push(two);
        zero
    })?;
    let decode = decoding_dots(c, &nb.zero);
    Ok((HalfGates { boxes, decode }, nb))
}

/// Bhuvan's work with half-gates: one key per input wire in, one key per
/// output wire out.
pub fn evaluate(
    c: &Circuit,
    g: &HalfGates,
    h: &Hasher,
    inputs: &[Key],
) -> Result<Vec<Key>, String> {
    let mut boxes = g.boxes.iter();
    let out = walk_evaluator(c, inputs, |n, ka, kb| {
        let two = boxes.next().ok_or("too few boxes")?;
        Ok(open_and(h, two, n, ka, kb))
    })?;
    if boxes.next().is_some() {
        return Err("more boxes than AND gates".into());
    }
    Ok(out)
}

/// The answer bits: each answer key's dot XOR its decoding dot.
pub fn decode(dots: &[bool], outs: &[Key]) -> Vec<bool> {
    outs.iter().zip(dots).map(|(k, d)| dot(k) ^ d).collect()
}

/// The boxes and decoding dots as bytes: 32 a gate, dots packed.
pub fn to_bytes(g: &HalfGates) -> Vec<u8> {
    let mut b: Vec<u8> = g.boxes.iter().flatten().flatten().copied().collect();
    b.extend(crate::gmw::pack(&g.decode));
    b
}

/// The other way; says what is wrong if the size does not fit.
pub fn from_bytes(
    b: &[u8],
    ands: usize,
    outputs: usize,
) -> Result<HalfGates, String> {
    let want = 32 * ands + outputs.div_ceil(8);
    if b.len() != want {
        return Err(format!("{} bytes of boxes, not {want}", b.len()));
    }
    let boxes = b[..32 * ands]
        .chunks(32)
        .map(|c| {
            let (mut x, mut y) = ([0u8; 16], [0u8; 16]);
            x.copy_from_slice(&c[..16]);
            y.copy_from_slice(&c[16..]);
            [x, y]
        })
        .collect();
    let decode = crate::gmw::unpack(&b[32 * ands..], outputs)?;
    Ok(HalfGates { boxes, decode })
}

/// Free XOR's trays as bytes: 64 a tray, dots packed.
pub fn free_xor_bytes(g: &FreeXor) -> Vec<u8> {
    let mut b: Vec<u8> = g.trays.iter().flatten().flatten().copied().collect();
    b.extend(crate::gmw::pack(&g.decode));
    b
}

/// The book's one-byte keys (sections 9.2 to 9.4): the offset, the XOR
/// gate for free, and one AND as two half-gates, small enough for a
/// pencil and a table of SHA-256 bytes.
pub mod tiny {
    use veil::sha256::sha256;

    /// The one-byte hash: the first byte of SHA-256 of two bytes, the key
    /// and the tweak.
    pub fn hash(k: u8, tweak: u8) -> u8 {
        sha256(&[k, tweak])[0]
    }

    /// The dot of a one-byte key: odd or even.
    pub fn dot(k: u8) -> bool {
        k & 1 == 1
    }

    /// One AND gate, number `n`, as two half-gates: Ananya's two boxes
    /// (her half's, his half's) and the two halves' 0-keys, from the
    /// 0-keys of a and b and the offset. The output's 0-key is the XOR
    /// of the halves' 0-keys.
    pub fn and_boxes(a0: u8, b0: u8, offset: u8, n: u8) -> ([u8; 2], [u8; 2]) {
        let (j, k) = (2 * n, 2 * n + 1);
        let (a1, b1) = (a0 ^ offset, b0 ^ offset);
        let r = dot(b0);
        let mut her_box = hash(a0, j) ^ hash(a1, j);
        if r {
            her_box ^= offset;
        }
        let her_zero = hash(a0, j) ^ if dot(a0) { her_box } else { 0 };
        let his_box = hash(b0, k) ^ hash(b1, k) ^ a0;
        let his_zero = hash(b0, k) ^ if r { his_box ^ a0 } else { 0 };
        ([her_box, his_box], [her_zero, his_zero])
    }

    /// Bhuvan opens it: his half-keys, and the output key.
    pub fn open(boxes: [u8; 2], ka: u8, kb: u8, n: u8) -> (u8, u8, u8) {
        let (j, k) = (2 * n, 2 * n + 1);
        let first = hash(ka, j) ^ if dot(ka) { boxes[0] } else { 0 };
        let second = hash(kb, k) ^ if dot(kb) { boxes[1] ^ ka } else { 0 };
        (first, second, first ^ second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bristol::{Builder, bits_u64, greater_than, number};

    // Sections 9.2 to 9.4: x keeps chapter 8's keys 37 and 200, so the
    // offset is 37 ^ 200 = 237; y's 0-key stays 114, its 1-key is 159.
    const OFFSET: u8 = 237;

    #[test]
    fn tiny_free_xor_by_hand() {
        assert_eq!(37 ^ 200, OFFSET);
        assert_eq!(114 ^ OFFSET, 159);
        let out0 = 37 ^ 114;
        assert_eq!((out0, out0 ^ OFFSET), (87, 186));
        for (x, y) in [(0u8, 0u8), (0, 1), (1, 0), (1, 1)] {
            let kx = if x == 1 { 200 } else { 37 };
            let ky = if y == 1 { 159 } else { 114 };
            let want = if x ^ y == 1 { 186 } else { 87 };
            assert_eq!(kx ^ ky, want);
        }
    }

    #[test]
    fn tiny_half_gates_by_hand() {
        // Section 9.4: one AND gate, number 0, x's 0-key 37, y's 114.
        let (boxes, halves) = tiny::and_boxes(37, 114, OFFSET, 0);
        assert_eq!(tiny::hash(37, 0), 187);
        assert_eq!(boxes, [BOX_HER, BOX_HIS]);
        assert_eq!(halves, [240, 65]);
        let out0 = halves[0] ^ halves[1];
        assert_eq!(out0, OUT0);
        for (x, y) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let ka = if x { 200 } else { 37 };
            let kb = if y { 159 } else { 114 };
            let (_, _, got) = tiny::open(boxes, ka, kb, 0);
            let want = if x & y { out0 ^ OFFSET } else { out0 };
            assert_eq!(got, want, "x = {x}, y = {y}");
        }
    }

    // The by-hand boxes, also printed by byhand.py (section 9.4).
    const BOX_HER: u8 = 75;
    const BOX_HIS: u8 = 180;
    const OUT0: u8 = 177;

    fn and_circuit() -> Circuit {
        let mut b = Builder::new(&[1, 1]);
        let out = b.and(0, 1);
        b.finish(&[vec![out]])
    }

    /// Garble with half-gates, then evaluate with the keys of the given
    /// input bits (picked from Ananya's notebook: OT is tested in ot.rs,
    /// and end to end by `huddle halfgates aes`).
    fn run(
        c: &Circuit,
        inputs: &[Vec<bool>],
        h: &Hasher,
        seed: u64,
    ) -> Vec<bool> {
        let (g, nb) = garble(c, h, &mut Random::Seeded(seed)).unwrap();
        let held: Vec<Key> = inputs
            .concat()
            .iter()
            .enumerate()
            .map(|(w, &b)| nb.key(w, b))
            .collect();
        decode(&g.decode, &evaluate(c, &g, h, &held).unwrap())
    }

    #[test]
    fn every_wire_has_one_offset() {
        let c = crate::bristol::who_earns_most(8);
        let h = Hasher::new(Hash::Aes);
        let (_, nb) = garble(&c, &h, &mut Random::Seeded(9)).unwrap();
        assert_eq!(nb.offset[15] & 1, 1);
        for w in 0..c.wires {
            let [k0, k1] = nb.pair(w);
            assert_eq!(xor(&k0, &k1), nb.offset);
            assert_ne!(dot(&k0), dot(&k1));
        }
    }

    #[test]
    fn half_gates_agree_with_the_clear() {
        for kind in [Hash::Aes, Hash::Sha256] {
            let h = Hasher::new(kind);
            let c1 = and_circuit();
            for (x, y) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                for seed in 0..64 {
                    let i = [bits_u64(x, 1), bits_u64(y, 1)];
                    assert_eq!(run(&c1, &i, &h, seed), vec![x & y == 1]);
                }
            }
            let c2 = greater_than(2);
            for a in 0..4 {
                for b in 0..4 {
                    let i = [bits_u64(a, 2), bits_u64(b, 2)];
                    let want = c2.eval(&i).unwrap()[0].clone();
                    assert_eq!(run(&c2, &i, &h, a * 4 + b), want);
                }
            }
        }
        // 1,000 pairs of 64-bit numbers, each garbled afresh, half of them
        // differing in one bit only.
        let h = Hasher::new(Hash::Aes);
        let c = greater_than(64);
        let mut r = Random::Seeded(20261210);
        let mut pairs = vec![(97, 89), (89, 97), (97, 97), (u64::MAX, 0)];
        while pairs.len() < 1000 {
            let x = r.next_u64();
            let y = if pairs.len() % 2 == 0 {
                r.next_u64()
            } else {
                x ^ (1 << (r.next_u64() % 64))
            };
            pairs.push((x, y));
        }
        for (k, &(x, y)) in pairs.iter().enumerate() {
            let i = [bits_u64(x, 64), bits_u64(y, 64)];
            assert_eq!(run(&c, &i, &h, k as u64), vec![x > y], "{x} > {y}");
        }
    }

    #[test]
    fn three_friends_and_not_gates() {
        let c = crate::bristol::who_earns_most(8);
        let h = Hasher::new(Hash::Aes);
        for (a, b, x) in [(97, 89, 88), (88, 89, 97), (89, 97, 88), (9, 9, 9)] {
            let i = [bits_u64(a, 8), bits_u64(b, 8), bits_u64(x, 8)];
            let want = c.eval(&i).unwrap().concat();
            assert_eq!(run(&c, &i, &h, a + b + x), want);
            assert!(number(&want) < 3);
        }
    }

    #[test]
    fn free_xor_agrees_with_the_clear() {
        let c = crate::bristol::who_earns_most(8);
        for (a, b, x) in [(97, 89, 88), (88, 89, 97), (89, 97, 88)] {
            let i = [bits_u64(a, 8), bits_u64(b, 8), bits_u64(x, 8)];
            let (g, nb) = garble_free_xor(&c, &mut Random::Seeded(a)).unwrap();
            assert_eq!(g.trays.len(), c.count(Op::And));
            let held: Vec<Key> = i
                .concat()
                .iter()
                .enumerate()
                .map(|(w, &v)| nb.key(w, v))
                .collect();
            let outs = evaluate_free_xor(&c, &g, &held).unwrap();
            assert_eq!(decode(&g.decode, &outs), c.eval(&i).unwrap().concat());
        }
    }

    #[test]
    fn a_wrong_key_opens_nothing() {
        // One AND gate. A key that is neither of a wire's two keys gives
        // an output key that is neither of the output's two: 1,000 tries
        // on each input wire.
        let c = and_circuit();
        let h = Hasher::new(Hash::Aes);
        let mut coins = Random::Seeded(8);
        let (g, nb) = garble(&c, &h, &mut coins).unwrap();
        let outs = nb.pair(2);
        for _ in 0..1000 {
            let wrong = random_key(&mut coins);
            for b in [false, true] {
                let got = open_and(&h, &g.boxes[0], 0, &wrong, &nb.key(1, b));
                assert!(!outs.contains(&got));
                let got = open_and(&h, &g.boxes[0], 0, &nb.key(0, b), &wrong);
                assert!(!outs.contains(&got));
            }
        }
    }

    #[test]
    fn whoever_knows_the_offset_can_flip_any_wire() {
        // Exercise 4's puzzle, counted: with the offset, Bhuvan turns
        // Ananya's key for x = 1 into her key for x = 0 and opens the gate
        // again; the AND now says 0 where it said 1, so he has learnt x.
        let c = and_circuit();
        let h = Hasher::new(Hash::Aes);
        let (g, nb) = garble(&c, &h, &mut Random::Seeded(4)).unwrap();
        let (kx, ky) = (nb.key(0, true), nb.key(1, true));
        let once = decode(&g.decode, &evaluate(&c, &g, &h, &[kx, ky]).unwrap());
        let flipped = xor(&kx, &nb.offset);
        let twice =
            decode(&g.decode, &evaluate(&c, &g, &h, &[flipped, ky]).unwrap());
        assert_eq!((once, twice), (vec![true], vec![false]));
    }

    #[test]
    fn bhuvans_view_is_the_same_for_every_input() {
        // Chitra's question for one AND gate. Bhuvan's view is the two
        // boxes, his two input keys, the output key and the decoding dot.
        // Fix every random byte but the dots (as chapter 8's test did),
        // and run through the dots Ananya's coins can give the two input
        // 0-keys: the dots Bhuvan holds come up in each of the four
        // patterns once, whatever x and y are.
        let h = Hasher::new(Hash::Aes);
        for x in [false, true] {
            for y in [false, true] {
                let mut seen = [0; 4];
                for pattern in 0..4u8 {
                    let mut nb = Notebook {
                        offset: [0x5a; 16],
                        zero: vec![[0x11; 16], [0x22; 16], [0; 16]],
                    };
                    nb.offset[15] |= 1;
                    nb.zero[0][15] = (nb.zero[0][15] & 0xfe) | (pattern & 1);
                    nb.zero[1][15] =
                        (nb.zero[1][15] & 0xfe) | ((pattern >> 1) & 1);
                    let (boxes, z) = and_boxes(&h, &nb, 0, 0, 1);
                    let (ka, kb) = (nb.key(0, x), nb.key(1, y));
                    let got = open_and(&h, &boxes, 0, &ka, &kb);
                    let want = if x & y { xor(&z, &nb.offset) } else { z };
                    assert_eq!(got, want);
                    seen[2 * dot(&ka) as usize + dot(&kb) as usize] += 1;
                }
                assert_eq!(seen, [1, 1, 1, 1], "x = {x}, y = {y}");
            }
        }
    }

    #[test]
    fn sizes_and_bytes_round_trip() {
        let c = greater_than(64);
        let h = Hasher::new(Hash::Aes);
        let (g, _) = garble(&c, &h, &mut Random::Seeded(5)).unwrap();
        let b = to_bytes(&g);
        assert_eq!(b.len(), 64 * 32 + 1);
        assert_eq!(from_bytes(&b, 64, 1).unwrap(), g);
        assert!(from_bytes(&b[1..], 64, 1).is_err());
        let (f, _) = garble_free_xor(&c, &mut Random::Seeded(5)).unwrap();
        assert_eq!(free_xor_bytes(&f).len(), 64 * 64 + 1);
    }

    #[test]
    fn the_two_hashes_differ_and_repeat() {
        let (a, s) = (Hasher::new(Hash::Aes), Hasher::new(Hash::Sha256));
        let k = [7u8; 16];
        assert_eq!(a.hash(&k, 3), a.hash(&k, 3));
        assert_ne!(a.hash(&k, 3), a.hash(&k, 4));
        assert_ne!(a.hash(&k, 3), s.hash(&k, 3));
    }
}
