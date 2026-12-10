//! Chapter 13: phones that run a different app, built on divviup's `prio`
//! crate instead of huddle. Prints one Prio3 report per measurement, as a
//! line that `huddle prio3 ... --prio-reports FILE` sends to huddle's
//! servers:
//!
//!     KIND MEASUREMENT NONCE PUBLIC LEADER_SHARE HELPER_SHARE
//!
//! all hex but the first two ("-" for an empty public share). The context
//! is the club's, "sudoku club"; a sum's max is 255 and a histogram has 4
//! boxes in chunks of 2, as in the chapter's runs. prio draws its random
//! bytes from the OS, so every run prints different bytes.
//!
//!     cd code/referee
//!     CARGO_TARGET_DIR=../target/referee cargo run -q --example \
//!         ch13_prio_client -- count 1 0

use prio::codec::Encode;
use prio::flp::Type;
use prio::vdaf::Client;
use prio::vdaf::prio3::Prio3;
use prio::vdaf::xof::XofTurboShake128;

const CTX: &[u8] = b"sudoku club";

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return "-".into();
    }
    b.iter().map(|v| format!("{v:02x}")).collect()
}

fn line<T: Type>(
    v: &Prio3<T, XofTurboShake128, 32>,
    kind: &str,
    shown: &str,
    m: &T::Measurement,
) -> String {
    let mut nonce = [0u8; 16];
    getrandom(&mut nonce);
    let (public, shares) = v.shard(CTX, m, &nonce).expect("shard");
    format!(
        "{kind} {shown} {} {} {} {}",
        hex(&nonce),
        hex(&public.get_encoded().unwrap()),
        hex(&shares[0].get_encoded().unwrap()),
        hex(&shares[1].get_encoded().unwrap())
    )
}

/// A nonce from the OS, as prio takes its own randomness.
fn getrandom(b: &mut [u8]) {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(b))
        .expect("reading /dev/urandom");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = args.first().map(String::as_str).unwrap_or("");
    for m in &args[1..] {
        let n: u64 = m.parse().expect("a whole number");
        let l = match kind {
            "count" => line(&Prio3::new_count(2).unwrap(), kind, m, &(n == 1)),
            "sum" => line(&Prio3::new_sum(2, 255).unwrap(), kind, m, &n),
            "histogram" => line(
                &Prio3::new_histogram(2, 4, 2).unwrap(),
                kind,
                m,
                &(n as usize),
            ),
            _ => panic!("count, sum or histogram"),
        };
        println!("{l}");
    }
}
