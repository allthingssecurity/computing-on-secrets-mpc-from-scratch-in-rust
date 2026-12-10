//! What goes wrong around the maths (chapter 16): four leaks shown on
//! huddle's own code, and the command `huddle leaks`.
//!
//! - timing: chapter 10's lock (h to the power of a secret key, by veil's
//!   square-and-multiply) takes longer for a key with more 1 bits, so a
//!   stopwatch learns something about the key; a lock that does the same
//!   work for every key closes most of the gap;
//! - a guessable seed: a Client that seeds its random numbers with a
//!   small number (a process ID, 1 to 32,768) can be undone by anyone who
//!   sees its report, with no private key at all;
//! - two servers together: the Leader's piece and the Helper's piece of a
//!   DAP report, added, are the patient's reading;
//! - a valid lie: Lalit's 99 made-up reports beside one patient's, and
//!   the same day when the Leader takes reports only from the hospitals.
//!
//! For learning: huddle is not constant-time anywhere, and `lock_even`
//! below is only less uneven, not constant-time (the program still
//! branches on the key's bits, and veil's numbers take longer when they
//! are longer).

use crate::dap::{self, CollectError, Interval, Month, Report, Task};
use crate::dap_cmd::{HOSPITALS, MONTH, NOVEMBER, patients, tasks};
use crate::dh::Setting;
use crate::prio3::InputShare;
use crate::prio3_cmd::random_bytes;
use crate::psi;
use crate::random::Random;
use std::time::Instant;
use veil::bignum::Big;

/// The length of chapter 10's short keys, in bits.
pub const KEY_BITS: usize = 256;

/// How many 1 bits a key has: one multiplication each in `psi::lock`.
pub fn ones(key: &Big) -> usize {
    (0..key.bits()).filter(|&i| key.bit(i)).count()
}

/// The same lock as `psi::lock`, with the same work for every key of
/// KEY_BITS bits: square, multiply, and keep one of the two.
pub fn lock_even(s: &Setting, key: &Big, h: &Big) -> Big {
    let n = &s.hours;
    let mut acc = Big::from_u64(1);
    for i in (0..KEY_BITS).rev() {
        acc = n.mul(&acc, &acc);
        let times_h = n.mul(&acc, h);
        // the multiplication is done whatever the bit says
        if key.bit(i) {
            acc = times_h;
        }
    }
    acc
}

/// A key of KEY_BITS bits from 64-bit limbs, top bit set.
pub fn key_from(limbs: [u64; 4]) -> Big {
    let mut l = limbs.to_vec();
    l[3] |= 1 << 63;
    Big::from_limbs(l)
}

/// The median, smallest and largest of some times.
fn spread(mut t: Vec<f64>) -> (f64, f64, f64) {
    t.sort_by(f64::total_cmp);
    (t[t.len() / 2], t[0], t[t.len() - 1])
}

/// Milliseconds per lock: `runs` runs of `per` locks each.
fn time_locks(
    s: &Setting,
    key: &Big,
    h: &Big,
    runs: usize,
    per: usize,
    lock: fn(&Setting, &Big, &Big) -> Big,
) -> (f64, f64, f64) {
    let mut times = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        for _ in 0..per {
            std::hint::black_box(lock(s, key, h));
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0 / per as f64);
    }
    spread(times)
}

/// A Client that seeds its coins with a small number makes its report
/// from `report_rand_size` bytes of `Random::Seeded(seed)`.
pub fn report_from_seed(
    m: &Month,
    measurement: u128,
    day: u64,
    seed: u64,
) -> Result<Report, String> {
    let t = &m.leader.task;
    let rand =
        random_bytes(&mut Random::Seeded(seed), dap::report_rand_size(t));
    let (l, h) = (m.leader.hpke_config(), m.helper.hpke_config());
    dap::make_report(t, &l, &h, measurement, day * dap::DAY, &rand, false)
}

/// What an eavesdropper finds: the seed, the measurement, and the number
/// of seeds tried. She uses the report and the servers' public keys only:
/// the report's ID is its first 16 random bytes, so trying each seed and
/// comparing 16 bytes finds the seed; remaking the report with each
/// possible measurement and that seed gives back the very same bytes.
pub fn guess_seed(
    m: &Month,
    seen: &Report,
    max_seed: u64,
    measurements: &[u128],
) -> Option<(u64, u128, u64)> {
    for seed in 1..=max_seed {
        let first = random_bytes(&mut Random::Seeded(seed), 16);
        if first != seen.id {
            continue;
        }
        let day = seen.time * m.leader.task.time_precision / dap::DAY;
        for &x in measurements {
            let remade = report_from_seed(m, x, day, seed);
            if remade.is_ok_and(|r| r.encode() == seen.encode()) {
                return Some((seed, x, seed));
            }
        }
    }
    None
}

