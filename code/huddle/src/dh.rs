//! The clock trick (Diffie-Hellman), on prime clocks with hours of any size.
//!
//! Copied from the ZK book ("Zero-Knowledge Proofs from Scratch in Rust"),
//! `code/mum/src/clock.rs` at commit c6a7b6f, for chapter 6's oblivious
//! transfer. Two changes: mum's `Clock` is called `BigClock` here, so that
//! it is never mixed up with huddle's own u64 `field::Clock`; and the
//! comments speak of the friends, not of Peggy and Victor. The numbers,
//! the code and the tests are mum's.
//!
//! On the 23-hour clock 15 + 12 = 4, 3 × 8 = 1 and 2^5 = 9. Hours are
//! veil's `Big`, whole numbers of any length, so the same code runs the
//! 23-hour clock of the book's hand-worked examples and RFC 7919's
//! 2048-bit clock.

use veil::bignum::Big;

/// A clock of `n` hours, 0 to n - 1. Every result is brought back onto the
/// clock by taking the remainder after dividing by n.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigClock {
    pub n: Big,
}

impl BigClock {
    pub fn new(n: Big) -> BigClock {
        BigClock { n }
    }

    /// Any whole number, as an hour on this clock.
    pub fn hour(&self, a: &Big) -> Big {
        a.rem(&self.n).expect("a clock has at least one hour")
    }

    pub fn add(&self, a: &Big, b: &Big) -> Big {
        self.hour(&a.add(b))
    }

    /// a - b: walk b hours backwards from a. Adding n first keeps it from
    /// going below 0 (a and b are hours, so both are below n).
    pub fn sub(&self, a: &Big, b: &Big) -> Big {
        let up = self.hour(a).add(&self.n);
        self.hour(&up.sub(&self.hour(b)).expect("a + n is more than b"))
    }

    pub fn mul(&self, a: &Big, b: &Big) -> Big {
        self.hour(&a.mul(b))
    }

    /// a^e by veil's square-and-multiply, reducing after every step.
    pub fn pow(&self, a: &Big, e: &Big) -> Big {
        a.modpow(e, &self.n).expect("a clock has at least one hour")
    }

    /// The hour that times `a` gives 1. Only on a prime clock, and never
    /// for 0. Fermat (1640): on a clock of p hours, p prime, a^(p-1) = 1
    /// for every a but 0, so a × a^(p-2) = 1.
    pub fn inv(&self, a: &Big) -> Option<Big> {
        let a = self.hour(a);
        if a.is_zero() {
            return None;
        }
        let two = Big::from_u64(2);
        Some(self.pow(&a, &self.n.sub(&two)?))
    }

    /// a / b = a × (the inverse of b).
    pub fn div(&self, a: &Big, b: &Big) -> Option<Big> {
        Some(self.mul(a, &self.inv(b)?))
    }
}

/// What the friends agree on before any oblivious transfer: a prime clock of p
/// hours (`hours`), a generator g on it, and the number of hours q that
/// g's powers visit before they come back to 1 (its order). Exponents count
/// steps of that walk, and after q steps the walk is back at 1, so
/// exponents live on a second clock, of q hours (`steps`).
#[derive(Clone, Debug)]
pub struct Setting {
    pub hours: BigClock,
    pub steps: BigClock,
    pub g: Big,
}

impl Setting {
    /// The book's hand-sized clock: 23 hours, g = 2, whose powers visit 11
    /// hours (2, 4, 8, 16, 9, 18, 13, 3, 6, 12, 1). 23 = 2 × 11 + 1.
    pub fn tiny() -> Setting {
        Setting {
            hours: BigClock::new(Big::from_u64(23)),
            steps: BigClock::new(Big::from_u64(11)),
            g: Big::from_u64(2),
        }
    }

    /// RFC 7919, appendix A.1: ffdhe2048, a 2048-bit prime p with
    /// q = (p - 1) / 2 also prime, and g = 2, whose order is q.
    pub fn ffdhe2048() -> Setting {
        let p = Big::from_hex(FFDHE2048_P).expect("RFC 7919's p is hex");
        let q = Big::from_hex(FFDHE2048_Q).expect("RFC 7919's q is hex");
        Setting {
            hours: BigClock::new(p),
            steps: BigClock::new(q),
            g: Big::from_u64(2),
        }
    }

