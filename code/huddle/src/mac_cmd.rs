//! The chapter 11 commands: `huddle mac average` (the friends' average with
//! a stamp on every piece, Lalit among them, as processes), `huddle
//! mac-speed` (its cost against chapter 3's plain pieces) and `huddle
//! cut-and-choose` (the cake, counted).
//!
//! Each friend is a process listening on 127.0.0.1, ports 7500 and up
//! (Lalit, the fourth, on 7503), all connected to each other as in chapter
//! 7; Malini, a fifth process, deals the stamped pieces first and leaves.

use crate::field::{Clock, FIELD64};
use crate::friend::average;
use crate::gmw::{MALINI, Mesh, TAG_HELLO, TAG_TRIPLES, TcpMesh};
use crate::mac::{self, Stamped};
use crate::net::Link;
use crate::random::Random;
use crate::share;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Ananya listens on the first port, Lalit on the fourth.
pub const FIRST_PORT: u16 = 7500;
pub const NAMES: [&str; 4] = ["Ananya", "Bhuvan", "Chitra", "Lalit"];
pub const LETTERS: [char; 4] = ['A', 'B', 'C', 'L'];
/// The friend whose process `--cheat` bends: Lalit.
pub const LALIT: usize = 3;

#[derive(Default)]
struct Opts {
    words: Vec<String>,
    me: Option<usize>,
    malini: bool,
    friends: Option<usize>,
    seed: Option<u64>,
    cheat: Option<u64>,
    runs: Option<usize>,
    copies: Option<usize>,
    trials: Option<usize>,
    plain: bool,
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
            "--me" => {
                let v = value("--me")?;
                let k = LETTERS.iter().position(|l| v == l.to_string());
                o.me = Some(k.ok_or(format!("--me {v}: A, B, C or L"))?);
            }
            "--malini" => o.malini = true,
            "--friends" => o.friends = Some(num(&value("--friends")?)?),
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--cheat" => {
                let what = value("--cheat")?;
                if what != "add" {
                    return Err(format!("--cheat {what}: try --cheat add 5"));
                }
                let n: u64 = num(&value("--cheat add")?)?;
                o.cheat = Some(FIELD64.hour(n as u128));
            }
            "--runs" => o.runs = Some(num(&value("--runs")?)?),
            "--copies" => o.copies = Some(num(&value("--copies")?)?),
            "--trials" => o.trials = Some(num(&value("--trials")?)?),
            "--plain" => o.plain = true,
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

/// Friend k tosses seed + k; Malini seed + 10, as in chapter 5.
fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

fn name(k: usize) -> String {
    format!("{} ({})", NAMES[k], LETTERS[k])
}

fn short(h: &[u8]) -> String {
    let s: Vec<String> = h[..4].iter().map(|b| format!("{b:02x}")).collect();
    format!("{}...", s.concat())
}

/// `huddle mac average ...`, or one process of it.
pub fn mac_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    if o.malini {
        return malini(&o);
    }
    if let Some(me) = o.me {
        return friend(&o, me);
    }
    match o.words.first().map(String::as_str) {
        Some("average") => launch_average(&o),
        _ => Err("usage: huddle mac average NUMBER... [--cheat add N] \
                  [--seed S] [--log]"
            .into()),
    }
}

/// What Malini hands friend k: her piece of α, her stamped piece of every
/// friend's mask, and her own mask whole.
fn dealt_bytes(key: u64, masks: &[Stamped], own: u64) -> Vec<u8> {
    let mut b = key.to_be_bytes().to_vec();
    for m in masks {
        b.extend_from_slice(&m.v.to_be_bytes());
        b.extend_from_slice(&m.s.to_be_bytes());
    }
    b.extend_from_slice(&own.to_be_bytes());
    b
}

fn hours(b: &[u8]) -> Vec<u64> {
    b.chunks(8)
        .map(|c| u64::from_be_bytes(c.try_into().expect("8 bytes")))
        .collect()
}