/// The Leader's and the Helper's pieces of one report's measurement,
/// each opened with its own server's private key, and their sum: what
/// one company running both servers could do with every report.
pub fn both_pieces(
    m: &Month,
    r: &Report,
) -> Result<(u128, u128, u128), String> {
    let v = m.leader.task.prio3();
    let f = v.field();
    let ctx = m.leader.task.ctx();
    let lead = match m.leader.open_share(r).map_err(|e| e.name())? {
        InputShare::Leader { meas, .. } => meas,
        _ => return Err("the Leader's share is not a Leader's".into()),
    };
    let help = match m.helper.open_share(r).map_err(|e| e.name())? {
        InputShare::Helper { seed, .. } => v.helper_meas(&ctx, 1, &seed),
        _ => return Err("the Helper's share is not a Helper's".into()),
    };
    let sum: Vec<u128> =
        lead.iter().zip(&help).map(|(a, b)| f.add(*a, *b)).collect();
    let l = v.kind.truncate(&f, &lead)[0];
    let h = v.kind.truncate(&f, &help)[0];
    Ok((l, h, v.kind.truncate(&f, &sum)[0]))
}

/// The sugar task of chapter 15.
pub fn sugar_task() -> Task {
    tasks(100)[1].clone()
}

/// What Dr Seema gets for a batch: its report count and total, or why
/// the servers refused.
pub type Answer = Result<(u64, Vec<u128>), CollectError>;

/// Lalit's padding (chapter 15's wall): on a quiet day one patient's
/// sugar report and his 99 made-up reports of 100 make a batch of 100.
/// Returns what Dr Seema gets back: with every Client accepted, and with
/// the Leader accepting reports only from the hospitals' own Clients.
pub fn lalit_pads(seed: u64, real: u128) -> (Answer, Answer) {
    let day = NOVEMBER.start + 2; // 3 November
    let q = Interval {
        start: day,
        days: 1,
    };
    let mut answers = Vec::new();
    for checked in [false, true] {
        let mut m = Month::new(&sugar_task(), seed);
        let mut reports = vec![m.report(real, day, false).expect("a reading")];
        if !checked {
            for _ in 0..99 {
                reports.push(m.report(100, day, false).expect("a reading"));
            }
        }
        m.aggregate(&reports);
        answers.push(m.collect(q));
    }
    let checked = answers.pop().expect("two answers");
    (answers.pop().expect("two answers"), checked)
}

/// `huddle leaks timing|seed|collude|padding [--runs N] [--seed S]`.
pub fn leaks_command(args: &[String]) -> Result<(), String> {
    let mut runs = 21usize;
    let mut seed = 20261216u64;
    let mut what = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value =
            |n: &str| it.next().cloned().ok_or(format!("{n} needs a value"));
        match a.as_str() {
            "--runs" => {
                runs = value("--runs")?.parse().map_err(|_| "--runs N")?
            }
            "--seed" => {
                seed = value("--seed")?.parse().map_err(|_| "--seed S")?
            }
            "timing" | "seed" | "collude" | "padding" => what = Some(a.clone()),
            _ => return Err(format!("huddle leaks: what is {a}?")),
        }
    }
    match what.as_deref() {
        Some("timing") => timing(runs.max(1), seed),
        Some("seed") => seed_guess(seed),
        Some("collude") => collude(seed),
        Some("padding") => padding(seed),
        _ => Err("huddle leaks timing|seed|collude|padding".into()),
    }
}

fn timing(runs: usize, seed: u64) -> Result<(), String> {
    let s = Setting::ffdhe2048();
    let h = psi::hash_to_walk(&s, b"9845012345");
    let mut coins = Random::Seeded(seed);
    let light = key_from([1, 0, 0, 0]);
    let heavy = key_from([u64::MAX; 4]);
    let mut keys =
        vec![("light key", light.clone()), ("heavy key", heavy.clone())];
    for k in 1..=3 {
        let l = [0; 4].map(|_| coins.next_u64());
        keys.push((["random 1", "random 2", "random 3"][k - 1], key_from(l)));
    }
    println!(
        "Bhuvan's lock (chapter 10): h to the power of his {KEY_BITS}-bit key \
         on RFC 7919's clock"
    );
    println!(
        "{runs} runs of 10 locks each, one core, --release; ms per lock, median (min to max)"
    );
    println!("as huddle locks (square, and multiply only on a 1 bit)");
    for (name, key) in &keys {
        let (m, lo, hi) = time_locks(&s, key, &h, runs, 10, psi::lock);
        println!(
            "  {name:<10} {:>3} ones  {m:6.3} ms ({lo:.3} to {hi:.3})",
            ones(key)
        );
    }
    println!("the same work for every key (square, multiply, keep one)");
    for (name, key) in &keys[..2] {
        assert_eq!(lock_even(&s, key, &h), psi::lock(&s, key, &h));
        let (m, lo, hi) = time_locks(&s, key, &h, runs, 10, lock_even);
        println!(
            "  {name:<10} {:>3} ones  {m:6.3} ms ({lo:.3} to {hi:.3})",
            ones(key)
        );
    }
    Ok(())
}

