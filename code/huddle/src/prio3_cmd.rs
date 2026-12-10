//! The chapter 13 commands: `huddle turboshake` (RFC 9861's vectors),
//! `huddle vdaf-vectors` (the CFRG's Prio3 vectors), `huddle prio3-walk`
//! (one vector, step by step), `huddle prio3` (the club's vote in real
//! Prio3 bytes, with two servers as processes), `huddle prio3-speed` and
//! `huddle prio3 --values N` (lines for the draft's Python reference).
//!
//! In a run, Ananya's server is the leader, on 127.0.0.1:7500, and
//! Chitra's is the helper, on 7502. Each phone is a process that sends one
//! report and stops: to the leader its nonce, the public share and the
//! leader's input share; to the helper the same nonce and public share
//! and the helper's 32-byte seed (64 bytes for a histogram). Then the
//! servers swap two messages: their verifier shares, and their aggregate
//! shares.

use crate::field128::Field;
use crate::json::{hex, unhex};
use crate::mac_cmd::launch;
use crate::net::{Link, PATIENCE};
use crate::prio_cmd::VOTERS;
use crate::prio3::{self, Kind, NONCE, Prio3, SEED, Xof, dst};
use crate::random::Random;
use crate::turboshake;
use crate::vectors;
use std::net::TcpListener;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

/// The application context both servers and every phone use.
pub const CTX: &[u8] = b"sudoku club";
/// The two servers: the leader is Ananya's, the helper Chitra's.
pub const SERVERS: [(&str, char, u16); 2] =
    [("Ananya", 'A', 7500), ("Chitra", 'C', 7502)];

// What each message carries (one-byte tags).
const TAG_REPORT: u8 = 50; // a phone's report: who, nonce, public, share
const TAG_HELLO: u8 = 51; // the helper to the leader: "I am the other"
const TAG_KEY: u8 = 52; // the leader to the helper: the verify key
const TAG_VERIFY: u8 = 53; // a server's verifier shares, one per report
const TAG_AGG: u8 = 54; // a server's aggregate share

#[derive(Default)]
struct Opts {
    words: Vec<String>,
    max: Option<u64>,
    length: Option<usize>,
    chunk: Option<usize>,
    seed: Option<u64>,
    prio_reports: Option<String>,
    from_line: Option<String>,
    tamper: bool,
    log: bool,
    server: Option<usize>,
    phone: Option<usize>,
    reports: Option<usize>,
    values: Option<usize>,
    runs: Option<usize>,
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--max" => o.max = Some(num(&value("--max")?)?),
            "--length" => o.length = Some(num(&value("--length")?)?),
            "--chunk" => o.chunk = Some(num(&value("--chunk")?)?),
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--prio-reports" => o.prio_reports = Some(value("--prio-reports")?),
            "--from-line" => o.from_line = Some(value("--from-line")?),
            "--tamper" => o.tamper = true,
            "--log" => o.log = true,
            "--server" => {
                let v = value("--server")?;
                let k = SERVERS.iter().position(|s| v == s.1.to_string());
                o.server = Some(k.ok_or(format!("--server {v}: A or C"))?);
            }
            "--phone" => o.phone = Some(num(&value("--phone")?)?),
            "--reports" => o.reports = Some(num(&value("--reports")?)?),
            "--values" => o.values = Some(num(&value("--values")?)?),
            "--runs" => o.runs = Some(num(&value("--runs")?)?),
            _ => o.words.push(a.clone()),
        }
    }
    Ok(o)
}

const USAGE: &str = "usage: huddle prio3 count|sum|histogram VALUE... \
                     [--max N] [--length N] [--chunk N] [--seed S] \
                     [--prio-reports FILE] [--tamper] [--log]";

fn kind(o: &Opts) -> Result<Kind, String> {
    match o.words.first().map(String::as_str) {
        Some("count") => Ok(Kind::Count),
        Some("sum") => Ok(Kind::Sum {
            max: o.max.unwrap_or(255),
        }),
        Some("histogram") => Ok(Kind::Histogram {
            length: o.length.unwrap_or(4),
            chunk: o.chunk.unwrap_or(2),
        }),
        _ => Err(USAGE.into()),
    }
}

