//! The chapter 10 commands: `huddle psi` (Chitra and Bhuvan find the
//! contacts they share, as two processes), `huddle psi-lists` (made-up
//! contact lists with a known overlap), `huddle psi-crack` (Bhuvan's
//! shortcut, reversed by trying every number) and `huddle psi-views`
//! (Chitra's question, counted). Chitra listens on 127.0.0.1:7502 and
//! Bhuvan connects to her.

use crate::dh::Setting;
use crate::net::Link;
use crate::psi::{self, Side};
use crate::random::Random;
use std::collections::HashSet;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use veil::bignum::Big;
use veil::sha256::sha256;

/// Chitra's port (party C); Bhuvan connects to it.
pub const PORT: u16 = 7502;

#[derive(Default)]
struct Opts {
    words: Vec<String>,
    me: Option<char>,
    seed: Option<u64>,
    shared: Option<usize>,
    prefix: Option<String>,
    out: Option<String>,
    tiny: bool,
    keep_order: bool,
    log: bool,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--me" => match value("--me")?.as_str() {
                "C" => o.me = Some('C'),
                "B" => o.me = Some('B'),
                v => return Err(format!("--me {v}: C or B")),
            },
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--shared" => o.shared = Some(num(&value("--shared")?)?),
            "--prefix" => o.prefix = Some(value("--prefix")?),
            "--out" => o.out = Some(value("--out")?),
            "--tiny" => o.tiny = true,
            "--keep-order" => o.keep_order = true,
            "--log" => o.log = true,
            _ => o.words.push(a.clone()),
        }
    }
    Ok(o)
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

fn setting(o: &Opts) -> Setting {
    if o.tiny {
        Setting::tiny()
    } else {
        Setting::ffdhe2048()
    }
}

/// Chitra tosses seed, Bhuvan seed + 1, or both the OS.
fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

fn read_list(path: &str) -> Result<Vec<Vec<u8>>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("reading {path}: {e}"))?;
    Ok(psi::read_list(&text))
}

/// Hours in full on the 23-hour clock, separated by spaces.
fn hours(v: &[Big]) -> String {
    let s: Vec<String> = v.iter().map(Big::to_dec).collect();
    s.join(" ")
}

fn text(c: &[u8]) -> String {
    String::from_utf8_lossy(c).into_owned()
}

