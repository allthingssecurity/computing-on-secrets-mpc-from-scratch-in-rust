//! The chapter 12 commands: `huddle prio count|sum|histogram` (a team
//! survey: each phone sends its answer and a proof, in pieces, to two
//! servers, which check every report without seeing it), `huddle prio
//! --values N` (lines for the referee), `huddle prio-speed` and `huddle
//! prio-trials` (the properties, counted).
//!
//! Ananya's server listens on 127.0.0.1:7500 and Chitra's on 7502. Each
//! phone is a process that connects to both, sends one report and stops.
//! Then the servers swap three messages: random numbers picked after every
//! report is in, their pieces of what each report's check opens, and
//! their pieces of the total of the valid reports.

use crate::field::{Clock, FIELD64};
use crate::flp::{self, Rule};
use crate::mac_cmd::launch;
use crate::net::{Link, PATIENCE};
use crate::random::Random;
use crate::share;
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

/// The six people who answer the survey; Lalit is the last.
pub const VOTERS: [&str; 6] =
    ["Ananya", "Bhuvan", "Chitra", "Dev", "Esha", "Lalit"];
pub const VOTER_LETTERS: [char; 6] = ['A', 'B', 'C', 'D', 'E', 'L'];
pub const LALIT: usize = 5;
/// The two servers: Ananya's on Ananya's port, Chitra's on Chitra's.
pub const SERVERS: [(&str, char, u16); 2] =
    [("Ananya", 'A', 7500), ("Chitra", 'C', 7502)];

// What each message carries (one-byte tags).
const TAG_REPORT: u8 = 40; // a phone's pieces: who, its numbers, its proof
const TAG_HELLO: u8 = 41; // Chitra's server to Ananya's: "I am the other"
const TAG_RAND: u8 = 42; // a server's random numbers, per report
const TAG_CHECK: u8 = 43; // a server's pieces of what each check opens
const TAG_TOTAL: u8 = 44; // a server's piece of the valid reports' total

#[derive(Default)]
struct Opts {
    words: Vec<String>,
    bits: Option<usize>,
    buckets: Option<usize>,
    seed: Option<u64>,
    forge: bool,
    log: bool,
    server: Option<usize>,
    phone: Option<usize>,
    reports: Option<usize>,
    values: Option<usize>,
    runs: Option<usize>,
    trials: Option<usize>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--bits" => o.bits = Some(num(&value("--bits")?)?),
            "--buckets" => o.buckets = Some(num(&value("--buckets")?)?),
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--forge" => o.forge = true,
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
            "--trials" => o.trials = Some(num(&value("--trials")?)?),
            _ => o.words.push(a.clone()),
        }
    }
    Ok(o)
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

fn rule(o: &Opts) -> Result<Rule, String> {
    let r = match o.words.first().map(String::as_str) {
        Some("count") => Rule::Count,
        Some("sum") => Rule::Sum {
            bits: o.bits.unwrap_or(4),
        },
        Some("histogram") => Rule::Histogram {
            buckets: o.buckets.unwrap_or(4),
        },
        _ => return Err(USAGE.into()),
    };
    match r {
        Rule::Sum { bits } if !(1..=32).contains(&bits) => {
            Err("--bits: 1 to 32".into())
        }
        Rule::Histogram { buckets } if !(2..=64).contains(&buckets) => {
            Err("--buckets: 2 to 64".into())
        }
        _ => Ok(r),
    }
}

const USAGE: &str = "usage: huddle prio count|sum|histogram VALUE... \
                     [--bits N] [--buckets N] [--seed S] [--forge] [--log]";

fn rule_flags(o: &Opts, r: Rule) -> Vec<String> {
    let mut v = vec![o.words[0].clone()];
    match r {
        Rule::Sum { bits } => v.extend(["--bits".into(), bits.to_string()]),
        Rule::Histogram { buckets } => {
            v.extend(["--buckets".into(), buckets.to_string()])
        }
        Rule::Count => {}
    }
    if let Some(s) = o.seed {
        v.extend(["--seed".into(), s.to_string()]);
    }
    if o.log {
        v.push("--log".into());
    }
    v
}