fn kind_flags(k: Kind) -> Vec<String> {
    match k {
        Kind::Count => vec!["count".into()],
        Kind::Sum { max } => {
            vec!["sum".into(), "--max".into(), max.to_string()]
        }
        Kind::Histogram { length, chunk } => vec![
            "histogram".into(),
            "--length".into(),
            length.to_string(),
            "--chunk".into(),
            chunk.to_string(),
        ],
    }
}

/// n random bytes: from the OS, or (with a seed) bytes that repeat.
pub fn random_bytes(r: &mut Random, n: usize) -> Vec<u8> {
    match r {
        Random::Os => veil::random::random_bytes(n)
            .expect("reading random bytes from the OS"),
        Random::Seeded(_) => {
            let mut v = Vec::with_capacity(n + 8);
            while v.len() < n {
                v.extend(r.next_u64().to_le_bytes());
            }
            v.truncate(n);
            v
        }
    }
}

fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

// --- huddle turboshake ---

/// `huddle turboshake [FILE]`: RFC 9861's 31 vectors.
pub fn turboshake_command(args: &[String]) -> Result<(), String> {
    let path = args
        .first()
        .map(String::as_str)
        .unwrap_or("lab/rfc9861-turboshake.txt");
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let vs = turboshake::read_vectors(&text)?;
    println!(
        "RFC 9861, section 5: {} TurboSHAKE vectors ({path})",
        vs.len()
    );
    let mut same = 0;
    for v in &vs {
        let t = Instant::now();
        let (got, ok) = v.run()?;
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        same += ok as usize;
        let m = match v.message.as_str() {
            "empty" => "empty".to_string(),
            m if m.starts_with("ptn") => m.into(),
            m => format!("{} bytes", m.len() / 2),
        };
        let shown = if v.last32 { "last 32" } else { "" };
        println!(
            "  {:<13} M {:<13} D {:02x}  L {:<5} {:<7} {}...  {}{}",
            v.function,
            m,
            v.d,
            v.len,
            shown,
            &got[..16],
            if ok { "same" } else { "DIFFERS" },
            if ms >= 100.0 {
                format!(" ({ms:.0} ms)")
            } else {
                String::new()
            }
        );
    }
    println!("{same} of {} agree", vs.len());
    if same != vs.len() {
        return Err("a TurboSHAKE vector differs".into());
    }
    Ok(())
}

// --- huddle vdaf-vectors ---

/// `huddle vdaf-vectors DIR`: every Prio3Count, Prio3Sum and
/// Prio3Histogram file in DIR/vdaf, and the XOF's own file.
pub fn vectors_command(args: &[String]) -> Result<(), String> {
    let dir = Path::new(
        args.first()
            .map(String::as_str)
            .unwrap_or("lab/vdaf/test_vec"),
    );
    println!(
        "The CFRG's test vectors for draft-irtf-cfrg-vdaf-22 ({})",
        dir.display()
    );
    let (n, ok) = vectors::check_xof(dir)?;
    println!(
        "  {:<25} {ok} of {n} byte strings match",
        "XofTurboShake128.json"
    );
    let (mut good, mut bad, mut strings, mut bad_ok) = (0, 0, 0, 0);
    let mut all = true;
    for f in vectors::files(dir)? {
        let c = vectors::check_file(&f)?;
        all &= c.ok();
        if c.must_fail == 0 {
            good += 1;
            strings += c.compared;
            let mut answer = c.answer.clone().unwrap_or("-".into());
            if answer.len() > 24 {
                // a 100-box histogram: its first boxes are enough here
                let cut = answer[..20].rfind(',').unwrap_or(20);
                answer = format!("{}, ...]", &answer[..cut]);
            }
            println!(
                "  {:<25} {} servers, {} report{}: {} of {} match, answer {}",
                c.file,
                c.prio3.shares,
                c.reports,
                if c.reports == 1 { "" } else { "s" },
                c.matched,
                c.compared,
                answer
            );
        } else {
            bad += 1;
            bad_ok += (c.failed == c.must_fail) as usize;
            println!("  {}", c.file);
        }
        for l in &c.lines {
            println!("  {l}");
        }
    }
    println!(
        "{} files: {good} match byte for byte ({strings} byte strings), \
         {bad_ok} of {bad} bad reports rejected",
        good + bad
    );
    if !all {
        return Err("a vector differs".into());
    }
    Ok(())
}

// --- huddle prio3-walk ---

