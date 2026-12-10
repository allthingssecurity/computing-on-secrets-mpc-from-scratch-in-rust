//! The chapter 8 commands. `huddle garble gate X Y` works the book's
//! one-byte AND gate in one process. `huddle garble who-earns-most A B`
//! and `huddle garble aes FILE` run a garbled circuit between two
//! processes: Ananya on 127.0.0.1:7500 locks the boxes, Bhuvan connects
//! to her, gets the keys for his own bits by oblivious transfer (chapter
//! 6, on RFC 7919's clock) and opens one box per tray. `huddle
//! garble-speed` times both.

use crate::bristol::{self, Circuit, Op, bits_of, bits_u64, bytes_of, hex};
use crate::dh::Setting;
use crate::garble::{self, Garbled, Key, tiny};
use crate::gmw_cmd::{AES_CIPHER, AES_KEY, AES_PLAIN};
use crate::net::Link;
use crate::ot::{self, OtChooser, OtSender};
use crate::random::Random;
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use veil::bignum::Big;

/// Ananya's port; Bhuvan connects to it.
pub const PORT: u16 = 7500;

/// Message tags on the link (chapter 6's OT uses 0x61 to 0x63).
const TAG_CIRCUIT: u8 = 0x71;
const TAG_HER_KEYS: u8 = 0x72;
const TAG_ANSWER: u8 = 0x73;

#[derive(Default, Clone)]
pub(crate) struct Opts {
    pub(crate) what: String,
    pub(crate) file: Option<String>,
    pub(crate) values: Vec<String>,
    pub(crate) me: Option<char>,
    pub(crate) seed: Option<u64>,
    pub(crate) log: bool,
}

pub(crate) fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    o.what = it
        .next()
        .cloned()
        .ok_or("garble gate X Y | who-earns-most A B | aes FILE")?;
    while let Some(a) = it.next() {
        let mut value =
            |n: &str| it.next().cloned().ok_or(format!("{n} needs a value"));
        match a.as_str() {
            "--me" => {
                o.me = match value("--me")?.as_str() {
                    "A" => Some('A'),
                    "B" => Some('B'),
                    v => return Err(format!("--me {v}: A or B")),
                }
            }
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--log" => o.log = true,
            v if o.what == "aes" && o.file.is_none() => {
                o.file = Some(v.to_string())
            }
            v => o.values.push(v.to_string()),
        }
    }
    Ok(o)
}

pub(crate) fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

pub(crate) fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

pub(crate) fn short(k: &Key) -> String {
    format!("{}...", &hex(k)[..8])
}

pub(crate) fn counts(c: &Circuit) -> String {
    let mut s = format!("AND {}, XOR {}", c.count(Op::And), c.count(Op::Xor));
    if c.count(Op::Inv) > 0 {
        s += &format!(", INV {}", c.count(Op::Inv));
    }
    s + &format!(", AND depth {}", c.and_depth())
}

/// `huddle garble ...`: the book's gate, or both friends, or (with --me)
/// one of them.
pub fn garble_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    if o.what == "gate" {
        return gate(&o);
    }
    match o.me {
        None => {
            let outs = launch_both("garble", &o)?;
            for s in outs {
                print!("\n{s}");
            }
            Ok(())
        }
        Some('A') => ananya(&o),
        Some(_) => bhuvan(&o),
    }
}

/// The circuit of a run, and what it computes.
pub(crate) fn circuit(o: &Opts) -> Result<(Circuit, String), String> {
    match o.what.as_str() {
        "who-earns-most" => Ok((bristol::greater_than(64), "a > b".into())),
        "aes" => {
            let f = o.file.as_ref().ok_or("which circuit file?")?;
            let (c, _) = bristol::load_checked(Path::new(f))?;
            Ok((c, "AES-128".into()))
        }
        w => Err(format!("garble {w}: gate, who-earns-most or aes")),
    }
}