/// Malini's dealing for a sum of n numbers: α, the masks, and each
/// friend's message.
pub fn deal_for_sum(n: usize, c: &mut Random) -> (u64, Vec<u64>, Vec<Vec<u8>>) {
    let f = FIELD64;
    let (alpha, key) = mac::deal_key(&f, n, c);
    let r: Vec<u64> = (0..n).map(|_| c.below(f.hours())).collect();
    let masks: Vec<Vec<Stamped>> =
        r.iter().map(|&m| mac::stamp(&f, m, alpha, n, c)).collect();
    let each = (0..n)
        .map(|k| {
            let mine: Vec<Stamped> = masks.iter().map(|m| m[k]).collect();
            dealt_bytes(key[k], &mine, r[k])
        })
        .collect();
    (alpha, r, each)
}

/// Malini's process: the stamp key α in pieces, and for each friend a random
/// mask r, stamped, in pieces for everyone and whole for its owner.
fn malini(o: &Opts) -> Result<(), String> {
    let n = o.friends.ok_or("Malini needs --friends")?;
    let (alpha, r, each) = deal_for_sum(n, &mut coins(o, 10));
    let mut bytes = 0;
    for (k, dealt) in each.iter().enumerate() {
        let mut l = Link::connect(FIRST_PORT + k as u16)
            .map_err(|e| format!("Malini: {e}"))?;
        l.send(TAG_HELLO, "hello", &[MALINI])?;
        l.send(TAG_TRIPLES, "stamped pieces", dealt)?;
        bytes += l.sent;
    }
    println!("Malini, the pretend dealer, the day before");
    println!("  stamp key   α = {alpha}");
    for (k, m) in r.iter().enumerate() {
        let head = if k == 0 { "masks" } else { "" };
        println!("  {head:<11} r = {m} for {}", NAMES[k]);
    }
    println!("  dealt       to each friend: her piece of α, a stamped");
    println!("              piece of every friend's mask, her own mask");
    println!("  sent        {n} messages, {bytes} bytes in all");
    println!("  has seen    α and the masks; nothing from the friends");
    Ok(())
}

/// One friend's process: the stamped sum, in four rounds.
fn friend(o: &Opts, me: usize) -> Result<(), String> {
    let n = o.friends.ok_or("--me needs --friends")?;
    if !(2..=4).contains(&n) || me >= n {
        return Err(format!("--friends {n}: no friend {}", LETTERS[me]));
    }
    let [ref x] = o.words[..] else {
        return Err("--me takes exactly one number: her own".into());
    };
    let x: u64 = num(x)?;
    let cheat = if me == LALIT { o.cheat } else { None };
    let mut mesh = TcpMesh::connect(me, n, FIRST_PORT, !o.plain, o.log)
        .map_err(|e| format!("{}: {e}", name(me)))?;
    if o.plain {
        let ev = plain_evening(&mut mesh, me, n, x, &mut coins(o, me as u64))
            .map_err(|e| format!("{}: {e}", name(me)))?;
        for line in ev {
            println!("{line}");
        }
        return Ok(());
    }
    let from_malini =
        mesh.from_malini.take().ok_or("no message from Malini")?;
    let ev = sum_evening(
        &mut mesh,
        &FIELD64,
        me,
        n,
        x,
        &from_malini,
        cheat,
        &mut coins(o, me as u64),
    )
    .map_err(|e| format!("{}: {e}", name(me)))?;
    for line in ev.story {
        println!("{line}");
    }
    Ok(())
}

/// Chapter 3's evening, for comparison, on the same standing connections:
/// her number in n pieces, one to each friend (round 1); her total read
/// out (round 2). No Malini, no stamps, no check.
pub fn plain_evening<M: Mesh>(
    mesh: &mut M,
    me: usize,
    n: usize,
    x: u64,
    coins: &mut Random,
) -> Result<Vec<String>, String> {
    let f = FIELD64;
    let pieces = share::split(&f, x, n, coins).map_err(|e| e.to_string())?;
    let t0 = Instant::now();
    let b0 = mesh.bytes_sent();
    let out: Vec<Vec<u8>> =
        pieces.iter().map(|p| p.to_be_bytes().to_vec()).collect();
    let mut got = mesh.round("pieces", &out)?;
    got[me] = out[me].clone();
    let total =
        share::add_up(&f, &got.iter().map(|b| hours(b)[0]).collect::<Vec<_>>());
    let totals = exchange(mesh, "totals", n, me, &total.to_be_bytes())?;
    let sum = share::add_up(
        &f,
        &totals.iter().map(|b| hours(b)[0]).collect::<Vec<_>>(),
    );
    let bytes = mesh.bytes_sent() - b0;
    let mut story = vec![format!(
        "{} on 127.0.0.1:{}",
        name(me),
        FIRST_PORT + me as u16
    )];
    story.push(format!("  own number  {x}"));
    story.push(format!("  sum         {sum}, no check"));
    story.push(format!("  average     {}", average(sum as i64, n)));
    story.push(format!(
        "  counted     2 rounds, {} messages sent, {bytes} bytes",
        2 * (n - 1)
    ));
    story.push(format!(
        "  time        {:.4} s, round 1 to the end",
        t0.elapsed().as_secs_f64()
    ));
    Ok(story)
}

