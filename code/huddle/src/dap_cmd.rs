//! The chapter 15 commands: `huddle dap` (three hospitals' month, with a
//! Client per hospital, a Leader, a Helper and a Collector, each its own
//! process on 127.0.0.1) and `huddle dap-speed` (one report's costs, in
//! one process).
//!
//! The run. Dr Seema, the Collector, makes her key pair and gives its
//! public half to both servers when the tasks are set up. Ananya's server
//! is the Leader (port 7500), Chitra's the Helper (7502). Each hospital's
//! reporting system is a Client: it asks each server for its public key,
//! makes one report per patient per task, sealing one share to each
//! server, and uploads them all to the Leader. The Leader then runs one
//! aggregation job per task with the Helper. Last, Dr Seema asks the
//! Leader for batches, and the Leader asks the Helper for its aggregate
//! share, sealed to her.

use crate::dap::{
    self, Aggregator, Collection, HELPER, HpkeConfig, Interval, LEADER, Report,
    Task,
};
use crate::hpke::KeyPair;
use crate::json::hex;
use crate::net::{Link, PATIENCE};
use crate::prio3::Kind;
use crate::prio3_cmd::random_bytes;
use crate::random::Random;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// The hospitals: city, patients this month, and how many in 100 of
/// them the synthetic data makes diabetic.
pub const HOSPITALS: [(&str, usize, u64); 3] = [
    ("Pune", 418, 18),
    ("Chennai", 563, 22),
    ("Hyderabad", 291, 15),
];
/// The servers: who runs it, the party letter, the port.
pub const LEADER_AT: (&str, char, u16) = ("Ananya", 'A', 7500);
pub const HELPER_AT: (&str, char, u16) = ("Chitra", 'C', 7502);
/// November 2026: day 20,758 since 1 January 1970, 30 days.
pub const NOVEMBER: Interval = Interval {
    start: 20_758,
    days: 30,
};
const MIN_BATCH: u64 = 100;

// What each message carries (one-byte tags).
const TAG_CONFIG_REQ: u8 = 70; // a Client asks for a server's public key
const TAG_CONFIG: u8 = 71; // the server's HpkeConfig
const TAG_UPLOAD: u8 = 72; // a Client's reports for one task
const TAG_UPLOADED: u8 = 73; // the Leader: how many it took
const TAG_DONE: u8 = 74; // a Client has sent everything
const TAG_HELLO: u8 = 75; // the Leader to the Helper: the verify key
const TAG_JOB: u8 = 76; // an aggregation job: task, reports, shares
const TAG_JOB_REPLY: u8 = 77; // the Helper's verdicts
const TAG_COLLECT: u8 = 78; // the Collector's question: task, batch
const TAG_AGG_REQ: u8 = 79; // the Leader asks for the Helper's share
const TAG_AGG_SHARE: u8 = 80; // the Helper's sealed share, or a refusal
const TAG_COLLECTION: u8 = 81; // the answer to the Collector, or a refusal
const TAG_BYE: u8 = 82; // no more questions

/// The two tasks the hospitals agreed with Dr Seema.
pub fn tasks(min_batch: u64) -> [Task; 2] {
    [
        Task::new(
            "diabetes diagnosed, three hospitals",
            Kind::Count,
            min_batch,
        ),
        Task::new(
            "fasting blood sugar mg/dL, three hospitals",
            Kind::Sum { max: 511 },
            min_batch,
        ),
    ]
}

const TASK_NAMES: [&str; 2] = ["diabetes", "sugar"];

/// One synthetic patient visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patient {
    /// The day in November, 1 to 30.
    pub day: u64,
    pub age: u64,
    pub diabetic: bool,
    /// Fasting blood sugar, mg/dL.
    pub sugar: u64,
}

/// The seed of the book's synthetic November: the same patients in every
/// run. `--seed` fixes the rest (keys and coins); without it they come
/// from the OS.
pub const MONTH: u64 = 20261215;

