//! veil: the TLS book's crypto library, vendored for this book. Only the
//! five modules huddle needs are kept (NOTE.md): AES-128, SHA-256, big
//! numbers, random bytes from the OS and the constant-time compare.

pub mod aes;
pub mod bignum;
pub mod ct;
pub mod random;
pub mod sha256;

/// The library's version (the TLS book's veil 0.12.0).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