/// One friend's input as bits, and how to say it.
pub(crate) fn input(
    o: &Opts,
    me: usize,
) -> Result<(Vec<bool>, String), String> {
    if o.what == "aes" {
        let (v, what) = if me == 0 {
            (AES_KEY, "the key")
        } else {
            (AES_PLAIN, "the plaintext")
        };
        let b = bristol::unhex(v)?;
        return Ok((bits_of(&b), format!("{what} {}...", &v[..16])));
    }
    let [v] = &o.values[..] else {
        return Err("one input: her own salary".into());
    };
    let x: u64 = num(v)?;
    Ok((
        bits_u64(x, 64),
        format!("{x}, as 64 bits (wire 0 the lowest)"),
    ))
}

pub(crate) fn answer(o: &Opts, bits: &[bool]) -> Result<String, String> {
    if o.what == "aes" {
        let got = hex(&bytes_of(bits));
        let ok = if got == AES_CIPHER { "right" } else { "WRONG" };
        return Ok(format!(
            "ciphertext {got}\n              FIPS-197 C.1: {ok}"
        ));
    }
    let a = bits[0];
    let who = if a {
        "Ananya earns more"
    } else {
        "Bhuvan earns at least as much"
    };
    Ok(format!("Ananya's > Bhuvan's: {}, {who}", a as u8))
}

/// Starts Ananya and Bhuvan, each with only her own input; returns the
/// head and what each printed.
pub(crate) fn launch_both(sub: &str, o: &Opts) -> Result<Vec<String>, String> {
    let (c, label) = circuit(o)?;
    let mut head = "Ananya and Bhuvan on 127.0.0.1, port 7500\n".to_string();
    head += &format!("a garbled circuit for {label}: {}\n", counts(&c));
    head += &match o.seed {
        Some(s) => format!("seed {s}\n"),
        None => "random from the OS\n".into(),
    };
    let mut common = vec![o.what.clone()];
    if let Some(f) = &o.file {
        common.push(f.clone());
    }
    if let Some(s) = o.seed {
        common.extend(["--seed".into(), s.to_string()]);
    }
    if o.log {
        common.push("--log".into());
    }
    if o.what == "who-earns-most" && o.values.len() != 2 {
        return Err(
            "who-earns-most: two salaries (garbled: two friends)".into()
        );
    }
    let mut jobs = Vec::new();
    for (k, who) in ["A", "B"].iter().enumerate() {
        let mut a = common.clone();
        a.extend(["--me".to_string(), who.to_string()]);
        if o.what == "who-earns-most" {
            let v = o.values.get(k).ok_or("who-earns-most: two salaries")?;
            a.push(v.clone());
        }
        jobs.push(a);
    }
    let mut outs = launch(sub, &jobs)?;
    outs.insert(0, head);
    Ok(outs)
}

/// Starts one `huddle SUB` process per job (`garble`, `halfgates`), waits for both, and
/// returns what each printed. If one fails, the other is stopped.
fn launch(sub: &str, jobs: &[Vec<String>]) -> Result<Vec<String>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut kids: Vec<Child> = Vec::new();
    for (k, job) in jobs.iter().enumerate() {
        let child = Command::new(&exe)
            .arg(sub)
            .args(job)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("starting process {k}: {e}"))?;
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
    Ok(readers
        .into_iter()
        .map(|r| r.join().unwrap_or_default())
        .collect())
}

pub(crate) fn secs(d: Duration) -> String {
    format!("{:.4} s", d.as_secs_f64())
}

/// One line of a round: what moved and its size on the wire.
pub(crate) fn moved(round: &str, what: &str, bytes: u64) {
    println!("  {round:<12}{what:<29}{bytes:>7} bytes");
}

