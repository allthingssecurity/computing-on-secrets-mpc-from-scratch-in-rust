//! Locked boxes (chapter 8): Yao's garbled circuits, for two friends.
//!
//! Ananya, the one who locks, gives every wire two keys: one that means 0
//! and one that means 1, random bytes that do not say which is which.
//! Every gate becomes a tray of four locked boxes, one for each pair of
//! input bits. A box opens with one key from each input wire, and holds
//! the output wire's key for that row of the gate's table.
//!
//! Bhuvan, who opens, holds one key per wire. At every gate he opens
//! exactly one box and gets one output key, without learning its meaning.
//! Only at the end does Ananya say what the answer wire's keys mean.
//!
//! - The lock is SHA-256 (veil's) of the two keys and the gate's number,
//!   cut to 16 bytes and laid over the output key with XOR: the same lock
//!   as the book's one-byte boxes, at full size.
//! - Point-and-permute (Beaver, Micali and Rogaway, STOC 1990): the last
//!   bit of every key is a colour dot, and a wire's two keys have opposite
//!   dots. The tray is sorted by the dots, which are random, so the order
//!   says nothing, and Bhuvan's two dots name the one box to open.
//! - NOT costs nothing: its output keys are its input keys with their
//!   meanings swapped. XOR and AND each cost a tray of four boxes.
//!
//! For learning: friends who follow the recipe, nothing constant-time.

use crate::bristol::{Circuit, Op};
use crate::random::Random;
use veil::sha256::Sha256;

/// A wire key: 16 random bytes. Its last bit is its colour dot.
pub type Key = [u8; 16];

/// The colour dot of a key: the lowest bit of its last byte.
pub fn dot(k: &Key) -> bool {
    k[15] & 1 == 1
}

/// Two fresh keys for one wire, [key for 0, key for 1], with opposite
/// dots. Which dot the 0-key gets is a coin toss.
pub fn fresh_pair(coins: &mut Random) -> [Key; 2] {
    let mut pair = [random_key(coins), random_key(coins)];
    let d = (pair[0][15] & 1) ^ 1;
    pair[1][15] = (pair[1][15] & 0xfe) | d;
    pair
}

/// 16 random bytes.
pub fn random_key(coins: &mut Random) -> Key {
    let mut k = [0u8; 16];
    k[..8].copy_from_slice(&coins.next_u64().to_be_bytes());
    k[8..].copy_from_slice(&coins.next_u64().to_be_bytes());
    k
}

/// The lock on one box: the first 16 bytes of SHA-256 of the left key,
/// the right key and the gate's number (so that the same two keys lock
/// different boxes in different gates).
pub fn pad(left: &Key, right: &Key, gate: u64) -> Key {
    let mut h = Sha256::new();
    h.update(left);
    h.update(right);
    h.update(&gate.to_be_bytes());
    let mut p = [0u8; 16];
    p.copy_from_slice(&h.finish()[..16]);
    p
}

/// XOR of two keys, byte by byte.
pub fn xor(a: &Key, b: &Key) -> Key {
    let mut out = *a;
    out.iter_mut().zip(b).for_each(|(x, y)| *x ^= y);
    out
}

/// A tray: four boxes of 16 bytes, sorted by the dots of the keys that
/// open them (box 2 × left dot + right dot).
pub type Tray = [Key; 4];

/// What Ananya hands Bhuvan: one tray per XOR or AND gate, in the order
/// of the file, and for each output wire the dot of its 0-key, which
/// turns the key he ends with into the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Garbled {
    pub trays: Vec<Tray>,
    pub decode: Vec<bool>,
}

/// One gate's tray. `left`, `right` and `out` are the three wires' key
/// pairs, `table` the gate's truth table (out bit for each input pair).
pub fn lock_tray(
    left: &[Key; 2],
    right: &[Key; 2],
    out: &[Key; 2],
    gate: u64,
    table: impl Fn(bool, bool) -> bool,
) -> Tray {
    let mut tray = [[0u8; 16]; 4];
    for a in [false, true] {
        for b in [false, true] {
            let (ka, kb) = (&left[a as usize], &right[b as usize]);
            // The dots, not the bits, say where the box goes.
            let at = 2 * dot(ka) as usize + dot(kb) as usize;
            let inside = &out[table(a, b) as usize];
            tray[at] = xor(inside, &pad(ka, kb, gate));
        }
    }
    tray
}

