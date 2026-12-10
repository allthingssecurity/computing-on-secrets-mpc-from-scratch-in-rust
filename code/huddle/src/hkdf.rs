//! HMAC-SHA-256 (RFC 2104) and HKDF (RFC 5869): one secret in, as many
//! keys out as you need. HMAC is a keyed fingerprint built from veil's
//! SHA-256; HKDF's extract concentrates any input into 32 even bytes, and
//! its expand stretches them into any length, labelled by `info`.
//!
//! Copied from veil, the library of "TLS from Scratch in Rust", files
//! `code/veil/veil/src/hmac.rs` and `hkdf.rs` at commit 23e81a91b352
//! (2026-12-09), MIT licence, for chapter 15's sealed shares (hpke.rs).
//! The changes: HMAC with SHA-256 only (the TLS book also had SHA-384),
//! the two files in one, and comments that pointed at the TLS book's
//! chapters removed. The tests are RFC 4231's and RFC 5869's, as there.

use veil::sha256::Sha256;

/// Bytes out of one HMAC-SHA-256.
pub const HASH_LEN: usize = 32;
/// SHA-256's block: 64 bytes.
const BLOCK: usize = 64;

fn digest(parts: &[&[u8]]) -> [u8; HASH_LEN] {
    let mut h = Sha256::new();
    for part in parts {
        h.update(part);
    }
    h.finish()
}

/// RFC 2104 section 2:
/// HMAC(K, m) = H((K ^ opad) || H((K ^ ipad) || m)).
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; HASH_LEN] {
    // The key fills exactly one block: a long key is hashed first,
    // a short one is followed by zero bytes.
    let mut block = if key.len() > BLOCK {
        digest(&[key]).to_vec()
    } else {
        key.to_vec()
    };
    block.resize(BLOCK, 0);
    let inner_key: Vec<u8> = block.iter().map(|b| b ^ 0x36).collect();
    let outer_key: Vec<u8> = block.iter().map(|b| b ^ 0x5c).collect();
    let inner = digest(&[&inner_key, message]);
    digest(&[&outer_key, &inner])
}

/// RFC 5869 2.2: PRK = HMAC(salt, IKM). The input is the message and the
/// salt is the key, so an uneven input (a curve point, a password) comes
/// out as 32 bytes that look random.
pub fn extract(salt: &[u8], ikm: &[u8]) -> [u8; HASH_LEN] {
    // "if not provided, [the salt] is set to a string of HashLen zeros";
    // HMAC pads a short key with zeros anyway, so b"" gives the same.
    hmac_sha256(salt, ikm)
}

/// RFC 5869 2.3: T(i) = HMAC(PRK, T(i-1) | info | i), and the output is
/// T(1) | T(2) | ... cut to `len` bytes.
pub fn expand(prk: &[u8], info: &[u8], len: usize) -> Vec<u8> {
    assert!(len <= 255 * HASH_LEN, "HKDF can stretch to 8160 bytes");
    let mut out = Vec::with_capacity(len);
    let mut t: Vec<u8> = Vec::new(); // T(0) is empty
    let mut i = 1u8;
    while out.len() < len {
        let mut input = t.clone();
        input.extend_from_slice(info);
        input.push(i);
        t = hmac_sha256(prk, &input).to_vec();
        out.extend_from_slice(&t);
        i = i.wrapping_add(1);
    }
    out.truncate(len);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        let s: String = s.split_whitespace().collect();
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn rfc4231_cases() {
        // RFC 4231 section 4, cases 1, 2 and 6 (a 131-byte key)
        let cases: [(Vec<u8>, &[u8], &str); 3] = [
            (
                vec![0x0b; 20],
                b"Hi There",
                "b0344c61d8db38535ca8afceaf0bf12b
                 881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe".to_vec(),
                b"what do ya want for nothing?",
                "5bdcc146bf60754e6a042426089575c7
                 5a003f089d2739839dec58b964ec3843",
            ),
            (
                vec![0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First",
                "60e431591ee0b67f0d8a26aacbf5b77f
                 8e0bc6213728c5140546040f0ee37f54",
            ),
        ];
        for (key, data, want) in cases {
            assert_eq!(hmac_sha256(&key, data).to_vec(), hex(want));
        }
    }

    #[test]
    fn rfc5869_test_case_1() {
        let ikm = [0x0b; 22];
        let salt = hex("000102030405060708090a0b0c");
        let info = hex("f0f1f2f3f4f5f6f7f8f9");
        let prk = extract(&salt, &ikm);
        assert_eq!(
            prk.to_vec(),
            hex("077709362c2e32df0ddc3f0dc47bba63
                 90b6c73bb50f9c3122ec844ad7c2b3e5")
        );
        assert_eq!(
            expand(&prk, &info, 42),
            hex("3cb25f25faacd57a90434f64d0362f2a
                 2d2d0a90cf1a5a4c5db02d56ecc4c5bf
                 34007208d5b887185865")
        );
    }

    #[test]
    fn rfc5869_test_case_2() {
        // longer inputs: 80 bytes each, 82 bytes out (three HMACs)
        let ikm: Vec<u8> = (0x00..=0x4f).collect();
        let salt: Vec<u8> = (0x60..=0xaf).collect();
        let info: Vec<u8> = (0xb0..=0xff).collect();
        let prk = extract(&salt, &ikm);
        assert_eq!(
            prk.to_vec(),
            hex("06a6b88c5853361a06104c9ceb35b45c
                 ef760014904671014a193f40c15fc244")
        );
        assert_eq!(
            expand(&prk, &info, 82),
            hex("b11e398dc80327a1c8e7f78c596a4934
                 4f012eda2d4efad8a050cc4c19afa97c
                 59045a99cac7827271cb41c65e590e09
                 da3275600c2f09b8367793a9aca3db71
                 cc30c58179ec3e87c14c01d5c1f3434f
                 1d87")
        );
    }

    #[test]
    fn rfc5869_test_case_3() {
        // no salt and no info
        let ikm = [0x0b; 22];
        let prk = extract(b"", &ikm);
        assert_eq!(
            prk.to_vec(),
            hex("19ef24a32c717b167f33a91d6f648bdf
                 96596776afdb6377ac434c1c293ccb04")
        );
        assert_eq!(
            expand(&prk, b"", 42),
            hex("8da4e775a563c18f715f802a063c5a31
                 b8a11f5c5ee1879ec3454e5f3c738d2d
                 9d201395faa4b61a96c8")
        );
    }
}