fn seed_guess(seed: u64) -> Result<(), String> {
    let m = Month::new(&tasks(100)[0], seed);
    // Hyderabad's Client seeds its coins with its process ID.
    let pid = 23_117;
    let day = NOVEMBER.start + 11; // 12 November
    let seen = report_from_seed(&m, 1, day, pid)?;
    println!("A Client whose coins come from Random::Seeded(process ID)");
    println!(
        "  one diabetes report, 12 November: {} bytes",
        seen.encode().len()
    );
    println!("  report id   {}", crate::json::hex(&seen.id));
    println!("an eavesdropper with the report and the servers' public keys");
    let t = Instant::now();
    let found = guess_seed(&m, &seen, 32_768, &[0, 1]);
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    match found {
        Some((s, x, tries)) => {
            println!("  tries seeds 1 to 32768; seed {s} gives the same id");
            println!(
                "  remakes the report with that seed: 0 differs, {x} matches byte for byte"
            );
            println!(
                "  the patient's answer: {x} (diabetes), after {tries} tries, {ms:.0} ms"
            );
        }
        None => println!("  no seed from 1 to 32768 gives this id"),
    }
    Ok(())
}

fn collude(seed: u64) -> Result<(), String> {
    let task = sugar_task();
    let mut m = Month::new(&task, seed);
    let pune = patients(MONTH, 0);
    println!(
        "One company runs both servers: it opens each report's Leader share \
         and Helper share"
    );
    println!("  sugar task, {}'s first five patients", HOSPITALS[0].0);
    println!(
        "  Leader's piece            Helper's piece             added   in the clear"
    );
    for p in pune.iter().take(5) {
        let r =
            m.report(u128::from(p.sugar), NOVEMBER.start + p.day - 1, false)?;
        let (l, h, sum) = both_pieces(&m, &r)?;
        println!("  {l:<24}  {h:<24}  {sum:>5}   {:>5}", p.sugar);
    }
    Ok(())
}

fn padding(seed: u64) -> Result<(), String> {
    let real = 212;
    let (open, checked) = lalit_pads(seed, real);
    println!("A quiet day, 3 November: one patient's sugar report");
    println!(
        "  Lalit's Client adds 99 reports of 100 mg/dL; the minimum is 100"
    );
    match open {
        Ok((n, sum)) => {
            println!("  any Client accepted: {n} reports, sum {}", sum[0]);
            println!(
                "  Lalit: {} - 99 · 100 = {}, the patient's reading",
                sum[0],
                sum[0] - 9900
            );
        }
        Err(e) => println!("  any Client accepted: refused, {e}"),
    }
    match checked {
        Ok((n, sum)) => println!(
            "  only the hospitals' Clients: {n} reports, sum {}",
            sum[0]
        ),
        Err(e) => println!("  only the hospitals' Clients: refused, {e}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_even_lock_gives_the_same_answer() {
        let s = Setting::tiny();
        let h = Big::from_u64(9);
        let mut coins = Random::Seeded(7);
        for _ in 0..50 {
            let key = key_from([0; 4].map(|_| coins.next_u64()));
            assert_eq!(lock_even(&s, &key, &h), psi::lock(&s, &key, &h));
        }
        assert_eq!(ones(&key_from([1, 0, 0, 0])), 2);
        assert_eq!(ones(&key_from([u64::MAX; 4])), 256);
    }

    #[test]
    fn a_small_seed_gives_the_report_away() {
        use crate::prio3::Kind;
        let task = Task::new("count", Kind::Count, 100);
        let m = Month::new(&task, 1);
        for (pid, x) in [(17u64, 0u128), (300, 1)] {
            let seen = report_from_seed(&m, x, NOVEMBER.start, pid).unwrap();
            assert_eq!(
                guess_seed(&m, &seen, 400, &[0, 1]),
                Some((pid, x, pid))
            );
        }
        // a report made with coins from the OS is not found
        let mut m2 = Month::new(&task, 1);
        m2.coins = Random::Os;
        let r = m2.report(1, NOVEMBER.start, false).unwrap();
        assert_eq!(guess_seed(&m, &r, 400, &[0, 1]), None);
    }

    #[test]
    fn lalits_padding_and_the_client_check() {
        let (open, checked) = lalit_pads(9, 212);
        assert_eq!(open, Ok((100, vec![10_112])));
        assert_eq!(
            checked,
            Err(CollectError::InvalidBatchSize { have: 1, need: 100 })
        );
    }

    #[test]
    fn both_pieces_add_up_to_the_reading() {
        let mut m = Month::new(&sugar_task(), 3);
        for x in [0u128, 117, 212, 511] {
            let r = m.report(x, NOVEMBER.start, false).unwrap();
            assert_eq!(both_pieces(&m, &r).unwrap().2, x);
        }
    }
}