/// Starts Chitra's and Bhuvan's processes, each with her own list, waits
/// for both, and prints what each printed, Chitra first. If one fails,
/// the other is stopped.
fn launch(files: [&str; 2], rest: &[String]) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut kids: Vec<Child> = Vec::new();
    for (who, file) in ["C", "B"].iter().zip(files) {
        let child = Command::new(&me)
            .args(["psi", "--me", who, file])
            .args(rest)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("starting {who}: {e}"))?;
        kids.push(child);
    }
    let readers: Vec<_> = kids
        .iter_mut()
        .map(|c| {
            let mut out = c.stdout.take().expect("piped");
            thread::spawn(move || {
                let mut s = String::new();
                let _ = out.read_to_string(&mut s);
                s
            })
        })
        .collect();
    loop {
        let mut done = 0;
        for k in 0..kids.len() {
            match kids[k].try_wait() {
                Ok(Some(s)) if !s.success() => {
                    let mut err = String::new();
                    if let Some(mut e) = kids[k].stderr.take() {
                        let _ = e.read_to_string(&mut err);
                    }
                    for c in kids.iter_mut() {
                        let _ = c.kill();
                        let _ = c.wait();
                    }
                    return Err(err
                        .trim()
                        .trim_start_matches("huddle: error: ")
                        .to_string());
                }
                Ok(Some(_)) => done += 1,
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if done == kids.len() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    for r in readers {
        print!("\n{}", r.join().unwrap_or_default());
    }
    Ok(())
}

/// `huddle psi CHITRA_FILE BHUVAN_FILE [--tiny] [--seed S] [--keep-order]
/// [--log]`, or one friend with `--me C FILE` / `--me B FILE`.
pub fn psi_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    match o.me {
        None => {
            let [c, b] = &o.words[..] else {
                return Err("two files: Chitra's list and Bhuvan's".into());
            };
            println!("private set intersection, Chitra on 127.0.0.1:{PORT}");
            let mut rest = Vec::new();
            if o.tiny {
                println!("on the 23-hour clock (its walk: 11 hours)");
                rest.push("--tiny".to_string());
            } else {
                println!("on RFC 7919's ffdhe2048 clock, 256-bit keys");
            }
            match o.seed {
                Some(seed) => {
                    println!("seed {seed}");
                    rest.extend(["--seed".into(), seed.to_string()]);
                }
                None => println!("random from the OS"),
            }
            if o.keep_order {
                println!("no shuffle: each sends her list in its own order");
                rest.push("--keep-order".into());
            }
            if o.log {
                rest.push("--log".into());
            }
            launch([c, b], &rest)
        }
        Some(me) => {
            let [file] = &o.words[..] else {
                return Err("one file: this friend's list".into());
            };
            one_friend(&o, me, &read_list(file)?)
        }
    }
}

fn one_friend(o: &Opts, me: char, list: &[Vec<u8>]) -> Result<(), String> {
    let s = setting(o);
    let chitra = me == 'C';
    let (name, other) = if chitra {
        ("Chitra (C)", "Bhuvan")
    } else {
        ("Bhuvan (B)", "Chitra")
    };
    let (her, hers) = if chitra {
        ("her", "her")
    } else {
        ("his", "his")
    };
    let mut coins = coins(o, if chitra { 0 } else { 1 });
    if chitra {
        println!("{name} on 127.0.0.1:{PORT}, {} contacts", list.len());
    } else {
        println!("{name}, {} contacts", list.len());
    }
    let mut link = if chitra {
        Link::accept(PORT)?
    } else {
        Link::connect(PORT)?
    };
    link.log = o.log;
    let start = Instant::now();
    let t = Instant::now();
    let side = Side::new(&s, list, &mut coins, o.keep_order);
    let hashed = t.elapsed().as_secs_f64();
    if o.tiny {
        let h: Vec<String> = list
            .iter()
            .map(|c| {
                format!("{} {}", text(c), psi::hash_to_walk(&s, c).to_dec())
            })
            .collect();
        println!("  hashed      {}", h.join(", "));
        println!("  {her} key     {} (kept)", side.key().to_dec());
    } else {
        println!(
            "  hashed      {} contacts onto g's walk: {hashed:.2} s",
            list.len()
        );
        println!("  {her} key     {} bits (kept)", side.key().bits());
    }
    let t = Instant::now();
    let mine = side.locked(&s);
    let locked = t.elapsed().as_secs_f64();
    let order = if o.keep_order {
        "in list order"
    } else {
        "shuffled"
    };
    let what = format!("{} locked contacts, {order}", mine.len());
    if o.tiny {
        let names: Vec<String> =
            side.order.iter().map(|&i| text(&list[i])).collect();
        println!("  locked      {}: {}", names.join(" "), hours(&mine));
    } else {
        println!("  locked      {} contacts: {locked:.2} s", mine.len());
    }
    // Chitra sends first; Bhuvan reads, then sends his.
    let theirs = if chitra {
        send(&mut link, &s, psi::TAG_LOCKED, &what, &mine)?;
        receive(&mut link, &s, psi::TAG_LOCKED, other, "locked")?
    } else {
        let theirs = receive(&mut link, &s, psi::TAG_LOCKED, other, "locked")?;
        send(&mut link, &s, psi::TAG_LOCKED, &what, &mine)?;
        theirs
    };
    if o.tiny {
        println!("  received    {other}'s, locked once: {}", hours(&theirs));
    }
    let t = Instant::now();
    let theirs_twice = side.lock_again(&s, &theirs);
    let again = t.elapsed().as_secs_f64();
    if o.tiny {
        println!("  locked      {other}'s again: {}", hours(&theirs_twice));
    } else {
        println!(
            "  locked      {other}'s {} again: {again:.2} s",
            theirs.len()
        );
    }
    let their = if chitra { "his" } else { "her" };
    let what2 = format!(
        "{other}'s {}, double-locked, in {their} order",
        theirs.len()
    );
    let mine_twice = if chitra {
        send(&mut link, &s, psi::TAG_TWICE, &what2, &theirs_twice)?;
        receive(&mut link, &s, psi::TAG_TWICE, other, "double-locked")?
    } else {
        let m = receive(&mut link, &s, psi::TAG_TWICE, other, "double-locked")?;
        send(&mut link, &s, psi::TAG_TWICE, &what2, &theirs_twice)?;
        m
    };
    if mine_twice.len() != mine.len() {
        return Err(format!(
            "{} double-locked values back for {} sent",
            mine_twice.len(),
            mine.len()
        ));
    }
    if o.tiny {
        println!(
            "  received    {hers} own, double-locked: {}",
            hours(&mine_twice)
        );
    }
    let shared = side.shared(&s, &mine_twice, &theirs_twice);
    let show: Vec<String> =
        shared.iter().take(3).map(|&i| text(&list[i])).collect();
    let more = if shared.len() > 3 { ", ..." } else { "" };
    println!(
        "  shared      {} of {hers} contacts: {}{more}",
        shared.len(),
        show.join(", ")
    );
    println!(
        "  has seen    the size of {other}'s list ({}), and which of",
        theirs.len()
    );
    println!("              {hers} own contacts are on it");
    println!(
        "  counted     4 messages, {} bytes sent, {} received, {:.2} s",
        link.sent,
        link.received,
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn send(
    link: &mut Link,
    s: &Setting,
    tag: u8,
    what: &str,
    v: &[Big],
) -> Result<(), String> {
    let b = psi::to_bytes(s, v);
    link.send(tag, what, &b)?;
    if !link.log {
        println!("  sent        {what}: {} bytes", b.len() + 5);
    }
    Ok(())
}

fn receive(
    link: &mut Link,
    s: &Setting,
    tag: u8,
    other: &str,
    what: &str,
) -> Result<Vec<Big>, String> {
    let b = link.receive(tag, &format!("{other}'s {what} values"))?;
    let v = psi::from_bytes(s, &b)?;
    if !link.log {
        println!(
            "  received    {} {what} values from {other}: {} bytes",
            v.len(),
            b.len() + 5
        );
    }
    Ok(v)
}

/// `huddle psi-lists N_C N_B --shared K --out DIR [--seed S]`: made-up
/// ten-digit numbers, Chitra's list of N_C and Bhuvan's of N_B with
/// exactly K in common, in DIR/chitra.txt, DIR/bhuvan.txt and (the
/// answer, for checking) DIR/shared.txt.
pub fn lists_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let [n_c, n_b] = &o.words[..] else {
        return Err("two sizes: Chitra's list and Bhuvan's".into());
    };
    let (n_c, n_b): (usize, usize) = (num(n_c)?, num(n_b)?);
    let k = o.shared.ok_or("--shared K")?;
    if k > n_c.min(n_b) || n_c.max(n_b) > 1_000_000 {
        return Err(
            "--shared at most the smaller list; lists up to 1000000".into()
        );
    }
    let dir = o.out.clone().ok_or("--out DIR")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s),
        None => Random::Os,
    };
    let (c, b, both) = psi::make_lists(n_c, n_b, k, &mut coins);
    for (name, v) in [("chitra", &c), ("bhuvan", &b), ("shared", &both)] {
        let mut t: String = v.iter().map(|x| format!("{x}\n")).collect();
        if name == "shared" {
            t.insert_str(0, "# the answer, for checking only\n");
        }
        let path = format!("{dir}/{name}.txt");
        std::fs::write(&path, t).map_err(|e| format!("{path}: {e}"))?;
    }
    println!(
        "made-up lists in {dir}: chitra.txt ({n_c}), bhuvan.txt ({n_b}), \
         shared.txt ({k})"
    );
    Ok(())
}