/// Ananya's work: a key pair for every wire, a tray for every XOR and
/// AND gate. `pair` makes each fresh pair of keys (random ones, or for a
/// test, chosen ones). Returns the garbled circuit and all the key pairs,
/// which only she keeps.
pub fn garble_with(
    c: &Circuit,
    mut pair: impl FnMut(usize) -> [Key; 2],
) -> Result<(Garbled, Vec<[Key; 2]>), String> {
    let mut keys = vec![[[0u8; 16]; 2]; c.wires];
    let inputs: usize = c.inputs.iter().sum();
    for (w, k) in keys.iter_mut().enumerate().take(inputs) {
        *k = pair(w);
    }
    let mut trays = Vec::new();
    for (n, g) in c.gates.iter().enumerate() {
        keys[g.out] = match g.op {
            Op::Xor | Op::And => {
                let out = pair(g.out);
                let and = g.op == Op::And;
                trays.push(lock_tray(
                    &keys[g.a],
                    &keys[g.b],
                    &out,
                    n as u64,
                    |a, b| if and { a & b } else { a ^ b },
                ));
                out
            }
            // NOT: the same two keys, meanings swapped. No box.
            Op::Inv => [keys[g.a][1], keys[g.a][0]],
            Op::Eqw => keys[g.a],
            Op::Eq(_) => return Err("EQ gates are not supported".into()),
        };
    }
    let decode = c
        .read_outputs(&keys)
        .concat()
        .iter()
        .map(|k| dot(&k[0]))
        .collect();
    Ok((Garbled { trays, decode }, keys))
}

/// `garble_with` and random keys.
pub fn garble(
    c: &Circuit,
    coins: &mut Random,
) -> Result<(Garbled, Vec<[Key; 2]>), String> {
    garble_with(c, |_| fresh_pair(coins))
}

/// Bhuvan's work: one key per input wire in, one key per output wire out.
/// At each gate his two dots name the box; his two keys open it.
pub fn evaluate(
    c: &Circuit,
    g: &Garbled,
    inputs: &[Key],
) -> Result<Vec<Key>, String> {
    let n: usize = c.inputs.iter().sum();
    if inputs.len() != n {
        return Err(format!("{} input keys, not {n}", inputs.len()));
    }
    let mut w = vec![[0u8; 16]; c.wires];
    w[..n].copy_from_slice(inputs);
    let mut trays = g.trays.iter();
    for (n, gate) in c.gates.iter().enumerate() {
        w[gate.out] = match gate.op {
            Op::Xor | Op::And => {
                let tray = trays.next().ok_or("too few trays")?;
                let (l, r) = (&w[gate.a], &w[gate.b]);
                let at = 2 * dot(l) as usize + dot(r) as usize;
                xor(&tray[at], &pad(l, r, n as u64))
            }
            Op::Inv | Op::Eqw => w[gate.a],
            Op::Eq(_) => return Err("EQ gates are not supported".into()),
        };
    }
    if trays.next().is_some() {
        return Err("more trays than gates".into());
    }
    Ok(c.read_outputs(&w).concat())
}

/// The answer bits from the keys Bhuvan ended with: his key's dot, flipped
/// where the 0-key's dot is 1.
pub fn decode(g: &Garbled, outs: &[Key]) -> Vec<bool> {
    outs.iter()
        .zip(&g.decode)
        .map(|(k, d)| dot(k) ^ d)
        .collect()
}

/// The trays and the decoding dots as bytes, for the network: 64 bytes a
/// tray, then the dots packed eight to a byte.
pub fn to_bytes(g: &Garbled) -> Vec<u8> {
    let mut b: Vec<u8> = g.trays.iter().flatten().flatten().copied().collect();
    b.extend(crate::gmw::pack(&g.decode));
    b
}

/// The other way; says what is wrong if the size does not fit.
pub fn from_bytes(
    b: &[u8],
    trays: usize,
    outputs: usize,
) -> Result<Garbled, String> {
    let want = 64 * trays + outputs.div_ceil(8);
    if b.len() != want {
        return Err(format!(
            "a garbled circuit of {} bytes, not {want}",
            b.len()
        ));
    }
    let t = b[..64 * trays]
        .chunks(64)
        .map(|c| {
            let mut tray = [[0u8; 16]; 4];
            for (k, key) in tray.iter_mut().enumerate() {
                key.copy_from_slice(&c[16 * k..16 * k + 16]);
            }
            tray
        })
        .collect();
    let decode = crate::gmw::unpack(&b[64 * trays..], outputs)?;
    Ok(Garbled { trays: t, decode })
}