/// Bytes as hex in groups of eight: "355e16daa732744c 34dc...".
fn groups(b: &[u8]) -> String {
    b.chunks(8).map(hex).collect::<Vec<_>>().join(" ")
}

fn mark(ok: bool) -> &'static str {
    if ok {
        "same as the file"
    } else {
        "DIFFERS from the file"
    }
}

/// `huddle prio3-walk FILE`: one Prio3Count report from a vector file,
/// worked step by step, each step's bytes beside the file's.
pub fn walk_command(args: &[String]) -> Result<(), String> {
    let path = args.first().ok_or("usage: huddle prio3-walk FILE")?;
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let j = crate::json::parse(&text)?;
    let name = Path::new(path).file_name().unwrap().to_string_lossy();
    let v = vectors::prio3_of(&name, &j)?;
    if v.kind != Kind::Count || v.shares != 2 {
        return Err("the walk is for a Prio3Count file with 2 servers".into());
    }
    let f = v.field();
    let key = j.need("verify_key")?.bytes()?;
    let ctx = j.need("ctx")?.bytes()?;
    let r = &j.need("reports")?.arr()?[0];
    let m = r.need("measurement")?.num()?;
    let nonce = r.need("nonce")?.bytes()?;
    let rand = r.need("rand")?.bytes()?;
    let (seed, prove_seed) = rand.split_at(SEED);
    let shares_want: Vec<Vec<u8>> = r
        .need("input_shares")?
        .arr()?
        .iter()
        .map(|x| x.bytes())
        .collect::<Result<_, _>>()?;
    println!("{name}: Prio3Count, 2 servers");
    println!("  context        \"{}\"", String::from_utf8_lossy(&ctx));
    println!("  measurement    {m}");
    println!("  nonce          {}", groups(&nonce));
    println!("  rand, 64 bytes the client drew:");
    for (name, b) in [("helper seed", seed), ("proof seed ", prove_seed)] {
        println!("    {name}  {}", groups(&b[..16]));
        println!("                 {}", groups(&b[16..]));
    }
    println!();
    println!("1. The Helper's pieces, stretched from its seed");
    let d1 = dst(1, prio3::USAGE_MEAS_SHARE, &ctx);
    println!("  dst            {} + the context", hex(&d1[..8]));
    let hm = v.helper_meas(&ctx, 1, seed);
    let raw = Xof::new(seed, &d1, &[1]).next(8);
    println!("  binder         01 (the Helper's number)");
    println!("  first 8 bytes  {}", hex(&raw));
    println!("  read backwards {:016x} = {}", hm[0], hm[0]);
    println!("2. The Leader's piece of the vote: 1 minus the Helper's");
    let lm = f.sub(m, hm[0]);
    println!("  {m} - {} + p = {lm}", hm[0]);
    println!("  as 8 bytes     {}", hex(&f.encode(lm)));
    println!("  check          {lm} + {}", hm[0]);
    let whole = lm + hm[0];
    let back = f.add(lm, hm[0]);
    if whole == f.modulus() + back {
        println!("                 = {whole} = p + {back}, so {back}");
    } else {
        println!("                 = {whole}");
    }
    println!("3. The proof's two seeds, stretched from the proof seed");
    let d4 = dst(1, prio3::USAGE_PROVE_RANDOMNESS, &ctx);
    let pr = Xof::expand(&f, prove_seed, &d4, &[1], 2);
    println!("  dst            {} + the context", hex(&d4[..8]));
    for (i, s) in pr.iter().enumerate() {
        println!("  seed {i}         {s}");
    }
    let proof = prio3::prove(v.kind, &[m], &pr, &[]);
    println!("4. The proof: 2 seeds and the product curve at 3 spots");
    for (i, p) in proof.iter().enumerate() {
        println!("  proof[{i}]       {p}");
    }
    let hp = v.helper_proof(&ctx, 1, seed);
    let lp: Vec<u128> =
        proof.iter().zip(&hp).map(|(&a, &b)| f.sub(a, b)).collect();
    println!("5. The Leader's input share: its piece of the vote, then of");
    println!("   the proof (each proof number minus the Helper's piece)");
    let mut lb = f.encode(lm);
    lb.extend(f.encode_vec(&lp));
    for (i, c) in lb.chunks(8).enumerate() {
        let what = if i == 0 { "vote" } else { "proof" };
        println!(
            "  bytes {:>2} to {:>2} {}  {what}",
            8 * i,
            8 * i + 7,
            hex(c)
        );
    }
    println!("  48 bytes       {}", mark(lb == shares_want[0]));
    println!(
        "  the Helper's   {} (its seed, 32 bytes)",
        mark(seed == shares_want[1])
    );
    println!();
    println!("6. Each server's verifier share: the spot t from the verify key");
    let qr = v.query_rands(&key, &ctx, &nonce);
    println!("  t              {}", qr[0]);
    let want_vs = r.need("verifier_shares")?.arr()?[0].arr()?;
    let public = Vec::new();
    let mut vss = Vec::new();
    let mut states = Vec::new();
    for id in 0..2 {
        let share = v.decode_input_share(id, &shares_want[id])?;
        let (st, vs) =
            v.verify_init(&key, &ctx, id, &nonce, &public, &share)?;
        let b = v.encode_verifier_share(&vs);
        let who = ["Leader", "Helper"][id];
        let who = format!("{who}'s");
        println!("  {who:<15}{}", groups(&b[..16]));
        let same = mark(b == want_vs[id].bytes()?);
        println!("{:17}{}  {same}", "", groups(&b[16..]));
        vss.push(vs);
        states.push(st);
    }
    let opened: Vec<u128> = (0..4)
        .map(|k| f.add(vss[0].verifiers[k], vss[1].verifiers[k]))
        .collect();
    println!("7. Added up: the check, u(t), w(t), g(t)");
    println!("  check          {}", opened[0]);
    println!("  u(t)           {}", opened[1]);
    println!("  w(t)           {}", opened[2]);
    let uw = f.mul(opened[1], opened[2]);
    let rel = if uw == opened[3] {
        "= u(t) · w(t)"
    } else {
        "is NOT u(t) · w(t)"
    };
    println!("  g(t)           {} {rel}", opened[3]);
    let msg = v.verifier_shares_to_message(&ctx, &vss)?;
    println!("  verdict        valid; the verifier message is empty");
    println!("8. Output shares, and the answer");
    let want_out = r.need("out_shares")?.arr()?;
    let mut outs = Vec::new();
    for (id, st) in states.iter().enumerate() {
        let o = v.verify_next(st, &msg)?;
        let b = f.encode_vec(&o);
        println!(
            "  {} {}  {}",
            ["Leader", "Helper"][id],
            hex(&b),
            mark(b == want_out[id].bytes()?)
        );
        outs.push(o);
    }
    println!("  answer         {}", v.unshard(&outs)[0]);
    Ok(())
}