/// What one friend's evening came to.
pub struct SumEvening {
    pub story: Vec<String>,
    /// The opened sum, as read out (bent or not).
    pub opened: u64,
    /// The check pieces added up: 0 when every piece was right.
    pub check: u64,
    /// The sum, only if the seals and the stamps passed.
    pub answer: Option<u64>,
    pub bytes: u64,
}

/// One friend's side of the stamped sum. Round 1: she reads out her
/// number minus her mask (a pad), and every friend turns each pad into
/// stamped pieces of its owner's number. Round 2: she reads out her piece
/// of the sum. Rounds 3 and 4: she seals her check piece, then shows it.
/// `cheat` adds to the piece she reads out in round 2 (Lalit's bend).
#[allow(clippy::too_many_arguments)]
pub fn sum_evening<M: Mesh>(
    mesh: &mut M,
    f: &Clock,
    me: usize,
    n: usize,
    x: u64,
    from_malini: &[u8],
    cheat: Option<u64>,
    coins: &mut Random,
) -> Result<SumEvening, String> {
    if from_malini.len() != 8 + 16 * n + 8 {
        return Err(format!("{} bytes from Malini", from_malini.len()));
    }
    let h = hours(from_malini);
    let key = h[0];
    let masks: Vec<Stamped> = (0..n)
        .map(|j| Stamped {
            v: h[1 + 2 * j],
            s: h[2 + 2 * j],
        })
        .collect();
    let r = h[1 + 2 * n];
    if x >= f.hours() {
        return Err(format!("{x} does not fit on the clock"));
    }
    let (him, his) = if me == LALIT {
        ("his", "his")
    } else {
        ("her", "hers")
    };
    let mut story = vec![format!(
        "{} on 127.0.0.1:{}",
        name(me),
        FIRST_PORT + me as u16
    )];
    story.push(format!("  own number  {x}"));
    story.push(format!("  from Malini key piece {key}"));
    story.push(format!("              mask r    {r}, {his}"));
    story.push("              a stamped piece of every friend's mask".into());
    let t0 = Instant::now();
    let b0 = mesh.bytes_sent();

    // Round 1: the pad x - r, read out to everyone.
    let pad = f.sub(x, r);
    story.push(format!("  round 1     reads out {x} - r = {pad}"));
    let pads = exchange(mesh, "pads", n, me, &pad.to_be_bytes())?;
    let pads: Vec<u64> = pads.iter().map(|b| hours(b)[0]).collect();
    let mut head = "  hears     ";
    for (j, p) in pads.iter().enumerate().filter(|&(j, _)| j != me) {
        story.push(format!("{head}  {} {p}", LETTERS[j]));
        head = "            ";
    }
    // Owner j's number in stamped pieces: her mask's, moved by her pad.
    let mut sum = Stamped::default();
    for j in 0..n {
        let xj = mac::add_public(f, me == 0, key, masks[j], pads[j]);
        sum = mac::add(f, sum, xj);
    }
    story.push(format!("  sum         piece {}", sum.v));
    story.push(format!("              stamp piece {}", sum.s));

    // Round 2: her piece of the sum, read out.
    let mut said = sum.v;
    if let Some(d) = cheat {
        said = f.add(sum.v, d);
        story.push(format!("  round 2     reads out {} + {d}", sum.v));
        story.push(format!("              = {said}: bends the recipe"));
    } else {
        story.push(format!("  round 2     reads out {said}"));
    }
    let pieces =
        exchange(mesh, "pieces of the sum", n, me, &said.to_be_bytes())?;
    let pieces: Vec<u64> = pieces.iter().map(|b| hours(b)[0]).collect();
    let opened = share::add_up(f, &pieces);
    story.push(format!("  opened      sum = {opened}"));

    // Round 3: the check piece, sealed.
    let check = mac::check_piece(f, sum, key, opened);
    let salt = mac::salt(coins);
    let seal = mac::seal(check, &salt);
    story.push(format!("  round 3     check piece {check}"));
    story.push(format!("              sends its seal {}", short(&seal)));
    let seals = exchange(mesh, "seals", n, me, &seal)?;

    // Round 4: the check piece and its 16 bytes, shown.
    let mut shown = check.to_be_bytes().to_vec();
    shown.extend_from_slice(&salt);
    story.push(format!("  round 4     shows {him} check piece"));
    let showns = exchange(mesh, "check pieces", n, me, &shown)?;
    let mut checks = Vec::new();
    let mut broken = Vec::new();
    for (j, s) in showns.iter().enumerate() {
        if s.len() != 24 {
            return Err(format!("{} bytes of check piece", s.len()));
        }
        let c = hours(&s[..8])[0];
        let salt: [u8; 16] = s[8..].try_into().expect("16 bytes");
        if mac::seal(c, &salt)[..] != seals[j][..] {
            broken.push(LETTERS[j].to_string());
        }
        checks.push(c);
    }
    let mut head = "  checks    ";
    for (j, c) in checks.iter().enumerate() {
        story.push(format!("{head}  {} {c}", LETTERS[j]));
        head = "            ";
    }
    let total = share::add_up(f, &checks);
    let bytes = mesh.bytes_sent() - b0;
    let seconds = t0.elapsed().as_secs_f64();
    let answer = if !broken.is_empty() {
        story.push(format!(
            "              the seal of {} does not match",
            broken.join(", ")
        ));
        None
    } else if total != 0 {
        story.push(
            "              seals match; the check pieces add up to".into(),
        );
        story.push(format!("              {total}, not 0"));
        None
    } else {
        story.push(
            "              seals match; the check pieces add up to 0".into(),
        );
        Some(opened)
    };
    match answer {
        Some(s) => {
            let avg = i64::try_from(s).map(|s| average(s, n));
            let avg = avg.unwrap_or_else(|_| format!("{s} on the clock"));
            story.push(format!("  average     {avg}"));
        }
        None => {
            story.push(
                "  stopped     someone bent the recipe; the stamps".into(),
            );
            story.push("              cannot say who. No average.".into());
        }
    }
    let msgs = 4 * (n - 1);
    story.push(format!(
        "  counted     4 rounds, {msgs} messages sent, {bytes} bytes"
    ));
    story.push(format!("  time        {seconds:.4} s, round 1 to the end"));
    Ok(SumEvening {
        story,
        opened,
        check: total,
        answer,
        bytes,
    })
}

