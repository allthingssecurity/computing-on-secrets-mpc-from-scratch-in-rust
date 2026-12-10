//! The draft's two clocks at their real size (chapter 13): Field64, which
//! chapter 3 built, and Field128, a prime clock of about 2^128 hours that
//! Prio3 uses for histograms. Chapter 3's `Clock` keeps an hour in a u64;
//! here an hour is a u128, so one type serves both clocks.
//!
//! Each clock also says how its hours travel: as a fixed number of bytes
//! (8 or 16), least significant byte first, "little-endian", as
//! draft-irtf-cfrg-vdaf-22 (2026-08-14), section 6.1, says.
//!
//! For learning: not constant-time, not audited, never for real secrets.

/// A prime clock whose hours are u128 numbers below `p`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    p: u128,
    /// Bytes per hour on the wire.
    pub size: usize,
    /// 2^128 on this clock, used to fold a 256-bit product back.
    wrap: u128,
}

const fn field(name: &'static str, p: u128, size: usize) -> Field {
    Field {
        name,
        p,
        size,
        wrap: (u128::MAX % p + 1) % p,
    }
}

/// Field64: 2^64 - 2^32 + 1 hours, 8 bytes each (chapter 3's clock).
pub const F64: Field = field("Field64", 0xffff_ffff_0000_0001, 8);
/// Field128: 2^66 × 4611686018427387897 + 1 hours, 16 bytes each.
pub const F128: Field =
    field("Field128", 0xffff_ffff_ffff_ffe4_0000_0000_0000_0001, 16);

/// a × b as a 256-bit number: (high 128 bits, low 128 bits). School
/// long multiplication with 64-bit digits: four digit products.
fn mul_wide(a: u128, b: u128) -> (u128, u128) {
    let (a0, a1) = (a as u64 as u128, a >> 64);
    let (b0, b1) = (b as u64 as u128, b >> 64);
    let (p00, p01, p10, p11) = (a0 * b0, a0 * b1, a1 * b0, a1 * b1);
    let mid = (p00 >> 64) + (p01 as u64 as u128) + (p10 as u64 as u128);
    let lo = (p00 as u64 as u128) | (mid << 64);
    let hi = p11 + (p01 >> 64) + (p10 >> 64) + (mid >> 64);
    (hi, lo)
}

impl Field {
    pub fn modulus(&self) -> u128 {
        self.p
    }

    pub fn add(&self, a: u128, b: u128) -> u128 {
        // a + b may pass 2^128 on Field128: subtract p in that case.
        let (s, over) = a.overflowing_add(b);
        if over || s >= self.p {
            s.wrapping_sub(self.p)
        } else {
            s
        }
    }

    pub fn sub(&self, a: u128, b: u128) -> u128 {
        if a >= b { a - b } else { self.p - (b - a) }
    }

    pub fn neg(&self, a: u128) -> u128 {
        self.sub(0, a)
    }

    /// a × b: a product of up to 256 bits, folded back onto the clock.
    /// Its top half counts whole 2^128s, and 2^128 is `wrap` hours, so
    /// top × wrap + bottom is the same hour; three or four folds bring
    /// the top half to 0.
    pub fn mul(&self, a: u128, b: u128) -> u128 {
        let (mut hi, mut lo) = mul_wide(a, b);
        while hi != 0 {
            let (h, l) = mul_wide(hi, self.wrap);
            let (s, carry) = lo.overflowing_add(l);
            lo = s;
            hi = h + carry as u128;
        }
        lo % self.p
    }

