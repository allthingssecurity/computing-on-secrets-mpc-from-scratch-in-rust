//! Circuits on shared bits (chapter 7): GMW, after Goldreich, Micali and
//! Wigderson, "How to Play ANY Mental Game" (STOC 1987).
//!
//! Every wire's bit is held as pieces, one per friend, whose XOR is the
//! bit: chapter 3's pieces on the 2-hour clock, where 1 + 1 = 0.
//!
//! - XOR gate: each friend XORs her own two pieces. No message.
//! - NOT gate: the first friend flips her piece. No message.
//! - AND gate: chapter 5's rectangle on the 2-hour clock, with a triple
//!   of bits (a, b, c = a AND b) that Malini deals the day before. Each
//!   friend reads out her pieces of d = x XOR a and e = y XOR b; then her
//!   piece of x AND y is c ^ (d & b) ^ (e & a), and the first friend also
//!   adds d & e.
//!
//! AND gates that do not wait for each other share a round, so the rounds
//! are: one to hand out the inputs, one per layer of AND gates (the AND
//! depth), and one to read out the answer.
//!
//! For learning: friends who follow the recipe, a dealer who never hears
//! what is read out, nothing constant-time.

use crate::bristol::{Circuit, Op};
use crate::net::Link;
use crate::random::Random;
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

/// One friend's pieces of a triple of bits: a, b and c = a AND b.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitTriple {
    pub a: bool,
    pub b: bool,
    pub c: bool,
}

/// A bit as `n` pieces whose XOR is the bit: n - 1 random, the last one
/// whatever makes them add up on the 2-hour clock.
pub fn split_bit(bit: bool, n: usize, coins: &mut Random) -> Vec<bool> {
    let mut pieces: Vec<bool> =
        (1..n).map(|_| coins.next_u64() & 1 == 1).collect();
    let others = pieces.iter().fold(false, |x, &p| x ^ p);
    pieces.push(bit ^ others);
    pieces
}

/// Malini's job, the day before: `count` triples of bits, each split into
/// pieces for `n` friends. Returns each friend's list.
pub fn deal(n: usize, count: usize, coins: &mut Random) -> Vec<Vec<BitTriple>> {
    let mut each = vec![Vec::with_capacity(count); n];
    for _ in 0..count {
        let a = coins.next_u64() & 1 == 1;
        let b = coins.next_u64() & 1 == 1;
        let (pa, pb) = (split_bit(a, n, coins), split_bit(b, n, coins));
        let pc = split_bit(a & b, n, coins);
        for (k, mine) in each.iter_mut().enumerate() {
            mine.push(BitTriple {
                a: pa[k],
                b: pb[k],
                c: pc[k],
            });
        }
    }
    each
}

/// The AND gate on pieces (chapter 5's rectangle, on the 2-hour clock):
/// d and e opened, her piece of x AND y. Only the first friend adds the
/// public tile d & e, or it would be counted once per friend.
pub fn and_piece(first: bool, d: bool, e: bool, t: &BitTriple) -> bool {
    t.c ^ (d & t.b) ^ (e & t.a) ^ (first & d & e)
}

/// Bits packed 8 to a byte, the first bit as the lowest bit of byte 0.
pub fn pack(bits: &[bool]) -> Vec<u8> {
    let mut b = vec![0u8; bits.len().div_ceil(8)];
    for (i, &bit) in bits.iter().enumerate() {
        b[i / 8] |= (bit as u8) << (i % 8);
    }
    b
}

/// The first `n` bits of `bytes` (the inverse of `pack`).
pub fn unpack(bytes: &[u8], n: usize) -> Result<Vec<bool>, String> {
    if bytes.len() != n.div_ceil(8) {
        return Err(format!("{} bytes for {n} bits", bytes.len()));
    }
    Ok((0..n).map(|i| (bytes[i / 8] >> (i % 8)) & 1 == 1).collect())
}

/// How a friend talks to the others, one round at a time.
pub trait Mesh {
    /// Sends `out[j]` to every other friend j (out[me] is not sent), then
    /// waits for one message from every other friend. One round.
    fn round(
        &mut self,
        what: &str,
        out: &[Vec<u8>],
    ) -> Result<Vec<Vec<u8>>, String>;
    /// Bytes sent so far.
    fn bytes_sent(&self) -> u64;
}