// --- huddle prio3: the club's vote ---

/// A report as a phone sends it, and as a line of a reports file (made by
/// the prio crate in code/referee): kind, measurement, nonce, public
/// share, leader's share, helper's share, all hex but the first two.
pub struct Report {
    pub nonce: Vec<u8>,
    pub public: Vec<u8>,
    pub shares: [Vec<u8>; 2],
}

fn read_line(line: &str) -> Result<(String, Report), String> {
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.len() != 6 {
        return Err(format!("a report line has 6 words: {line:.40}"));
    }
    let b = |s: &str| if s == "-" { Ok(Vec::new()) } else { unhex(s) };
    Ok((
        w[1].to_string(),
        Report {
            nonce: b(w[2])?,
            public: b(w[3])?,
            shares: [b(w[4])?, b(w[5])?],
        },
    ))
}

/// `huddle prio3 ...`, or one process of it.
pub fn prio3_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    if let Some(n) = o.values {
        print!("{}", referee_lines(n, o.seed.unwrap_or(20261213))?);
        return Ok(());
    }
    let k = kind(&o)?;
    let v = Prio3::new(k, 2)?;
    if let Some(s) = o.server {
        let n = o.reports.ok_or("--server needs --reports N")?;
        return server(&o, &v, s, n);
    }
    if let Some(p) = o.phone {
        return phone(&o, &v, p);
    }
    club(&o, &v)
}

fn what(k: Kind) -> String {
    match k {
        Kind::Count => "Prio3Count: a vote, 0 or 1, on Field64".into(),
        Kind::Sum { max } => format!("Prio3Sum: 0 to {max}, on Field64"),
        Kind::Histogram { length, chunk } => format!(
            "Prio3Histogram: one of {length} boxes (chunks of {chunk}), \
             on Field128"
        ),
    }
}

