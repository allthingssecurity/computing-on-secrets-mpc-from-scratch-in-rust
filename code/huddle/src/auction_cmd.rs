//! `huddle auction`: the rebuilt sugar-beet auction as five processes on
//! 127.0.0.1. Ananya, Bhuvan and Chitra run the three servers (ports
//! 7500, 7501 and 7502); Malini deals masks and triples the day before; the
//! bid box plays the 2008 web server, which held every bidder's sealed
//! pieces until the deadline. Every message carries a 4-byte length and
//! a 1-byte tag, as on chapter 6's links.

use crate::auction::{self, Bid, Compared, Net, Rows, Search};
use crate::friend::NAMES;
use crate::net::Link;
use crate::random::Random;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const PORTS: [u16; 3] = [7500, 7501, 7502];
const LETTERS: [char; 3] = ['A', 'B', 'C'];
/// Who says hello on a connection: a server (0 to 2), Malini, the bid box.
const MALINI: u8 = 10;
const BOX: u8 = 11;
// The tags on a link.
const HELLO: u8 = 0; // who is calling
const MASKS: u8 = 1; // Malini's pieces for every comparison
const BOOK: u8 = 2; // the bid box: how many bidders and levels
const ROW: u8 = 3; // one bidder's buy and sell points
const ROUND: u8 = 4; // a server's points, read out in one round

const USAGE: &str = "usage:
  huddle auction [--bidders N] [--levels P] [--seed S] [--kill A|B|C]
         [--dies-after K] [--log]
      the rebuilt sugar-beet auction: synthetic bids (1229 bidders and
      4000 price levels unless told), three servers on ports 7500 to
      7502, Malini and the bid box; --kill C stops Chitra's server after
      K comparisons (6 unless told), as if her laptop died
  huddle auction --bids FILE [--seed S] [--log]
      the same with the bids in FILE: one line per bidder,
      NAME buy Q Q Q ... sell Q Q Q ... (one amount per level)
  huddle auction-speed [--runs N]
      the whole auction N times (3 unless told), timed";

#[derive(Default, Clone)]
struct Opts {
    bidders: Option<usize>,
    levels: Option<usize>,
    seed: Option<u64>,
    kill: Option<usize>,
    dies_after: Option<usize>,
    bids: Option<String>,
    log: bool,
    me: Option<String>,
    runs: Option<usize>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |what: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{what} needs a value"))
        };
        match a.as_str() {
            "--bidders" => o.bidders = Some(num(&value(a)?)?),
            "--levels" => o.levels = Some(num(&value(a)?)?),
            "--seed" => o.seed = Some(num(&value(a)?)?),
            "--dies-after" => o.dies_after = Some(num(&value(a)?)?),
            "--runs" => o.runs = Some(num(&value(a)?)?),
            "--bids" => o.bids = Some(value(a)?),
            "--me" => o.me = Some(value(a)?),
            "--kill" => {
                let k = value(a)?;
                o.kill = Some(
                    LETTERS
                        .iter()
                        .position(|c| k == c.to_string())
                        .ok_or(format!("--kill {k}: A, B or C"))?,
                );
            }
            "--log" => o.log = true,
            _ => return Err(format!("{a}?\n{USAGE}")),
        }
    }
    Ok(o)
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

/// The bids: from a file, or synthetic from the seed.
fn book(o: &Opts) -> Result<(Vec<String>, Vec<Bid>, usize), String> {
    if let Some(path) = &o.bids {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("reading {path}: {e}"))?;
        return read_bids(&text);
    }
    let n = o.bidders.unwrap_or(auction::BIDDERS);
    let levels = o.levels.unwrap_or(auction::LEVELS);
    if n == 0 || !(1..=100_000).contains(&levels) || n > 4000 {
        return Err("1 to 4000 bidders, 1 to 100000 levels".into());
    }
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s),
        None => Random::Os,
    };
    let bids = auction::synthetic(n, levels, &mut coins);
    let names = (1..=n).map(|i| format!("bidder {i}")).collect();
    Ok((names, bids, levels))
}