/// What one friend counted during a run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Count {
    pub rounds: usize,
    pub messages: usize,
    pub bytes: u64,
    pub ands: usize,
    /// The widest layer of AND gates.
    pub widest: usize,
    pub seconds: f64,
}

/// What one friend saw, for the book's ledger (with `--log`): each AND
/// layer's opened d and e bits, the first few layers only.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    pub opened: Vec<(Vec<bool>, Vec<bool>)>,
}

/// One friend's side of a whole circuit. Input k belongs to friend k
/// (`mine` is her own input's bits, wire 0 first); `triples` are her
/// pieces of Malini's, one per AND gate, used in layer order. Returns the
/// opened outputs, what she counted and what she saw.
pub fn run(
    c: &Circuit,
    me: usize,
    mesh: &mut dyn Mesh,
    mine: &[bool],
    triples: &[BitTriple],
    coins: &mut Random,
) -> Result<(Vec<Vec<bool>>, Count, Seen), String> {
    let n = c.inputs.len();
    if mine.len() != c.inputs[me] {
        return Err(format!(
            "{} bits, the input needs {}",
            mine.len(),
            c.inputs[me]
        ));
    }
    let t0 = Instant::now();
    let b0 = mesh.bytes_sent();
    let mut count = Count::default();
    let mut seen = Seen::default();
    // Round 1: each friend hands every other friend a piece of every bit
    // of her input, and keeps one.
    let mut out = vec![Vec::new(); n];
    let mut kept = Vec::with_capacity(mine.len());
    let mut sent: Vec<Vec<bool>> = vec![Vec::new(); n];
    for &bit in mine {
        let p = split_bit(bit, n, coins);
        for j in 0..n {
            if j == me {
                kept.push(p[j]);
            } else {
                sent[j].push(p[j]);
            }
        }
    }
    for j in 0..n {
        out[j] = pack(&sent[j]);
    }
    let got = mesh.round("input pieces", &out)?;
    count.rounds += 1;
    count.messages += n - 1;
    let mut w = vec![false; c.wires];
    let mut at = 0;
    for (k, &size) in c.inputs.iter().enumerate() {
        let bits = if k == me {
            kept.clone()
        } else {
            unpack(&got[k], size)?
        };
        w[at..at + size].copy_from_slice(&bits);
        at += size;
    }
    // Sort the gates into layers by AND depth: an AND gate at layer L
    // needs only wires from layers before L; the free gates at layer L
    // need that layer's ANDs.
    let depth = c.depths();
    let top = depth.iter().copied().max().unwrap_or(0);
    let mut ands = vec![Vec::new(); top + 1];
    let mut free = vec![Vec::new(); top + 1];
    for g in &c.gates {
        if g.op == Op::And {
            ands[depth[g.out]].push(*g);
        } else {
            free[depth[g.out]].push(*g);
        }
    }
    let mut next = 0; // the next unused triple
    for layer in 0..=top {
        let gates = &ands[layer];
        if !gates.is_empty() {
            let k = gates.len();
            if next + k > triples.len() {
                return Err(format!(
                    "{} triples, more AND gates",
                    triples.len()
                ));
            }
            let ts = &triples[next..next + k];
            // Each friend's pieces of d = x XOR a and e = y XOR b, all
            // the layer's d's then all its e's, in one message to each.
            let mut de: Vec<bool> =
                gates.iter().zip(ts).map(|(g, t)| w[g.a] ^ t.a).collect();
            de.extend(gates.iter().zip(ts).map(|(g, t)| w[g.b] ^ t.b));
            let msg = pack(&de);
            let got = mesh.round("d and e pieces", &vec![msg; n])?;
            for (j, m) in got.iter().enumerate() {
                if j != me {
                    let theirs = unpack(m, 2 * k)?;
                    de.iter_mut().zip(theirs).for_each(|(x, y)| *x ^= y);
                }
            }
            let (d, e) = de.split_at(k);
            for (i, g) in gates.iter().enumerate() {
                w[g.out] = and_piece(me == 0, d[i], e[i], &ts[i]);
            }
            if seen.opened.len() < 4 {
                seen.opened.push((d.to_vec(), e.to_vec()));
            }
            next += k;
            count.rounds += 1;
            count.messages += n - 1;
            count.ands += k;
            count.widest = count.widest.max(k);
        }
        for g in &free[layer] {
            w[g.out] = match g.op {
                Op::Xor => w[g.a] ^ w[g.b],
                // Flipping a bit is adding 1: one friend adds it.
                Op::Inv => w[g.a] ^ (me == 0),
                Op::Eqw => w[g.a],
                Op::Eq(v) => v & (me == 0),
                Op::And => unreachable!("AND gates are in `ands`"),
            };
        }
    }
    // The last round: everyone reads out her pieces of the outputs.
    let mine_out: Vec<bool> = c.read_outputs(&w).concat();
    let got = mesh.round("output pieces", &vec![pack(&mine_out); n])?;
    count.rounds += 1;
    count.messages += n - 1;
    let mut opened = mine_out.clone();
    for (j, m) in got.iter().enumerate() {
        if j != me {
            let theirs = unpack(m, opened.len())?;
            opened.iter_mut().zip(theirs).for_each(|(x, y)| *x ^= y);
        }
    }
    let mut outs = Vec::new();
    let mut at = 0;
    for &size in &c.outputs {
        outs.push(opened[at..at + size].to_vec());
        at += size;
    }
    count.bytes = mesh.bytes_sent() - b0;
    count.seconds = t0.elapsed().as_secs_f64();
    Ok((outs, count, seen))
}

