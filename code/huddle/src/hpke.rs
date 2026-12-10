//! Sealing a piece to one server's public key: HPKE (RFC 9180), base mode,
//! with the one suite DAP requires (draft-ietf-ppm-dap-21, section 7):
//! DHKEM(X25519, HKDF-SHA256), HKDF-SHA256 and AES-128-GCM.
//!
//! The idea in three steps. The sender makes a fresh key pair for this one
//! message, and mixes its private half with the receiver's public key
//! (X25519): only the receiver, with her private key, can mix the same
//! secret from the fresh public half, which travels with the message as
//! `enc`. HKDF turns that secret, and a label saying what the message is
//! for (`info`), into an AES-128-GCM key and nonce. AES-128-GCM locks the
//! message and ties it to bytes that stay readable (`aad`): change a byte
//! of either, or open with another key or label, and `open` refuses.
//!
//! The parts come from the TLS book's veil (x25519.rs, hkdf.rs, gcm.rs);
//! this file is new. One message per key pair, so the sequence number of
//! RFC 9180's contexts is always 0 and is left out. Checked against RFC
//! 9180, Appendix A.1.1. For learning: not constant-time throughout, not
//! audited, never for real secrets.

use crate::gcm;
use crate::hkdf;
use crate::x25519;

/// RFC 9180, section 7: DHKEM(X25519, HKDF-SHA256), HKDF-SHA256,
/// AES-128-GCM.
pub const KEM_ID: u16 = 0x0020;
pub const KDF_ID: u16 = 0x0001;
pub const AEAD_ID: u16 = 0x0001;
/// Bytes of `enc` (the sender's fresh public key) and of the GCM tag.
pub const ENC_LEN: usize = 32;
pub const TAG_LEN: usize = 16;

fn kem_suite() -> Vec<u8> {
    [&b"KEM"[..], &KEM_ID.to_be_bytes()].concat()
}

fn hpke_suite() -> Vec<u8> {
    let mut s = b"HPKE".to_vec();
    for id in [KEM_ID, KDF_ID, AEAD_ID] {
        s.extend(id.to_be_bytes());
    }
    s
}

// RFC 9180, 4: every use of HKDF carries the version, the suite and a
// label, so no two uses can ever give the same bytes.
fn labeled_extract(
    suite: &[u8],
    salt: &[u8],
    label: &[u8],
    ikm: &[u8],
) -> Vec<u8> {
    let m = [&b"HPKE-v1"[..], suite, label, ikm].concat();
    hkdf::extract(salt, &m).to_vec()
}

fn labeled_expand(
    suite: &[u8],
    prk: &[u8],
    label: &[u8],
    info: &[u8],
    len: usize,
) -> Vec<u8> {
    let n = (len as u16).to_be_bytes();
    let m = [&n[..], b"HPKE-v1", suite, label, info].concat();
    hkdf::expand(prk, &m, len)
}

/// A private key and its public key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPair {
    pub secret: [u8; 32],
    pub public: [u8; 32],
}

impl KeyPair {
    /// RFC 9180, 7.1.3 (DeriveKeyPair for X25519): a key pair from at
    /// least 32 bytes of random input. Fresh random input is how a key
    /// pair is generated; fixed input gives the RFC's test keys.
    pub fn derive(ikm: &[u8]) -> KeyPair {
        let s = kem_suite();
        let prk = labeled_extract(&s, b"", b"dkp_prk", ikm);
        let mut secret = [0u8; 32];
        secret.copy_from_slice(&labeled_expand(&s, &prk, b"sk", b"", 32));
        KeyPair {
            public: x25519::public_key(&secret),
            secret,
        }
    }
}

/// RFC 9180, 4.1: the KEM's shared secret from the X25519 secret `dh`,
/// tied to both public keys.
fn shared_secret(dh: &[u8], enc: &[u8], pk_r: &[u8]) -> Vec<u8> {
    let s = kem_suite();
    let prk = labeled_extract(&s, b"", b"eae_prk", dh);
    let context = [enc, pk_r].concat();
    labeled_expand(&s, &prk, b"shared_secret", &context, 32)
}

/// RFC 9180, 5.1, base mode (no pre-shared key): the AES-128-GCM key
/// and nonce from the shared secret and `info`.
pub fn key_schedule(shared: &[u8], info: &[u8]) -> ([u8; 16], [u8; 12]) {
    let s = hpke_suite();
    let psk_id_hash = labeled_extract(&s, b"", b"psk_id_hash", b"");
    let info_hash = labeled_extract(&s, b"", b"info_hash", info);
    let context = [&[0u8][..], &psk_id_hash, &info_hash].concat();
    let secret = labeled_extract(&s, shared, b"secret", b"");
    let mut key = [0u8; 16];
    let mut nonce = [0u8; 12];
    key.copy_from_slice(&labeled_expand(&s, &secret, b"key", &context, 16));
    nonce.copy_from_slice(&labeled_expand(
        &s,
        &secret,
        b"base_nonce",
        &context,
        12,
    ));
    (key, nonce)
}

