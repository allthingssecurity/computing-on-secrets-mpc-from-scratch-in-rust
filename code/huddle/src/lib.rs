//! huddle: computing on secrets (secure multi-party computation) built from
//! scratch, one chapter at a time. A huddle: a few people put their heads
//! together and come out with one answer, and nobody shows their own number.
//!
//! For learning only: not constant-time, not audited, secure against
//! cheaters only where a chapter says so, never for real secrets.

#![forbid(unsafe_code)]

pub mod cards;
pub mod field;
pub mod friend;
pub mod net;
pub mod random;
pub mod shamir;
pub mod share;
pub mod slips;
pub mod triples;

/// The library's version: `0.N.0` at the tag `chNN`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