/// Ananya's process: garble, send, run the OTs as sender, hear the answer.
fn ananya(o: &Opts) -> Result<(), String> {
    let fail = |e: String| format!("Ananya (A): {e}");
    let (c, _) = circuit(o).map_err(fail)?;
    let (mine, said) = input(o, 0).map_err(fail)?;
    let mut coins = coins(o, 0);
    let mut link = Link::accept(PORT).map_err(fail)?;
    let t = Instant::now();
    let (g, keys) = garble::garble(&c, &mut coins).map_err(fail)?;
    let garbling = t.elapsed();
    let start = Instant::now();
    // Round 1: the trays and decoding dots, then her own input keys.
    link.send(TAG_CIRCUIT, "the garbled circuit", &garble::to_bytes(&g))
        .map_err(fail)?;
    let circuit_bytes = link.sent;
    let n0 = c.inputs[0];
    let her: Vec<u8> =
        (0..n0).flat_map(|w| keys[w][mine[w] as usize]).collect();
    link.send(TAG_HER_KEYS, "her input keys", &her)
        .map_err(fail)?;
    let her_bytes = link.sent - circuit_bytes;
    // Rounds 1 to 3: one OT per bit of Bhuvan's input, the messages
    // being that wire's two keys (chapter 6's send_many: A, then the B's
    // come back, then the locked pairs go).
    let pairs: Vec<[Vec<u8>; 2]> = (n0..n0 + c.inputs[1])
        .map(|w| [keys[w][0].to_vec(), keys[w][1].to_vec()])
        .collect();
    let t = Instant::now();
    let s = Setting::ffdhe2048();
    ot::send_many(&mut link, &s, &pairs, &mut coins).map_err(fail)?;
    let ots = t.elapsed();
    let a_bytes = 5 + s.hour_bytes(&s.g).len() as u64;
    let locked_bytes = link.sent - circuit_bytes - her_bytes - a_bytes;
    let b_bytes = link.received;
    // Round 4: the keys Bhuvan ended with on the answer wires.
    let got = link.receive(TAG_ANSWER, "the answer keys").map_err(fail)?;
    let total = start.elapsed();
    let outs = c.read_outputs(&keys).concat();
    if got.len() != 16 * outs.len() {
        return Err(fail(format!("{} bytes of answer keys", got.len())));
    }
    let mut bits = Vec::new();
    for (k, pair) in got.chunks(16).zip(&outs) {
        // He can only send a key he opened: one of her two, or nothing.
        match pair.iter().position(|p| p[..] == *k) {
            Some(v) => bits.push(v == 1),
            None => return Err(fail("an answer key not hers".into())),
        }
    }
    let ands = c.count(Op::And);
    let trays = g.trays.len();
    let m = pairs.len();
    println!("Ananya (A) on 127.0.0.1:{PORT}, locks the boxes");
    println!("  own input   {said}");
    println!("  garbled     {} wires, two keys each, kept", c.wires);
    println!(
        "              {trays} trays of 4 boxes ({ands} AND, {} XOR)",
        trays - ands
    );
    moved("round 1", "sent the garbled circuit", circuit_bytes);
    moved("", &format!("sent her {n0} input keys"), her_bytes);
    moved("", "sent A, for the OTs", a_bytes);
    moved("round 2", &format!("received {m} B's"), b_bytes);
    moved(
        "round 3",
        &format!("sent {m} locked pairs of keys"),
        locked_bytes,
    );
    if outs.len() == 1 {
        moved(
            "round 4",
            "received the answer key",
            link.received - b_bytes,
        );
        println!(
            "              {}, her {}-key on the answer wire",
            short(&keys_at(&got, 0)),
            bits[0] as u8
        );
    } else {
        moved(
            "round 4",
            "received the answer keys",
            link.received - b_bytes,
        );
        println!(
            "              {} of her keys, one per answer wire",
            outs.len()
        );
    }
    println!("  answer      {}", answer(o, &bits)?);
    println!(
        "  counted     4 rounds, 4 messages sent, {} bytes",
        link.sent
    );
    println!("  time        garbling {} (before round 1)", secs(garbling));
    println!("              OTs {} (rounds 1 to 3)", secs(ots));
    println!("              round 1 to the answer {}", secs(total));
    println!("  has seen    her own input; {m} B's, each any hour of g's");
    println!("              walk; the answer, as her own keys");
    if o.what == "aes" && hex(&bytes_of(&bits)) != AES_CIPHER {
        return Err("AES gave the wrong answer".into());
    }
    Ok(())
}

