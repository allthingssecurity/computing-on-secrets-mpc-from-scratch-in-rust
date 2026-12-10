//! huddle: computing on secrets (secure multi-party computation) built from
//! scratch, one chapter at a time. A huddle: a few people put their heads
//! together and come out with one answer, and nobody shows their own number.
//!
//! For learning only: not constant-time, not audited, secure against
//! cheaters only where a chapter says so, never for real secrets.

#![forbid(unsafe_code)]

pub mod auction;
pub mod auction_cmd;
pub mod bristol;
pub mod cards;
pub mod cut;
pub mod dap;
pub mod dap_cmd;
pub mod dh;
pub mod field;
pub mod field128;
pub mod flp;
pub mod friend;
pub mod garble;
pub mod garble_cmd;
pub mod gcm;
pub mod gmw;
pub mod gmw_cmd;
pub mod halfgates;
pub mod halfgates_cmd;
pub mod head;
pub mod head_cmd;
pub mod hkdf;
pub mod hpke;
pub mod json;
pub mod leaks;
pub mod mac;
pub mod mac_cmd;
pub mod net;
pub mod ot;
pub mod ot_cmd;
pub mod ot_ext;
pub mod ot_triples;
pub mod prio3;
pub mod prio3_cmd;
pub mod prio_cmd;
pub mod psi;
pub mod psi_cmd;
pub mod random;
pub mod shamir;
pub mod share;
pub mod slips;
pub mod triples;
pub mod turboshake;
pub mod vectors;
pub mod x25519;

/// The library's version: `0.N.0` at the tag `chNN`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