/// How many trays a circuit needs: one per XOR and AND gate.
pub fn tray_count(c: &Circuit) -> usize {
    c.count(Op::Xor) + c.count(Op::And)
}

/// The book's one-byte boxes (sections 8.2 and 8.4), small enough to
/// work with a pencil and a table of SHA-256 bytes.
pub mod tiny {
    use veil::sha256::sha256;

    /// The first `n` bytes of SHA-256 of three bytes: the left key, the
    /// right key and the gate's number.
    pub fn pad(left: u8, right: u8, gate: u8, n: usize) -> Vec<u8> {
        sha256(&[left, right, gate])[..n].to_vec()
    }

    /// The dot of a one-byte key: odd or even.
    pub fn dot(k: u8) -> bool {
        k & 1 == 1
    }

    /// Yao's first way (section 8.2): each box holds the output key and a
    /// 0 byte, so that the right box shows itself by its 0; the tray is in
    /// the order `order` gives (the input bits of each box).
    pub fn tray_with_zeros(
        keys: [[u8; 2]; 3],
        gate: u8,
        order: [(bool, bool); 4],
        table: impl Fn(bool, bool) -> bool,
    ) -> [[u8; 2]; 4] {
        order.map(|(a, b)| {
            let (l, r) = (keys[0][a as usize], keys[1][b as usize]);
            let p = pad(l, r, gate, 2);
            [keys[2][table(a, b) as usize] ^ p[0], p[1]]
        })
    }

    /// Bhuvan tries his one pad on every box; the box whose second byte
    /// comes out 0 is his. Returns (box, output key) for each box that
    /// shows a 0.
    pub fn try_all(
        tray: &[[u8; 2]; 4],
        l: u8,
        r: u8,
        gate: u8,
    ) -> Vec<(usize, u8)> {
        let p = pad(l, r, gate, 2);
        (0..4)
            .filter(|&k| tray[k][1] ^ p[1] == 0)
            .map(|k| (k, tray[k][0] ^ p[0]))
            .collect()
    }

    /// With dots (section 8.4): one byte per box, the box at 2 × left dot
    /// + right dot.
    pub fn tray_with_dots(
        keys: [[u8; 2]; 3],
        gate: u8,
        table: impl Fn(bool, bool) -> bool,
    ) -> [u8; 4] {
        let mut tray = [0u8; 4];
        for a in [false, true] {
            for b in [false, true] {
                let (l, r) = (keys[0][a as usize], keys[1][b as usize]);
                let at = 2 * dot(l) as usize + dot(r) as usize;
                tray[at] =
                    keys[2][table(a, b) as usize] ^ pad(l, r, gate, 1)[0];
            }
        }
        tray
    }

