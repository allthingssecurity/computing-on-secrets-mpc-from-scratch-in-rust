//! Oblivious transfer: Ananya offers two messages, Bhuvan takes exactly
//! one, Ananya never learns which, and the other stays locked.
//!
//! This is the clock-trick version of Chou and Orlandi, "The Simplest
//! Protocol for Oblivious Transfer" (LATINCRYPT 2015, ePrint 2015/267), on
//! the clocks of `dh.rs`: the 23-hour clock by hand, RFC 7919's 2048-bit
//! clock for real. Their ePrint version withdraws a stronger claim made in
//! the proceedings; for friends who follow the recipe, which is all this
//! chapter promises, it is fine.
//!
//!   Ananya: a random a, sends A = g^a.
//!   Bhuvan: a random b; to choose 0 he sends B = g^b, to choose 1 he
//!           sends B = A × g^b. His key is A^b.
//!   Ananya: key 0 is B^a, key 1 is (B / A)^a. Bhuvan's key is one of
//!           them, and she cannot tell which, since both kinds of B are
//!           any hour of g's walk.
//!
//! A key locks a message by XOR with SHA-256 (veil's) of A, B and the key.
//! For learning only: not constant-time, never for real secrets.

use crate::dh::Setting;
use crate::net::Link;
use crate::random::Random;
use veil::bignum::Big;
use veil::sha256::Sha256;

/// The most a key can lock: one SHA-256 output, 32 bytes. huddle's
/// messages are 16-byte seeds and 8-byte hours.
pub const MAX_MESSAGE: usize = 32;

/// A random number of steps, 0 to q - 1, every one equally likely (on a
/// clock of steps above 2^63: 64 extra random bits, then the remainder,
/// which favours some numbers by less than 1 in 2^64).
pub fn random_steps(s: &Setting, coins: &mut Random) -> Big {
    let q = &s.steps.n;
    if q.bits() <= 63 {
        return Big::from_u64(coins.below(q.limbs()[0]));
    }
    let limbs = (0..q.limbs().len() + 1).map(|_| coins.next_u64());
    s.steps.hour(&Big::from_limbs(limbs.collect()))
}

/// Ananya's side of one or many OTs: her secret a and A = g^a.
pub struct OtSender {
    a: Big,
    pub big_a: Big,
    /// 1 / A^a, worked out once: (B / A)^a = B^a / A^a for every B.
    over_a_a: Big,
}

impl OtSender {
    /// A random a from 1 to q - 1 (a = 0 would make both keys equal).
    pub fn new(s: &Setting, coins: &mut Random) -> OtSender {
        loop {
            let a = random_steps(s, coins);
            if !a.is_zero() {
                return OtSender::with_steps(s, a);
            }
        }
    }

    /// Ananya's a, given (for the book's by-hand example and tests).
    pub fn with_steps(s: &Setting, a: Big) -> OtSender {
        let big_a = s.g_to(&a);
        let a_a = s.hours.pow(&big_a, &a);
        let over_a_a = s.hours.inv(&a_a).expect("A^a is never 0");
        OtSender { a, big_a, over_a_a }
    }

    /// Her two keys from Bhuvan's B: B^a for message 0, (B / A)^a for
    /// message 1. A B that is not on g's walk is refused.
    pub fn keys(&self, s: &Setting, big_b: &Big) -> Result<[Big; 2], String> {
        if !s.on_walk(big_b) {
            return Err("B is not an hour of g's walk".into());
        }
        let k0 = s.hours.pow(big_b, &self.a);
        let k1 = s.hours.mul(&k0, &self.over_a_a);
        Ok([k0, k1])
    }

    /// Both messages, each locked with its own key.
    pub fn lock(
        &self,
        s: &Setting,
        big_b: &Big,
        m: [&[u8]; 2],
    ) -> Result<[Vec<u8>; 2], String> {
        let [k0, k1] = self.keys(s, big_b)?;
        Ok([
            xor(m[0], &pad(s, &self.big_a, big_b, &k0, m[0].len())?),
            xor(m[1], &pad(s, &self.big_a, big_b, &k1, m[1].len())?),
        ])
    }
}

/// Bhuvan's side of one OT: the B he sends and his one key.
pub struct OtChooser {
    pub choice: bool,
    pub big_b: Big,
    pub key: Big,
    big_a: Big,
}

impl OtChooser {
    /// A random b from 0 to q - 1, so that B is any hour of g's walk,
    /// whichever message he chooses.
    pub fn new(
        s: &Setting,
        big_a: &Big,
        choice: bool,
        coins: &mut Random,
    ) -> Result<OtChooser, String> {
        OtChooser::with_steps(s, big_a, choice, random_steps(s, coins))
    }

    pub fn with_steps(
        s: &Setting,
        big_a: &Big,
        choice: bool,
        b: Big,
    ) -> Result<OtChooser, String> {
        check_a(s, big_a)?;
        Ok(OtChooser::unchecked(s, big_a, choice, b))
    }