/// What a rule is, in words, for the first lines of a run.
fn says(r: Rule) -> String {
    match r {
        Rule::Count => "the rule: a vote is 0 or 1: x · x - x must be 0".into(),
        Rule::Sum { bits } => format!(
            "the rule: a score from 0 to {}, sent as {bits} bits;\n\
             b · b - b must be 0 for each bit",
            (1u64 << bits) - 1
        ),
        Rule::Histogram { buckets } => format!(
            "the rule: one 1 among {buckets} boxes; e · e - e must be 0\n\
             for each box, and the boxes add up to 1"
        ),
    }
}

/// Phone k tosses seed + 100 + k; server s tosses seed + s.
fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

fn hours(b: &[u8]) -> Vec<u64> {
    b.chunks(8)
        .map(|c| u64::from_be_bytes(c.try_into().expect("8 bytes")))
        .collect()
}

fn bytes(v: &[u64]) -> Vec<u8> {
    v.iter().flat_map(|h| h.to_be_bytes()).collect()
}

/// `huddle prio ...`, or one process of it.
pub fn prio_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    if let Some(n) = o.values {
        return values(n, o.seed.unwrap_or(20261212));
    }
    let r = rule(&o)?;
    if let Some(s) = o.server {
        let n = o.reports.ok_or("--server needs --reports N")?;
        return server(&o, r, s, n);
    }
    if let Some(k) = o.phone {
        if k >= VOTERS.len() || o.words.len() != 2 {
            return Err("--phone K takes one value".into());
        }
        return phone(&o, r, k, &o.words[1]);
    }
    survey(&o, r)
}

/// What Lalit's copy of the program sends for a value the rule refuses: a
/// count sends the number as it is; a sum puts what does not fit in the
/// lower bits into the top "bit" (99 in 4 bits: 1, 1, 0 and 12, since
/// 1 + 2 + 8 × 12 = 99); a histogram takes the boxes as written, 0,0,1,1.
pub fn lalit_encode(r: Rule, value: &str) -> Result<Vec<u64>, String> {
    let f = FIELD64;
    if let Rule::Histogram { buckets } = r
        && value.contains(',')
    {
        let e: Vec<u64> = value
            .split(',')
            .map(|w| num::<u64>(w).map(|v| f.hour(v as u128)))
            .collect::<Result<_, _>>()?;
        if e.len() != buckets {
            return Err(format!("Lalit's boxes: {buckets} wanted"));
        }
        return Ok(e);
    }
    let v: u64 = num(value)?;
    if let Ok(m) = r.encode(v) {
        return Ok(m);
    }
    match r {
        Rule::Count => Ok(vec![f.hour(v as u128)]),
        Rule::Sum { bits } => {
            let mut m: Vec<u64> = (0..bits - 1).map(|i| (v >> i) & 1).collect();
            m.push(v >> (bits - 1));
            Ok(m)
        }
        Rule::Histogram { .. } => {
            Err(format!("Lalit's box {value}: write the boxes, as 0,0,1,1"))
        }
    }
}