/// The friends in one process, one thread each, talking over channels:
/// for tests and the exercises. A channel per pair keeps every pair's
/// messages in order, as a TCP connection does.
pub struct LocalMesh {
    me: usize,
    to: Vec<Option<Sender<Vec<u8>>>>,
    from: Vec<Option<Receiver<Vec<u8>>>>,
    sent: u64,
}

/// One `LocalMesh` for each of `n` friends.
pub fn local_meshes(n: usize) -> Vec<LocalMesh> {
    let mut to: Vec<Vec<Option<Sender<Vec<u8>>>>> =
        (0..n).map(|_| (0..n).map(|_| None).collect()).collect();
    let mut from: Vec<Vec<Option<Receiver<Vec<u8>>>>> =
        (0..n).map(|_| (0..n).map(|_| None).collect()).collect();
    for i in 0..n {
        for j in 0..n {
            if i != j {
                let (s, r) = channel();
                to[i][j] = Some(s);
                from[j][i] = Some(r);
            }
        }
    }
    to.into_iter()
        .zip(from)
        .enumerate()
        .map(|(me, (to, from))| LocalMesh {
            me,
            to,
            from,
            sent: 0,
        })
        .collect()
}

impl Mesh for LocalMesh {
    fn round(
        &mut self,
        what: &str,
        out: &[Vec<u8>],
    ) -> Result<Vec<Vec<u8>>, String> {
        for (j, s) in self.to.iter().enumerate() {
            if let Some(s) = s {
                s.send(out[j].clone())
                    .map_err(|_| format!("{what}: friend {j} left"))?;
                self.sent += out[j].len() as u64;
            }
        }
        let mut got = vec![Vec::new(); self.to.len()];
        for (j, r) in self.from.iter().enumerate() {
            if let Some(r) = r {
                got[j] =
                    r.recv().map_err(|_| format!("{what}: friend {j} left"))?;
            }
        }
        let _ = self.me;
        Ok(got)
    }

    fn bytes_sent(&self) -> u64 {
        self.sent
    }
}

