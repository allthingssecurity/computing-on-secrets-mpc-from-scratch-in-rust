//! Chapter 13: huddle's Prio3 against divviup's `prio` crate (0.18.1), for
//! Prio3Count, Prio3Sum (max 255) and Prio3Histogram (4 boxes, chunks of
//! 2). Only bytes cross over: a report's shares, the servers' verifier
//! shares, aggregate shares, and the answer as a number.
//!
//! 1. huddle's reports, checked and added up by prio's servers;
//! 2. prio's reports, checked and added up by huddle's servers;
//! 3. one server of each: huddle's leader and prio's helper swap verifier
//!    shares and must reach the same verdict and the same answer;
//! 4. a report with one byte changed: both refuse it.
//!
//! Run with --nocapture to see the counts the chapter quotes.

use huddle::prio3::{Kind, NONCE, Prio3 as H, SEED, VerifierShare};
use prio::codec::{Encode, ParameterizedDecode};
use prio::flp::Type;
use prio::vdaf::prio3::{Prio3, Prio3InputShare, Prio3PublicShare};
use prio::vdaf::xof::XofTurboShake128;
use prio::vdaf::{
    Aggregator, Client, Collector, OutputShare, VerifyTransition,
};

type P3<T> = Prio3<T, XofTurboShake128, 32>;
const CTX: &[u8] = b"sudoku club";
const KEY: [u8; SEED] = [0x42; SEED];

/// Bytes that repeat: test inputs, not secrets.
fn bytes(seed: u64, n: usize) -> Vec<u8> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (s >> 56) as u8
        })
        .collect()
}

/// A report as bytes: nonce, public share, leader's and helper's shares.
struct Wire {
    nonce: [u8; NONCE],
    public: Vec<u8>,
    shares: [Vec<u8>; 2],
}

fn huddle_report(h: &H, m: u128, seed: u64) -> Wire {
    let nonce: [u8; NONCE] = bytes(seed, NONCE).try_into().unwrap();
    let rand = bytes(seed + 1, h.rand_size());
    let (public, s) = h.shard(CTX, m, &nonce, &rand).unwrap();
    Wire {
        nonce,
        public: h.encode_public_share(&public),
        shares: [h.encode_input_share(&s[0]), h.encode_input_share(&s[1])],
    }
}

fn prio_report<T: Type>(p: &P3<T>, m: &T::Measurement, seed: u64) -> Wire {
    let nonce: [u8; NONCE] = bytes(seed, NONCE).try_into().unwrap();
    let (public, s) = p.shard(CTX, m, &nonce).unwrap();
    Wire {
        nonce,
        public: public.get_encoded().unwrap(),
        shares: [s[0].get_encoded().unwrap(), s[1].get_encoded().unwrap()],
    }
}

/// prio's two servers on a report's bytes: their verifier shares as
/// bytes, and their output shares (None if prio refuses the report).
#[allow(clippy::type_complexity)]
fn prio_servers<T: Type>(
    p: &P3<T>,
    w: &Wire,
) -> Option<([Vec<u8>; 2], [OutputShare<T::Field>; 2])> {
    let public = Prio3PublicShare::get_decoded_with_param(p, &w.public).ok()?;
    let mut states = Vec::new();
    let mut vss = Vec::new();
    for id in 0..2 {
        let share =
            Prio3InputShare::get_decoded_with_param(&(p, id), &w.shares[id])
                .ok()?;
        let (st, vs) = p
            .verify_init(&KEY, CTX, id, &(), &w.nonce, &public, &share)
            .ok()?;
        states.push(st);
        vss.push(vs);
    }
    let vbytes = [vss[0].get_encoded().unwrap(), vss[1].get_encoded().unwrap()];
    let msg = p.verifier_shares_to_message(CTX, &(), vss).ok()?;
    let mut outs = Vec::new();
    for st in states {
        match p.verify_next(CTX, st, msg.clone()).ok()? {
            VerifyTransition::Finish(o) => outs.push(o),
            _ => return None,
        }
    }
    Some((vbytes, outs.try_into().ok()?))
}

