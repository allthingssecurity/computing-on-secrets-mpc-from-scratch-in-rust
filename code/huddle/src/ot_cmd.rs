//! The chapter 6 commands: `huddle ot` (one oblivious transfer between
//! two processes), `huddle ot-triples` (triples made by Ananya and Bhuvan
//! with no Malini, then chapter 5's raise question), `huddle ot-views`
//! (Chitra's question, counted) and `huddle ot-speed` (slow and fast OTs
//! timed). Ananya listens on 127.0.0.1:7500 and Bhuvan connects to her.

use crate::dh::Setting;
use crate::field::FIELD64;
use crate::net::Link;
use crate::ot::{self, OtChooser, OtSender};
use crate::ot_ext;
use crate::ot_triples;
use crate::random::Random;
use crate::share;
use crate::triples::{self, Triple};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use veil::bignum::Big;

/// Ananya's port; Bhuvan connects to it.
pub const PORT: u16 = 7500;

/// The options every chapter 6 command takes.
#[derive(Default)]
struct Opts {
    numbers: Vec<String>,
    me: Option<char>,
    seed: Option<u64>,
    choice: Option<bool>,
    tiny: bool,
    count: Option<usize>,
    runs: Option<usize>,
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
                "A" => o.me = Some('A'),
                "B" => o.me = Some('B'),
                v => return Err(format!("--me {v}: A or B")),
            },
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--count" => o.count = Some(num(&value("--count")?)?),
            "--runs" => o.runs = Some(num(&value("--runs")?)?),
            "--choice" => match value("--choice")?.as_str() {
                "0" => o.choice = Some(false),
                "1" => o.choice = Some(true),
                v => return Err(format!("--choice {v}: 0 or 1")),
            },
            "--tiny" => o.tiny = true,
            "--log" => o.log = true,
            _ => o.numbers.push(a.clone()),
        }
    }
    Ok(o)
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

/// Each friend tosses her own coins: seed for Ananya, seed + 1 for
/// Bhuvan (as in chapters 1 to 5), or the OS.
fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

fn setting(o: &Opts) -> Setting {
    if o.tiny {
        Setting::tiny()
    } else {
        Setting::ffdhe2048()
    }
}