/// A whole run in one process: Malini deals (seeded with `seed + 10`, as in
/// chapter 5), and friend k, seeded with `seed + k`, brings input k.
/// Returns the opened outputs (the same for every friend) and each
/// friend's count.
pub fn run_local(
    c: &Circuit,
    inputs: &[Vec<bool>],
    seed: u64,
) -> Result<(Vec<Vec<bool>>, Vec<Count>), String> {
    let n = c.inputs.len();
    let ands = c.count(Op::And);
    let dealt = deal(n, ands, &mut Random::Seeded(seed + 10));
    let handles: Vec<_> = local_meshes(n)
        .into_iter()
        .zip(dealt)
        .enumerate()
        .map(|(k, (mut mesh, triples))| {
            let (c, mine) = (c.clone(), inputs[k].clone());
            thread::spawn(move || {
                let mut coins = Random::Seeded(seed + k as u64);
                run(&c, k, &mut mesh, &mine, &triples, &mut coins)
            })
        })
        .collect();
    let mut outs = Vec::new();
    let mut counts = Vec::new();
    for h in handles {
        let (o, count, _) =
            h.join().map_err(|_| "a friend's thread failed")??;
        outs.push(o);
        counts.push(count);
    }
    if outs.windows(2).any(|p| p[0] != p[1]) {
        return Err("the friends opened different answers".into());
    }
    Ok((outs.remove(0), counts))
}

/// Tags of the messages between processes.
pub const TAG_HELLO: u8 = 0x68; // who is calling: a friend's number, or Malini's
pub const TAG_TRIPLES: u8 = 0x74; // Malini's pieces: all a's, then b's, then c's
pub const TAG_ROUND: u8 = 0x72; // one round's pieces
/// Malini's number in the hello message (chapter 5's dealer number).
pub const MALINI: u8 = crate::net::DEALER;

/// The friends as processes on 127.0.0.1: friend k listens on
/// `first_port + k`, calls every friend before her, and takes calls from
/// every friend after her, and from Malini.
pub struct TcpMesh {
    me: usize,
    links: Vec<Option<Link>>,
    /// Malini's message, if she called.
    pub from_malini: Option<Vec<u8>>,
}