pub(crate) fn keys_at(b: &[u8], k: usize) -> Key {
    let mut key = [0u8; 16];
    key.copy_from_slice(&b[16 * k..16 * k + 16]);
    key
}

/// Bhuvan's process: receive, choose his keys by OT, open one box per
/// tray, read the answer, send his answer keys back.
fn bhuvan(o: &Opts) -> Result<(), String> {
    let fail = |e: String| format!("Bhuvan (B): {e}");
    let (c, _) = circuit(o).map_err(fail)?;
    let (mine, said) = input(o, 1).map_err(fail)?;
    let mut coins = coins(o, 1);
    let mut link = Link::connect(PORT).map_err(fail)?;
    let trays = garble::tray_count(&c);
    let outputs: usize = c.outputs.iter().sum();
    let b = link
        .receive(TAG_CIRCUIT, "the garbled circuit")
        .map_err(fail)?;
    let start = Instant::now();
    let circuit_bytes = link.received;
    let g: Garbled = garble::from_bytes(&b, trays, outputs).map_err(fail)?;
    let n0 = c.inputs[0];
    let her = link.receive(TAG_HER_KEYS, "her input keys").map_err(fail)?;
    if her.len() != 16 * n0 {
        return Err(fail(format!("{} bytes of her keys", her.len())));
    }
    let her_bytes = link.received - circuit_bytes;
    let s = Setting::ffdhe2048();
    let t = Instant::now();
    let his =
        ot::choose_many(&mut link, &s, &mine, 16, &mut coins).map_err(fail)?;
    let ots = t.elapsed();
    let a_bytes = 5 + s.hour_bytes(&s.g).len() as u64;
    let locked_bytes = link.received - circuit_bytes - her_bytes - a_bytes;
    let b_bytes = link.sent;
    let mut inputs: Vec<Key> = (0..n0).map(|k| keys_at(&her, k)).collect();
    for k in &his {
        inputs.push(k[..].try_into().map_err(|_| fail("a short key".into()))?);
    }
    let t = Instant::now();
    let outs = garble::evaluate(&c, &g, &inputs).map_err(fail)?;
    let opening = t.elapsed();
    let bits = garble::decode(&g, &outs);
    let back: Vec<u8> = outs.iter().flatten().copied().collect();
    link.send(TAG_ANSWER, "the answer keys", &back)
        .map_err(fail)?;
    let total = start.elapsed();
    let m = mine.len();
    let dots = if g.decode.len() == 1 { "dot" } else { "dots" };
    println!("Bhuvan (B), opens the boxes");
    println!("  own input   {said}");
    moved("round 1", "received the garbled circuit", circuit_bytes);
    println!(
        "              {trays} trays and {} decoding {dots}",
        g.decode.len()
    );
    moved("", &format!("received her {n0} input keys"), her_bytes);
    moved("", "received A", a_bytes);
    moved("round 2", &format!("sent {m} B's, one per bit"), b_bytes);
    moved(
        "round 3",
        &format!("received {m} locked pairs"),
        locked_bytes,
    );
    println!("              opened one key of each, by his own bits");
    println!("  opened      {trays} boxes, one in each tray");
    if o.log {
        log_gates(&c, &g, &inputs);
    }
    if outs.len() == 1 {
        let (d, e) = (garble::dot(&outs[0]) as u8, g.decode[0] as u8);
        println!(
            "  answer key  {}, dot {d}; decoding dot {e}",
            short(&outs[0])
        );
        println!("              {d} XOR {e} = {}", bits[0] as u8);
        moved("round 4", "sent the answer key back", link.sent - b_bytes);
    } else {
        println!("  answer keys {}, each read by its dot", outs.len());
        moved("round 4", "sent the answer keys back", link.sent - b_bytes);
    }
    println!("  answer      {}", answer(o, &bits)?);
    println!(
        "  counted     4 rounds, 2 messages sent, {} bytes",
        link.sent
    );
    println!("  time        OTs {} (rounds 1 to 3)", secs(ots));
    println!("              opening the boxes {}", secs(opening));
    println!("              round 1 to the answer {}", secs(total));
    println!("  has seen    {trays} trays and one key per wire; the");
    println!("              meaning of none but the answer's");
    Ok(())
}