    /// Many OTs under one A, one choice each, A checked once.
    pub fn many(
        s: &Setting,
        big_a: &Big,
        choices: &[bool],
        coins: &mut Random,
    ) -> Result<Vec<OtChooser>, String> {
        check_a(s, big_a)?;
        Ok(choices
            .iter()
            .map(|&c| OtChooser::unchecked(s, big_a, c, random_steps(s, coins)))
            .collect())
    }

    /// The same, for an A already checked (many OTs share one A, and the
    /// check costs as much as the rest of the OT).
    fn unchecked(s: &Setting, big_a: &Big, choice: bool, b: Big) -> OtChooser {
        let g_b = s.g_to(&b);
        // Choice 0: B = g^b. Choice 1: B = A × g^b.
        let big_b = if choice {
            s.hours.mul(big_a, &g_b)
        } else {
            g_b
        };
        let key = s.hours.pow(big_a, &b);
        OtChooser {
            choice,
            big_b,
            key,
            big_a: big_a.clone(),
        }
    }

    /// Opens the locked message his key fits.
    pub fn unlock(
        &self,
        s: &Setting,
        locked: &[u8],
    ) -> Result<Vec<u8>, String> {
        Ok(xor(locked, &self.pad(s, locked.len())?))
    }

    /// The pad his key makes (for the book: what he gets when he tries
    /// his key on the message he did not choose).
    pub fn pad(&self, s: &Setting, len: usize) -> Result<Vec<u8>, String> {
        pad(s, &self.big_a, &self.big_b, &self.key, len)
    }
}

/// Bhuvan checks Ananya's A once: an hour of g's walk, and not 1 (with
/// A = 1 both of her keys would be the same).
fn check_a(s: &Setting, big_a: &Big) -> Result<(), String> {
    if !s.on_walk(big_a) || *big_a == Big::from_u64(1) {
        return Err("A is not an hour of g's walk (other than 1)".into());
    }
    Ok(())
}

/// The first `len` bytes of SHA-256(A, B, key), each hour written as the
/// clock's width of bytes, biggest first (1 byte each on the 23-hour
/// clock, 256 on RFC 7919's).
pub fn pad(
    s: &Setting,
    big_a: &Big,
    big_b: &Big,
    key: &Big,
    len: usize,
) -> Result<Vec<u8>, String> {
    if len > MAX_MESSAGE {
        return Err(format!("a message of {len} bytes: at most 32"));
    }
    let mut h = Sha256::new();
    h.update(&s.hour_bytes(big_a));
    h.update(&s.hour_bytes(big_b));
    h.update(&s.hour_bytes(key));
    Ok(h.finish()[..len].to_vec())
}

/// XOR, byte by byte: each bit of `m` flipped wherever the pad has a 1.
/// Doing it twice with the same pad gives `m` back.
pub fn xor(m: &[u8], pad: &[u8]) -> Vec<u8> {
    m.iter().zip(pad).map(|(x, p)| x ^ p).collect()
}

/// Message tags on a link (net::Link): what each OT message carries.
pub const TAG_A: u8 = 0x61;
pub const TAG_B: u8 = 0x62;
pub const TAG_LOCKED: u8 = 0x63;

/// Ananya's side of `pairs.len()` OTs over a link: one A for all of
/// them, then every pair locked under its own B. Messages of equal
/// length, at most 32 bytes.
pub fn send_many(
    link: &mut Link,
    s: &Setting,
    pairs: &[[Vec<u8>; 2]],
    coins: &mut Random,
) -> Result<(), String> {
    let me = OtSender::new(s, coins);
    let width = s.hour_bytes(&me.big_a).len();
    link.send(TAG_A, "A", &s.hour_bytes(&me.big_a))?;
    let bs = link.receive(TAG_B, "the B's")?;
    if bs.len() != width * pairs.len() {
        return Err(format!("{} bytes of B's", bs.len()));
    }
    let mut out = Vec::new();
    for (pair, b) in pairs.iter().zip(bs.chunks(width)) {
        let [l0, l1] =
            me.lock(s, &Big::from_be_bytes(b), [&pair[0], &pair[1]])?;
        out.extend_from_slice(&l0);
        out.extend_from_slice(&l1);
    }
    link.send(TAG_LOCKED, "the locked pairs", &out)
}