/// One phone: splits its value (or sends a report the prio crate made),
/// sends the leader and the helper their parts, and says what it sent.
fn phone(o: &Opts, v: &Prio3, k: usize) -> Result<(), String> {
    let who = VOTERS.get(k).ok_or("--phone: 0 to 5")?;
    let (shown, app, mut rep) = match &o.from_line {
        Some(line) => {
            let (m, rep) = read_line(line)?;
            (m, "the prio crate", rep)
        }
        None => {
            let m = o.words.get(1).ok_or("--phone K needs a value")?;
            let mut c = coins(o, 100 + k as u64);
            let nonce = random_bytes(&mut c, NONCE);
            let rand = random_bytes(&mut c, v.rand_size());
            let (public, shares) = v
                .shard(CTX, num(m)?, &nonce, &rand)
                .map_err(|e| format!("{who}'s phone: {e}"))?;
            let rep = Report {
                nonce,
                public: v.encode_public_share(&public),
                shares: [
                    v.encode_input_share(&shares[0]),
                    v.encode_input_share(&shares[1]),
                ],
            };
            (m.clone(), "huddle", rep)
        }
    };
    if o.tamper {
        // Lalit's copy of the app adds 1 to the first number of the
        // Leader's share after sharding, so that his yes would count
        // twice: the vectors' Prio3Count_bad_meas_share, on purpose.
        let f = v.field();
        let first = &mut rep.shares[0][..f.size];
        let x = f.decode_vec(first)?[0];
        first.copy_from_slice(&f.encode(f.add(x, 1)));
    }
    for (s, share) in rep.shares.iter().enumerate() {
        let mut link = Link::connect(SERVERS[s].2)?;
        link.log = o.log;
        let mut body = vec![k as u8];
        body.extend(&rep.nonce);
        body.extend((rep.public.len() as u16).to_be_bytes());
        body.extend(&rep.public);
        body.extend(share);
        link.send(TAG_REPORT, "a report", &body)?;
    }
    let note = if o.tamper {
        ", then 1 added to the Leader's piece"
    } else {
        ""
    };
    println!("  {who:<10} {shown}, made with {app}{note}");
    println!(
        "             to the Leader {} bytes, to the Helper {} \
         (nonce 16, public {})",
        16 + rep.public.len() + rep.shares[0].len(),
        16 + rep.public.len() + rep.shares[1].len(),
        rep.public.len()
    );
    Ok(())
}

/// A report as one server holds it.
struct Held {
    nonce: Vec<u8>,
    public: Vec<u8>,
    share: Vec<u8>,
}