/// Lines `NAME buy Q Q ... sell Q Q ...`; `#` starts a comment.
pub fn read_bids(text: &str) -> Result<(Vec<String>, Vec<Bid>, usize), String> {
    let (mut names, mut bids) = (Vec::new(), Vec::new());
    for (k, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let at = |s: &str| w.iter().position(|x| *x == s);
        let (Some(b), Some(s)) = (at("buy"), at("sell")) else {
            return Err(format!("line {}: NAME buy ... sell ...", k + 1));
        };
        let q = |ws: &[&str]| -> Result<Vec<u64>, String> {
            ws.iter()
                .map(|x| num(x).map_err(|e| format!("line {}: {e}", k + 1)))
                .collect()
        };
        if !(b == 1 && s > b) {
            return Err(format!("line {}: NAME buy ... sell ...", k + 1));
        }
        let bid = Bid {
            buy: q(&w[b + 1..s])?,
            sell: q(&w[s + 1..])?,
        };
        names.push(w[0].to_string());
        bids.push(bid);
    }
    let levels = bids.first().map_or(0, |b| b.buy.len());
    if levels == 0 {
        return Err("no bids".into());
    }
    for (n, b) in names.iter().zip(&bids) {
        auction::check_bid(b, levels).map_err(|e| format!("{n}: {e}"))?;
    }
    Ok((names, bids, levels))
}

/// `huddle auction ...`, or one process of it.
pub fn auction_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    match o.me.as_deref() {
        Some("malini") => malini(&o),
        Some("box") => bid_box(&o),
        Some(s) => {
            let k = LETTERS
                .iter()
                .position(|c| s == c.to_string())
                .ok_or(format!("--me {s}: A, B, C, malini or box"))?;
            server(&o, k)
        }
        None => launch(&o).map(|out| print!("{out}")),
    }
}

fn hello(port: u16, who: u8) -> Result<Link, String> {
    let mut l = Link::connect(port)?;
    l.send(HELLO, "hello", &[who])?;
    Ok(l)
}

/// Malini, the day before: masks and triples for the most comparisons the
/// search can need, as Shamir pieces, one message to each server.
fn malini(o: &Opts) -> Result<(), String> {
    let (_, _, levels) = book_size(o)?;
    let k = auction::max_comparisons(levels);
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s + 10),
        None => Random::Os,
    };
    let dealt = auction::deal(k, &mut coins);
    let mut sent = 0;
    for (s, d) in dealt.iter().enumerate() {
        let mut l = hello(PORTS[s], MALINI)?;
        l.send(MASKS, "Malini's pieces", &auction::dealt_bytes(d))?;
        sent += l.sent;
    }
    let per = (auction::L as usize + 2 + 3 * auction::L as usize) * 8;
    println!("Malini, the dealer, the day before");
    println!("  dealt       for each of {k} comparisons, to each server:");
    println!(
        "              pieces of the {} bits of a mask r,",
        auction::L + 1
    );
    println!("              of r itself and of {} triples", auction::L);
    println!("              ({per} bytes a comparison)");
    println!("  sent        {sent} bytes in all");
    println!("  has seen    her masks and triples; no bid");
    Ok(())
}

/// The size of the book without making it twice: the file, or the
/// options.
fn book_size(o: &Opts) -> Result<(usize, usize, usize), String> {
    if o.bids.is_some() {
        let (n, b, l) = book(o)?;
        return Ok((n.len(), b.len(), l));
    }
    let n = o.bidders.unwrap_or(auction::BIDDERS);
    Ok((n, n, o.levels.unwrap_or(auction::LEVELS)))
}