/// Bhuvan's side: one B per choice, then the message he chose from each
/// locked pair. Every message is `len` bytes.
pub fn choose_many(
    link: &mut Link,
    s: &Setting,
    choices: &[bool],
    len: usize,
    coins: &mut Random,
) -> Result<Vec<Vec<u8>>, String> {
    let big_a = Big::from_be_bytes(&link.receive(TAG_A, "A")?);
    let me = OtChooser::many(s, &big_a, choices, coins)?;
    let bs: Vec<u8> = me.iter().flat_map(|o| s.hour_bytes(&o.big_b)).collect();
    link.send(TAG_B, "the B's", &bs)?;
    let locked = link.receive(TAG_LOCKED, "the locked pairs")?;
    if locked.len() != 2 * len * choices.len() {
        return Err(format!("{} bytes of locked pairs", locked.len()));
    }
    let mut got = Vec::new();
    for (one, pair) in me.iter().zip(locked.chunks(2 * len)) {
        let mine = if one.choice {
            &pair[len..]
        } else {
            &pair[..len]
        };
        got.push(one.unlock(s, mine)?);
    }
    Ok(got)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn tiny_clock() {
        // Section 6.3, by hand on the 23-hour clock: a = 3, b = 4.
        let s = Setting::tiny();
        let ananya = OtSender::with_steps(&s, n(3));
        assert_eq!(ananya.big_a, n(8));
        // Choice 0: B = 2^4 = 16; Bhuvan's key 8^4 = 2.
        let b0 = OtChooser::with_steps(&s, &n(8), false, n(4)).unwrap();
        assert_eq!((b0.big_b.clone(), b0.key.clone()), (n(16), n(2)));
        assert_eq!(ananya.keys(&s, &n(16)).unwrap(), [n(2), n(8)]);
        // Choice 1: B = 8 × 16 = 128, which is 13; the same key 2.
        let b1 = OtChooser::with_steps(&s, &n(8), true, n(4)).unwrap();
        assert_eq!((b1.big_b.clone(), b1.key.clone()), (n(13), n(2)));
        assert_eq!(ananya.keys(&s, &n(13)).unwrap(), [n(12), n(2)]);
        // The locks: messages 5 and 9, one byte each.
        let [l0, l1] = ananya.lock(&s, &n(16), [&[5], &[9]]).unwrap();
        assert_eq!(b0.unlock(&s, &l0).unwrap(), [5]);
        assert_ne!(b0.unlock(&s, &l1).unwrap(), [9]);
        let [l0, l1] = ananya.lock(&s, &n(13), [&[5], &[9]]).unwrap();
        assert_eq!(b1.unlock(&s, &l1).unwrap(), [9]);
        assert_ne!(b1.unlock(&s, &l0).unwrap(), [5]);
    }

    #[test]
    fn chooser_gets_exactly_his_message_every_time() {
        // Every a, every b and both choices on the 23-hour clock.
        let s = Setting::tiny();
        for a in 1..11 {
            let ananya = OtSender::with_steps(&s, n(a));
            for b in 0..11 {
                for c in [false, true] {
                    let bh = OtChooser::with_steps(&s, &ananya.big_a, c, n(b))
                        .unwrap();
                    let keys = ananya.keys(&s, &bh.big_b).unwrap();
                    assert_eq!(keys[c as usize], bh.key);
                    assert_ne!(keys[!c as usize], bh.key);
                }
            }
        }
    }

    #[test]
    fn ananya_sees_the_same_b_for_both_choices() {
        // Chitra's question, on the 23-hour clock: over Bhuvan's 11
        // equally likely b, choice 0 and choice 1 each send every hour of
        // g's walk exactly once. B says nothing about the choice.
        let s = Setting::tiny();
        for a in 1..11 {
            let big_a = s.g_to(&n(a));
            for c in [false, true] {
                let mut seen: Vec<u64> = (0..11)
                    .map(|b| {
                        OtChooser::with_steps(&s, &big_a, c, n(b))
                            .unwrap()
                            .big_b
                            .limbs()[0]
                    })
                    .collect();
                seen.sort();
                assert_eq!(seen, [1, 2, 3, 4, 6, 8, 9, 12, 13, 16, 18]);
            }
        }
    }

    #[test]
    fn a_b_off_the_walk_is_refused() {
        let s = Setting::tiny();
        let ananya = OtSender::with_steps(&s, n(3));
        assert!(ananya.keys(&s, &n(5)).is_err()); // 5 is off 2's walk
        assert!(OtChooser::with_steps(&s, &n(1), false, n(2)).is_err());
        assert!(pad(&s, &n(8), &n(16), &n(2), 33).is_err());
    }

    #[test]
    fn rfc_7919_clock() {
        // Two OTs on the 2048-bit clock, one for each choice.
        let s = Setting::ffdhe2048();
        let mut coins = Random::Seeded(6);
        let ananya = OtSender::new(&s, &mut coins);
        for c in [false, true] {
            let bh = OtChooser::new(&s, &ananya.big_a, c, &mut coins).unwrap();
            let m: [&[u8]; 2] = [b"sixteen bytes, 0", b"sixteen bytes, 1"];
            let locked = ananya.lock(&s, &bh.big_b, m).unwrap();
            let got = bh.unlock(&s, &locked[c as usize]).unwrap();
            assert_eq!(got, m[c as usize]);
            let other = bh.unlock(&s, &locked[!c as usize]).unwrap();
            assert_ne!(other, m[!c as usize]);
        }
    }
}