/// huddle's two servers on a report's bytes: their verifier shares as
/// bytes, and their output shares (None if huddle refuses it).
#[allow(clippy::type_complexity)]
fn huddle_servers(h: &H, w: &Wire) -> Option<([Vec<u8>; 2], [Vec<u128>; 2])> {
    let public = h.decode_public_share(&w.public).ok()?;
    let mut states = Vec::new();
    let mut vss = Vec::new();
    for id in 0..2 {
        let share = h.decode_input_share(id, &w.shares[id]).ok()?;
        let (st, vs) = h
            .verify_init(&KEY, CTX, id, &w.nonce, &public, &share)
            .ok()?;
        states.push(st);
        vss.push(vs);
    }
    let vbytes = [
        h.encode_verifier_share(&vss[0]),
        h.encode_verifier_share(&vss[1]),
    ];
    let msg = h.verifier_shares_to_message(CTX, &vss).ok()?;
    let o0 = h.verify_next(&states[0], &msg).ok()?;
    let o1 = h.verify_next(&states[1], &msg).ok()?;
    Some((vbytes, [o0, o1]))
}

/// The three Prio3s, each on both sides, and a few measurements.
fn cases() -> Vec<(H, Vec<u64>)> {
    vec![
        (H::new(Kind::Count, 2).unwrap(), vec![1, 0, 1, 1, 0, 1]),
        (
            H::new(Kind::Sum { max: 255 }, 2).unwrap(),
            vec![97, 89, 88, 94, 0, 255],
        ),
        (
            H::new(
                Kind::Histogram {
                    length: 4,
                    chunk: 2,
                },
                2,
            )
            .unwrap(),
            vec![0, 3, 1, 1, 2, 1],
        ),
    ]
}

/// Runs `job` with the matching prio Prio3 and measurement type.
macro_rules! with_prio {
    ($h:expr, $m:ident, |$p:ident, $pm:ident| $body:expr) => {
        match $h.kind {
            Kind::Count => {
                let $p = Prio3::new_count(2).unwrap();
                let $pm = $m == 1;
                $body
            }
            Kind::Sum { max } => {
                let $p = Prio3::new_sum(2, max).unwrap();
                let $pm = $m;
                $body
            }
            Kind::Histogram { length, chunk } => {
                let $p = Prio3::new_histogram(2, length, chunk).unwrap();
                let $pm = $m as usize;
                $body
            }
        }
    };
}

/// The answer prio's collector gives from two aggregate shares' bytes,
/// as text ("4", "[1, 3, 1, 1]").
fn prio_unshard<T: Type>(p: &P3<T>, aggs: &[Vec<u8>; 2], n: usize) -> String
where
    T::AggregateResult: std::fmt::Debug,
{
    let a: Vec<_> = aggs
        .iter()
        .map(|b| {
            ParameterizedDecode::get_decoded_with_param(&(p, &()), b).unwrap()
        })
        .collect();
    format!("{:?}", p.unshard(&(), a, n).unwrap())
}

fn show(v: &[u128]) -> String {
    if v.len() == 1 {
        v[0].to_string()
    } else {
        let s: Vec<String> = v.iter().map(|x| x.to_string()).collect();
        format!("[{}]", s.join(", "))
    }
}

#[test]
fn huddles_reports_pass_prios_servers() {
    let mut total = 0;
    for (h, ms) in cases() {
        let mut aggs = [vec![], vec![]];
        for (i, &m) in ms.iter().enumerate() {
            let w = huddle_report(&h, m as u128, 100 * i as u64);
            let (hv, houts) = huddle_servers(&h, &w).unwrap();
            let pv = with_prio!(h, m, |p, _pm| {
                let (pv, pouts) = prio_servers(&p, &w).expect("prio accepts");
                for id in 0..2 {
                    // Same output share, byte for byte.
                    assert_eq!(
                        pouts[id].get_encoded().unwrap(),
                        h.field().encode_vec(&houts[id])
                    );
                }
                pv
            });
            // Same verifier shares, byte for byte.
            assert_eq!(pv, hv);
            for id in 0..2 {
                aggs[id].push(houts[id].clone());
            }
            total += 1;
        }
        let agg = [h.aggregate(&aggs[0]), h.aggregate(&aggs[1])];
        let ab = [h.field().encode_vec(&agg[0]), h.field().encode_vec(&agg[1])];
        let first = ms[0];
        let theirs =
            with_prio!(h, first, |p, _pm| prio_unshard(&p, &ab, ms.len()));
        assert_eq!(theirs, show(&h.unshard(&agg)));
        println!(
            "{}: huddle's {} reports, prio's servers: {theirs}",
            h.kind.name(),
            ms.len()
        );
    }
    println!("{total} reports made by huddle, accepted by prio, same bytes");
}