/// One server: takes every report, then checks them with the other.
fn server(o: &Opts, v: &Prio3, me: usize, n: usize) -> Result<(), String> {
    let f: Field = v.field();
    let (who, letter, port) = SERVERS[me];
    let role = ["the Leader", "the Helper"][me];
    let mut story = vec![format!(
        "{who}'s server, {role} ({letter}), on 127.0.0.1:{port}"
    )];
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("listening on port {port}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut held: Vec<Option<Held>> = (0..n).map(|_| None).collect();
    let mut other: Option<Link> = None;
    let mut got = 0;
    let start = Instant::now();
    while held.iter().any(Option::is_none) || (me == 0 && other.is_none()) {
        let stream = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() > PATIENCE {
                    return Err(format!(
                        "{who}'s server: not every report came"
                    ));
                }
                thread::sleep(Duration::from_millis(2));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let mut link = Link::over(stream)?;
        link.log = o.log;
        let (tag, body) = link.receive_any("a first message")?;
        match tag {
            TAG_HELLO => other = Some(link),
            TAG_REPORT if body.len() >= 1 + NONCE + 2 => {
                let k = body[0] as usize;
                let plen = u16::from_be_bytes([body[17], body[18]]) as usize;
                if k >= n || body.len() < 19 + plen {
                    return Err(format!("{who}'s server: a broken report"));
                }
                got += 5 + body.len();
                held[k] = Some(Held {
                    nonce: body[1..17].to_vec(),
                    public: body[19..19 + plen].to_vec(),
                    share: body[19 + plen..].to_vec(),
                });
            }
            _ => return Err(format!("{who}'s server: a message, tag {tag}")),
        }
    }
    let held: Vec<Held> =
        held.into_iter().map(|h| h.expect("all in")).collect();
    let mut link = match other {
        Some(l) => l,
        None => {
            let mut l = Link::connect(SERVERS[0].2)?;
            l.log = o.log;
            l.send(TAG_HELLO, "hello", &[1])?;
            l
        }
    };
    story.push(format!("  received    {n} reports, {} bytes in all", got));
    // The verify key: the leader makes it and gives it to the helper. No
    // phone ever sees it, so no phone can know the spot t in advance.
    let key = if me == 0 {
        let key = random_bytes(&mut coins(o, 7), SEED);
        link.send(TAG_KEY, "the verify key", &key)?;
        story.push(
            "  verify key  32 bytes, made here, sent to the Helper".into(),
        );
        key
    } else {
        let key = link.receive(TAG_KEY, "the verify key")?;
        story.push("  verify key  32 bytes, from the Leader".into());
        key
    };
    let t0 = Instant::now();

    // Round 1: this server's verifier share for every report (or a 0 byte
    // where its share would not even decode), swapped with the other's.
    let mut states = Vec::new();
    let mut mine = Vec::new();
    let mut wire = Vec::new();
    for h in &held {
        let r = (|| {
            let public = v.decode_public_share(&h.public)?;
            let share = v.decode_input_share(me, &h.share)?;
            v.verify_init(&key, CTX, me, &h.nonce, &public, &share)
        })();
        match r {
            Ok((st, vs)) => {
                wire.push(1);
                wire.extend(v.encode_verifier_share(&vs));
                states.push(Some(st));
                mine.push(Some(vs));
            }
            Err(e) => {
                wire.push(0);
                wire.extend(vec![0; vlen(v)]);
                states.push(None);
                mine.push(None);
                let _ = e;
            }
        }
    }
    link.send(TAG_VERIFY, "verifier shares", &wire)?;
    let theirs = link.receive(TAG_VERIFY, "verifier shares")?;
    if theirs.len() != wire.len() {
        return Err("the other server's verifier shares: wrong length".into());
    }
    story.push(format!(
        "  round 1     sends its verifier shares, {} bytes per report",
        vlen(v)
    ));
    let mut outs = Vec::new();
    let mut left = Vec::new();
    for (i, chunk) in theirs.chunks(1 + vlen(v)).enumerate() {
        let name = VOTERS[i];
        let verdict = (|| {
            let my = mine[i].clone().ok_or("its own share did not decode")?;
            if chunk[0] == 0 {
                return Err("the other server's share did not decode".into());
            }
            let other = v.decode_verifier_share(&chunk[1..])?;
            let pair = if me == 0 { [my, other] } else { [other, my] };
            let msg = v.verifier_shares_to_message(CTX, &pair)?;
            let st = states[i].as_ref().expect("decoded");
            v.verify_next(st, &msg)
        })();
        match verdict {
            Ok(out) => {
                let b = f.encode_vec(&out);
                story.push(format!(
                    "  {name:<10}  valid; output share {}...",
                    hex(&b[..8])
                ));
                outs.push(out);
            }
            Err(e) => {
                story.push(format!("  {name:<10}  NOT valid: {e}"));
                left.push(name);
            }
        }
    }

    // Round 2: the aggregate shares, swapped; each server unshards.
    let agg = v.aggregate(&outs);
    link.send(TAG_AGG, "an aggregate share", &f.encode_vec(&agg))?;
    let theirs = f.decode_vec(&link.receive(TAG_AGG, "an aggregate share")?)?;
    let pair = if me == 0 {
        [agg.clone(), theirs]
    } else {
        [theirs, agg.clone()]
    };
    let answer = v.unshard(&pair);
    let elapsed = t0.elapsed().as_secs_f64();
    story.push(format!(
        "  round 2     sends its aggregate share, {} bytes: {}{}",
        agg.len() * f.size,
        hex(&f.encode_vec(&agg)[..f.size.min(agg.len() * f.size)]),
        if agg.len() > 1 { "..." } else { "" }
    ));
    let good = outs.len();
    let out = match v.kind {
        Kind::Count => format!("{} yes of {good} valid votes", answer[0]),
        Kind::Sum { .. } => format!("{} from {good} valid reports", answer[0]),
        Kind::Histogram { .. } => {
            let s: Vec<String> = answer.iter().map(|h| h.to_string()).collect();
            format!("boxes {} from {good} valid reports", s.join(" "))
        }
    };
    story.push(format!("  answer      {out}"));
    if !left.is_empty() {
        story.push(format!("              left out: {}", left.join(", ")));
    }
    story.push(format!(
        "  sent        {} bytes to the other server in 2 rounds",
        link.sent
    ));
    story.push(format!(
        "  time        {:.0} µs, round 1 to the answer",
        elapsed * 1e6
    ));
    println!("{}", story.join("\n"));
    Ok(())
}

/// A verifier share's length in bytes.
fn vlen(v: &Prio3) -> usize {
    v.field().size * v.kind.verifier_len()
        + if v.kind.joint_rand_len() > 0 { SEED } else { 0 }
}

/// The whole vote: two servers and one phone per report, as processes.
fn club(o: &Opts, v: &Prio3) -> Result<(), String> {
    let vals = &o.words[1..];
    let mut lines = Vec::new();
    if let Some(p) = &o.prio_reports {
        let text =
            std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
        for l in text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            let w0 = l.split_whitespace().next().unwrap_or("");
            if w0 != o.words[0] {
                return Err(format!(
                    "{p}: a {w0} report in a {} run",
                    o.words[0]
                ));
            }
            lines.push(l.to_string());
        }
    }
    let n = vals.len() + lines.len();
    if !(1..=VOTERS.len()).contains(&n) {
        return Err(
            "1 to 6 reports: Ananya, Bhuvan, Chitra, Dev, Esha, Lalit".into()
        );
    }
    println!("{n} phones and 2 servers on 127.0.0.1");
    println!(
        "Ananya's server is the Leader (port 7500), Chitra's the Helper (7502)"
    );
    println!("{}", what(v.kind));
    println!(
        "draft-irtf-cfrg-vdaf-22, context \"{}\", {}",
        String::from_utf8_lossy(CTX),
        match o.seed {
            Some(s) => format!("seed {s}"),
            None => "random from the OS".into(),
        }
    );
    println!();
    let mut flags = kind_flags(v.kind);
    if let Some(s) = o.seed {
        flags.extend(["--seed".into(), s.to_string()]);
    }
    if o.log {
        flags.push("--log".into());
    }
    let mut jobs: Vec<Vec<String>> = Vec::new();
    for (_, letter, _) in SERVERS {
        let mut j = flags.clone();
        j.extend([
            "--server".into(),
            letter.to_string(),
            "--reports".into(),
            n.to_string(),
        ]);
        jobs.push(j);
    }
    for k in 0..n {
        let mut j = flags.clone();
        if k < vals.len() {
            j.insert(1, vals[k].clone());
        } else {
            j.extend(["--from-line".into(), lines[k - vals.len()].clone()]);
        }
        j.extend(["--phone".into(), k.to_string()]);
        if o.tamper && k == n - 1 {
            j.push("--tamper".into());
        }
        jobs.push(j);
    }
    let outs = launch("prio3", &jobs)?;
    println!("The phones");
    for out in &outs[2..] {
        print!("{out}");
    }
    for out in &outs[..2] {
        println!();
        print!("{out}");
    }
    Ok(())
}