/// With --log: the first few gates as Bhuvan meets them.
fn log_gates(c: &Circuit, g: &Garbled, inputs: &[Key]) {
    let mut w = vec![[0u8; 16]; c.wires];
    w[..inputs.len()].copy_from_slice(inputs);
    let mut shown = 0;
    let mut t = 0;
    for (n, gate) in c.gates.iter().enumerate() {
        let (l, r) = (w[gate.a], w[gate.b]);
        w[gate.out] = match gate.op {
            Op::Xor | Op::And => {
                let at =
                    2 * garble::dot(&l) as usize + garble::dot(&r) as usize;
                let k = garble::xor(
                    &g.trays[t][at],
                    &garble::pad(&l, &r, n as u64),
                );
                t += 1;
                if shown < 4 {
                    let op = if gate.op == Op::And { "AND" } else { "XOR" };
                    println!(
                        "    gate {n}    {op}, wires {} and {}: dots {} {}, box {at}",
                        gate.a,
                        gate.b,
                        garble::dot(&l) as u8,
                        garble::dot(&r) as u8
                    );
                    println!(
                        "              key for wire {}: {}",
                        gate.out,
                        short(&k)
                    );
                    shown += 1;
                }
                k
            }
            _ => l,
        };
    }
}

/// `huddle garble gate X Y`: the book's AND gate with one-byte keys
/// (sections 8.2 to 8.4), Ananya's bit X and Bhuvan's bit Y, in one
/// process. Bhuvan's key comes by chapter 6's OT on the 23-hour clock with
/// a = 3 and b = 4.
fn gate(o: &Opts) -> Result<(), String> {
    let bit = |v: &str| match v {
        "0" => Ok(false),
        "1" => Ok(true),
        v => Err(format!("{v}: a bit is 0 or 1")),
    };
    let [x, y] = &o.values[..] else {
        return Err("garble gate X Y: two bits".into());
    };
    let (x, y) = (bit(x)?, bit(y)?);
    let keys = TINY_KEYS;
    println!("One AND gate with one-byte keys (sections 8.2 to 8.4)");
    println!("  wire          0-key  1-key");
    for (k, name) in ["x, Ananya's", "y, Bhuvan's", "out"].iter().enumerate() {
        println!("  {name:<13} {:<6} {}", keys[k][0], keys[k][1]);
    }
    let tray = tiny::tray_with_dots(keys, 0, |a, b| a & b);
    println!("Ananya's tray, sorted by dots (box = 2 × left dot + right dot)");
    for a in [false, true] {
        for b in [false, true] {
            let (l, r) = (keys[0][a as usize], keys[1][b as usize]);
            let at = 2 * tiny::dot(l) as usize + tiny::dot(r) as usize;
            let p = tiny::pad(l, r, 0, 1)[0];
            let out = keys[2][(a & b) as usize];
            println!(
                "  x={} y={}  keys {l:>3} {r:>3}  box {at}: {out:>3} XOR {p:>3} = {:>3}",
                a as u8, b as u8, tray[at]
            );
        }
    }
    // Bhuvan's key by OT on the 23-hour clock (chapter 6's numbers).
    let s = Setting::tiny();
    let sender = OtSender::with_steps(&s, Big::from_u64(3));
    let chooser =
        OtChooser::with_steps(&s, &sender.big_a, y, Big::from_u64(4))?;
    let pair = [[keys[1][0]], [keys[1][1]]];
    let locked = sender.lock(&s, &chooser.big_b, [&pair[0], &pair[1]])?;
    let his = chooser.unlock(&s, &locked[y as usize])?[0];
    let her = keys[0][x as usize];
    println!("Bhuvan");
    println!("  from Ananya {her} (her key for x; its meaning is hers)");
    println!(
        "  by OT       {his} (A = 8, B = {}, locked pair {} {})",
        chooser.big_b.limbs()[0],
        locked[0][0],
        locked[1][0]
    );
    let (at, got) = tiny::open(&tray, her, his, 0);
    println!(
        "  dots        {} {}: box {at}",
        tiny::dot(her) as u8,
        tiny::dot(his) as u8
    );
    println!(
        "  opens       {} XOR {} = {got}",
        tray[at],
        tiny::pad(her, his, 0, 1)[0]
    );
    let meaning = keys[2].iter().position(|&k| k == got);
    match meaning {
        Some(v) => println!("Ananya reads {got} as {v}: x AND y = {v}"),
        None => return Err(format!("{got} is not an output key")),
    }
    Ok(())
}