impl TcpMesh {
    pub fn connect(
        me: usize,
        n: usize,
        first_port: u16,
        malini: bool,
        log: bool,
    ) -> Result<TcpMesh, String> {
        let port = first_port + me as u16;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .map_err(|e| format!("listening on port {port}: {e}"))?;
        let mut links: Vec<Option<Link>> = (0..n).map(|_| None).collect();
        for (j, slot) in links.iter_mut().enumerate().take(me) {
            let mut l = Link::connect(first_port + j as u16)?;
            l.send(TAG_HELLO, "hello", &[me as u8])?;
            *slot = Some(l);
        }
        let mut from_malini = None;
        let calls = n - 1 - me + malini as usize;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let start = Instant::now();
        let mut taken = 0;
        while taken < calls {
            match listener.accept() {
                Ok((s, _)) => {
                    let mut l = Link::over(s)?;
                    let who = l.receive(TAG_HELLO, "hello")?;
                    match who.first() {
                        Some(&MALINI) => {
                            from_malini = Some(
                                l.receive(TAG_TRIPLES, "Malini's triples")?,
                            )
                        }
                        Some(&j) if (j as usize) > me && (j as usize) < n => {
                            links[j as usize] = Some(l);
                        }
                        _ => return Err(format!("a call from {who:?}")),
                    }
                    taken += 1;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if start.elapsed() > crate::net::PATIENCE {
                        return Err(format!(
                            "waited for {} calls on port {port}",
                            calls - taken
                        ));
                    }
                    thread::sleep(Duration::from_millis(2));
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        for l in links.iter_mut().flatten() {
            l.log = log;
            l.sent = 0;
            l.received = 0;
        }
        Ok(TcpMesh {
            me,
            links,
            from_malini,
        })
    }
}

impl Mesh for TcpMesh {
    fn round(
        &mut self,
        what: &str,
        out: &[Vec<u8>],
    ) -> Result<Vec<Vec<u8>>, String> {
        for (j, l) in self.links.iter_mut().enumerate() {
            if let Some(l) = l {
                l.send(TAG_ROUND, what, &out[j])?;
            }
        }
        let mut got = vec![Vec::new(); self.links.len()];
        for (j, l) in self.links.iter_mut().enumerate() {
            if let Some(l) = l {
                got[j] = l.receive(TAG_ROUND, what)?;
            }
        }
        let _ = self.me;
        Ok(got)
    }

    fn bytes_sent(&self) -> u64 {
        self.links.iter().flatten().map(|l| l.sent).sum()
    }
}

/// Malini's triples for one friend as one message: all the a pieces packed,
/// then the b pieces, then the c pieces.
pub fn pack_triples(t: &[BitTriple]) -> Vec<u8> {
    let a: Vec<bool> = t.iter().map(|x| x.a).collect();
    let b: Vec<bool> = t.iter().map(|x| x.b).collect();
    let c: Vec<bool> = t.iter().map(|x| x.c).collect();
    [pack(&a), pack(&b), pack(&c)].concat()
}

pub fn unpack_triples(
    bytes: &[u8],
    count: usize,
) -> Result<Vec<BitTriple>, String> {
    let k = count.div_ceil(8);
    if bytes.len() != 3 * k {
        return Err(format!("{} bytes of triples for {count}", bytes.len()));
    }
    let (a, b, c) = (
        unpack(&bytes[..k], count)?,
        unpack(&bytes[k..2 * k], count)?,
        unpack(&bytes[2 * k..], count)?,
    );
    Ok((0..count)
        .map(|i| BitTriple {
            a: a[i],
            b: b[i],
            c: c[i],
        })
        .collect())
}

/// Malini's process: deals `count` triples to `n` friends and leaves. She
/// hears nothing back. Returns the bytes she sent.
pub fn malini_deals(
    n: usize,
    count: usize,
    first_port: u16,
    coins: &mut Random,
) -> Result<u64, String> {
    let dealt = deal(n, count, coins);
    let mut bytes = 0;
    for (k, mine) in dealt.iter().enumerate() {
        let mut l = Link::connect(first_port + k as u16)?;
        l.send(TAG_HELLO, "hello", &[MALINI])?;
        l.send(TAG_TRIPLES, "triples", &pack_triples(mine))?;
        bytes += l.sent;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bristol::{bits_u64, greater_than, number, who_earns_most};

    #[test]
    fn tiny_and() {
        // Section 7.5 by hand: Ananya's yes and Bhuvan's yes, one AND.
        // x = 1 as pieces 0 (A) and 1 (B); y = 1 as 1 and 0. Malini's
        // a = 1 (pieces 1, 0), b = 0 (1, 1), c = 0 (1, 1).
        let ta = BitTriple {
            a: true,
            b: true,
            c: true,
        };
        let tb = BitTriple {
            a: false,
            b: true,
            c: true,
        };
        let (xa, xb, ya, yb) = (false, true, true, false);
        let (da, db) = (xa ^ ta.a, xb ^ tb.a);
        let (ea, eb) = (ya ^ ta.b, yb ^ tb.b);
        assert_eq!((da, db, ea, eb), (true, true, false, true));
        let (d, e) = (da ^ db, ea ^ eb);
        assert_eq!((d, e), (false, true));
        let (za, zb) =
            (and_piece(true, d, e, &ta), and_piece(false, d, e, &tb));
        assert_eq!((za, zb), (false, true));
        assert!(za ^ zb);
    }

    #[test]
    fn two_bit_comparator_by_hand() {
        // Section 7.6: a = 2 (Ananya's), b = 1 (Bhuvan's) on shared bits,
        // wire by wire, with the book's pieces and Malini's two triples.
        let c = crate::bristol::greater_than(2);
        let mut w =
            [(true, true), (false, true), (true, false), (true, true)].to_vec();
        w.resize(c.wires, (false, false));
        let t = |a: (bool, bool, bool)| BitTriple {
            a: a.0,
            b: a.1,
            c: a.2,
        };
        let triples = [
            (t((false, true, true)), t((true, false, false))),
            (t((true, false, true)), t((true, true, true))),
        ];
        let mut next = 0;
        let mut opened = Vec::new();
        for g in &c.gates {
            w[g.out] = match g.op {
                Op::Xor => (w[g.a].0 ^ w[g.b].0, w[g.a].1 ^ w[g.b].1),
                _ => {
                    let (ta, tb) = &triples[next];
                    next += 1;
                    let d = w[g.a].0 ^ ta.a ^ w[g.a].1 ^ tb.a;
                    let e = w[g.b].0 ^ ta.b ^ w[g.b].1 ^ tb.b;
                    opened.push((d, e));
                    (and_piece(true, d, e, ta), and_piece(false, d, e, tb))
                }
            };
        }
        assert_eq!(opened, [(false, true), (true, false)]);
        let pieces: Vec<(u8, u8)> =
            w[4..].iter().map(|&(a, b)| (a as u8, b as u8)).collect();
        assert_eq!(pieces, [(0, 1), (1, 1), (1, 0), (1, 0), (1, 0), (0, 1)]);
    }

    #[test]
    fn every_and_with_every_triple() {
        // Two friends: every x and y, every way to split them, every
        // triple and every way to split it: 2^9 = 512 runs. The
        // product is always right, and the opened (d, e) is each of the
        // four pairs equally often for every (x, y): it says nothing.
        let bit = |v: u32, i: u32| (v >> i) & 1 == 1;
        for x in [false, true] {
            for y in [false, true] {
                let mut seen = [0u32; 4];
                // Seven bits: a, b, Ananya's a, b and c, her x and y.
                for v in 0..128u32 {
                    let (a, b) = (bit(v, 0), bit(v, 1));
                    let ta = BitTriple {
                        a: bit(v, 2),
                        b: bit(v, 3),
                        c: bit(v, 4),
                    };
                    let tb = BitTriple {
                        a: a ^ ta.a,
                        b: b ^ ta.b,
                        c: (a & b) ^ ta.c,
                    };
                    let (xa, ya) = (bit(v, 5), bit(v, 6));
                    let (xb, yb) = (x ^ xa, y ^ ya);
                    let d = (xa ^ ta.a) ^ (xb ^ tb.a);
                    let e = (ya ^ ta.b) ^ (yb ^ tb.b);
                    let z = and_piece(true, d, e, &ta)
                        ^ and_piece(false, d, e, &tb);
                    assert_eq!(z, x & y);
                    seen[(d as usize) * 2 + e as usize] += 1;
                }
                assert_eq!(seen, [32; 4]);
            }
        }
    }

    #[test]
    fn comparator_two_and_three_friends() {
        let gt = greater_than(64);
        for (a, b) in [(97, 89), (89, 97), (97, 97), (0, u64::MAX)] {
            let (out, counts) =
                run_local(&gt, &[bits_u64(a, 64), bits_u64(b, 64)], 5).unwrap();
            assert_eq!(out[0][0], a > b);
            // 1 round of inputs, 64 AND layers, 1 round of answers.
            assert_eq!(counts[0].rounds, 66);
            assert_eq!(counts[0].bytes, 8 + 64 + 1);
        }
        let most = who_earns_most(64);
        for (s, want) in [([97, 89, 88], 0), ([1, 3, 2], 1), ([1, 2, 3], 2)] {
            let ins: Vec<Vec<bool>> =
                s.iter().map(|&x| bits_u64(x, 64)).collect();
            let (out, counts) = run_local(&most, &ins, 9).unwrap();
            assert_eq!(number(&out[0]), want);
            assert_eq!(counts[0].rounds, 132);
        }
    }

    #[test]
    fn packing() {
        let bits = [true, false, false, true, true, true, false, false, true];
        assert_eq!(pack(&bits), [0b0011_1001, 1]);
        assert_eq!(unpack(&pack(&bits), 9).unwrap(), bits);
        assert!(unpack(&[1, 2, 3], 9).is_err());
        let t = deal(3, 20, &mut Random::Seeded(1));
        for k in 0..20 {
            let x = |f: fn(&BitTriple) -> bool| {
                t.iter().fold(false, |s, m| s ^ f(&m[k]))
            };
            assert_eq!(x(|t| t.c), x(|t| t.a) & x(|t| t.b));
        }
        assert_eq!(unpack_triples(&pack_triples(&t[0]), 20).unwrap(), t[0]);
    }
}