// --- huddle prio3-speed ---

/// `huddle prio3-speed [--runs N]`: one report, in one process: the
/// client's shard, and each server's first step, timed.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(1001);
    let key = [1u8; SEED];
    let nonce = [2u8; NONCE];
    println!("One report, {runs} runs each, one process (--release)");
    println!("{:<26} {:>8} {:>8} {:>8}", "", "Leader", "Helper", "public");
    let kinds = [
        Kind::Count,
        Kind::Sum { max: 255 },
        Kind::Histogram {
            length: 4,
            chunk: 2,
        },
        Kind::Histogram {
            length: 100,
            chunk: 10,
        },
    ];
    let mut rows = Vec::new();
    for k in kinds {
        let v = Prio3::new(k, 2)?;
        let rand = vec![3u8; v.rand_size()];
        let (public, shares) = v.shard(CTX, 1, &nonce, &rand)?;
        let label = label(k);
        println!(
            "{label:<26} {:>6} B {:>6} B {:>6} B",
            v.encode_input_share(&shares[0]).len(),
            v.encode_input_share(&shares[1]).len(),
            v.encode_public_share(&public).len()
        );
        rows.push((k, v, public, shares));
    }
    println!("(input shares and public share; every report also carries a");
    println!("16-byte nonce to each server)");
    println!();
    println!("Median time per report, µs (from min to max)");
    for (k, v, public, shares) in &rows {
        println!("{}", label(*k));
        let rand = vec![3u8; v.rand_size()];
        let t = time(runs, || v.shard(CTX, 1, &nonce, &rand).map(|_| ()))?;
        println!("  phone: shard              {t}");
        for (id, who) in [(0, "Leader"), (1, "Helper")] {
            let t = time(runs, || {
                v.verify_init(&key, CTX, id, &nonce, public, &shares[id])
                    .map(|_| ())
            })?;
            println!("  {who}: verify_init       {t}");
        }
    }
    Ok(())
}

