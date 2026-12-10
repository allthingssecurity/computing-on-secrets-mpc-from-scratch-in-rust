# veil, vendored (five modules)

This folder holds five modules of the crate `veil` 0.12.0 from the book "TLS
from Scratch in Rust" (by the same author). MIT licence, no dependencies.

Where each file came from:

- `src/sha256.rs`, `src/bignum.rs`, `src/random.rs`, `src/ct.rs`: copied
  from `code/veil/` of "Zero-Knowledge Proofs from Scratch in Rust" (commit
  c6a7b6f, 2026-12-10), which vendored them unchanged from the TLS book's
  repository at commit 23e81a91b352 (2026-12-09). They are byte-identical to
  the TLS book's files at that commit.
- `src/aes.rs`: copied from the TLS book's repository at commit 23e81a91b352
  (`code/veil/veil/src/aes.rs`), because the ZK book's copy of veil left AES
  out.

Kept, byte for byte, with their tests:

- `src/aes.rs`: AES-128 (FIPS 197), one block at a time, table-based and
  not constant-time; for garbling (fixed-key AES as a fast scrambler), for
  OT extension and for the AES circuit's known answer;
- `src/sha256.rs`: SHA-256 (FIPS 180-4), including the bare compression
  function, for hashing in oblivious transfer and for the SHA-256 circuit's
  known answer;
- `src/bignum.rs`: whole numbers of any size (`Big`), for the curve that
  oblivious transfer runs on and for 128-bit-by-128-bit products until huddle
  has its own;
- `src/random.rs`: random bytes from the OS (`/dev/urandom`), the pieces'
  only protection;
- `src/ct.rs`: the constant-time byte compare.

The only file changed is `src/lib.rs`, which declares just these five modules
(the TLS book's GCM, HMAC, HKDF, X25519, RSA, ECDSA, X.509 and TLS modules,
its binaries and its examples are left out: huddle does not use them).

Do not edit files here. Everything new (shares, the clock, Shamir, triples,
oblivious transfer, circuits, garbling, Prio3, TurboSHAKE) is written in
huddle, in the chapter that needs it. `Cargo.toml` takes edition,
rust-version and licence from the workspace (`code/Cargo.toml`), exactly as
it did in the TLS book.