/// One round: the same bytes to every other friend; returns what each
/// friend said, her own included, in party order.
fn exchange<M: Mesh>(
    mesh: &mut M,
    what: &str,
    n: usize,
    me: usize,
    mine: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let out = vec![mine.to_vec(); n];
    let mut got = mesh.round(what, &out)?;
    got[me] = mine.to_vec();
    Ok(got)
}

fn launch_average(o: &Opts) -> Result<(), String> {
    let numbers = &o.words[1..];
    let n = numbers.len();
    if !(2..=4).contains(&n) {
        return Err("give 2 to 4 numbers: Ananya, Bhuvan, Chitra, Lalit".into());
    }
    if o.cheat.is_some() && n < 4 {
        return Err("--cheat bends Lalit's process: give four numbers".into());
    }
    let last = FIRST_PORT + n as u16 - 1;
    if o.plain && o.cheat.is_some() {
        return Err("--plain has nothing to bend: no stamps".into());
    }
    let malini = if o.plain { "" } else { ", and Malini" };
    println!("{n} friends on 127.0.0.1, ports {FIRST_PORT} to {last}{malini}");
    let seed = match o.seed {
        Some(s) => format!("seed {s}"),
        None => "random from the OS".into(),
    };
    if o.plain {
        println!("chapter 3's pieces, no stamps, on Field64, {seed}");
    } else {
        println!("a sum with a stamp on every piece, on Field64, {seed}");
    }
    if let Some(d) = o.cheat {
        println!("Lalit's process bends the recipe: adds {d} to the piece he");
        println!("reads out");
    }
    println!();
    let mut rest: Vec<String> = vec!["--friends".into(), n.to_string()];
    if let Some(s) = o.seed {
        rest.extend(["--seed".into(), s.to_string()]);
    }
    if o.log {
        rest.push("--log".into());
    }
    if o.plain {
        rest.push("--plain".into());
    }
    let mut jobs: Vec<Vec<String>> = Vec::new();
    for (k, x) in numbers.iter().enumerate() {
        let mut j = vec!["--me".into(), LETTERS[k].to_string(), x.clone()];
        j.extend(rest.clone());
        if k == LALIT
            && let Some(d) = o.cheat
        {
            j.extend(["--cheat".into(), "add".into(), d.to_string()]);
        }
        jobs.push(j);
    }
    if !o.plain {
        let mut malini = vec!["--malini".to_string()];
        malini.extend(rest.clone());
        jobs.push(malini);
    }
    let outs = launch("mac", &jobs)?;
    if !o.plain {
        print!("{}", outs[n]);
    }
    for (k, out) in outs[..n].iter().enumerate() {
        if k > 0 || !o.plain {
            println!();
        }
        print!("{out}");
    }
    if outs[..n].iter().any(|s| s.contains("  stopped")) {
        return Err("the check failed: the friends stopped without an \
                    answer"
            .into());
    }
    Ok(())
}