fn label(k: Kind) -> String {
    match k {
        Kind::Count => "Prio3Count".into(),
        Kind::Sum { max } => format!("Prio3Sum, max {max}"),
        Kind::Histogram { length, chunk } => {
            format!("Prio3Histogram, {length}/{chunk}")
        }
    }
}

fn time(
    runs: usize,
    mut job: impl FnMut() -> Result<(), String>,
) -> Result<String, String> {
    let mut t = Vec::with_capacity(runs);
    for _ in 0..runs {
        let s = Instant::now();
        job()?;
        t.push(s.elapsed().as_secs_f64() * 1e6);
    }
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Ok(format!(
        "{:.1} ({:.1} to {:.1})",
        t[runs / 2],
        t[0],
        t[runs - 1]
    ))
}

// --- huddle prio3 --values N: lines for the draft's Python reference ---

/// N random reports per kind (Count, Sum with max 255 and 1337,
/// Histogram 4/2 and 11/3), each with every byte huddle made:
/// `KIND PARAMS | measurement | nonce | rand | verify key | public |
/// leader share | helper share | leader verifier share | helper's |
/// verifier message | leader out share | helper's`, hex where bytes.
pub fn referee_lines(n: usize, seed: u64) -> Result<String, String> {
    let mut c = Random::Seeded(seed);
    let mut out = format!("# huddle prio3 --values {n} --seed {seed}\n");
    let kinds = [
        Kind::Count,
        Kind::Sum { max: 255 },
        Kind::Sum { max: 1337 },
        Kind::Histogram {
            length: 4,
            chunk: 2,
        },
        Kind::Histogram {
            length: 11,
            chunk: 3,
        },
    ];
    for _ in 0..n {
        for k in kinds {
            let v = Prio3::new(k, 2)?;
            let top = match k {
                Kind::Count => 2,
                Kind::Sum { max } => max as u128 + 1,
                Kind::Histogram { length, .. } => length as u128,
            };
            let m = c.next_u64() as u128 % top;
            let nonce = random_bytes(&mut c, NONCE);
            let rand = random_bytes(&mut c, v.rand_size());
            let key = random_bytes(&mut c, SEED);
            let (public, shares) = v.shard(CTX, m, &nonce, &rand)?;
            let mut vss = Vec::new();
            let mut sts = Vec::new();
            for (id, s) in shares.iter().enumerate() {
                let (st, vs) =
                    v.verify_init(&key, CTX, id, &nonce, &public, s)?;
                vss.push(vs);
                sts.push(st);
            }
            let msg = v.verifier_shares_to_message(CTX, &vss)?;
            let o0 = v.verify_next(&sts[0], &msg)?;
            let o1 = v.verify_next(&sts[1], &msg)?;
            let f = v.field();
            let params = match k {
                Kind::Count => "count -".to_string(),
                Kind::Sum { max } => format!("sum {max}"),
                Kind::Histogram { length, chunk } => {
                    format!("histogram {length},{chunk}")
                }
            };
            let h = |b: &[u8]| if b.is_empty() { "-".into() } else { hex(b) };
            out += &format!(
                "{params} {m} {} {} {} {} {} {} {} {} {} {} {}\n",
                h(&nonce),
                h(&rand),
                h(&key),
                h(&v.encode_public_share(&public)),
                h(&v.encode_input_share(&shares[0])),
                h(&v.encode_input_share(&shares[1])),
                h(&v.encode_verifier_share(&vss[0])),
                h(&v.encode_verifier_share(&vss[1])),
                h(msg.as_deref().unwrap_or(&[])),
                h(&f.encode_vec(&o0)),
                h(&f.encode_vec(&o1)),
            );
        }
    }
    Ok(out)
}