/// The ten digits of `n` as text, written into `out` (no allocation: this
/// runs a hundred million times).
fn digits(mut n: u64, out: &mut [u8; 10]) {
    for d in out.iter_mut().rev() {
        *d = b'0' + (n % 10) as u8;
        n /= 10;
    }
}

/// `huddle psi-crack FILE --prefix DIGITS`: Bhuvan's shortcut (send the
/// SHA-256 of each contact) and Chitra reversing it, by hashing every
/// ten-digit number that starts with DIGITS and looking each one up.
pub fn crack_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let [file] = &o.words[..] else {
        return Err("one file: Bhuvan's list".into());
    };
    let prefix = o.prefix.clone().ok_or("--prefix DIGITS")?;
    if prefix.is_empty()
        || prefix.len() > 9
        || !prefix.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("--prefix: 1 to 9 digits".into());
    }
    let list = read_list(file)?;
    let sent: HashSet<[u8; 32]> = list.iter().map(|c| sha256(c)).collect();
    println!(
        "Bhuvan's shortcut: the SHA-256 of each of his {} contacts",
        list.len()
    );
    let width = 10 - prefix.len() as u32;
    let count = 10u64.pow(width);
    let first = num::<u64>(&prefix)? * count;
    println!(
        "Chitra tries every ten-digit number starting {prefix}: {count} numbers"
    );
    let t = Instant::now();
    let mut buf = [0u8; 10];
    let mut found = Vec::new();
    for n in first..first + count {
        digits(n, &mut buf);
        if sent.contains(&sha256(&buf)) {
            found.push(n);
        }
    }
    let secs = t.elapsed().as_secs_f64();
    let rate = count as f64 / secs;
    println!(
        "  hashed      {count} numbers in {secs:.2} s, {:.2} million a second, \
         one core",
        rate / 1e6
    );
    let inside = list
        .iter()
        .filter(|c| c.len() == 10 && c.starts_with(prefix.as_bytes()))
        .count();
    let show: Vec<String> =
        found.iter().take(3).map(|n| n.to_string()).collect();
    println!(
        "  found       {} of his contacts: {}{}",
        found.len(),
        show.join(", "),
        if found.len() > 3 { ", ..." } else { "" }
    );
    let verdict = if found.len() == inside {
        "every one found"
    } else {
        "NOT all found"
    };
    println!("  his list    has {inside} numbers starting {prefix}: {verdict}");
    let all = 1e10 / rate;
    println!(
        "  every ten-digit number, 10^10 of them, at this speed: {all:.0} s \
         ({:.1} minutes)",
        all / 60.0
    );
    if found.len() != inside {
        return Err("the reversal missed a number".into());
    }
    Ok(())
}