/// Seals `plaintext` to the receiver's public key `pk_r` (RFC 9180,
/// SealBase). `ikm_e` is 32 fresh random bytes for the one-message key
/// pair. Returns `enc` (32 bytes) and the ciphertext with its 16-byte tag.
pub fn seal(
    pk_r: &[u8; 32],
    info: &[u8],
    aad: &[u8],
    plaintext: &[u8],
    ikm_e: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let e = KeyPair::derive(ikm_e);
    let dh = x25519::shared_secret(&e.secret, pk_r)
        .map_err(|err| format!("sealing: {err}"))?;
    let shared = shared_secret(&dh, &e.public, pk_r);
    let (key, nonce) = key_schedule(&shared, info);
    let ct = gcm::seal(&key, &nonce, aad, plaintext)
        .map_err(|err| format!("sealing: {err}"))?;
    Ok((e.public.to_vec(), ct))
}

/// Opens a sealed message with the receiver's key pair (RFC 9180,
/// OpenBase). Any change to `enc`, the ciphertext, `info` or `aad`, or
/// another key pair, gives an error and no plaintext.
pub fn open(
    me: &KeyPair,
    enc: &[u8],
    info: &[u8],
    aad: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    let enc: [u8; 32] = enc
        .try_into()
        .map_err(|_| format!("enc is {} bytes; 32 wanted", enc.len()))?;
    let dh = x25519::shared_secret(&me.secret, &enc)
        .map_err(|err| format!("opening: {err}"))?;
    let shared = shared_secret(&dh, &enc, &me.public);
    let (key, nonce) = key_schedule(&shared, info);
    gcm::open(&key, &nonce, aad, ciphertext)
        .map_err(|err| format!("opening: {err}"))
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

    // RFC 9180, Appendix A.1.1: DHKEM(X25519, HKDF-SHA256), HKDF-SHA256,
    // AES-128-GCM, base mode, and its first encryption (sequence 0).
    const INFO: &str = "4f6465206f6e2061204772656369616e2055726e";
    const IKM_E: &str =
        "7268600d403fce431561aef583ee1613527cff655c1343f29812e66706df3234";
    const PK_E: &str =
        "37fda3567bdbd628e88668c3c8d7e97d1d1253b6d4ea6d44c150f741f1bf4431";
    const SK_E: &str =
        "52c4a758a802cd8b936eceea314432798d5baf2d7e9235dc084ab1b9cfa2f736";
    const IKM_R: &str =
        "6db9df30aa07dd42ee5e8181afdb977e538f5e1fec8a06223f33f7013e525037";
    const PK_R: &str =
        "3948cfe0ad1ddb695d780e59077195da6c56506b027329794ab02bca80815c4d";
    const SK_R: &str =
        "4612c550263fc8ad58375df3f557aac531d26850903e55a9f23f21d8534e8ac8";
    const SHARED: &str =
        "fe0e18c9f024ce43799ae393c7e8fe8fce9d218875e8227b0187c04e7d2ea1fc";
    const KEY: &str = "4531685d41d65f03dc48f6b8302c05b0";
    const NONCE: &str = "56d890e5accaaf011cff4b7d";
    const PT: &str =
        "4265617574792069732074727574682c20747275746820626561757479";
    const AAD: &str = "436f756e742d30";
    const CT: &str = "f938558b5d72f1a23810b4be2ab4f84331acc02fc97babc53a52ae82
                      18a355a96d8770ac83d07bea87e13c512a";

    #[test]
    fn rfc9180_a_1_1_keys() {
        let e = KeyPair::derive(&hex(IKM_E));
        assert_eq!(e.secret.to_vec(), hex(SK_E));
        assert_eq!(e.public.to_vec(), hex(PK_E));
        let r = KeyPair::derive(&hex(IKM_R));
        assert_eq!(r.secret.to_vec(), hex(SK_R));
        assert_eq!(r.public.to_vec(), hex(PK_R));
        let dh = x25519::shared_secret(&e.secret, &r.public).unwrap();
        let shared = shared_secret(&dh, &e.public, &r.public);
        assert_eq!(shared, hex(SHARED));
        let (key, nonce) = key_schedule(&shared, &hex(INFO));
        assert_eq!(key.to_vec(), hex(KEY));
        assert_eq!(nonce.to_vec(), hex(NONCE));
    }

    #[test]
    fn rfc9180_a_1_1_seal_and_open() {
        let r = KeyPair::derive(&hex(IKM_R));
        let (enc, ct) =
            seal(&r.public, &hex(INFO), &hex(AAD), &hex(PT), &hex(IKM_E))
                .unwrap();
        assert_eq!(enc, hex(PK_E));
        assert_eq!(ct, hex(CT));
        let pt = open(&r, &enc, &hex(INFO), &hex(AAD), &ct).unwrap();
        assert_eq!(pt, hex(PT));
    }

    #[test]
    fn only_the_receiver_opens_and_nothing_may_change() {
        let r = KeyPair::derive(&[1; 32]);
        let other = KeyPair::derive(&[2; 32]);
        let (enc, ct) =
            seal(&r.public, b"for the helper", b"aad", b"piece", &[3; 32])
                .unwrap();
        assert_eq!(
            open(&r, &enc, b"for the helper", b"aad", &ct).unwrap(),
            b"piece"
        );
        assert!(open(&other, &enc, b"for the helper", b"aad", &ct).is_err());
        assert!(open(&r, &enc, b"for the leader", b"aad", &ct).is_err());
        assert!(open(&r, &enc, b"for the helper", b"aaD", &ct).is_err());
        for i in 0..ct.len() {
            let mut c = ct.clone();
            c[i] ^= 1;
            assert!(open(&r, &enc, b"for the helper", b"aad", &c).is_err());
        }
        assert!(open(&r, &enc[..31], b"for the helper", b"aad", &ct).is_err());
    }
}