/// Hospital `k`'s month of patients, from the seed. byhand.py rebuilds
/// the same patients with its own copy of the recipe.
pub fn patients(seed: u64, k: usize) -> Vec<Patient> {
    let (_, n, rate) = HOSPITALS[k];
    let mut r = Random::Seeded(seed + 1000 * (k as u64 + 1));
    (0..n)
        .map(|_| {
            let day = r.between(1, 30) as u64;
            let age = r.between(18, 90) as u64;
            let diabetic = r.below(100) < rate;
            let sugar = if diabetic {
                r.between(130, 280)
            } else {
                r.between(70, 125)
            } as u64;
            Patient {
                day,
                age,
                diabetic,
                sugar,
            }
        })
        .collect()
}

#[derive(Default)]
struct Opts {
    seed: Option<u64>,
    min_batch: Option<u64>,
    role: Option<String>,
    hospital: Option<String>,
    collector: Option<String>,
    clients: Option<usize>,
    lalit: bool,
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
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--min-batch" => o.min_batch = Some(num(&value("--min-batch")?)?),
            "--role" => o.role = Some(value("--role")?),
            "--hospital" => o.hospital = Some(value("--hospital")?),
            "--collector" => o.collector = Some(value("--collector")?),
            "--clients" => o.clients = Some(num(&value("--clients")?)?),
            "--lalit" => o.lalit = true,
            "--runs" => o.runs = Some(num(&value("--runs")?)?),
            _ => return Err(format!("huddle dap: what is {a}?")),
        }
    }
    Ok(o)
}

fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

fn day_name(d: u64) -> String {
    format!("{} November 2026", d - NOVEMBER.start + 1)
}

fn batch_name(q: Interval) -> String {
    if q.days == 1 {
        day_name(q.start)
    } else {
        let end = q.start + q.days - 1;
        format!("{} to {}", q.start - NOVEMBER.start + 1, day_name(end))
    }
}

/// `huddle dap [--seed S] [--min-batch N] [--lalit]`
pub fn dap_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    match o.role.as_deref() {
        None => launch(&o),
        Some("leader") => leader(&o),
        Some("helper") => helper(&o),
        Some("client") => client(&o),
        Some("collector") => collector(&o),
        Some(r) => {
            Err(format!("--role {r}: leader, helper, client, collector"))
        }
    }
}

// ---- the launcher ----

fn spawn(args: &[String], stdin: bool) -> Result<Child, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Command::new(exe)
        .arg("dap")
        .args(args)
        .stdin(if stdin { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("starting a process: {e}"))
}

/// Waits for a process; its output, or its error message.
fn finish(slot: &mut Option<Child>) -> Result<String, String> {
    let mut c = slot.take().ok_or("a process finished twice")?;
    let mut out = String::new();
    if let Some(mut s) = c.stdout.take() {
        let _ = s.read_to_string(&mut out);
    }
    let status = c.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        let mut err = String::new();
        if let Some(mut e) = c.stderr.take() {
            let _ = e.read_to_string(&mut err);
        }
        return Err(err.trim().trim_start_matches("huddle: error: ").into());
    }
    Ok(out)
}