    /// g^e: e steps of g's walk, starting from 1.
    pub fn g_to(&self, e: &Big) -> Big {
        self.hours.pow(&self.g, e)
    }

    /// Is `a` one of the hours g's walk visits? RFC 8235, section 2.2: a
    /// public number must be on the clock and come back to 1 after q steps.
    pub fn on_walk(&self, a: &Big) -> bool {
        !a.is_zero()
            && *a < self.hours.n
            && self.hours.pow(a, &self.steps.n) == Big::from_u64(1)
    }

    /// Bytes for one hour: as many as the largest hour needs (1 byte on
    /// the 23-hour clock, 256 on RFC 7919's), most significant first.
    pub fn hour_bytes(&self, a: &Big) -> Vec<u8> {
        let len = self.hours.n.bits().div_ceil(8);
        a.to_be_bytes(len).expect("an hour fits the clock's width")
    }

    /// The same for a number of steps (an exponent, below q).
    pub fn step_bytes(&self, a: &Big) -> Vec<u8> {
        let len = self.steps.n.bits().div_ceil(8);
        a.to_be_bytes(len)
            .expect("a step count fits the clock's width")
    }
}

/// Going backward by walking: the number of steps of g's walk from 1 to
/// y, on a clock of p hours (p below 2^63). The only way this book knows,
/// and the way that gets hopeless as p grows.
pub fn steps_to(g: u64, y: u64, p: u64) -> Option<u64> {
    let mut at = 1u64;
    let mut steps = 0u64;
    loop {
        if at == y {
            return Some(steps);
        }
        at = (at as u128 * g as u128 % p as u128) as u64;
        steps += 1;
        if at == 1 {
            return None; // back at the start: y is not on g's walk
        }
    }
}

/// p from RFC 7919, appendix A.1, as printed there.
pub const FFDHE2048_P: &str = "
    FFFFFFFF FFFFFFFF ADF85458 A2BB4A9A AFDC5620 273D3CF1
    D8B9C583 CE2D3695 A9E13641 146433FB CC939DCE 249B3EF9
    7D2FE363 630C75D8 F681B202 AEC4617A D3DF1ED5 D5FD6561
    2433F51F 5F066ED0 85636555 3DED1AF3 B557135E 7F57C935
    984F0C70 E0E68B77 E2A689DA F3EFE872 1DF158A1 36ADE735
    30ACCA4F 483A797A BC0AB182 B324FB61 D108A94B B2C8E3FB
    B96ADAB7 60D7F468 1D4F42A3 DE394DF4 AE56EDE7 6372BB19
    0B07A7C8 EE0A6D70 9E02FCE1 CDF7E2EC C03404CD 28342F61
    9172FE9C E98583FF 8E4F1232 EEF28183 C3FE3B1B 4C6FAD73
    3BB5FCBC 2EC22005 C58EF183 7D1683B2 C6F34A26 C1B2EFFA
    886B4238 61285C97 FFFFFFFF FFFFFFFF";

/// q = (p - 1) / 2 from RFC 7919, appendix A.1, as printed there.
pub const FFDHE2048_Q: &str = "
    7FFFFFFF FFFFFFFF D6FC2A2C 515DA54D 57EE2B10 139E9E78
    EC5CE2C1 E7169B4A D4F09B20 8A3219FD E649CEE7 124D9F7C
    BE97F1B1 B1863AEC 7B40D901 576230BD 69EF8F6A EAFEB2B0
    9219FA8F AF833768 42B1B2AA 9EF68D79 DAAB89AF 3FABE49A
    CC278638 707345BB F15344ED 79F7F439 0EF8AC50 9B56F39A
    98566527 A41D3CBD 5E0558C1 59927DB0 E88454A5 D96471FD
    DCB56D5B B06BFA34 0EA7A151 EF1CA6FA 572B76F3 B1B95D8C
    8583D3E4 770536B8 4F017E70 E6FBF176 601A0266 941A17B0
    C8B97F4E 74C2C1FF C7278919 777940C1 E1FF1D8D A637D6B9
    9DDAFE5E 17611002 E2C778C1 BE8B41D9 6379A513 60D977FD
    4435A11C 30942E4B FFFFFFFF FFFFFFFF";