/// An hour, short enough to print: in full on the 23-hour clock, the
/// first 16 hex digits and its length on RFC 7919's.
fn show(h: &Big) -> String {
    let hex = h.to_hex();
    if hex.len() <= 16 {
        h.to_dec()
    } else {
        format!("{}... ({} hex digits)", &hex[..16], hex.len())
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Starts Ananya's and Bhuvan's processes with `args` (plus --me), waits
/// for both, and prints what each printed, Ananya first. If one fails,
/// the other is stopped.
fn launch(what: &str, args: &[String]) -> Result<(), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut kids: Vec<Child> = Vec::new();
    for who in ["A", "B"] {
        let child = Command::new(&me)
            .arg(what)
            .args(["--me", who])
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("starting {who}: {e}"))?;
        kids.push(child);
    }
    // Read each child's output as it comes, so a long --log never fills
    // the pipe and stops the child.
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

fn connect(o: &Opts) -> Result<Link, String> {
    let mut link = match o.me {
        Some('A') => Link::accept(PORT)?,
        _ => Link::connect(PORT)?,
    };
    link.log = o.log;
    Ok(link)
}

/// `huddle ot M0 M1 --choice C [--tiny] [--seed S] [--log]`: one OT.
/// Ananya offers M0 and M1 (numbers, 0 to 255 with --tiny), Bhuvan takes
/// message C.
pub fn ot_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let s = setting(&o);
    let width = if o.tiny { 1 } else { 8 };
    let message = |v: &String| -> Result<Vec<u8>, String> {
        let v: u64 = num(v)?;
        if o.tiny && v > 255 {
            return Err(format!("{v}: with --tiny a message is 0 to 255"));
        }
        Ok(v.to_be_bytes()[8 - width..].to_vec())
    };
    let as_num = |b: &[u8]| {
        let mut w = [0u8; 8];
        w[8 - b.len()..].copy_from_slice(b);
        u64::from_be_bytes(w)
    };
    match o.me {
        None => {
            let choice = o.choice.ok_or("--choice 0 or --choice 1")?;
            let [m0, m1] = &o.numbers[..] else {
                return Err("two messages, M0 and M1".into());
            };
            let mut a = vec![m0.clone(), m1.clone()];
            a.extend(["--choice".into(), (choice as u8).to_string()]);
            println!("one oblivious transfer, Ananya on 127.0.0.1:{PORT}");
            if o.tiny {
                println!("on the 23-hour clock, g = 2 (its walk: 11 hours)");
                a.push("--tiny".into());
            } else {
                println!("on RFC 7919's ffdhe2048 clock, g = 2");
            }
            match o.seed {
                Some(seed) => {
                    println!("seed {seed}");
                    a.extend(["--seed".into(), seed.to_string()]);
                }
                None => println!("random from the OS"),
            }
            if o.log {
                a.push("--log".into());
            }
            launch("ot", &a)
        }
        Some('A') => {
            let [m0, m1] = &o.numbers[..] else {
                return Err("Ananya needs both messages".into());
            };
            let (m0, m1) = (message(m0)?, message(m1)?);
            let mut coins = coins(&o, 0);
            println!("Ananya (A) on 127.0.0.1:{PORT}, offers two messages");
            println!("  messages    {} and {}", as_num(&m0), as_num(&m1));
            let mut link = connect(&o)?;
            // a from 1 to q - 1, as OtSender::new draws it, but kept here
            // so that the book's run can print it.
            let a = loop {
                let a = ot::random_steps(&s, &mut coins);
                if !a.is_zero() {
                    break a;
                }
            };
            println!("  her a       {} (kept)", show(&a));
            let me = OtSender::with_steps(&s, a);
            println!("  sent        A = g^a = {}", show(&me.big_a));
            link.send(ot::TAG_A, "A", &s.hour_bytes(&me.big_a))?;
            let b = Big::from_be_bytes(&link.receive(ot::TAG_B, "B")?);
            println!("  received    B = {}", show(&b));
            let [k0, k1] = me.keys(&s, &b)?;
            println!("  key 0       B^a = {}", show(&k0));
            println!("  key 1       (B / A)^a = {}", show(&k1));
            let p0 = ot::pad(&s, &me.big_a, &b, &k0, width)?;
            let p1 = ot::pad(&s, &me.big_a, &b, &k1, width)?;
            println!("  pad 0       {} (SHA-256 of A, B, key 0)", hex(&p0));
            println!("  pad 1       {} (SHA-256 of A, B, key 1)", hex(&p1));
            let [l0, l1] = me.lock(&s, &b, [&m0, &m1])?;
            println!(
                "  sent        locked 0 = {}, locked 1 = {}",
                hex(&l0),
                hex(&l1)
            );
            link.send(ot::TAG_LOCKED, "the locked pair", &[l0, l1].concat())?;
            println!("  has seen    B, which is any hour of g's walk");
            println!("              for either choice: not the choice");
            Ok(())
        }
        Some(_) => {
            let choice = o.choice.ok_or("Bhuvan needs --choice")?;
            let mut coins = coins(&o, 1);
            println!("Bhuvan (B), chooses message {}", choice as u8);
            let mut link = connect(&o)?;
            let big_a = Big::from_be_bytes(&link.receive(ot::TAG_A, "A")?);
            println!("  received    A = {}", show(&big_a));
            let b = ot::random_steps(&s, &mut coins);
            println!("  his b       {} (kept)", show(&b));
            let me = OtChooser::with_steps(&s, &big_a, choice, b)?;
            let how = if choice { "A × g^b" } else { "g^b" };
            println!("  sent        B = {how} = {}", show(&me.big_b));
            link.send(ot::TAG_B, "B", &s.hour_bytes(&me.big_b))?;
            println!("  his key     A^b = {}", show(&me.key));
            let pair = link.receive(ot::TAG_LOCKED, "the locked pair")?;
            if pair.len() != 2 * width {
                return Err(format!("a locked pair of {} bytes", pair.len()));
            }
            let (l0, l1) = pair.split_at(width);
            println!(
                "  received    locked 0 = {}, locked 1 = {}",
                hex(l0),
                hex(l1)
            );
            println!("  his pad     {}", hex(&me.pad(&s, width)?));
            let (mine, other) = if choice { (l1, l0) } else { (l0, l1) };
            let got = me.unlock(&s, mine)?;
            let junk = me.unlock(&s, other)?;
            let c = choice as u8;
            println!("  opened      message {c} = {}", as_num(&got));
            println!(
                "  his key on  message {}: {} (not a message he can read)",
                1 - c,
                as_num(&junk)
            );
            println!("  has seen    A, one message, and the other locked");
            Ok(())
        }
    }
}