fn launch(o: &Opts) -> Result<(), String> {
    let min = o.min_batch.unwrap_or(MIN_BATCH);
    let mut common: Vec<String> = vec!["--min-batch".into(), min.to_string()];
    if let Some(s) = o.seed {
        common.extend(["--seed".into(), s.to_string()]);
    }
    let n_clients = HOSPITALS.len() + usize::from(o.lalit);
    println!("Three hospitals, one month, DAP-shaped, on 127.0.0.1");
    println!(
        "roles from draft-ietf-ppm-dap-21, Prio3 from draft-irtf-cfrg-vdaf-22"
    );
    println!(
        "the patients: synthetic, seed {MONTH}; keys and coins: {}",
        match o.seed {
            Some(s) => format!("seed {s}"),
            None => "random from the OS".into(),
        }
    );
    println!(
        "Ananya's server is the Leader ({}), Chitra's the Helper ({})",
        LEADER_AT.2, HELPER_AT.2
    );
    for (t, name) in tasks(min).iter().zip(TASK_NAMES) {
        let what = match t.kind {
            Kind::Sum { max } => format!("Prio3Sum, 0 to {max}"),
            k => k.name().to_string(),
        };
        println!(
            "task {name:<9}{what}, at least {} reports a batch",
            t.min_batch_size
        );
    }
    println!();

    // The Collector first: her public key goes to both servers with the
    // tasks; her private key never leaves her process.
    // Every process is in `kids` until it has finished, so that an error
    // anywhere stops all of them (none is left listening or retrying).
    let mut kids: Vec<Option<Child>> = Vec::new();
    let result = (|| {
        let mut col = spawn(
            &[&["--role".into(), "collector".into()], &common[..]].concat(),
            true,
        )?;
        let mut first = String::new();
        let mut lines = BufReader::new(col.stdout.take().expect("piped"));
        let mut go = col.stdin.take().expect("piped");
        kids.push(Some(col));
        lines.read_line(&mut first).map_err(|e| e.to_string())?;
        let public = first
            .trim()
            .strip_prefix("public ")
            .ok_or("the Collector did not give her public key")?
            .to_string();
        println!("Dr Seema, the Collector");
        println!(
            "  public key  {}... (32 bytes), given to both servers",
            &public[..16]
        );
        println!();
        for role in ["leader", "helper"] {
            let mut a = vec!["--role".into(), role.into()];
            a.extend(["--collector".into(), public.clone()]);
            a.extend(["--clients".into(), n_clients.to_string()]);
            a.extend(common.clone());
            kids.push(Some(spawn(&a, false)?));
        }
        let mut senders: Vec<&str> = HOSPITALS.iter().map(|h| h.0).collect();
        if o.lalit {
            senders.push("lalit");
        }
        for name in senders {
            let mut a = vec!["--role".into(), "client".into()];
            let h = name.to_string();
            a.extend(["--hospital".into(), h]);
            a.extend(common.clone());
            kids.push(Some(spawn(&a, false)?));
        }
        println!("The Clients");
        for kid in kids.iter_mut().skip(3) {
            print!("{}", finish(kid)?);
        }
        // Everything is uploaded: Dr Seema may ask.
        go.write_all(b"go\n").map_err(|e| e.to_string())?;
        drop(go);
        let mut rest = String::new();
        let _ = lines.read_to_string(&mut rest);
        // The servers' errors first: a Collector cut off mid-question
        // says less about what went wrong than the server that stopped.
        let seema = finish(&mut kids[0]);
        let leader = finish(&mut kids[1]);
        let helper = finish(&mut kids[2]);
        let (seema, leader, helper) = match (seema, leader, helper) {
            (Ok(s), Ok(l), Ok(h)) => (s, l, h),
            (s, l, h) => {
                let e = |r: Result<String, String>| r.err().unwrap_or_default();
                return Err(format!(
                    "the Leader: {}; the Helper: {}; the Collector: {}",
                    e(l),
                    e(h),
                    e(s)
                ));
            }
        };
        println!();
        print!("{leader}");
        println!();
        print!("{helper}");
        println!();
        print!("{rest}{seema}");
        Ok::<(), String>(())
    })();
    for c in kids.iter_mut().flatten() {
        let _ = c.kill();
        let _ = c.wait();
    }
    result?;

    // The same patients, added up in the clear: the launcher's check.
    let all: Vec<Patient> = (0..HOSPITALS.len())
        .flat_map(|k| patients(MONTH, k))
        .collect();
    let n = all.len() as u64;
    let ill = all.iter().filter(|p| p.diabetic).count();
    let sugar: u64 = all.iter().map(|p| p.sugar).sum();
    let day30 = all.iter().filter(|p| p.day == 30).count();
    println!();
    println!(
        "in the clear, the same patients: {n}, {ill} with diabetes,\n  \
         sugar {sugar}, {day30} on 30 November"
    );
    Ok(())
}

