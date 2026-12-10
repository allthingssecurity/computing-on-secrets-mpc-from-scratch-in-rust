//! OT extension: 128 slow oblivious transfers, done once, stretched into
//! as many fast ones as the friends need (Ishai, Kilian, Nissim and
//! Petrank, "Extending Oblivious Transfers Efficiently", CRYPTO 2003; the
//! version for friends who follow the recipe).
//!
//! The picture is a grid of bits, m rows (one per OT wanted) by 128
//! columns. Bhuvan, who will choose, fills it with random bits T. Ananya,
//! who will send, holds 128 secret bits s, one per column. For each
//! column i they run one slow OT the other way round: Bhuvan offers the
//! column t_i and the column t_i XOR r (r = his m choices, top to bottom),
//! and Ananya takes the one s_i names. Her grid Q, read across, then has
//!
//!   row j of Q = row j of T,            if Bhuvan's choice r_j is 0
//!              = row j of T XOR s,      if r_j is 1
//!
//! so her two keys for OT j are row q_j and q_j XOR s, and Bhuvan knows
//! exactly one of them, t_j. The 128 slow OTs carry only 16-byte seeds;
//! both stretch the seeds into columns with AES-128 (veil's), and only
//! the differences are sent. Keys become pads through SHA-256 (veil's).
//!
//! For learning only: not constant-time, never for real secrets.

use crate::dh::Setting;
use crate::net::Link;
use crate::ot;
use crate::random::Random;
use veil::aes::Aes128;
use veil::sha256::Sha256;

/// The number of slow OTs (columns): 128, so that guessing Ananya's s is
/// one chance in 2^128.
pub const K: usize = 128;

/// A 16-byte seed stretched into `len` bytes: AES-128 with the seed as
/// its key, encrypting the counter `from`, `from + 1`, ... (one 16-byte
/// block each). Nobody without the seed can tell the bytes from random.
pub fn stretch(seed: &[u8; 16], from: u64, len: usize) -> Vec<u8> {
    let aes = Aes128::new(seed);
    let mut out = Vec::with_capacity(len.div_ceil(16) * 16);
    for k in 0..len.div_ceil(16) as u64 {
        let mut block = [0u8; 16];
        block[8..].copy_from_slice(&(from + k).to_be_bytes());
        out.extend_from_slice(&aes.encrypt_block(&block));
    }
    out.truncate(len);
    out
}

/// The grid read across: column i's bit j becomes bit i of row j. Each
/// of the 128 columns holds `m` bits (bit j is bit j % 8 of byte j / 8);
/// each row is one u128 (bit i is column i).
pub fn rows_from_columns(columns: &[Vec<u8>], m: usize) -> Vec<u128> {
    let mut rows = vec![0u128; m];
    for (i, col) in columns.iter().enumerate() {
        for (j, row) in rows.iter_mut().enumerate() {
            let bit = (col[j / 8] >> (j % 8)) & 1;
            *row |= (bit as u128) << i;
        }
    }
    rows
}

/// The pad for OT number j from a 128-bit row: the first `len` bytes of
/// SHA-256(j, row). The hash breaks the link between rows: q_j and
/// q_j XOR s differ by the same s in every row, their hashes by nothing
/// anyone can see.
pub fn pad(j: u64, row: u128, len: usize) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update(&j.to_be_bytes());
    h.update(&row.to_be_bytes());
    h.finish()[..len.min(32)].to_vec()
}

/// m choices as bytes, 8 to a byte, choice j in bit j % 8 of byte j / 8.
fn bits_to_bytes(bits: &[bool]) -> Vec<u8> {
    let mut b = vec![0u8; bits.len().div_ceil(8)];
    for (j, &x) in bits.iter().enumerate() {
        b[j / 8] |= (x as u8) << (j % 8);
    }
    b
}

/// Ananya's side, the sender of the extended OTs: her secret s and, for
/// each column, the one seed of Bhuvan's pair that s_i chose.
pub struct ExtSender {
    s: u128,
    seeds: Vec<[u8; 16]>,
    /// How far the stretched columns have been used (AES blocks), and the
    /// next OT's number: each batch continues where the last stopped.
    block: u64,
    next: u64,
}

/// Bhuvan's side, the chooser: both seeds of every column.
pub struct ExtChooser {
    seeds: Vec<[[u8; 16]; 2]>,
    block: u64,
    next: u64,
}

impl ExtSender {
    /// After the slow OTs: her s and the seeds she received.
    pub fn new(s: u128, seeds: Vec<[u8; 16]>) -> ExtSender {
        ExtSender {
            s,
            seeds,
            block: 0,
            next: 0,
        }
    }