#[test]
fn prios_reports_pass_huddles_servers() {
    let mut total = 0;
    for (h, ms) in cases() {
        let mut aggs = [vec![], vec![]];
        for (i, &m) in ms.iter().enumerate() {
            let (w, pv) = with_prio!(h, m, |p, pm| {
                let w = prio_report(&p, &pm, 7 + i as u64);
                let (pv, _) = prio_servers(&p, &w).unwrap();
                (w, pv)
            });
            let (hv, houts) = huddle_servers(&h, &w).expect("huddle accepts");
            assert_eq!(hv, pv);
            for id in 0..2 {
                aggs[id].push(houts[id].clone());
            }
            total += 1;
        }
        let answer = h.unshard(&[h.aggregate(&aggs[0]), h.aggregate(&aggs[1])]);
        println!(
            "{}: prio's {} reports, huddle's servers: {}",
            h.kind.name(),
            ms.len(),
            show(&answer)
        );
        let want = match h.kind {
            Kind::Histogram { length, .. } => {
                let mut c = vec![0u128; length];
                for &m in &ms {
                    c[m as usize] += 1;
                }
                c
            }
            _ => vec![ms.iter().map(|&m| m as u128).sum()],
        };
        assert_eq!(answer, want);
    }
    println!("{total} reports made by prio, accepted by huddle, same bytes");
}

#[test]
fn a_huddle_leader_and_a_prio_helper() {
    for (h, ms) in cases() {
        for (i, &m) in ms.iter().enumerate() {
            let w = huddle_report(&h, m as u128, 500 + i as u64);
            with_prio!(h, m, |p, _pm| {
                // huddle is the leader (0), prio the helper (1).
                let public_h = h.decode_public_share(&w.public).unwrap();
                let share_h = h.decode_input_share(0, &w.shares[0]).unwrap();
                let (st_h, vs_h) = h
                    .verify_init(&KEY, CTX, 0, &w.nonce, &public_h, &share_h)
                    .unwrap();
                let public_p =
                    Prio3PublicShare::get_decoded_with_param(&p, &w.public)
                        .unwrap();
                let share_p = Prio3InputShare::get_decoded_with_param(
                    &(&p, 1),
                    &w.shares[1],
                )
                .unwrap();
                let (st_p, vs_p) = p
                    .verify_init(
                        &KEY,
                        CTX,
                        1,
                        &(),
                        &w.nonce,
                        &public_p,
                        &share_p,
                    )
                    .unwrap();
                // They swap verifier shares as bytes.
                let to_prio = h.encode_verifier_share(&vs_h);
                let to_huddle = vs_p.get_encoded().unwrap();
                let vs_p_seen_by_h: VerifierShare =
                    h.decode_verifier_share(&to_huddle).unwrap();
                let msg_h = h
                    .verifier_shares_to_message(CTX, &[vs_h, vs_p_seen_by_h])
                    .unwrap();
                let vs_h_seen_by_p =
                    ParameterizedDecode::get_decoded_with_param(
                        &st_p, &to_prio,
                    )
                    .unwrap();
                let msg_p = p
                    .verifier_shares_to_message(
                        CTX,
                        &(),
                        [vs_h_seen_by_p, vs_p],
                    )
                    .unwrap();
                assert_eq!(
                    msg_p.get_encoded().unwrap(),
                    msg_h.clone().unwrap_or_default()
                );
                let out_h = h.verify_next(&st_h, &msg_h).unwrap();
                let out_p = match p.verify_next(CTX, st_p, msg_p).unwrap() {
                    VerifyTransition::Finish(o) => o,
                    _ => panic!("one round"),
                };
                // The two output shares add up to the measurement.
                let ob = out_p.get_encoded().unwrap();
                let theirs = h.field().decode_vec(&ob).unwrap();
                let sum = h.unshard(&[out_h, theirs]);
                let want = h.kind.encode(m as u128).unwrap();
                let want = h.kind.truncate(&h.field(), &want);
                assert_eq!(sum, want);
            });
        }
    }
    println!("huddle's Leader and prio's Helper agree on 18 reports");
}

#[test]
fn one_changed_byte_and_both_refuse() {
    let mut refused = 0;
    for (h, ms) in cases() {
        let m = ms[0];
        let mut w = huddle_report(&h, m as u128, 900);
        w.shares[0][0] ^= 1; // Lalit changes one byte of the leader's share
        assert!(huddle_servers(&h, &w).is_none());
        with_prio!(h, m, |p, _pm| assert!(prio_servers(&p, &w).is_none()));
        refused += 1;
        let mut w = huddle_report(&h, m as u128, 901);
        w.shares[1][0] ^= 1; // or one byte of the helper's seed
        assert!(huddle_servers(&h, &w).is_none());
        with_prio!(h, m, |p, _pm| assert!(prio_servers(&p, &w).is_none()));
        refused += 1;
    }
    println!("{refused} changed reports: refused by huddle and by prio");
}