// ---- a Client ----

fn ask_config(link: &mut Link) -> Result<HpkeConfig, String> {
    link.send(TAG_CONFIG_REQ, "a key request", &[])?;
    HpkeConfig::decode(&link.receive(TAG_CONFIG, "a public key")?)
}

fn client(o: &Opts) -> Result<(), String> {
    let name = o.hospital.clone().ok_or("--hospital")?;
    let min = o.min_batch.unwrap_or(MIN_BATCH);
    let tasks = tasks(min);
    let lalit = name == "lalit";
    let k = HOSPITALS.iter().position(|h| h.0 == name);

    let mut c = coins(o, 10 + k.unwrap_or(9) as u64);
    // Each server's public key, from the server itself (4.4.1).
    let mut leader = Link::connect(LEADER_AT.2)?;
    let lc = ask_config(&mut leader)?;
    let hc = ask_config(&mut Link::connect(HELPER_AT.2)?)?;
    let mut story = Vec::new();
    let mut sizes = Vec::new();
    let mut total = 0;
    let mut sent = 0;
    let t0 = Instant::now();
    for (j, t) in tasks.iter().enumerate() {
        let mut reports: Vec<Report> = Vec::new();
        if lalit {
            if j == 1 {
                continue;
            }
            // Lalit's script: a diabetic patient on 12 November, with 1
            // added to the Leader's piece so that she counts twice.
            let rand = random_bytes(&mut c, dap::report_rand_size(t));
            let day = NOVEMBER.start + 11;
            let rep =
                dap::make_report(t, &lc, &hc, 1, day * dap::DAY, &rand, true)?;
            story.push(
                "  Lalit's     1 diabetes report, 12 November, 1 added to \
                 the Leader's piece"
                    .to_string(),
            );
            story.push(format!("              report id {}", hex(&rep.id)));
            reports.push(rep);
        } else {
            for p in patients(MONTH, k.ok_or("--hospital: a city")?) {
                let m = if j == 0 {
                    u128::from(p.diabetic)
                } else {
                    u128::from(p.sugar)
                };
                let day = NOVEMBER.start + p.day - 1;
                let rand = random_bytes(&mut c, dap::report_rand_size(t));
                reports.push(dap::make_report(
                    t,
                    &lc,
                    &hc,
                    m,
                    day * dap::DAY,
                    &rand,
                    false,
                )?);
            }
        }
        sizes.push(reports[0].encode().len());
        total += reports.len();
        let body = dap::encode_upload(t, &reports);
        sent += body.len() + 5;
        leader.send(TAG_UPLOAD, "an upload", &body)?;
        leader.receive(TAG_UPLOADED, "the Leader's receipt")?;
    }
    let made = t0.elapsed().as_secs_f64();
    leader.send(TAG_DONE, "done", &[])?;
    if !lalit {
        let n = total / 2;
        println!("  {name:<11} {n} patients: {total} reports, 2 tasks");
        println!(
            "              asked the Leader and the Helper for their keys"
        );
        println!(
            "              a report is {} bytes (diabetes), {} (sugar)",
            sizes[0], sizes[1]
        );
        println!(
            "              uploaded {} bytes to the Leader in {:.0} ms",
            sent as u64,
            made * 1e3
        );
    } else {
        println!("{}", story.join("\n"));
    }
    Ok(())
}

// ---- the servers ----

struct Server {
    aggs: Vec<Aggregator>,
    story: Vec<String>,
}

/// A server's key pair, made once when it starts.
fn server_keys(o: &Opts, role: u8) -> KeyPair {
    KeyPair::derive(&random_bytes(&mut coins(o, role as u64), 32))
}