/// `huddle ot-triples X Y [--count N] [--seed S] [--log]`: Ananya and
/// Bhuvan make N triples (1,000 unless --count says) with OT extension,
/// no Malini, then multiply Ananya's x by Bhuvan's y with the first.
pub fn triples_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let count = o.count.unwrap_or(1000);
    if count == 0 || count > 100_000 {
        return Err("--count: 1 to 100000 triples".into());
    }
    let yes_no = |v: &String| match v.as_str() {
        "yes" => Ok(1),
        "no" => Ok(0),
        v => num::<u64>(v),
    };
    match o.me {
        None => {
            let [x, y] = &o.numbers[..] else {
                return Err("two numbers, Ananya's x and Bhuvan's y".into());
            };
            println!("Ananya and Bhuvan on 127.0.0.1, port {PORT}; no Malini");
            println!("{count} triples on Field64 from oblivious transfer");
            let mut a = vec!["--count".to_string(), count.to_string()];
            match o.seed {
                Some(seed) => {
                    println!("seed {seed}");
                    a.extend(["--seed".into(), seed.to_string()]);
                }
                None => println!("random from the OS"),
            }
            if o.log {
                a.push("--log".into());
            }
            a.push(x.clone());
            a.push(y.clone());
            launch("ot-triples", &a)
        }
        Some(who) => {
            let first = who == 'A';
            let [x, y] = &o.numbers[..] else {
                return Err("two numbers, Ananya's x and Bhuvan's y".into());
            };
            let mine = if first { yes_no(x)? } else { yes_no(y)? };
            let mut coins = coins(&o, !first as u64);
            friend_triples(&o, first, mine, count, &mut coins)
        }
    }
}

fn secs(d: Duration) -> String {
    format!("{:.2} s", d.as_secs_f64())
}