/// Starts one `huddle WHAT ...` process per job, waits for all, and
/// returns what each printed. If one fails, the others are stopped.
pub(crate) fn launch(
    what: &str,
    jobs: &[Vec<String>],
) -> Result<Vec<String>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut kids: Vec<Child> = Vec::new();
    for (k, job) in jobs.iter().enumerate() {
        let child = Command::new(&exe)
            .arg(what)
            .args(job)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match child {
            Ok(c) => kids.push(c),
            Err(e) => {
                stop(&mut kids);
                return Err(format!("starting process {k}: {e}"));
            }
        }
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
                    stop(&mut kids);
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
        thread::sleep(Duration::from_millis(2));
    }
    Ok(readers
        .into_iter()
        .map(|r| r.join().unwrap_or_default())
        .collect())
}

fn stop(kids: &mut [Child]) {
    for c in kids.iter_mut() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

/// `huddle mac-speed`: chapter 3's plain pieces against the stamped sum,
/// four friends each, every run a whole command (processes started and
/// stopped), timed on this machine.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(11);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let salaries = ["97", "89", "88", "94"];
    let mut plain = vec!["pieces"];
    plain.extend(salaries);
    plain.extend(["--seed", "20261211"]);
    let mut same = vec!["mac", "average"];
    same.extend(salaries);
    same.extend(["--seed", "20261211", "--plain"]);
    let mut stamped = vec!["mac", "average"];
    stamped.extend(salaries);
    stamped.extend(["--seed", "20261211"]);
    println!("The friends' sum, four processes, {runs} runs each");
    let rows = [
        ("chapter 3's huddle pieces", plain),
        ("the same, mac's connections", same),
        ("stamped, with Malini", stamped),
    ];
    for (label, args) in rows {
        let mut t = Vec::new();
        for _ in 0..runs {
            let start = Instant::now();
            let s = Command::new(&exe)
                .args(&args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| e.to_string())?;
            if !s.success() {
                return Err(format!("{label}: a run failed"));
            }
            t.push(start.elapsed().as_secs_f64());
        }
        t.sort_by(f64::total_cmp);
        println!(
            "  {label:<28} median {:.4} s (from {:.4} to {:.4})",
            t[t.len() / 2],
            t[0],
            t[t.len() - 1]
        );
    }
    // The same two evenings in one process, the friends as threads, so
    // that starting processes and connecting do not hide the work.
    let local = runs * 100;
    println!("The same sums in one process, 4 threads, {local} runs each");
    for stamped in [false, true] {
        let mut t = Vec::new();
        for r in 0..local {
            let mut c = Random::Seeded(r as u64);
            let (_, _, each) = deal_for_sum(4, &mut c);
            let start = Instant::now();
            let hs: Vec<_> = crate::gmw::local_meshes(4)
                .into_iter()
                .zip(each)
                .enumerate()
                .map(|(k, (mut m, dealt))| {
                    let x = [97, 89, 88, 94][k];
                    thread::spawn(move || {
                        let mut c = Random::Seeded(k as u64);
                        if stamped {
                            sum_evening(
                                &mut m, &FIELD64, k, 4, x, &dealt, None, &mut c,
                            )
                            .map(|e| e.answer)
                        } else {
                            plain_evening(&mut m, k, 4, x, &mut c)
                                .map(|_| Some(368))
                        }
                    })
                })
                .collect();
            for h in hs {
                let a = h.join().map_err(|_| "a thread failed")??;
                if a != Some(368) {
                    return Err("a local sum went wrong".into());
                }
            }
            t.push(start.elapsed().as_secs_f64());
        }
        t.sort_by(f64::total_cmp);
        let label = if stamped { "stamped" } else { "plain pieces" };
        println!(
            "  {label:<28} median {:.1} µs (from {:.1} to {:.1})",
            t[t.len() / 2] * 1e6,
            t[0] * 1e6,
            t[t.len() - 1] * 1e6
        );
    }
    Ok(())
}