    /// Bhuvan opens the one box his dots name.
    pub fn open(tray: &[u8; 4], l: u8, r: u8, gate: u8) -> (usize, u8) {
        let at = 2 * dot(l) as usize + dot(r) as usize;
        (at, tray[at] ^ pad(l, r, gate, 1)[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bristol::{Builder, bits_u64, greater_than, number};

    const AND: fn(bool, bool) -> bool = |a, b| a & b;
    const XOR: fn(bool, bool) -> bool = |a, b| a ^ b;

    #[test]
    fn tiny_gate_by_hand() {
        // Section 8.2: x's keys 37 and 200, y's 114 and 91, the output's
        // 58 and 163; the tray shuffled as (0,1), (1,1), (0,0), (1,0).
        let keys = [[37, 200], [114, 91], [58, 163]];
        let order =
            [(false, true), (true, true), (false, false), (true, false)];
        let tray = tiny::tray_with_zeros(keys, 0, order, AND);
        assert_eq!(tray, [[54, 203], [115, 194], [52, 238], [189, 81]]);
        // Bhuvan holds 200 and 91 (both yes): only the second box shows a 0.
        assert_eq!(tiny::pad(200, 91, 0, 2), [208, 194]);
        assert_eq!(tiny::try_all(&tray, 200, 91, 0), [(1, 163)]);
        // Section 8.4: the same keys with dots, one byte a box.
        let tray = tiny::tray_with_dots(keys, 0, AND);
        assert_eq!(tray, [189, 115, 52, 54]);
        assert_eq!(tiny::open(&tray, 200, 91, 0), (1, 163));
        for a in [false, true] {
            for b in [false, true] {
                let (l, r) = (keys[0][a as usize], keys[1][b as usize]);
                assert_eq!(
                    tiny::open(&tray, l, r, 0).1,
                    keys[2][(a & b) as usize]
                );
            }
        }
    }

    /// The book's one-byte keys walked through a circuit: the key Bhuvan
    /// holds on every wire, and the box he opens at every gate.
    fn tiny_walk(
        c: &crate::bristol::Circuit,
        keys: &[[u8; 2]],
        inputs: &[bool],
    ) -> (Vec<u8>, Vec<usize>) {
        let mut held: Vec<u8> = vec![0; c.wires];
        let mut bits = vec![false; c.wires];
        for (w, &b) in inputs.iter().enumerate() {
            held[w] = keys[w][b as usize];
            bits[w] = b;
        }
        let mut boxes = Vec::new();
        for (n, g) in c.gates.iter().enumerate() {
            let and = g.op == Op::And;
            let k = [keys[g.a], keys[g.b], keys[g.out]];
            let tray =
                tiny::tray_with_dots(k, n as u8, if and { AND } else { XOR });
            let (at, got) = tiny::open(&tray, held[g.a], held[g.b], n as u8);
            bits[g.out] = if and {
                bits[g.a] & bits[g.b]
            } else {
                bits[g.a] ^ bits[g.b]
            };
            assert_eq!(got, keys[g.out][bits[g.out] as usize]);
            held[g.out] = got;
            boxes.push(at);
        }
        (held, boxes)
    }

    #[test]
    fn one_bit_comparator_by_hand() {
        // Section 8.5: a0 = 1 (Ananya), b0 = 0 (Bhuvan).
        let keys = [[76, 141], [219, 48], [105, 22], [180, 59]];
        let (held, boxes) = tiny_walk(&greater_than(1), &keys, &[true, false]);
        assert_eq!(held, [141, 219, 22, 59]);
        assert_eq!(boxes, [3, 1]);
    }

    #[test]
    fn two_bit_comparator_by_hand() {
        // Section 8.5's table: a = 2, b = 1, chapter 7's wires 0 to 9.
        let keys = [
            [17, 230],
            [99, 4],
            [128, 201],
            [45, 172],
            [66, 251],
            [9, 120],
            [190, 33],
            [212, 87],
            [155, 70],
            [36, 117],
        ];
        let inputs = [false, true, true, false];
        let (held, boxes) = tiny_walk(&greater_than(2), &keys, &inputs);
        assert_eq!(held, [17, 4, 201, 45, 251, 9, 33, 87, 70, 117]);
        assert_eq!(boxes, [3, 3, 1, 1, 3, 2]);
    }

    /// Garble, then evaluate with the keys of the given input bits (the
    /// keys picked straight from Ananya's list: OT is tested in ot.rs).
    fn run(
        c: &crate::bristol::Circuit,
        inputs: &[Vec<bool>],
        seed: u64,
    ) -> Vec<bool> {
        let (g, keys) = garble(c, &mut Random::Seeded(seed)).unwrap();
        let bits = inputs.concat();
        let held: Vec<Key> = bits
            .iter()
            .enumerate()
            .map(|(w, &b)| keys[w][b as usize])
            .collect();
        decode(&g, &evaluate(c, &g, &held).unwrap())
    }

    #[test]
    fn garbled_comparator_agrees_with_the_clear() {
        let c2 = greater_than(2);
        for a in 0..4 {
            for b in 0..4 {
                let i = [bits_u64(a, 2), bits_u64(b, 2)];
                assert_eq!(run(&c2, &i, a * 4 + b), c2.eval(&i).unwrap()[0]);
            }
        }
        // 1,000 pairs of 64-bit numbers from a fixed seed, half of them
        // differing in one bit only; each garbled afresh.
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
            assert_eq!(run(&c, &i, k as u64), vec![x > y], "{x} > {y}");
        }
    }

    #[test]
    fn not_gates_cost_nothing() {
        // Who earns most among three (chapter 7) has one NOT: no tray.
        let c = crate::bristol::who_earns_most(8);
        let (g, _) = garble(&c, &mut Random::Seeded(1)).unwrap();
        assert_eq!(g.trays.len(), c.count(Op::And) + c.count(Op::Xor));
        for (a, b, x) in [(97, 89, 88), (88, 89, 97), (89, 97, 88), (9, 9, 9)] {
            let i = [bits_u64(a, 8), bits_u64(b, 8), bits_u64(x, 8)];
            let want = c.eval(&i).unwrap().concat();
            assert_eq!(run(&c, &i, a + b + x), want);
            assert!(number(&want) < 3);
        }
    }

    #[test]
    fn a_wrong_key_opens_no_box() {
        // One AND gate at full size. With his two keys Bhuvan makes one
        // pad; laid on any of the other three boxes it gives neither of
        // the output's keys. And a key that is not one of a wire's two
        // keys opens nothing either: 1,000 random tries.
        let mut b = Builder::new(&[1, 1]);
        let out = b.and(0, 1);
        let c = b.finish(&[vec![out]]);
        let mut coins = Random::Seeded(8);
        let (g, keys) = garble(&c, &mut coins).unwrap();
        let outs = keys[2];
        for x in [false, true] {
            for y in [false, true] {
                let (l, r) = (keys[0][x as usize], keys[1][y as usize]);
                let mine = 2 * dot(&l) as usize + dot(&r) as usize;
                for (at, closed) in g.trays[0].iter().enumerate() {
                    let got = xor(closed, &pad(&l, &r, 0));
                    if at == mine {
                        assert_eq!(got, outs[(x & y) as usize]);
                    } else {
                        assert!(!outs.contains(&got));
                    }
                }
            }
        }
        for _ in 0..1000 {
            let wrong = random_key(&mut coins);
            let r = keys[1][1];
            let at = 2 * dot(&wrong) as usize + dot(&r) as usize;
            let got = xor(&g.trays[0][at], &pad(&wrong, &r, 0));
            assert!(!outs.contains(&got));
        }
    }

    #[test]
    fn bhuvans_view_is_the_same_for_every_input() {
        // Chitra's question for the 2-bit comparator. Bhuvan's view is the
        // trays, one key per wire and the decoding dot. The keys' bytes are
        // coin tosses; the only pattern in them is the dots, and the dots
        // pick the boxes. For each of the 16 input pairs, try all 2^10 ways
        // Ananya's coins can give the 0-keys their dots: the dots Bhuvan
        // holds come up in every one of the 1,024 patterns exactly once,
        // whatever the inputs.
        let c = greater_than(2);
        let mut base = Random::Seeded(3);
        let fixed: Vec<[Key; 2]> =
            (0..c.wires).map(|_| fresh_pair(&mut base)).collect();
        for a in 0..4u64 {
            for b in 0..4u64 {
                let i = [bits_u64(a, 2), bits_u64(b, 2)];
                let mut seen = vec![0u32; 1 << c.wires];
                for pattern in 0..1usize << c.wires {
                    let (g, keys) = garble_with(&c, |w| {
                        let mut p = fixed[w];
                        let d = ((pattern >> w) & 1) as u8;
                        p[0][15] = (p[0][15] & 0xfe) | d;
                        p[1][15] = (p[1][15] & 0xfe) | (d ^ 1);
                        p
                    })
                    .unwrap();
                    let bits = i.concat();
                    let held: Vec<Key> = bits
                        .iter()
                        .enumerate()
                        .map(|(w, &v)| keys[w][v as usize])
                        .collect();
                    let mut w = held.clone();
                    w.resize(c.wires, [0; 16]);
                    for (n, gate) in c.gates.iter().enumerate() {
                        let at = 2 * dot(&w[gate.a]) as usize
                            + dot(&w[gate.b]) as usize;
                        w[gate.out] = xor(
                            &g.trays[n][at],
                            &pad(&w[gate.a], &w[gate.b], n as u64),
                        );
                    }
                    let dots = w
                        .iter()
                        .enumerate()
                        .fold(0, |s, (k, key)| s | (dot(key) as usize) << k);
                    seen[dots] += 1;
                    assert_eq!(decode(&g, &w[9..]), vec![a > b]);
                }
                assert!(seen.iter().all(|&n| n == 1), "a = {a}, b = {b}");
            }
        }
    }

    #[test]
    fn bytes_round_trip_and_bad_sizes_are_errors() {
        let c = greater_than(64);
        let (g, _) = garble(&c, &mut Random::Seeded(5)).unwrap();
        let b = to_bytes(&g);
        assert_eq!(b.len(), 254 * 64 + 1);
        assert_eq!(from_bytes(&b, 254, 1).unwrap(), g);
        assert!(from_bytes(&b[1..], 254, 1).is_err());
        let wrong = [vec![0u8; 3]];
        assert!(
            evaluate(
                &c,
                &g,
                &wrong
                    .concat()
                    .chunks(16)
                    .map(|_| [0u8; 16])
                    .collect::<Vec<_>>()
            )
            .is_err()
        );
    }
}