/// The bid box: makes (or reads) every bid, splits each amount on a line
/// before it leaves its bidder, and sends each server only its points.
fn bid_box(o: &Opts) -> Result<(), String> {
    let (_, bids, levels) = book(o)?;
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s + 20),
        None => Random::Os,
    };
    let mut links = Vec::new();
    for &p in &PORTS {
        links.push(hello(p, BOX)?);
    }
    let start = Instant::now();
    let head = auction::bytes(&[bids.len() as u64, levels as u64]);
    for l in links.iter_mut() {
        l.send(BOOK, "the book", &head)?;
    }
    for b in &bids {
        let mut rows: [Vec<u64>; 3] = Default::default();
        for &q in b.buy.iter().chain(&b.sell) {
            let p = auction::split3(q, &mut coins);
            for s in 0..3 {
                rows[s].push(p[s]);
            }
        }
        for (l, r) in links.iter_mut().zip(&rows) {
            l.send(ROW, "a bidder's points", &auction::bytes(r))?;
        }
    }
    let amounts = bids.len() * levels * 2;
    println!("the bid box (the 2008 web server's job)");
    println!(
        "  bids        {} sealed bids, {levels} price levels each,",
        bids.len()
    );
    println!("              an amount to buy and to sell at every level");
    println!(
        "  pieces      {amounts} amounts, each split on a line of its own"
    );
    println!("              before it left its bidder");
    for (s, l) in links.iter().enumerate() {
        println!("  sent        {} bytes to {}", l.sent, NAMES[s]);
    }
    println!(
        "  time        {:.3} s to split and send",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// A server's links to the other two, as a `Net`, counting as it goes.
struct TcpNet {
    me: usize,
    peers: [Option<Link>; 3],
    rounds: usize,
    messages: usize,
    bytes: u64,
}

impl Net for TcpNet {
    fn me(&self) -> usize {
        self.me
    }

    fn round(
        &mut self,
        what: &str,
        mine: &[u64],
    ) -> Result<[Option<Vec<u64>>; 3], String> {
        let body = auction::bytes(mine);
        self.rounds += 1;
        for p in self.peers.iter_mut() {
            if let Some(l) = p {
                if l.send(ROUND, what, &body).is_err() {
                    *p = None; // her laptop is dark
                } else {
                    self.messages += 1;
                    self.bytes += 5 + body.len() as u64;
                }
            }
        }
        let mut got: [Option<Vec<u64>>; 3] = Default::default();
        for (j, p) in self.peers.iter_mut().enumerate() {
            if let Some(l) = p {
                match l.receive(ROUND, what) {
                    Ok(b) if b.len() == body.len() => {
                        got[j] = Some(auction::hours(&b));
                    }
                    Ok(_) => return Err(format!("{what}: a short message")),
                    Err(_) => *p = None,
                }
            }
        }
        Ok(got)
    }
}

/// Waits on `port` for `n` callers, and sorts them by who said hello.
fn take_calls(port: u16, n: usize) -> Result<Vec<(u8, Link)>, String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("listening on port {port}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut calls = Vec::new();
    while calls.len() < n {
        match listener.accept() {
            Ok((s, _)) => {
                let mut l = Link::over(s)?;
                let who = l.receive(HELLO, "hello")?;
                calls.push((*who.first().ok_or("an empty hello")?, l));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() > Duration::from_secs(30) {
                    return Err(format!(
                        "only {} callers on {port}",
                        calls.len()
                    ));
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(calls)
}

fn server(o: &Opts, me: usize) -> Result<(), String> {
    let who = format!("{} ({})", NAMES[me], LETTERS[me]);
    let mut story =
        vec![format!("{who} on 127.0.0.1:{}, x = {}", PORTS[me], me + 1)];
    // Ananya takes 4 calls (Bhuvan, Chitra, Malini, the box), Bhuvan 3,
    // Chitra 2; each server calls the ones before her.
    let mut peers: [Option<Link>; 3] = Default::default();
    for (s, p) in PORTS.iter().enumerate().take(me) {
        peers[s] = Some(hello(*p, me as u8)?);
    }
    let mut malini_link = None;
    let mut box_link = None;
    for (w, l) in take_calls(PORTS[me], 4 - me)? {
        match w {
            MALINI => malini_link = Some(l),
            BOX => box_link = Some(l),
            s if (s as usize) < 3 => peers[s as usize] = Some(l),
            _ => return Err(format!("an unknown caller {w}")),
        }
    }
    let mut ml = malini_link.ok_or("Malini never called")?;
    let mb = ml.receive(MASKS, "Malini's pieces")?;
    let dealt = auction::dealt_from(&mb)?;
    story.push(format!(
        "  from Malini pieces for {} comparisons, {} bytes",
        dealt.len(),
        mb.len()
    ));
    let mut bl = box_link.ok_or("the bid box never called")?;
    let head = auction::hours(&bl.receive(BOOK, "the book")?);
    let (n, levels) = (head[0] as usize, head[1] as usize);
    let start = Instant::now();
    let mut rows: Rows = Vec::with_capacity(n);
    for _ in 0..n {
        let b = auction::hours(&bl.receive(ROW, "a bidder's points")?);
        if b.len() != 2 * levels {
            return Err("a bidder's points: the wrong length".into());
        }
        rows.push((b[..levels].to_vec(), b[levels..].to_vec()));
    }
    let t_in = start.elapsed().as_secs_f64();
    story.push(format!(
        "  bids in     points of {n} bids, {} amounts, {} bytes,",
        2 * n * levels,
        n * (5 + 16 * levels)
    ));
    story.push(format!("              in {t_in:.3} s"));
    let t0 = Instant::now();
    let z = auction::differences(&rows, levels);
    story.push(format!(
        "  added       demand - supply at {levels} levels, {:.3} s",
        t0.elapsed().as_secs_f64()
    ));
    let mut net = TcpNet {
        me,
        peers,
        rounds: 0,
        messages: 0,
        bytes: 0,
    };
    let t_search = Instant::now();
    let dies = (o.dies_after.unwrap_or(usize::MAX), &who);
    let mut k = 0;
    let found: Search =
        auction::serve(&mut net, &z, &dealt, |j, c: &Compared| {
            k += 1;
            let mut line = format!(
                "  compare {k:<3} level {}: demand >= supply? {}",
                j + 1,
                if c.yes { "yes" } else { "no" }
            );
            if o.log {
                line.push_str(&format!("\n              opened c = {}", c.c));
            }
            story.push(line);
            if k == dies.0 {
                for l in &story {
                    println!("{l}");
                }
                let their = if me == 1 { "his" } else { "her" };
                println!("  {their} laptop dies here");
                println!("  (stopped by the launcher, as kill -9 would)");
                let _ = std::io::stdout().flush();
                loop {
                    thread::sleep(Duration::from_secs(1));
                }
            }
        })?;
    let t_s = t_search.elapsed().as_secs_f64();
    let alive = |net: &TcpNet| {
        let v: Vec<String> = (0..3)
            .filter(|&s| s == me || net.peers[s].is_some())
            .map(|s| LETTERS[s].to_string())
            .collect();
        match v.len() {
            3 => format!("{}, {} and {}", v[0], v[1], v[2]),
            _ => v.join(" and "),
        }
    };
    let search_rounds = net.rounds;
    match found.level {
        None => story.push(
            "  clears at   no level: demand is below supply at every price"
                .into(),
        ),
        Some(j) => {
            story.push(format!(
                "  clears at   level {} ({} comparisons, {} rounds)",
                j + 1,
                found.asked.len(),
                search_rounds
            ));
            // The paper's last step: open every bidder's amounts at the
            // clearing level, so each knows what she buys or sells.
            let mut mine: Vec<u64> = rows.iter().map(|r| r.0[j]).collect();
            mine.extend(rows.iter().map(|r| r.1[j]));
            let got = auction::open(
                &mut net,
                "the amounts at the clearing level",
                &mine,
            )?;
            let (buy, sell) = got.split_at(n);
            let nb = buy.iter().filter(|&&q| q > 0).count();
            let ns = sell.iter().filter(|&&q| q > 0).count();
            let (d, s): (u64, u64) = (buy.iter().sum(), sell.iter().sum());
            story.push(format!(
                "  opened      every bidder's amounts at level {}:",
                j + 1
            ));
            if n <= 10 {
                let names = book(o).map(|b| b.0).unwrap_or_default();
                for i in 0..n {
                    let nm = names
                        .get(i)
                        .cloned()
                        .unwrap_or(format!("bidder {}", i + 1));
                    story.push(format!(
                        "              {nm:<8} buys {}, sells {}",
                        buy[i], sell[i]
                    ));
                }
            } else {
                story
                    .push(format!("              {nb} bidders buy, {ns} sell"));
            }
            story.push(format!("              demand {d}, supply {s}"));
        }
    }
    story.push(format!(
        "  counted     {} rounds, {} messages and {} bytes sent",
        net.rounds, net.messages, net.bytes
    ));
    story.push(format!(
        "  time        search {t_s:.3} s; bids in to answer {:.3} s",
        start.elapsed().as_secs_f64()
    ));
    story.push(format!("  finished    with {}", alive(&net)));
    for l in &story {
        println!("{l}");
    }
    Ok(())
}

/// Starts the five processes, stops Chitra's (or whoever's) when she says
/// her laptop dies, and returns what each printed: Malini, the bid box,
/// then the servers.
fn launch(o: &Opts) -> Result<String, String> {
    let (_, _, levels) = book_size(o)?;
    let (_, bids, _) = book(o)?;
    let mut head = String::new();
    head.push_str(&format!(
        "the sugar-beet auction, rebuilt: {} bidders, {levels} price levels\n",
        bids.len()
    ));
    head.push_str(
        "3 servers on 127.0.0.1, ports 7500 to 7502, Malini and the bid box\n",
    );
    let seed = o
        .seed
        .map_or("random from the OS".into(), |s| format!("seed {s}"));
    head.push_str(&format!(
        "pieces on a line, any 2 of 3 finish, Field64, {seed}\n"
    ));
    head.push_str(&format!(
        "a comparison: l = {} bits, a mask {} bits longer\n",
        auction::L,
        auction::KAPPA
    ));
    let mut common: Vec<String> = Vec::new();
    for (flag, v) in [
        ("--bidders", o.bidders.map(|v| v.to_string())),
        ("--levels", o.levels.map(|v| v.to_string())),
        ("--seed", o.seed.map(|v| v.to_string())),
        ("--bids", o.bids.clone()),
    ] {
        if let Some(v) = v {
            common.extend([flag.to_string(), v]);
        }
    }
    if o.log {
        common.push("--log".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let roles = ["malini", "box", "A", "B", "C"];
    let mut kids: Vec<Child> = Vec::new();
    let mut outs: Vec<Arc<Mutex<Vec<String>>>> = Vec::new();
    let start = Instant::now();
    for (k, r) in roles.iter().enumerate() {
        let mut cmd = Command::new(&exe);
        cmd.arg("auction").args(["--me", r]).args(&common);
        if o.kill == Some(k.wrapping_sub(2)) {
            let after = o.dies_after.unwrap_or(6).to_string();
            cmd.args(["--dies-after", &after]);
        }
        match cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
            Ok(mut c) => {
                let lines = Arc::new(Mutex::new(Vec::new()));
                let keep = Arc::clone(&lines);
                let out = c.stdout.take().expect("piped");
                thread::spawn(move || {
                    for l in BufReader::new(out).lines().map_while(Result::ok) {
                        keep.lock().unwrap().push(l);
                    }
                });
                kids.push(c);
                outs.push(lines);
            }
            Err(e) => {
                stop(&mut kids);
                return Err(format!("starting {r}: {e}"));
            }
        }
    }
    let dying = o.kill.map(|k| k + 2);
    let mut killed = false;
    loop {
        let mut done = 0;
        for k in 0..kids.len() {
            if Some(k) == dying && !killed {
                let said =
                    outs[k].lock().unwrap().iter().any(|l| l.contains("dies"));
                if said {
                    let _ = kids[k].kill();
                    let _ = kids[k].wait();
                    killed = true;
                }
            }
            if Some(k) == dying && killed {
                done += 1;
                continue;
            }
            match kids[k].try_wait() {
                Ok(Some(s)) if !s.success() => {
                    let mut err = String::new();
                    if let Some(mut e) = kids[k].stderr.take() {
                        let _ = e.read_to_string(&mut err);
                    }
                    stop(&mut kids);
                    return Err(format!(
                        "{}: {}",
                        roles[k],
                        err.trim().trim_start_matches("huddle: error: ")
                    ));
                }
                Ok(Some(_)) => done += 1,
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if done == kids.len() {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let wall = start.elapsed().as_secs_f64();
    thread::sleep(Duration::from_millis(50)); // the readers' last lines
    let mut text = head;
    for lines in &outs {
        text.push('\n');
        for l in lines.lock().unwrap().iter() {
            text.push_str(l);
            text.push('\n');
        }
    }
    text.push_str(&format!("\nall five processes done in {wall:.3} s\n"));
    // The referee, for the book only: the same bids added up in the
    // clear, which no server ever does.
    let plain = auction::clear_plain(&bids, levels);
    let (d, s) = auction::totals(&bids, levels);
    let at = match plain.level {
        Some(j) => format!("level {}, demand {}, supply {}", j + 1, d[j], s[j]),
        None => "no level".into(),
    };
    let steps: Vec<String> = plain
        .asked
        .iter()
        .map(|(j, y)| format!("{}{}", j + 1, if *y { "+" } else { "-" }))
        .collect();
    text.push_str(&format!("in the clear, the same bids: {at}\n"));
    text.push_str(&format!("  its search: {}\n", steps.join(" ")));
    Ok(text)
}

fn stop(kids: &mut [Child]) {
    for c in kids.iter_mut() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

/// `huddle auction-speed`: the whole auction, five processes, N times
/// with the book's seed; the median of the wall time and of Ananya's
/// search.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(3).max(1);
    let mut whole = Vec::new();
    let mut search = Vec::new();
    let mut bids_in = Vec::new();
    for _ in 0..runs {
        let mut one = o.clone();
        one.seed = Some(o.seed.unwrap_or(20261214));
        let out = launch(&one)?;
        let grab = |key: &str, after: &str| -> f64 {
            out.lines()
                .filter(|l| l.contains(key))
                .find_map(|l| {
                    l.split(after)
                        .nth(1)?
                        .split_whitespace()
                        .next()?
                        .parse()
                        .ok()
                })
                .unwrap_or(f64::NAN)
        };
        whole.push(grab("all five processes done", "done in "));
        search.push(grab("time        search", "search "));
        bids_in.push(grab("              in ", " in "));
    }
    let show = |name: &str, v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        println!(
            "  {name:<26} median {:.3} s (from {:.3} to {:.3})",
            v[v.len() / 2],
            v[0],
            v[v.len() - 1]
        );
    };
    let (_, _, levels) = book_size(&o)?;
    println!(
        "the rebuilt auction, {} bidders, {levels} levels, {runs} runs (seed 20261214)",
        o.bidders.unwrap_or(auction::BIDDERS)
    );
    show("all five processes", &mut whole);
    show("Ananya: bids in", &mut bids_in);
    show("Ananya: the search", &mut search);
    Ok(())
}