/// `huddle cut-and-choose`: one trial shown in full, then many counted.
pub fn cut_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let k = o.copies.unwrap_or(4);
    let trials = o.trials.unwrap_or(1000);
    if !(2..=40).contains(&k) {
        return Err("--copies: 2 to 40".into());
    }
    let mut c = coins(&o, 0);
    for line in crate::cut::one_trial(k, 97, 89, &mut c)? {
        println!("{line}");
    }
    println!();
    let (caught, survived) = crate::cut::count(k, trials, &mut c)?;
    println!("{trials} trials, {k} copies each, one of them bent");
    println!(
        "  Bhuvan keeps one copy at random and opens the other {}",
        k - 1
    );
    println!("  caught      {caught}");
    println!("  survived    {survived}");
    println!(
        "  expected    1 in {k}: about {:.0} of {trials}",
        trials as f64 / k as f64
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gmw::local_meshes;

    /// The stamped sum with the friends as threads; Lalit bends by `cheat`.
    fn at_one_table(
        xs: &[u64],
        cheat: Option<u64>,
        seed: u64,
    ) -> (u64, Vec<SumEvening>) {
        let n = xs.len();
        let (alpha, _, each) = deal_for_sum(n, &mut Random::Seeded(seed + 10));
        let hs: Vec<_> = local_meshes(n)
            .into_iter()
            .zip(each)
            .enumerate()
            .map(|(k, (mut m, dealt))| {
                let (x, bend) = (xs[k], if k == LALIT { cheat } else { None });
                thread::spawn(move || {
                    let mut c = Random::Seeded(seed + k as u64);
                    sum_evening(&mut m, &FIELD64, k, n, x, &dealt, bend, &mut c)
                        .unwrap()
                })
            })
            .collect();
        (alpha, hs.into_iter().map(|h| h.join().unwrap()).collect())
    }

    #[test]
    fn the_stamped_sum_is_right() {
        let (_, evs) = at_one_table(&[97, 89, 88, 94], None, 20261211);
        for e in &evs {
            assert_eq!((e.opened, e.check, e.answer), (368, 0, Some(368)));
            // To 3 friends, 4 rounds: 8 + 8 + 32 + 24 bytes (over TCP,
            // each message also carries 5 bytes of length and tag).
            assert_eq!(e.bytes, 3 * (8 + 8 + 32 + 24));
        }
    }

    #[test]
    fn leos_plus_five_stops_everyone() {
        let (alpha, evs) = at_one_table(&[97, 89, 88, 94], Some(5), 20261211);
        let f = FIELD64;
        for e in &evs {
            assert_eq!(e.opened, 373);
            // The check pieces add up to α × (368 - 373) = -5α.
            assert_eq!(e.check, f.sub(0, f.mul(5, alpha)));
            assert_eq!(e.answer, None);
        }
    }

    #[test]
    fn every_bent_sum_is_caught_and_every_right_one_passes() {
        let f = FIELD64;
        let mut coins = Random::Seeded(99);
        for t in 0..200 {
            let xs: Vec<u64> = (0..4).map(|_| coins.below(1000)).collect();
            let want = share::add_up(&f, &xs);
            let delta = 1 + coins.below(f.hours() - 1);
            let (_, right) = at_one_table(&xs, None, 1000 + t);
            assert!(right.iter().all(|e| e.answer == Some(want)));
            let (_, bent) = at_one_table(&xs, Some(delta), 1000 + t);
            assert!(bent.iter().all(|e| e.answer.is_none()));
        }
    }
}