/// 2^k.
pub fn two_to(k: usize) -> Big {
    let mut limbs = vec![0u64; k / 64 + 1];
    limbs[k / 64] = 1 << (k % 64);
    Big::from_limbs(limbs)
}

/// RFC 7919's recipe for p, rebuilt: p = 2^2048 - 2^1984 plus
/// ([2^1918 × e] + 560316) × 2^64 - 1, where [..] rounds down and e is
/// 2.71828..., summed as 1 + 1/1! + 1/2! + 1/3! + ... with 64 spare bits.
pub fn ffdhe2048_from_formula() -> Big {
    let scale = two_to(1918 + 64);
    let (mut term, mut sum) = (scale.clone(), Big::zero());
    let mut k = 1u64;
    while !term.is_zero() {
        sum = sum.add(&term);
        term = term.divrem(&Big::from_u64(k)).expect("k is not 0").0;
        k += 1;
    }
    // drop the 64 spare bits: [2^1918 × e]
    let floor = Big::from_limbs(sum.limbs()[1..].to_vec());
    let middle = floor.add(&Big::from_u64(560316)).mul(&two_to(64));
    let top = two_to(2048).sub(&two_to(1984)).expect("2^2048 > 2^1984");
    top.add(&middle)
        .sub(&Big::from_u64(1))
        .expect("p is positive")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Big {
        Big::from_u64(v)
    }

    #[test]
    fn tiny_clock() {
        // Section 3.2, on the 23-hour clock.
        let c = BigClock::new(n(23));
        assert_eq!(c.add(&n(15), &n(12)), n(4));
        assert_eq!(c.mul(&n(5), &n(7)), n(12));
        assert_eq!(c.sub(&n(3), &n(5)), n(21));
        assert_eq!(c.pow(&n(2), &n(5)), n(9));
        assert_eq!(c.inv(&n(3)), Some(n(8)));
        assert_eq!(c.inv(&n(7)), Some(n(10)));
        assert_eq!(c.div(&n(12), &n(3)), Some(n(4)));
        assert_eq!(c.inv(&n(0)), None);
        // every hour but 0 has an inverse on a prime clock
        for a in 1..23 {
            let i = c.inv(&n(a)).unwrap();
            assert_eq!(c.mul(&n(a), &i), n(1));
        }
    }

    #[test]
    fn the_walks_of_2_and_5() {
        let s = Setting::tiny();
        let walk: Vec<Big> = (1..=11).map(|k| s.g_to(&n(k))).collect();
        let want = [2, 4, 8, 16, 9, 18, 13, 3, 6, 12, 1];
        assert_eq!(walk, want.map(n).to_vec());
        assert_eq!(steps_to(2, 13, 23), Some(7));
        assert_eq!(steps_to(2, 5, 23), None); // 5 is not on 2's walk
        assert_eq!(steps_to(5, 5, 23), Some(1));
        // 5 visits all 22 hours before it comes back to 1
        let mut seen: Vec<u64> = (1..=22)
            .map(|k| s.hours.pow(&n(5), &n(k)).limbs()[0])
            .collect();
        seen.sort();
        assert_eq!(seen, (1..=22).collect::<Vec<u64>>());
    }

    #[test]
    fn rfc_7919_ffdhe2048() {
        let s = Setting::ffdhe2048();
        let (p, q) = (&s.hours.n, &s.steps.n);
        assert_eq!(p.bits(), 2048);
        assert_eq!(*p, ffdhe2048_from_formula());
        assert_eq!(p.sub(&n(1)).unwrap().divrem(&n(2)).unwrap().0, *q);
        assert_eq!(s.g_to(q), n(1));
        assert!(s.on_walk(&s.g));
    }
}