    pub fn pow(&self, a: u128, mut e: u128) -> u128 {
        let (mut r, mut sq) = (1, a % self.p);
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, sq);
            }
            sq = self.mul(sq, sq);
            e >>= 1;
        }
        r
    }

    /// One over a (Fermat, as in chapter 3); 0 has none.
    pub fn inv(&self, a: u128) -> Option<u128> {
        (!a.is_multiple_of(self.p)).then(|| self.pow(a, self.p - 2))
    }

    /// A whole number as an hour (numbers below p, as every caller has).
    pub fn of(&self, v: u128) -> u128 {
        v % self.p
    }

    /// An n-th root of 1, n a power of 2: 7^((p - 1) / n). The draft's
    /// spots are its powers (chapter 12 used the same on Field64).
    pub fn root(&self, n: usize) -> u128 {
        self.pow(7, (self.p - 1) / n as u128)
    }

    /// One hour as `size` bytes, least significant first.
    pub fn encode(&self, x: u128) -> Vec<u8> {
        x.to_le_bytes()[..self.size].to_vec()
    }

    pub fn encode_vec(&self, v: &[u128]) -> Vec<u8> {
        v.iter().flat_map(|&x| self.encode(x)).collect()
    }

    /// Bytes back to hours. A number at or past p is refused, not folded:
    /// the draft calls it a "modulus overflow", and a server that folded
    /// it would accept bytes that no client following the recipe sends.
    pub fn decode_vec(&self, b: &[u8]) -> Result<Vec<u128>, String> {
        if !b.len().is_multiple_of(self.size) {
            return Err(format!(
                "{} bytes are not whole {}-byte numbers",
                b.len(),
                self.size
            ));
        }
        b.chunks(self.size)
            .map(|c| {
                let mut w = [0u8; 16];
                w[..self.size].copy_from_slice(c);
                let x = u128::from_le_bytes(w);
                if x >= self.p {
                    Err(format!("{x} is past the end of {}", self.name))
                } else {
                    Ok(x)
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;

    #[test]
    fn the_two_clocks() {
        assert_eq!(F64.modulus(), 18446744069414584321);
        assert_eq!(F128.modulus(), (1u128 << 66) * 4611686018427387897 + 1);
        // Field128 is 2^128 - 7 × 2^66 + 1, so 2^128 is 7 × 2^66 - 1
        // hours on it.
        assert_eq!(F128.wrap, 7 * (1u128 << 66) - 1);
        // The same answers as chapter 3's Clock on Field64.
        for (a, b) in [(3, 5), (1 << 63, 1 << 63), (F64.p - 1, F64.p - 2)] {
            let (x, y) = (a as u64, b as u64);
            assert_eq!(F64.mul(a, b), FIELD64.mul(x, y) as u128);
            assert_eq!(F64.add(a, b), FIELD64.add(x, y) as u128);
            assert_eq!(F64.sub(a, b), FIELD64.sub(x, y) as u128);
        }
        // (-1) × (-1) = 1 and a × (1/a) = 1 on Field128.
        let p = F128.modulus();
        assert_eq!(F128.mul(p - 1, p - 1), 1);
        assert_eq!(F128.add(p - 1, p - 1), p - 2);
        for a in [2, 3, 7, 1 << 100, p - 2] {
            assert_eq!(F128.mul(a, F128.inv(a).unwrap()), 1);
        }
        // The roots: an 8th root of 1 to the 8th is 1, to the 4th is not.
        for f in [F64, F128] {
            let r = f.root(8);
            assert_eq!(f.pow(r, 8), 1);
            assert_ne!(f.pow(r, 4), 1);
        }
    }

    #[test]
    fn little_endian_on_the_wire() {
        // 1 on Field64 is 01 00 00 00 00 00 00 00: the small end first.
        assert_eq!(F64.encode(1), [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(F128.encode(0x0102).len(), 16);
        assert_eq!(F128.encode(0x0102)[..2], [2, 1]);
        let v = vec![5, F64.modulus() - 1];
        assert_eq!(F64.decode_vec(&F64.encode_vec(&v)).unwrap(), v);
        // p itself does not fit: refused, not folded to 0.
        assert!(F64.decode_vec(&F64.p.to_le_bytes()[..8]).is_err());
        assert!(F64.decode_vec(&[1, 2, 3]).is_err());
    }
}