    /// Her grid Q, read across, from Bhuvan's differences u (128 columns
    /// of m bits): column i is stretch(her seed) XOR (u_i if s_i is 1).
    pub fn rows(&mut self, u: &[Vec<u8>], m: usize) -> Vec<u128> {
        let len = m.div_ceil(8);
        let columns: Vec<Vec<u8>> = (0..K)
            .map(|i| {
                let mut col = stretch(&self.seeds[i], self.block, len);
                if (self.s >> i) & 1 == 1 {
                    col = ot::xor(&col, &u[i]);
                }
                col
            })
            .collect();
        self.block += len.div_ceil(16) as u64;
        rows_from_columns(&columns, m)
    }

    /// Both pads of every OT in the batch: from q_j and from q_j XOR s.
    pub fn pads(&mut self, rows: &[u128], len: usize) -> Vec<[Vec<u8>; 2]> {
        let first = self.next;
        self.next += rows.len() as u64;
        rows.iter()
            .enumerate()
            .map(|(k, &q)| {
                let j = first + k as u64;
                [pad(j, q, len), pad(j, q ^ self.s, len)]
            })
            .collect()
    }
}

impl ExtChooser {
    pub fn new(seeds: Vec<[[u8; 16]; 2]>) -> ExtChooser {
        ExtChooser {
            seeds,
            block: 0,
            next: 0,
        }
    }

    /// His grid T (from his first seeds), read across, and the 128
    /// differences u_i = stretch(seed 0) XOR stretch(seed 1) XOR r that he
    /// sends Ananya.
    pub fn grid(&mut self, choices: &[bool]) -> (Vec<u128>, Vec<Vec<u8>>) {
        let m = choices.len();
        let len = m.div_ceil(8);
        let r = bits_to_bytes(choices);
        let mut t = Vec::with_capacity(K);
        let mut u = Vec::with_capacity(K);
        for [s0, s1] in &self.seeds {
            let t_i = stretch(s0, self.block, len);
            let other = stretch(s1, self.block, len);
            u.push(ot::xor(&ot::xor(&t_i, &other), &r));
            t.push(t_i);
        }
        self.block += len.div_ceil(16) as u64;
        (rows_from_columns(&t, m), u)
    }

    /// His one pad for each OT in the batch: from t_j.
    pub fn pads(&mut self, rows: &[u128], len: usize) -> Vec<Vec<u8>> {
        let first = self.next;
        self.next += rows.len() as u64;
        rows.iter()
            .enumerate()
            .map(|(k, &t)| pad(first + k as u64, t, len))
            .collect()
    }
}

/// The slow part, the roles turned round: Bhuvan (the extension's
/// chooser) offers 128 pairs of random seeds by clock-trick OT, and
/// Ananya (its sender) takes one of each pair with her secret bits s.
/// This is her side.
pub fn setup_sender(
    link: &mut Link,
    s: &Setting,
    coins: &mut Random,
) -> Result<ExtSender, String> {
    let secret = ((coins.next_u64() as u128) << 64) | coins.next_u64() as u128;
    let choices: Vec<bool> = (0..K).map(|i| (secret >> i) & 1 == 1).collect();
    let got = ot::choose_many(link, s, &choices, 16, coins)?;
    let seeds = got.iter().map(|g| g[..].try_into().unwrap()).collect();
    Ok(ExtSender::new(secret, seeds))
}

/// Bhuvan's side of the slow part.
pub fn setup_chooser(
    link: &mut Link,
    s: &Setting,
    coins: &mut Random,
) -> Result<ExtChooser, String> {
    let mut seeds = Vec::with_capacity(K);
    for _ in 0..K {
        let mut pair = [[0u8; 16]; 2];
        for seed in pair.iter_mut() {
            seed[..8].copy_from_slice(&coins.next_u64().to_be_bytes());
            seed[8..].copy_from_slice(&coins.next_u64().to_be_bytes());
        }
        seeds.push(pair);
    }
    let pairs: Vec<[Vec<u8>; 2]> = seeds
        .iter()
        .map(|[a, b]| [a.to_vec(), b.to_vec()])
        .collect();
    ot::send_many(link, s, &pairs, coins)?;
    Ok(ExtChooser::new(seeds))
}

pub const TAG_U: u8 = 0x75;
pub const TAG_PAIRS: u8 = 0x70;

/// One batch of fast OTs, Ananya's side: every pair locked with its two
/// pads, once Bhuvan's differences have come in. Messages of equal
/// length, at most 32 bytes.
pub fn send(
    link: &mut Link,
    me: &mut ExtSender,
    pairs: &[[Vec<u8>; 2]],
) -> Result<(), String> {
    let m = pairs.len();
    let len = pairs.first().map_or(0, |p| p[0].len());
    let u_bytes = link.receive(TAG_U, "the grid's differences")?;
    let col = m.div_ceil(8);
    if u_bytes.len() != K * col {
        return Err(format!("{} bytes of differences", u_bytes.len()));
    }
    let u: Vec<Vec<u8>> = u_bytes.chunks(col).map(<[u8]>::to_vec).collect();
    let rows = me.rows(&u, m);
    let mut out = Vec::with_capacity(2 * len * m);
    for (pair, [p0, p1]) in pairs.iter().zip(me.pads(&rows, len)) {
        out.extend_from_slice(&ot::xor(&pair[0], &p0));
        out.extend_from_slice(&ot::xor(&pair[1], &p1));
    }
    link.send(TAG_PAIRS, "the locked pairs", &out)
}