/// One phone: makes its report, splits every number into two pieces,
/// sends one set to each server, and says what it sent.
fn phone(o: &Opts, r: Rule, k: usize, value: &str) -> Result<(), String> {
    let f = FIELD64;
    let me = format!("{}'s phone", VOTERS[k]);
    let meas = if k == LALIT {
        lalit_encode(r, value)?
    } else {
        let v: u64 = num(value)?;
        r.encode(v).map_err(|e| format!("{me}: {e}"))?
    };
    let mut c = coins(o, 100 + k as u64);
    let seeds: Vec<u64> = (0..r.gadget().arity())
        .map(|_| c.below(f.hours()))
        .collect();
    let forged = o.forge && k == LALIT && r == Rule::Count;
    let proof = if forged {
        // Lalit cannot know the servers' spot; he picks two of his own.
        let lucky = [c.below(f.hours()), c.below(f.hours())];
        flp::forge_count(&f, meas[0], &seeds, lucky)?
    } else {
        flp::prove(&f, r, &meas, &seeds)?
    };
    let mut pieces = [Vec::new(), Vec::new()];
    for &h in meas.iter().chain(&proof) {
        let p = share::split(&f, h, 2, &mut c).map_err(|e| e.to_string())?;
        pieces[0].push(p[0]);
        pieces[1].push(p[1]);
    }
    for (s, piece) in pieces.iter().enumerate() {
        let mut link = Link::connect(SERVERS[s].2)?;
        link.log = o.log;
        let mut body = vec![k as u8];
        body.extend(bytes(piece));
        link.send(TAG_REPORT, "a report's pieces", &body)?;
    }
    let shown: Vec<String> = meas.iter().map(|h| h.to_string()).collect();
    let what = match r {
        Rule::Count => format!("vote {}", shown[0]),
        Rule::Sum { .. } => format!("score {value}, bits {}", shown.join(" ")),
        Rule::Histogram { .. } => format!("boxes {}", shown.join(" ")),
    };
    let note =
        if k == LALIT && r.encode(num(value).unwrap_or(u64::MAX)).is_err() {
            if forged {
                "  (his copy sends it, with a forged proof)"
            } else {
                "  (his copy of the program sends it anyway)"
            }
        } else {
            ""
        };
    println!("  {:<10} {what}{note}", VOTERS[k]);
    let n = meas.len() + proof.len();
    println!(
        "             sends {} bytes to each server: {n} numbers",
        n * 8
    );
    Ok(())
}

/// A report as one server holds it: its pieces of the numbers and of the
/// proof.
struct Held {
    meas: Vec<u64>,
    proof: Vec<u64>,
}