/// The book's one-byte keys for the AND gate: [0-key, 1-key] for x
/// (Ananya's), y (Bhuvan's) and the output.
pub const TINY_KEYS: [[u8; 2]; 3] = [[37, 200], [114, 91], [58, 163]];

/// `huddle garble-speed DIR [--runs N] [--seed S]`: the comparator and
/// AES-128, both friends as processes, N runs each.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let mut dir = "lab/circuits".to_string();
    let mut runs = 3;
    let mut seed = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--runs" => runs = num(it.next().ok_or("--runs N")?)?,
            "--seed" => seed = Some(num::<u64>(it.next().ok_or("--seed S")?)?),
            d => dir = d.to_string(),
        }
    }
    if !(1..=9).contains(&runs) {
        return Err("--runs: 1 to 9".into());
    }
    println!("Garbled circuits, Ananya and Bhuvan as processes on 127.0.0.1,");
    println!("{runs} runs each (times from Ananya's and Bhuvan's processes)");
    let jobs = [
        (
            "who-earns-most",
            vec!["97".to_string(), "89".to_string()],
            None,
        ),
        (
            "aes",
            vec![],
            Some(Path::new(&dir).join("aes_128.txt").display().to_string()),
        ),
    ];
    for (what, values, file) in jobs {
        let o = Opts {
            what: what.into(),
            file,
            values,
            seed,
            ..Opts::default()
        };
        let (c, label) = circuit(&o)?;
        let mut all: Vec<[f64; 4]> = Vec::new();
        let mut last = Vec::new();
        for _ in 0..runs {
            let outs = launch_both("garble", &o)?;
            let (a, b) = (&outs[1], &outs[2]);
            let field = |s: &str, key: &str| -> Result<f64, String> {
                s.split(key)
                    .nth(1)
                    .and_then(|r| r.split_whitespace().next())
                    .and_then(|v| v.parse().ok())
                    .ok_or(format!("no '{key}' in the output"))
            };
            all.push([
                field(a, "garbling ")?,
                field(a, "\n              OTs ")?,
                field(b, "opening the boxes ")?,
                field(a, "round 1 to the answer ")?,
            ]);
            last = outs;
        }
        let med = |k: usize| {
            let mut v: Vec<f64> = all.iter().map(|r| r[k]).collect();
            v.sort_by(f64::total_cmp);
            (v[v.len() / 2], v[0], v[v.len() - 1])
        };
        let line = |s: &str, key: &str| {
            s.lines()
                .find(|l| l.contains(key))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        println!();
        println!("  {label}  {}", counts(&c));
        println!(
            "    {}",
            line(&last[1], "  answer  ")
                .trim_start_matches("answer")
                .trim()
        );
        if what == "aes" {
            println!("    {}", line(&last[1], "FIPS-197").trim());
        }
        println!(
            "    Ananya {}",
            line(&last[1], "counted")
                .trim_start_matches("counted")
                .trim()
        );
        for (k, name) in [
            "garbling (Ananya)",
            "OTs (Ananya's side)",
            "opening the boxes (Bhuvan)",
            "round 1 to the answer",
        ]
        .iter()
        .enumerate()
        {
            let (m, lo, hi) = med(k);
            println!(
                "    {name:<27} median {m:.4} s (min {lo:.4}, max {hi:.4})"
            );
        }
    }
    Ok(())
}