/// `huddle psi-views [--seed S]`: what the bytes say about the overlap,
/// and where a shared contact sits in what Chitra sends.
pub fn views_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let seed = o.seed.unwrap_or(20261210);
    let s = Setting::ffdhe2048();
    let n = 100;
    println!("What the bytes say: lists of {n} and {n}, RFC 7919's clock");
    println!("  shared   message 1  message 2  message 3  message 4  found");
    for k in [0, 10, 50, 100] {
        let mut coins = Random::Seeded(seed + k as u64);
        let (c, b, _) = psi::make_lists(n, n, k, &mut coins);
        let as_text = |v: &[u64]| -> Vec<Vec<u8>> {
            v.iter().map(|x| x.to_string().into_bytes()).collect()
        };
        let mut cc = Random::Seeded(seed + 100);
        let mut cb = Random::Seeded(seed + 101);
        let out =
            psi::both(&s, &as_text(&c), &as_text(&b), &mut cc, &mut cb, false)?;
        let m = out.messages.map(|m| m.len());
        println!(
            "  {k:>6}   {:>9}  {:>9}  {:>9}  {:>9}  {:>5}",
            m[0],
            m[1],
            m[2],
            m[3],
            out.chitra_shared.len()
        );
    }
    println!("  (message bytes without the 5 of length and tag)");
    println!();
    let runs = 10_000;
    let s = psi::small_clock();
    let list: Vec<Vec<u8>> = (0..10)
        .map(|k| format!("98450{k:05}").into_bytes())
        .collect();
    let his: Vec<Vec<u8>> = ["9845000000", "7000000001", "7000000002"]
        .iter()
        .map(|c| c.as_bytes().to_vec())
        .collect();
    println!("Where Chitra's first contact, the one Bhuvan has, sits in what");
    println!("she sends: 10 contacts, {runs} runs (a 63-bit clock, for speed)");
    print!("  place       ");
    for p in 0..10 {
        print!("{p:>6}");
    }
    println!();
    let mut coins = Random::Seeded(seed);
    for keep in [false, true] {
        let mut count = [0u32; 10];
        for _ in 0..runs {
            let mut cb = Random::Seeded(coins.next_u64());
            let c = Side::new(&s, &list, &mut coins, keep);
            let b = Side::new(&s, &his, &mut cb, keep);
            // Bhuvan's view: Chitra's values double-locked by him, in the
            // order she sent them, against his own double-locked by her.
            let c_twice = b.lock_again(&s, &c.locked(&s));
            let his_twice: HashSet<Vec<u8>> = c
                .lock_again(&s, &b.locked(&s))
                .iter()
                .map(|v| s.hour_bytes(v))
                .collect();
            let place = c_twice
                .iter()
                .position(|v| his_twice.contains(&s.hour_bytes(v)))
                .ok_or("no match found")?;
            count[place] += 1;
        }
        print!("  {}", if keep { "in order    " } else { "shuffled    " });
        for v in count {
            print!("{v:>6}");
        }
        println!();
    }
    Ok(())
}

/// `huddle psi-speed [--seed S]`: one lock on RFC 7919's clock, with a
/// key as long as the walk's steps (about 2,048 bits) and with a 256-bit
/// key (RFC 7919, section 5.2), 5 runs of 20 locks each.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = 5;
    let s = Setting::ffdhe2048();
    let mut coins = Random::Seeded(o.seed.unwrap_or(1));
    let h = psi::hash_to_walk(&s, b"9845012345");
    let long = crate::ot::random_steps(&s, &mut coins);
    let short = psi::secret_key(&s, &mut coins);
    println!("One lock on RFC 7919's clock, one core, {runs} runs of 20 locks");
    for (what, key) in [("long key ", &long), ("short key", &short)] {
        let mut times = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            let mut v = h.clone();
            for _ in 0..20 {
                v = psi::lock(&s, key, &v);
            }
            times.push(t.elapsed().as_secs_f64() * 1000.0 / 20.0);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "  {what} {:>4} bits: median {:.2} ms a lock (min {:.2}, max {:.2})",
            key.bits(),
            times[runs / 2],
            times[0],
            times[runs - 1]
        );
    }
    Ok(())
}