/// One batch, Bhuvan's side: the message he chose from each pair.
pub fn receive(
    link: &mut Link,
    me: &mut ExtChooser,
    choices: &[bool],
    len: usize,
) -> Result<Vec<Vec<u8>>, String> {
    let (rows, u) = me.grid(choices);
    link.send(TAG_U, "the grid's differences", &u.concat())?;
    let locked = link.receive(TAG_PAIRS, "the locked pairs")?;
    if locked.len() != 2 * len * choices.len() {
        return Err(format!("{} bytes of locked pairs", locked.len()));
    }
    let pads = me.pads(&rows, len);
    Ok(locked
        .chunks(2 * len)
        .zip(choices)
        .zip(pads)
        .map(|((pair, &c), p)| {
            let mine = if c { &pair[len..] } else { &pair[..len] };
            ot::xor(mine, &p)
        })
        .collect())
}

/// Both sides in one process, the seeds handed over directly as the slow
/// OTs would hand them, for tests and for timing the fast part alone.
pub fn local_pair(coins: &mut Random) -> (ExtSender, ExtChooser) {
    let s = ((coins.next_u64() as u128) << 64) | coins.next_u64() as u128;
    let mut seeds = Vec::new();
    let mut got = Vec::new();
    for i in 0..K {
        let mut two = [[0u8; 16]; 2];
        for seed in two.iter_mut() {
            seed[..8].copy_from_slice(&coins.next_u64().to_be_bytes());
            seed[8..].copy_from_slice(&coins.next_u64().to_be_bytes());
        }
        got.push(two[((s >> i) & 1) as usize]);
        seeds.push(two);
    }
    (ExtSender::new(s, got), ExtChooser::new(seeds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_columns() {
        // Two columns of 3 bits: column 0 = 1, 0, 1 and column 1 = 0, 1,
        // 1, read across: rows 01, 10, 11 (bit i = column i).
        let cols = vec![vec![0b101u8], vec![0b110u8]];
        assert_eq!(rows_from_columns(&cols, 3), [0b01, 0b10, 0b11]);
    }

    #[test]
    fn chooser_gets_exactly_his_pad_every_time() {
        // 1,000 extended OTs in two batches: q_j XOR (r_j × s) = t_j, so
        // Bhuvan's pad is Ananya's pad for his choice and never the other.
        let mut coins = Random::Seeded(20261210);
        let (mut a, mut b) = local_pair(&mut coins);
        for m in [600usize, 400] {
            let choices: Vec<bool> =
                (0..m).map(|_| coins.next_u64() & 1 == 1).collect();
            let (t, u) = b.grid(&choices);
            let q = a.rows(&u, m);
            for j in 0..m {
                let want = if choices[j] { t[j] ^ a.s } else { t[j] };
                assert_eq!(q[j], want);
            }
            let both = a.pads(&q, 8);
            let mine = b.pads(&t, 8);
            for j in 0..m {
                let c = choices[j] as usize;
                assert_eq!(mine[j], both[j][c]);
                assert_ne!(mine[j], both[j][1 - c]);
            }
        }
    }

    #[test]
    fn differences_look_random_whatever_the_choices() {
        // Ananya sees u_i = stretch(seed0) XOR stretch(seed1) XOR r. For
        // all-0 and all-1 choices the columns have about half their bits
        // set, the same as for random choices: r is hidden by the stretch
        // of a seed she does not hold.
        for all in [false, true] {
            let mut coins = Random::Seeded(7);
            let (_, mut b) = local_pair(&mut coins);
            let (_, u) = b.grid(&vec![all; 8192]);
            let ones: u32 = u.concat().iter().map(|x| x.count_ones()).sum();
            let total = (K * 8192) as f64;
            assert!((ones as f64 / total - 0.5).abs() < 0.01);
        }
    }

    #[test]
    fn stretch_is_aes_counter() {
        // FIPS-197 C.1's key and block, as a stretch: block 0 of a seed is
        // AES of the counter 0, so check against veil directly.
        let seed = [7u8; 16];
        let out = stretch(&seed, 3, 40);
        let aes = Aes128::new(&seed);
        let mut block = [0u8; 16];
        block[15] = 4;
        assert_eq!(out[16..32], aes.encrypt_block(&block));
        assert_eq!(out.len(), 40);
    }
}