fn server_setup(
    o: &Opts,
    role: u8,
    keys: KeyPair,
    verify: &[u8],
) -> Result<Server, String> {
    let min = o.min_batch.unwrap_or(MIN_BATCH);
    let col = o.collector.as_deref().ok_or("--collector")?;
    let col: [u8; 32] = crate::json::unhex(col)?
        .try_into()
        .map_err(|_| "--collector: 32 bytes in hex")?;
    let aggs = tasks(min)
        .into_iter()
        .map(|t| Aggregator::new(role, t, keys.clone(), verify, col))
        .collect();
    Ok(Server {
        aggs,
        story: Vec::new(),
    })
}

fn listen(port: u16) -> Result<TcpListener, String> {
    let l = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("listening on port {port}: {e}"))?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(l)
}

fn accept(l: &TcpListener, who: &str) -> Result<Link, String> {
    let start = Instant::now();
    loop {
        match l.accept() {
            Ok((s, _)) => return Link::over(s),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if start.elapsed() > PATIENCE * 6 {
                    return Err(format!("{who}: nobody came"));
                }
                thread::sleep(Duration::from_millis(2));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

fn leader(o: &Opts) -> Result<(), String> {
    let n_clients = o.clients.ok_or("--clients")?;
    let verify = random_bytes(&mut coins(o, 4), 32);
    let mut s = server_setup(o, LEADER, server_keys(o, LEADER), &verify)?;
    let (who, letter, port) = LEADER_AT;
    s.story.push(format!(
        "{who}'s server, the Leader ({letter}), 127.0.0.1:{port}"
    ));
    let listener = listen(port)?;
    let mut held: Vec<Vec<Report>> = vec![vec![], vec![]];
    let (mut done, mut got, mut keys_given) = (0, 0u64, 0);
    while done < n_clients {
        let mut link = accept(&listener, "the Leader")?;
        let mut first = true;
        loop {
            // A connection that closes before saying anything is dropped:
            // on macOS a retried connect can leave one behind, unused.
            let (tag, body) = match link.receive_any("a Client's message") {
                Err(_) if first => break,
                r => r?,
            };
            first = false;
            match tag {
                TAG_CONFIG_REQ => {
                    keys_given += 1;
                    let c = s.aggs[0].hpke_config().encode();
                    link.send(TAG_CONFIG, "its public key", &c)?;
                }
                TAG_UPLOAD => {
                    got += 5 + body.len() as u64;
                    let (id, reports) = dap::decode_upload(&body)?;
                    let j = s
                        .aggs
                        .iter()
                        .position(|a| a.task.id == id)
                        .ok_or("an upload for a task we do not run")?;
                    let n = reports.len() as u32;
                    held[j].extend(reports);
                    link.send(TAG_UPLOADED, "a receipt", &n.to_be_bytes())?;
                }
                TAG_DONE => {
                    done += 1;
                    break;
                }
                t => return Err(format!("the Leader: a message, tag {t}")),
            }
        }
    }
    let n_reports: usize = held.iter().map(Vec::len).sum();
    s.story.push(format!(
        "  keys        its public key to {keys_given} Clients"
    ));
    s.story.push(format!(
        "  uploads     {n_reports} reports from {n_clients} Clients, {} bytes",
        got
    ));
    // The Leader holds every Helper share and can open none of them.
    let opened = held
        .iter()
        .flatten()
        .filter(|r| {
            let mut swapped = (*r).clone();
            swapped.leader = r.helper.clone();
            swapped.leader.config_id = LEADER;
            s.aggs[0].open_share(&swapped).is_ok()
        })
        .count();
    s.story.push(format!(
        "  sealed      {n_reports} Helper shares held; its own key opens {opened}"
    ));

    // Aggregation: one job per task, with the Helper (4.5).
    let mut h = Link::connect(HELPER_AT.2)?;
    h.send(TAG_HELLO, "hello, and the verify key", &verify)?;
    let t0 = Instant::now();
    for (j, a) in s.aggs.iter_mut().enumerate() {
        let (job, bytes) = dap::leader_start(a, &held[j]);
        let mut msg = vec![j as u8];
        msg.extend(bytes);
        h.send(TAG_JOB, "an aggregation job", &msg)?;
        let reply = h.receive(TAG_JOB_REPLY, "the Helper's verdicts")?;
        let dropped = dap::leader_finish(a, job, &reply)?;
        s.story.push(format!(
            "  job {}       {}: {} reports, {} valid, {} rejected",
            j + 1,
            TASK_NAMES[j],
            held[j].len(),
            a.outs.len(),
            dropped.len()
        ));
        for (id, e) in dropped {
            s.story
                .push(format!("              {}: {}", hex(&id), e.name()));
        }
    }
    let agg_time = t0.elapsed().as_secs_f64();
    s.story.push(format!(
        "  to Helper   {} bytes for 2 jobs, in {:.0} ms",
        h.sent,
        agg_time * 1e3
    ));

    // Collection: Dr Seema's questions, one at a time (4.6).
    let mut col = accept(&listener, "the Leader")?;
    let mut asked = 0;
    let mut c = coins(o, 5);
    loop {
        let (tag, body) = match col.receive_any("Dr Seema's question") {
            // an empty leftover connection (see above): take the next one
            Err(_) if asked == 0 => {
                col = accept(&listener, "the Leader")?;
                continue;
            }
            r => r?,
        };
        if tag == TAG_BYE {
            break;
        }
        if tag != TAG_COLLECT || body.is_empty() {
            return Err(format!("the Leader: a message, tag {tag}"));
        }
        asked += 1;
        let j = usize::from(body[0]).min(1);
        let req = &body[1..];
        let q = dap::read_collect_request(req)?;
        let a = &mut s.aggs[j];
        let what = format!("{}, {}", TASK_NAMES[j], batch_name(q));
        let answer = match a.check_batch(q) {
            Err(e) => Err(e.to_string()),
            Ok((n, agg)) => {
                let mut m = vec![j as u8];
                m.extend(dap::agg_share_request(q, n));
                h.send(TAG_AGG_REQ, "an aggregate share request", &m)?;
                let r = h.receive(TAG_AGG_SHARE, "the Helper's share")?;
                if r.first() == Some(&0) {
                    let helper = decode_sealed(&r[1..])?;
                    let ikm = random_bytes(&mut c, 32);
                    let leader = a.seal_aggregate(q, &agg, &ikm)?;
                    Ok(Collection {
                        report_count: n,
                        interval: dap::tight_interval(a, q),
                        leader,
                        helper,
                    })
                } else {
                    Err(String::from_utf8_lossy(r.get(1..).unwrap_or(&[]))
                        .to_string())
                }
            }
        };
        match answer {
            Ok(coll) => {
                s.story.push(format!("  collect {asked}   {what}"));
                s.story.push(format!(
                    "              {} reports, both shares sealed to \
                     Dr Seema",
                    coll.report_count
                ));
                let mut m = vec![0];
                m.extend(coll.encode());
                col.send(TAG_COLLECTION, "a collection", &m)?;
            }
            Err(e) => {
                s.story.push(format!("  collect {asked}   {what}"));
                s.story.push(format!("              refused: {e}"));
                let mut m = vec![1];
                m.extend(e.as_bytes());
                col.send(TAG_COLLECTION, "a refusal", &m)?;
            }
        }
    }
    h.send(TAG_BYE, "bye", &[])?;
    s.story.push(format!(
        "  all told    sent {} bytes to the Helper, {} to Dr Seema",
        h.sent, col.sent
    ));
    println!("{}", s.story.join("\n"));
    Ok(())
}

fn encode_sealed(s: &dap::Sealed) -> Vec<u8> {
    let mut w = dap::W::default();
    w.u8(s.config_id).opaque(2, &s.enc).opaque(4, &s.payload);
    w.0
}

fn decode_sealed(b: &[u8]) -> Result<dap::Sealed, String> {
    let mut r = dap::R::new(b);
    let s = dap::Sealed {
        config_id: r.u8("config id")?,
        enc: r.opaque(2, "enc")?.to_vec(),
        payload: r.opaque(4, "payload")?.to_vec(),
    };
    r.done("a sealed share")?;
    Ok(s)
}

fn helper(o: &Opts) -> Result<(), String> {
    let n_clients = o.clients.ok_or("--clients")?;
    let (who, letter, port) = HELPER_AT;
    let listener = listen(port)?;
    let mut keys_given = 0;
    let mut c = coins(o, 6);
    let keys = server_keys(o, HELPER);
    // Clients come for the public key; then the Leader comes, and stays.
    let (mut link, verify) = loop {
        let mut link = accept(&listener, "the Helper")?;
        let Ok((tag, body)) = link.receive_any("a first message") else {
            continue; // an empty leftover connection, as at the Leader
        };
        match tag {
            TAG_CONFIG_REQ => {
                keys_given += 1;
                let cfg = HpkeConfig {
                    id: HELPER,
                    public: keys.public,
                };
                link.send(TAG_CONFIG, "its public key", &cfg.encode())?;
            }
            TAG_HELLO => break (link, body),
            t => return Err(format!("the Helper: a message, tag {t}")),
        }
    };
    let mut s = server_setup(o, HELPER, keys, &verify)?;
    s.story.push(format!(
        "{who}'s server, the Helper ({letter}), 127.0.0.1:{port}"
    ));
    s.story.push(format!(
        "  keys        its public key to {keys_given} of {n_clients} Clients"
    ));
    s.story
        .push("  verify key  32 bytes, from the Leader with its hello".into());
    loop {
        let (tag, body) = link.receive_any("the Leader's message")?;
        match tag {
            TAG_JOB if !body.is_empty() => {
                let j = usize::from(body[0]).min(1);
                let a = &mut s.aggs[j];
                let before = a.outs.len();
                let reply = dap::helper_aggregate(a, &body[1..])?;
                s.story.push(format!(
                    "  job {}       {}: opened its shares, {} valid",
                    j + 1,
                    TASK_NAMES[j],
                    a.outs.len() - before
                ));
                link.send(TAG_JOB_REPLY, "its verdicts", &reply)?;
            }
            TAG_AGG_REQ if !body.is_empty() => {
                let j = usize::from(body[0]).min(1);
                let ikm = random_bytes(&mut c, 32);
                let a = &mut s.aggs[j];
                match dap::helper_agg_share(a, &body[1..], &ikm)? {
                    Ok(sealed) => {
                        s.story.push(format!(
                            "  agg share   {}: sealed to Dr Seema, {} bytes",
                            TASK_NAMES[j],
                            sealed.payload.len()
                        ));
                        let mut m = vec![0];
                        m.extend(encode_sealed(&sealed));
                        link.send(TAG_AGG_SHARE, "its aggregate share", &m)?;
                    }
                    Err(e) => {
                        let mut m = vec![1];
                        m.extend(e.to_string().as_bytes());
                        link.send(TAG_AGG_SHARE, "a refusal", &m)?;
                    }
                }
            }
            TAG_BYE => break,
            t => return Err(format!("the Helper: a message, tag {t}")),
        }
    }
    s.story.push(format!(
        "  all told    sent {} bytes to the Leader",
        link.sent
    ));
    println!("{}", s.story.join("\n"));
    Ok(())
}

// ---- the Collector ----

fn collector(o: &Opts) -> Result<(), String> {
    let min = o.min_batch.unwrap_or(MIN_BATCH);
    let tasks = tasks(min);
    let me = KeyPair::derive(&random_bytes(&mut coins(o, 7), 32));
    println!("public {}", hex(&me.public));
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut go = String::new();
    std::io::stdin()
        .read_line(&mut go)
        .map_err(|e| e.to_string())?;
    let day30 = Interval {
        start: NOVEMBER.start + 29,
        days: 1,
    };
    // Her questions: one day, the month, the month again, then the sugar.
    let questions = [(0, day30), (0, NOVEMBER), (0, NOVEMBER), (1, NOVEMBER)];
    let mut leader = Link::connect(LEADER_AT.2)?;
    let mut story = vec!["Dr Seema, the Collector".to_string()];
    for (j, q) in questions {
        let mut m = vec![j as u8];
        m.extend(dap::collect_request(q));
        leader.send(TAG_COLLECT, "a question", &m)?;
        let r = leader.receive(TAG_COLLECTION, "the answer")?;
        story.push(format!(
            "  asks        {}, {}",
            TASK_NAMES[j],
            batch_name(q)
        ));
        if r.first() != Some(&0) {
            story.push(format!(
                "  answer      refused: {}",
                String::from_utf8_lossy(r.get(1..).unwrap_or(&[]))
            ));
            continue;
        }
        let c = Collection::decode(&r[1..])?;
        let shares = dap::collector_shares(&tasks[j], &me, q, &c)?;
        let answer = tasks[j].prio3().unshard(&shares);
        story.push(format!(
            "  opened      both sealed shares: {} reports, {}",
            c.report_count,
            batch_name(c.interval)
        ));
        story.push(format!("  Leader's    {}", shares[0][0]));
        story.push(format!("  Helper's    {}", shares[1][0]));
        if j == 0 {
            story.push(format!("  answer      {} with diabetes", answer[0]));
        } else {
            let n = c.report_count as u128;
            story.push(format!(
                "  answer      fasting blood sugar adds up to {} mg/dL",
                answer[0]
            ));
            // The average, to one decimal place, from whole numbers.
            let tenths = (answer[0] * 10 + n / 2) / n;
            story.push(format!(
                "  average     {} / {n} = {}.{} mg/dL",
                answer[0],
                tenths / 10,
                tenths % 10
            ));
        }
    }
    leader.send(TAG_BYE, "bye", &[])?;
    println!("{}", story.join("\n"));
    Ok(())
}

// ---- huddle dap-speed ----

/// `huddle dap-speed [--runs N]`: one report's costs in one process, for
/// the diabetes task and the sugar task: the Client's split and two
/// seals, the Leader's opening and first step, the Helper's opening,
/// check and decision.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let runs = o.runs.unwrap_or(1001);
    println!(
        "one report, {runs} runs each, in one process (--release), \
         median (min to max)"
    );
    for (t, name) in tasks(1).iter().zip(TASK_NAMES) {
        let mut m = dap::Month::new(t, 7);
        let x = if name == "sugar" { 117 } else { 1 };
        let reports: Vec<Report> = (0..runs)
            .map(|_| m.report(x, NOVEMBER.start, false))
            .collect::<Result<_, _>>()?;
        let mut client = Vec::new();
        for _ in 0..runs {
            let t0 = Instant::now();
            m.report(x, NOVEMBER.start, false)?;
            client.push(t0.elapsed().as_secs_f64() * 1e6);
        }
        let mut lead = Vec::new();
        let mut help = Vec::new();
        for r in &reports {
            let one = std::slice::from_ref(r);
            let t0 = Instant::now();
            let (job, bytes) = dap::leader_start(&mut m.leader, one);
            lead.push(t0.elapsed().as_secs_f64() * 1e6);
            let t1 = Instant::now();
            let reply = dap::helper_aggregate(&mut m.helper, &bytes)?;
            help.push(t1.elapsed().as_secs_f64() * 1e6);
            dap::leader_finish(&mut m.leader, job, &reply)?;
        }
        println!("  {name:<9} a report {} bytes", reports[0].encode().len());
        for (who, v) in [
            ("Client", &mut client),
            ("Leader", &mut lead),
            ("Helper", &mut help),
        ] {
            v.sort_by(f64::total_cmp);
            println!(
                "            {who:<7}{:>8.1} µs ({:.1} to {:.1})",
                v[v.len() / 2],
                v[0],
                v[v.len() - 1]
            );
        }
    }
    Ok(())
}