fn friend_triples(
    o: &Opts,
    first: bool,
    mine: u64,
    count: usize,
    coins: &mut Random,
) -> Result<(), String> {
    let f = FIELD64;
    let s = Setting::ffdhe2048();
    let name = if first { "Ananya (A)" } else { "Bhuvan (B)" };
    println!("{name}");
    let mut link = connect(o)?;
    // The slow part, once: 128 clock-trick OTs in each direction, so that
    // each friend can be the sender of fast OTs and the chooser of others.
    let t = Instant::now();
    let (mut sender, mut chooser) = if first {
        let sender = ot_ext::setup_sender(&mut link, &s, coins)?;
        (sender, ot_ext::setup_chooser(&mut link, &s, coins)?)
    } else {
        let chooser = ot_ext::setup_chooser(&mut link, &s, coins)?;
        (ot_ext::setup_sender(&mut link, &s, coins)?, chooser)
    };
    let slow = t.elapsed();
    println!(
        "  slow OTs    128 + 128 on RFC 7919's clock: {}",
        secs(slow)
    );
    let t = Instant::now();
    let made = ot_triples::make(
        &mut link,
        first,
        &f,
        count,
        &mut sender,
        &mut chooser,
        coins,
    )?;
    let fast = t.elapsed();
    let n = 2 * 64 * count;
    println!(
        "  fast OTs    {n} (64 per mixed tile, 2 per triple): {}",
        secs(fast)
    );
    println!("  triples     {count}, made with no Malini");
    // Chapter 5's raise question with the first triple, two friends.
    let x_or_y = if first { "x" } else { "y" };
    println!("  own number  {mine}, the {x_or_y}");
    let pieces = share::split(&f, mine, 2, coins).map_err(|e| e.to_string())?;
    let me = !first as usize;
    let (tag_x, tag_d, tag_z) = (0x78, 0x64, 0x7a);
    let send_u64 = |l: &mut Link, tag: u8, what: &str, v: &[u64]| {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_be_bytes()).collect();
        l.send(tag, what, &b)
    };
    let get_u64 =
        |l: &mut Link, tag: u8, what: &str| -> Result<Vec<u64>, String> {
            let b = l.receive(tag, what)?;
            Ok(b.chunks(8)
                .map(|c| u64::from_be_bytes(c.try_into().unwrap()))
                .collect())
        };
    send_u64(&mut link, tag_x, "a piece of my number", &[pieces[1 - me]])?;
    let theirs = get_u64(&mut link, tag_x, "a piece of theirs")?[0];
    let (px, py) = if first {
        (pieces[me], theirs)
    } else {
        (theirs, pieces[me])
    };
    let tr: Triple = made[0];
    let (d, e) = triples::disguise(&f, px, py, &tr);
    send_u64(&mut link, tag_d, "d and e pieces", &[d, e])?;
    let other = get_u64(&mut link, tag_d, "d and e pieces")?;
    let (d, e) = (f.add(d, other[0]), f.add(e, other[1]));
    println!("  opened      d = {d}");
    println!("              e = {e}");
    let z = triples::product_piece(&f, first, d, e, &tr);
    println!("  x · y piece {z}");
    send_u64(&mut link, tag_z, "product piece", &[z])?;
    let zo = get_u64(&mut link, tag_z, "product piece")?[0];
    println!("  x · y       {} on the clock", f.add(z, zo));
    // For the book only: both open every other triple and check it. A
    // triple opened is spent; real friends never do this.
    let rest: Vec<u64> =
        made[1..].iter().flat_map(|t| [t.a, t.b, t.c]).collect();
    send_u64(&mut link, 0x74, "the other triples, opened", &rest)?;
    let theirs = get_u64(&mut link, 0x74, "the other triples, opened")?;
    let good = made[1..]
        .iter()
        .zip(theirs.chunks(3))
        .filter(|(t, u)| {
            let (a, b) = (f.add(t.a, u[0]), f.add(t.b, u[1]));
            f.add(t.c, u[2]) == f.mul(a, b)
        })
        .count();
    println!(
        "  checked     the other {} triples, opened: c = a · b in {good}",
        count - 1
    );
    println!(
        "  bytes       {} sent, {} received",
        link.sent, link.received
    );
    if good != count - 1 {
        return Err(format!("{} triples wrong", count - 1 - good));
    }
    Ok(())
}

