//! The clock: arithmetic that wraps round after a fixed number of hours.
//!
//! huddle's real clock is Field64, with 2^64 - 2^32 + 1 hours, a prime just
//! under 2^64. It is the clock the CFRG's draft-irtf-cfrg-vdaf-22 (an
//! Internet-Draft, 2026-08-14) uses for its simplest counts and sums, and
//! chapter 3 checks huddle's arithmetic against that draft's reference
//! code. Small clocks (7, 12, 101, 997 hours) are for working by hand.
//!
//! For learning: every operation goes through u128 and a remainder, which
//! is easy to read and not fast; nothing here is constant-time.

/// A clock with `hours` hours, numbered 0 to hours - 1. An hour is a
/// plain `u64` below `hours`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    hours: u64,
}

/// Field64: 2^64 - 2^32 + 1 = 18446744069414584321 hours, a prime.
pub const FIELD64: Clock = Clock {
    hours: 0xffff_ffff_0000_0001,
};

impl Clock {
    /// A clock of `hours` hours (at least 2).
    pub fn new(hours: u64) -> Result<Clock, String> {
        if hours < 2 {
            return Err(format!("a clock of {hours} hours: at least 2"));
        }
        Ok(Clock { hours })
    }

    pub fn hours(&self) -> u64 {
        self.hours
    }

    /// The hour a whole number lands on: what is left after taking away
    /// as many whole laps of the clock as fit (the remainder).
    pub fn hour(&self, x: u128) -> u64 {
        (x % self.hours as u128) as u64
    }

    pub fn add(&self, a: u64, b: u64) -> u64 {
        self.hour(a as u128 + b as u128)
    }

    /// a - b: walk b hours back from a. Adding one whole lap first keeps
    /// the walk from going below 0.
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        let (a, b) = (self.hour(a as u128), self.hour(b as u128));
        self.hour(a as u128 + self.hours as u128 - b as u128)
    }

    /// Two hours below 2^64 multiply to less than 2^128: a u128 holds it.
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        self.hour(a as u128 * b as u128)
    }

    /// a multiplied by itself e times, by square-and-multiply: one
    /// squaring per bit of e, and one more multiplication per 1 bit.
    pub fn pow(&self, a: u64, e: u64) -> u64 {
        let mut result = 1;
        let mut square = self.hour(a as u128);
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                result = self.mul(result, square);
            }
            square = self.mul(square, square);
            e >>= 1;
        }
        result
    }

    /// One over `a`: the hour that times a gives 1, if there is one.
    /// Fermat (1640): on a clock of p hours, p prime, a^(p-1) = 1 for
    /// every hour but 0, so a × a^(p-2) = 1. On a clock that is not prime
    /// the shortcut can give a wrong hour, so the answer is checked, and
    /// `None` comes back instead of a wrong hour: huddle divides on prime
    /// clocks only.
    pub fn inv(&self, a: u64) -> Option<u64> {
        let a = self.hour(a as u128);
        if a == 0 {
            return None;
        }
        let guess = self.pow(a, self.hours - 2);
        (self.mul(a, guess) == 1).then_some(guess)
    }

    /// a / b: a times one over b.
    pub fn div(&self, a: u64, b: u64) -> Option<u64> {
        Some(self.mul(a, self.inv(b)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(n: u64) -> Clock {
        Clock::new(n).unwrap()
    }

    #[test]
    fn tiny_clock() {
        // Section 3.1, by hand.
        assert_eq!(clock(12).add(9, 5), 2);
        let seven = clock(7);
        assert_eq!(seven.add(5, 4), 2);
        assert_eq!(seven.sub(2, 5), 4);
        assert_eq!(seven.mul(3, 4), 5);
        // Section 3.6: one half on the 7-hour clock is 4, by trying and
        // by Fermat (2^5 = 32 = 4 × 7 + 4); half of 1 is 4, half of 3 is 5.
        assert_eq!(seven.mul(2, 4), 1);
        assert_eq!(seven.pow(2, 5), 4);
        assert_eq!(seven.inv(2), Some(4));
        assert_eq!(seven.div(1, 2), Some(4));
        assert_eq!(seven.div(3, 2), Some(5));
        // Doubling on 7 lands on every hour once; on 12 only on the even
        // hours, so 2 has no inverse there and half of 1 does not exist.
        let doubles: Vec<u64> = (0..7).map(|h| seven.mul(2, h)).collect();
        assert_eq!(doubles, [0, 2, 4, 6, 1, 3, 5]);
        let twelve = clock(12);
        let evens = [0, 2, 4, 6, 8, 10];
        assert!((0..12).all(|h| evens.contains(&twelve.mul(2, h))));
        assert_eq!(twelve.inv(2), None);
        assert_eq!(seven.inv(0), None);
    }

    #[test]
    fn the_friends_clock() {
        // The friends' 997-hour clock: one third is 665, since
        // 3 × 665 = 1995 = 2 × 997 + 1; and 258 / 3 = 86 on it too.
        let c = clock(997);
        assert_eq!(c.inv(3), Some(665));
        assert_eq!(c.mul(258, 665), 86);
        // Section 3.5: the 101-hour clock is too small for 258.
        assert_eq!(clock(101).add(clock(101).add(92, 78), 88), 56);
    }

    #[test]
    fn field64() {
        let f = FIELD64;
        let p = f.hours();
        assert_eq!(p, 18446744069414584321);
        assert_eq!(p as u128, (1u128 << 64) - (1 << 32) + 1);
        assert_eq!(f.add(p - 1, 1), 0);
        assert_eq!(f.sub(0, 1), p - 1);
        assert_eq!(f.mul(p - 1, p - 1), 1); // (-1) × (-1) = 1
        // 2^64 lands on 2^32 - 1: why this clock is quick (section 3.6).
        assert_eq!(f.hour(1u128 << 64), (1 << 32) - 1);
        // Fermat: a^(p-1) = 1 for every hour but 0 on a prime clock.
        for a in [2, 3, 7, 92, 1 << 40, p - 2] {
            assert_eq!(f.pow(a, p - 1), 1);
            assert_eq!(f.mul(a, f.inv(a).unwrap()), 1);
        }
        // Answers from the CFRG reference code (vdaf_poc.field.Field64)
        // at draft-irtf-cfrg-vdaf-22: Field64(5).inv() and Field64(3).inv().
        assert_eq!(f.inv(5), Some(14757395255531667457));
        assert_eq!(f.inv(3), Some(12297829379609722881));
        assert_eq!(f.div(258, 3), Some(86));
    }
}