/// One server: takes every report, then checks them all with the other
/// server, on its own pieces.
fn server(o: &Opts, r: Rule, me: usize, n: usize) -> Result<(), String> {
    let f = FIELD64;
    let (who, letter, port) = SERVERS[me];
    let mut story =
        vec![format!("{who}'s server ({letter}) on 127.0.0.1:{port}")];
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("listening on port {port}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut held: Vec<Option<Held>> = (0..n).map(|_| None).collect();
    let mut other: Option<Link> = None;
    let mut got_bytes = 0;
    let start = Instant::now();
    let want_other = me == 0;
    while held.iter().any(Option::is_none) || (want_other && other.is_none()) {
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
            TAG_REPORT if !body.is_empty() => {
                let k = body[0] as usize;
                let nums = hours(&body[1..]);
                let want = r.meas_len() + r.proof_len();
                if k >= n || nums.len() != want || (body.len() - 1) % 8 != 0 {
                    return Err(format!(
                        "{who}'s server: a report of {} bytes from phone {k}; \
                         {} wanted",
                        body.len(),
                        1 + 8 * want
                    ));
                }
                got_bytes += 5 + body.len();
                let (m, p) = nums.split_at(r.meas_len());
                held[k] = Some(Held {
                    meas: m.to_vec(),
                    proof: p.to_vec(),
                });
            }
            _ => {
                return Err(format!(
                    "{who}'s server: a message with tag {tag}"
                ));
            }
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
    let per = r.meas_len() + r.proof_len();
    story.push(format!(
        "  received    {n} reports, {} bytes each: its pieces of",
        per * 8
    ));
    story.push(format!(
        "              the {} and of a {}-number proof",
        match r {
            Rule::Count => "vote".into(),
            Rule::Sum { bits } => format!("{bits} bits"),
            Rule::Histogram { buckets } => format!("{buckets} boxes"),
        },
        r.proof_len()
    ));
    let t0 = Instant::now();

    // Round 1: random numbers, picked now that every report is in. Each
    // server adds the other's to its own, so neither chooses them alone.
    let mut c = coins(o, me as u64);
    let k = r.rand_len();
    let mine: Vec<u64> = (0..n * k).map(|_| c.below(f.hours())).collect();
    link.send(TAG_RAND, "random numbers", &bytes(&mine))?;
    let theirs = hours(&link.receive(TAG_RAND, "random numbers")?);
    if theirs.len() != mine.len() {
        return Err("the other server's random numbers: wrong count".into());
    }
    let at = flp::spots(&f, r.spots_len())?;
    let mut rand: Vec<Vec<u64>> = (0..n)
        .map(|i| {
            (0..k)
                .map(|j| f.add(mine[i * k + j], theirs[i * k + j]))
                .collect()
        })
        .collect();
    for rr in rand.iter_mut() {
        // A spot the curves were drawn through would open an input; the
        // draft refuses such a spot. Both servers step on to the next
        // hour (on Field64 this happens about once in 2^61 reports).
        while at.contains(&rr[k - 1]) {
            rr[k - 1] = f.add(rr[k - 1], 1);
        }
    }
    story.push(format!(
        "  round 1     picks {k} random number{} per report, after",
        if k == 1 { "" } else { "s" }
    ));
    story.push("              all came in; adds the other server's".into());

    // Round 2: each server's pieces of what each check opens.
    let mut pieces = Vec::new();
    for (i, h) in held.iter().enumerate() {
        pieces.extend(flp::query(&f, r, &h.meas, &h.proof, &rand[i], me == 0)?);
    }
    link.send(TAG_CHECK, "pieces of the checks", &bytes(&pieces))?;
    let theirs = hours(&link.receive(TAG_CHECK, "pieces of the checks")?);
    let vl = r.verifier_len();
    if theirs.len() != n * vl {
        return Err("the other server's checks: wrong count".into());
    }
    story.push("  round 2     sends its pieces of each check; opens".into());
    let mut valid = vec![false; n];
    for i in 0..n {
        let opened = flp::open(
            &f,
            &[
                pieces[i * vl..(i + 1) * vl].to_vec(),
                theirs[i * vl..(i + 1) * vl].to_vec(),
            ],
        );
        valid[i] = flp::decide(&f, r, &opened);
        report_story(&mut story, r, i, rand[i][k - 1], &opened, valid[i]);
    }

    // Round 3: the total of the valid reports, in pieces.
    let width = r.output(&f, &held[0].meas).len();
    let mut total = vec![0; width];
    for (h, _) in held.iter().zip(&valid).filter(|(_, v)| **v) {
        for (t, v) in total.iter_mut().zip(r.output(&f, &h.meas)) {
            *t = f.add(*t, v);
        }
    }
    link.send(TAG_TOTAL, "a piece of the total", &bytes(&total))?;
    let theirs = hours(&link.receive(TAG_TOTAL, "a piece of the total")?);
    let answer = flp::open(&f, &[total.clone(), theirs]);
    let elapsed = t0.elapsed().as_secs_f64();
    let good = valid.iter().filter(|v| **v).count();
    story.push(format!(
        "  round 3     its piece of the valid reports' total, {}",
        total[0]
    ));
    let left: Vec<&str> =
        (0..n).filter(|&i| !valid[i]).map(|i| VOTERS[i]).collect();
    let out = match r {
        Rule::Count => format!("{} yes of {good} valid votes", answer[0]),
        Rule::Sum { .. } => format!("{} from {good} valid scores", answer[0]),
        Rule::Histogram { .. } => {
            let s: Vec<String> = answer.iter().map(|h| h.to_string()).collect();
            format!("boxes {} from {good} valid reports", s.join(" "))
        }
    };
    story.push(format!("  answer      {out}"));
    if !left.is_empty() {
        story.push(format!("              left out: {}", left.join(", ")));
    }
    story.push(format!(
        "  counted     {} bytes from the phones; 3 rounds with",
        got_bytes
    ));
    story.push(format!(
        "              the other server, {} bytes sent",
        link.sent
    ));
    story.push(format!(
        "  time        {elapsed:.4} s, round 1 to the answer"
    ));
    println!("{}", story.join("\n"));
    Ok(())
}

fn report_story(
    story: &mut Vec<String>,
    r: Rule,
    i: usize,
    t: u64,
    opened: &[u64],
    valid: bool,
) {
    let f = FIELD64;
    let last = opened.len() - 1;
    story.push(format!("  {:<10}  spot t  {t}", VOTERS[i]));
    let check = if opened[0] == 0 {
        "0".to_string()
    } else {
        format!("{}, not 0", opened[0])
    };
    story.push(format!("              check   {check}"));
    let two = r.gadget().arity() == 2;
    let names = if two { ["u(t)", "w(t)"] } else { ["u(t)", ""] };
    for (j, h) in opened[1..last].iter().enumerate() {
        story.push(format!("              {}    {h}", names[j]));
    }
    let product = r.gadget().eval(&f, &opened[1..last]);
    let rel = if product == opened[last] {
        "="
    } else {
        "is NOT"
    };
    let what = if two {
        "u(t) · w(t)"
    } else {
        "u(t) · u(t) - u(t)"
    };
    story.push(format!(
        "              g(t)    {} {rel} {what}",
        opened[last]
    ));
    story.push(format!(
        "              {}",
        if valid {
            "valid"
        } else {
            "NOT valid: left out"
        }
    ));
}

/// The whole survey: two servers and one phone per value, as processes.
fn survey(o: &Opts, r: Rule) -> Result<(), String> {
    let vals = &o.words[1..];
    let n = vals.len();
    if !(1..=VOTERS.len()).contains(&n) {
        return Err("give 1 to 6 values: Ananya, Bhuvan, Chitra, Dev, Esha \
                    and Lalit"
            .into());
    }
    if o.forge && (n <= LALIT || r != Rule::Count) {
        return Err("--forge forges Lalit's proof for a count: give six \
                    votes"
            .into());
    }
    let seed = match o.seed {
        Some(s) => format!("seed {s}"),
        None => "random from the OS".into(),
    };
    println!("{n} phones and 2 servers on 127.0.0.1");
    println!("Ananya's server on port 7500, Chitra's on 7502");
    println!("{}", says(r));
    println!("on Field64, {seed}");
    println!();
    let flags = rule_flags(o, r);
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
    for (k, v) in vals.iter().enumerate() {
        let mut j = vec![o.words[0].clone(), v.clone()];
        j.extend(flags[1..].iter().cloned());
        j.extend(["--phone".into(), k.to_string()]);
        if o.forge && k == LALIT {
            j.push("--forge".into());
        }
        jobs.push(j);
    }
    let outs = launch("prio", &jobs)?;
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

/// `huddle prio --values N`: lines for code/ch12-prio-proofs/referee.py.
/// Each is one report, its two servers' pieces and what huddle decided,
/// as `RULE PARAM KIND | numbers | proof | numbers' piece for A | proof's
/// piece for A | random numbers | A's opened pieces | C's | accept or reject`.
fn values(n: usize, seed: u64) -> Result<(), String> {
    print!("{}", referee_lines(n, seed)?);
    Ok(())
}

/// The lines `huddle prio --values N` prints (the referee's tests call
/// this too).
pub fn referee_lines(n: usize, seed: u64) -> Result<String, String> {
    let mut out = String::new();
    let f = FIELD64;
    let mut c = Random::Seeded(seed);
    let list = |v: &[u64]| {
        let s: Vec<String> = v.iter().map(|h| h.to_string()).collect();
        s.join(" ")
    };
    out += &format!("# huddle prio --values {n} --seed {seed}\n");
    let mut lines = 0;
    for i in 0..n {
        for (r, kind) in [
            (Rule::Count, "valid"),
            (Rule::Count, "invalid"),
            (Rule::Count, "forged"),
            (Rule::Sum { bits: 4 }, "valid"),
            (Rule::Sum { bits: 4 }, "invalid"),
            (Rule::Sum { bits: 8 }, "valid"),
            (Rule::Sum { bits: 8 }, "invalid"),
        ] {
            let mut draw = |m: usize| -> Vec<u64> {
                (0..m).map(|_| c.below(f.hours())).collect()
            };
            let meas = match (r, kind) {
                (Rule::Count, "valid") => vec![(i % 2) as u64],
                (Rule::Count, _) => vec![2 + draw(1)[0] % 1_000_000],
                (Rule::Sum { bits }, "valid") => {
                    r.encode(draw(1)[0] % (1 << bits))?
                }
                (Rule::Sum { bits }, _) => {
                    let mut m = r.encode(draw(1)[0] % (1 << bits))?;
                    let j = (draw(1)[0] % bits as u64) as usize;
                    m[j] = 2 + draw(1)[0] % 100;
                    m
                }
                _ => unreachable!(),
            };
            let seeds = draw(r.gadget().arity());
            let proof = if kind == "forged" {
                let lucky = [draw(1)[0], draw(1)[0]];
                flp::forge_count(&f, meas[0], &seeds, lucky)?
            } else {
                flp::prove(&f, r, &meas, &seeds)?
            };
            let ma = draw(meas.len());
            let pa = draw(proof.len());
            let mc: Vec<u64> =
                meas.iter().zip(&ma).map(|(&x, &a)| f.sub(x, a)).collect();
            let pc: Vec<u64> =
                proof.iter().zip(&pa).map(|(&x, &a)| f.sub(x, a)).collect();
            let at = flp::spots(&f, r.spots_len())?;
            let mut rand = draw(r.rand_len());
            let last = rand.len() - 1;
            while at.contains(&rand[last]) {
                rand[last] = f.add(rand[last], 1);
            }
            let va = flp::query(&f, r, &ma, &pa, &rand, true)?;
            let vc = flp::query(&f, r, &mc, &pc, &rand, false)?;
            let ok =
                flp::decide(&f, r, &flp::open(&f, &[va.clone(), vc.clone()]));
            let (name, param) = match r {
                Rule::Count => ("count", 0),
                Rule::Sum { bits } => ("sum", bits),
                Rule::Histogram { buckets } => ("histogram", buckets),
            };
            out += &format!(
                "{name} {param} {kind} | {} | {} | {} | {} | {} | {} | {} | {}\n",
                list(&meas),
                list(&proof),
                list(&ma),
                list(&pa),
                list(&rand),
                list(&va),
                list(&vc),
                if ok { "accept" } else { "reject" }
            );
            lines += 1;
        }
    }
    out += &format!("# {lines} reports\n");
    Ok(out)
}

fn median_spread(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(|a, b| a.partial_cmp(b).expect("a time"));
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

/// `huddle prio-speed`: each rule's sizes, and the time for one report's
/// proof (the phone), one server's check and the verdict, in one process.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(1001);
    let f = FIELD64;
    let mut c = Random::Seeded(o.seed.unwrap_or(20261212));
    println!("One report on Field64, {runs} runs each, one process");
    println!(
        "{:<18}{:>9}{:>9}{:>9}",
        "rule", "numbers", "proof", "report"
    );
    let rules = [
        ("count", Rule::Count),
        ("sum, 4 bits", Rule::Sum { bits: 4 }),
        ("sum, 8 bits", Rule::Sum { bits: 8 }),
        ("histogram, 4", Rule::Histogram { buckets: 4 }),
        ("histogram, 10", Rule::Histogram { buckets: 10 }),
    ];
    for (name, r) in rules {
        println!(
            "{name:<18}{:>7} B{:>7} B{:>7} B",
            r.meas_len() * 8,
            r.proof_len() * 8,
            (r.meas_len() + r.proof_len()) * 8 * 2
        );
    }
    println!("(report: both servers' pieces of the numbers and the proof)");
    println!();
    println!("Median time per report, µs (from min to max)");
    for (name, r) in rules {
        let (mut tp, mut tq, mut td) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..runs {
            let meas = r.encode((i % 2) as u64)?;
            let s = Instant::now();
            let seeds: Vec<u64> = (0..r.gadget().arity())
                .map(|_| c.below(f.hours()))
                .collect();
            let proof = flp::prove(&f, r, &meas, &seeds)?;
            let mut pieces = Vec::new();
            for &h in meas.iter().chain(&proof) {
                pieces.push(
                    share::split(&f, h, 2, &mut c)
                        .map_err(|e| e.to_string())?,
                );
            }
            tp.push(s.elapsed().as_secs_f64() * 1e6);
            let ma: Vec<u64> =
                pieces[..meas.len()].iter().map(|p| p[0]).collect();
            let pa: Vec<u64> =
                pieces[meas.len()..].iter().map(|p| p[0]).collect();
            let mc: Vec<u64> =
                pieces[..meas.len()].iter().map(|p| p[1]).collect();
            let pc: Vec<u64> =
                pieces[meas.len()..].iter().map(|p| p[1]).collect();
            let rand: Vec<u64> =
                (0..r.rand_len()).map(|_| c.below(f.hours())).collect();
            let s = Instant::now();
            let va = flp::query(&f, r, &ma, &pa, &rand, true)?;
            tq.push(s.elapsed().as_secs_f64() * 1e6);
            let vc = flp::query(&f, r, &mc, &pc, &rand, false)?;
            let s = Instant::now();
            let ok = flp::decide(&f, r, &flp::open(&f, &[va, vc]));
            td.push(s.elapsed().as_secs_f64() * 1e6);
            if !ok {
                return Err(format!("{name}: a valid report was refused"));
            }
        }
        let show = |v: Vec<f64>| {
            let (m, lo, hi) = median_spread(v);
            format!("{m:.1} ({lo:.1} to {hi:.1})")
        };
        println!("{name}");
        println!("  phone: proof and pieces   {}", show(tp));
        println!("  one server's check        {}", show(tq));
        println!("  the verdict               {}", show(td));
    }
    Ok(())
}

/// `huddle prio-trials`: the properties, counted on the 11-hour clock
/// (where every case can be tried) and on Field64.
pub fn trials_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let trials = o.trials.unwrap_or(900);
    let seed = o.seed.unwrap_or(20261212);
    let mut coins = Random::Seeded(seed);
    let c = Clock::new(11)?;
    let allowed: Vec<u64> = (0..11).filter(|&t| t != 1 && t != 10).collect();
    let pick = |coins: &mut Random| allowed[coins.below(9) as usize];
    println!("Counts on the 11-hour clock (the spots 1 and 10 are the");
    println!("client's; the servers' spot is one of the other 9), seed {seed}");

    // 1. Every valid vote, every pair of seeds, every allowed spot.
    let (mut tried, mut ok) = (0, 0);
    for x in 0..2 {
        for s0 in 0..11 {
            for s1 in 0..11 {
                let proof = flp::prove(&c, Rule::Count, &[x], &[s0, s1])?;
                for &t in &allowed {
                    let v =
                        flp::query(&c, Rule::Count, &[x], &proof, &[t], true)?;
                    tried += 1;
                    ok += flp::decide(&c, Rule::Count, &v) as u32;
                }
            }
        }
    }
    println!();
    println!("Valid votes 0 and 1, every seed pair and spot");
    println!("  accepted    {ok} of {tried}");

    // 2. Invalid votes with the recipe's proof: the check is not 0.
    let (mut tried, mut ok) = (0, 0);
    for x in 2..11 {
        for s0 in 0..11 {
            for s1 in 0..11 {
                let proof = flp::prove(&c, Rule::Count, &[x], &[s0, s1])?;
                for &t in &allowed {
                    let v =
                        flp::query(&c, Rule::Count, &[x], &proof, &[t], true)?;
                    tried += 1;
                    ok += flp::decide(&c, Rule::Count, &v) as u32;
                }
            }
        }
    }
    println!("Votes 2 to 10 with the recipe's proof, every seed pair and spot");
    println!("  accepted    {ok} of {tried}");

    // 3. Lalit's best: a forged bend that is right at two of the 9 spots.
    println!("Votes 2 to 10 with Lalit's forged proof (lucky at 2 spots he");
    println!("picks), {trials} trials each, the servers' spot at random");
    println!("  vote   accepted   expected 2 in 9");
    let (mut all, mut all_ok) = (0, 0);
    for x in 2..11 {
        let mut ok = 0;
        for _ in 0..trials {
            let seeds = [coins.below(11), coins.below(11)];
            let a = pick(&mut coins);
            let mut b = pick(&mut coins);
            while b == a {
                b = pick(&mut coins);
            }
            let proof = flp::forge_count(&c, x, &seeds, [a, b])?;
            let t = pick(&mut coins);
            let v = flp::query(&c, Rule::Count, &[x], &proof, &[t], true)?;
            ok += flp::decide(&c, Rule::Count, &v) as usize;
        }
        all += trials;
        all_ok += ok;
        println!(
            "  {x:>4} {ok:>10}   {:.0} of {trials}",
            trials as f64 * 2.0 / 9.0
        );
    }
    println!(
        "  all  {all_ok:>10}   {:.0} of {all}",
        all as f64 * 2.0 / 9.0
    );

    // 4. The same forgery on Field64.
    let f = FIELD64;
    let big = 10 * trials;
    let mut ok = 0;
    for _ in 0..big {
        let x = 2 + coins.below(1_000_000);
        let seeds = [coins.below(f.hours()), coins.below(f.hours())];
        let lucky = [coins.below(f.hours()), coins.below(f.hours())];
        let proof = flp::forge_count(&f, x, &seeds, lucky)?;
        let t = coins.below(f.hours());
        let v = flp::query(&f, Rule::Count, &[x], &proof, &[t], true)?;
        ok += flp::decide(&f, Rule::Count, &v) as usize;
    }
    println!();
    println!("Field64: {big} forged votes from 2 to 1000001, random spots");
    println!("  accepted    {ok} (expected 2 in 18446744069414584319 each)");

    // 5. What the servers open does not depend on the vote.
    println!();
    println!("What is opened for a valid vote: u(t) over 11 · {trials}");
    println!("reports each, random seeds and spot");
    println!(
        "  u(t)  {}",
        (0..11).map(|h| format!("{h:>5}")).collect::<String>()
    );
    for x in 0..2u64 {
        let mut count = [0u32; 11];
        for _ in 0..11 * trials {
            let seeds = [coins.below(11), coins.below(11)];
            let proof = flp::prove(&c, Rule::Count, &[x], &seeds)?;
            let t = pick(&mut coins);
            let v = flp::query(&c, Rule::Count, &[x], &proof, &[t], true)?;
            count[v[1] as usize] += 1;
        }
        let row: String = count.iter().map(|k| format!("{k:>5}")).collect();
        println!("  x = {x}{row}");
    }
    let mut every = true;
    for x in 0..2 {
        let mut seen = [0u32; 121];
        for s0 in 0..11 {
            for s1 in 0..11 {
                let proof = flp::prove(&c, Rule::Count, &[x], &[s0, s1])?;
                let v = flp::query(&c, Rule::Count, &[x], &proof, &[3], true)?;
                seen[(v[1] * 11 + v[2]) as usize] += 1;
            }
        }
        every &= seen.iter().all(|&k| k == 1);
    }
    println!(
        "At the spot 3, every seed pair: each (u(t), w(t)) once for x = 0"
    );
    println!(
        "  and once for x = 1: {}",
        if every { "yes, all 121 pairs" } else { "NO" }
    );
    Ok(())
}