/// `huddle ot-views [--runs N] [--seed S]`: Chitra's question, counted.
/// N OTs on the 23-hour clock with choice 0 and N with choice 1: how
/// often Ananya sees each B. Then the fast OTs: the share of 1 bits in
/// the differences she receives, for all-0 and all-1 choices.
pub fn views_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(11_000);
    let s = Setting::tiny();
    let mut coins = match o.seed {
        Some(x) => Random::Seeded(x),
        None => Random::Os,
    };
    let walk = [1u64, 2, 3, 4, 6, 8, 9, 12, 13, 16, 18];
    println!("What Ananya sees, {runs} OTs for each choice, 23-hour clock");
    println!("(a fresh a and b for every OT)");
    let mut table = [[0u32; 11]; 2];
    for (c, row) in table.iter_mut().enumerate() {
        for _ in 0..runs {
            let a = OtSender::new(&s, &mut coins);
            let b = OtChooser::new(&s, &a.big_a, c == 1, &mut coins)?;
            let h = b.big_b.limbs()[0];
            let k = walk.iter().position(|&w| w == h).ok_or("off the walk")?;
            row[k] += 1;
        }
    }
    print!("  B          ");
    for w in walk {
        print!("{w:>5}");
    }
    println!();
    for (c, row) in table.iter().enumerate() {
        print!("  choice {c}   ");
        for v in row {
            print!("{v:>5}");
        }
        println!();
    }
    let lo = table.iter().flatten().min().unwrap_or(&0);
    let hi = table.iter().flatten().max().unwrap_or(&0);
    println!("  every count from {lo} to {hi}; {} expected", runs / 11);
    println!();
    let m = 8192;
    println!("What Ananya receives for {m} fast OTs: 128 columns of {m} bits");
    for all in [false, true] {
        let (_, mut b) = ot_ext::local_pair(&mut coins);
        let (_, u) = b.grid(&vec![all; m]);
        let ones: u32 = u.concat().iter().map(|x| x.count_ones()).sum();
        let total = 128 * m;
        println!(
            "  all choices {}: {ones} of {total} bits are 1 ({:.2}%)",
            all as u8,
            100.0 * ones as f64 / total as f64
        );
    }
    Ok(())
}

/// Median, min and max of some timings, in seconds.
fn spread(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

/// `huddle ot-speed [--runs N] [--count M] [--seed S]`: slow OTs on RFC
/// 7919's clock (32 per run) and fast OTs (M per run, 2^20 unless --count
/// says), both sides' work in this one process, one core.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(5);
    let m = o.count.unwrap_or(1 << 20);
    let mut coins = match o.seed {
        Some(x) => Random::Seeded(x),
        None => Random::Os,
    };
    let s = Setting::ffdhe2048();
    let base = 32;
    println!("One core, both friends' work in one process, {runs} runs");
    println!("(slow: one A for all, as huddle ot-triples does)");
    let mut slow = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        let a = OtSender::new(&s, &mut coins);
        let choices: Vec<bool> = (0..base).map(|k| k % 2 == 1).collect();
        let bs = OtChooser::many(&s, &a.big_a, &choices, &mut coins)?;
        for (b, &c) in bs.iter().zip(&choices) {
            let msgs: [&[u8]; 2] = [&[0u8; 16], &[1u8; 16]];
            let locked = a.lock(&s, &b.big_b, msgs)?;
            let got = b.unlock(&s, &locked[c as usize])?;
            if got != msgs[c as usize] {
                return Err("a slow OT gave the wrong message".into());
            }
        }
        slow.push(t.elapsed().as_secs_f64());
    }
    let (med, lo, hi) = spread(slow);
    println!(
        "  slow OTs    {base} per run: median {:.3} s (min {:.3}, max {:.3})",
        med, lo, hi
    );
    println!("              {:.1} OTs per second", base as f64 / med);
    let mut fast = Vec::new();
    for _ in 0..runs {
        let (mut a, mut b) = ot_ext::local_pair(&mut coins);
        let choices: Vec<bool> = (0..m).map(|j| j % 3 == 0).collect();
        let t = Instant::now();
        let (rows_t, u) = b.grid(&choices);
        let rows_q = a.rows(&u, m);
        let pads = a.pads(&rows_q, 16);
        let mine = b.pads(&rows_t, 16);
        fast.push(t.elapsed().as_secs_f64());
        if (0..m).any(|j| mine[j] != pads[j][choices[j] as usize]) {
            return Err("a fast OT gave the wrong pad".into());
        }
    }
    let (med, lo, hi) = spread(fast);
    println!(
        "  fast OTs    {m} per run: median {:.3} s (min {:.3}, max {:.3})",
        med, lo, hi
    );
    println!("              {:.0} OTs per second", m as f64 / med);
    Ok(())
}
