//! Where random numbers come from: the operating system, or a seed.

/// A source of random numbers.
pub enum Random {
    /// Numbers nobody can predict: bytes from the operating system, which
    /// mixes in noise from the hardware (veil's `random_bytes`).
    Os,
    /// Numbers that look random but repeat: the same seed gives the same
    /// numbers on every run and every machine. Good for a book and a
    /// test; no good for a secret, since whoever knows the seed knows
    /// every number.
    Seeded(u64),
}

impl Random {
    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        match self {
            Random::Os => {
                let b = veil::random::random_bytes(8)
                    .expect("reading random bytes from the OS");
                u64::from_be_bytes(b.try_into().unwrap())
            }
            // SplitMix64, a well-known recipe: step a counter by a fixed
            // odd number, then scramble its bits.
            Random::Seeded(state) => {
                *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
                let mut z = *state;
                z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                z ^ (z >> 31)
            }
        }
    }

    /// A whole number from `lo` to `hi`, both included, every one of them
    /// equally likely.
    pub fn between(&mut self, lo: i64, hi: i64) -> i64 {
        assert!(lo <= hi, "between: lo > hi");
        let span = (hi as i128 - lo as i128 + 1) as u128; // 1 to 2^64
        // Taking the remainder of a 64-bit draw would favour small numbers
        // a little, unless span divides 2^64; so draws past the last whole
        // multiple of span are thrown away and drawn again.
        let zone = (1u128 << 64) / span * span;
        loop {
            let v = self.next_u64() as u128;
            if v < zone {
                return (lo as i128 + (v % span) as i128) as i64;
            }
        }
    }

    /// An hour on a clock of `n` hours: a whole number from 0 to n - 1,
    /// every one of them equally likely (n at least 1).
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n >= 1, "below: a clock needs at least one hour");
        // As in `between`: draws past the last whole multiple of n are
        // thrown away, so that no hour comes up more often than another.
        // For Field64 that throws away 1 draw in about 4 billion.
        let zone = (1u128 << 64) / n as u128 * n as u128;
        loop {
            let v = self.next_u64();
            if (v as u128) < zone {
                return v % n;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_repeats() {
        // SplitMix64's first output from seed 0, as published with it.
        assert_eq!(Random::Seeded(0).next_u64(), 0xe220_a839_7b1d_cdaf);
        let mut a = Random::Seeded(20261210);
        let mut b = Random::Seeded(20261210);
        for _ in 0..100 {
            assert_eq!(a.between(-1000, 1000), b.between(-1000, 1000));
        }
    }

    #[test]
    fn between_stays_in_range_and_hits_both_ends() {
        let mut r = Random::Seeded(1);
        let draws: Vec<i64> = (0..10_000).map(|_| r.between(-3, 3)).collect();
        assert!(draws.iter().all(|d| (-3..=3).contains(d)));
        assert!(draws.contains(&-3) && draws.contains(&3));
        let mut r = Random::Seeded(2);
        let x = r.between(i64::MIN, i64::MAX); // the widest range works too
        let _ = x;
    }

    #[test]
    fn below_gives_every_hour_equally_often() {
        // 70,000 draws on the 7-hour clock: about 10,000 per hour.
        let mut r = Random::Seeded(20261210);
        let mut count = [0u32; 7];
        for _ in 0..70_000 {
            count[r.below(7) as usize] += 1;
        }
        assert!(count.iter().all(|&c| (9_600..=10_400).contains(&c)));
        let p = 0xffff_ffff_0000_0001; // Field64's hours
        assert!((0..1000).all(|_| r.below(p) < p));
        assert_eq!(r.below(1), 0);
    }

    #[test]
    fn os_numbers_differ() {
        // Equal by chance once in 2^64 tries.
        assert_ne!(Random::Os.next_u64(), Random::Os.next_u64());
    }
}
