//! The chapter 7 commands. `huddle bristol` runs circuits in the clear
//! (huddle's own, and the downloaded Bristol Fashion files, each checked
//! against its pinned SHA-256 and a published answer). `huddle gmw` runs
//! a circuit on shared bits among two or three friends, each a process
//! on 127.0.0.1 (ports 7500 and up), with Malini's triples; `huddle
//! gmw-speed` times AES-128 and SHA-256 that way.

use crate::bristol::{
    self, Circuit, Op, bits_of, bits_u64, bits_wrong_order, bytes_of,
    bytes_wrong_order, hex, number, unhex,
};
use crate::gmw::{self, Count, TcpMesh};
use crate::random::Random;
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

/// Ananya's port; Bhuvan's is the next, Chitra's the one after.
pub const FIRST_PORT: u16 = 7500;
const NAMES: [&str; 3] = ["Ananya (A)", "Bhuvan (B)", "Chitra (C)"];
const SHORT: [&str; 3] = ["Ananya", "Bhuvan", "Chitra"];

/// FIPS-197 Appendix C.1: the key, the plaintext and the ciphertext.
pub const AES_KEY: &str = "000102030405060708090a0b0c0d0e0f";
pub const AES_PLAIN: &str = "00112233445566778899aabbccddeeff";
pub const AES_CIPHER: &str = "69c4e0d86a7b0430d8cdb78070b4c55a";
/// SHA-256("abc"), FIPS 180-4's first example.
pub const SHA_ABC: &str =
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
/// SHA-256's starting state (FIPS 180-4, 5.3.3).
pub const SHA_IV: &str =
    "6a09e667bb67ae853c6ef372a54ff53a510e527f9b05688c1f83d9ab5be0cd19";

/// "abc" as SHA-256's one padded block of 64 bytes.
pub fn abc_block() -> Vec<u8> {
    let mut b = b"abc".to_vec();
    b.extend(veil::sha256::padding(3));
    b
}

fn counts(c: &Circuit) -> String {
    let mut s = format!("AND {}, XOR {}", c.count(Op::And), c.count(Op::Xor));
    if c.count(Op::Inv) > 0 {
        s += &format!(", INV {}", c.count(Op::Inv));
    }
    s + &format!(", AND depth {}", c.and_depth())
}

fn sizes(v: &[usize]) -> String {
    let s: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    s.join(",")
}

fn ok(right: bool) -> &'static str {
    if right { "right" } else { "WRONG" }
}

/// Pairs for the 64-bit checks: the book's salaries, the edges, and
/// numbers from a fixed seed (half of them differing in one bit only).
fn pairs(n: usize) -> Vec<(u64, u64)> {
    let mut r = Random::Seeded(20261210);
    let mut p = vec![(97, 89), (89, 97), (97, 97), (u64::MAX, 0), (0, 1)];
    while p.len() < n {
        let x = r.next_u64();
        let y = if p.len() % 2 == 0 {
            r.next_u64()
        } else {
            x ^ (1 << (r.next_u64() % 64))
        };
        p.push((x, y));
    }
    p
}

/// `huddle bristol check DIR`: every circuit in the clear.
fn check(dir: &str) -> Result<(), String> {
    let mut wrong = 0;
    println!("huddle's own circuits, run in the clear");
    let gt2 = bristol::greater_than(2);
    let mut right = 0;
    for a in 0..4 {
        for b in 0..4 {
            let o = gt2.eval(&[bits_u64(a, 2), bits_u64(b, 2)])?;
            right += (o[0][0] == (a > b)) as usize;
        }
    }
    println!("  greater-than, 2 bits    inputs 2,2 -> 1");
    println!("    {}", counts(&gt2));
    println!("    a > b for all 16 pairs of 2-bit numbers: {right} right");
    wrong += 16 - right;
    let gt = bristol::greater_than(64);
    println!("  greater-than, 64 bits   inputs 64,64 -> 1");
    println!("    {}", counts(&gt));
    let ps = pairs(1000);
    let mut right = 0;
    for &(a, b) in &ps {
        let o = gt.eval(&[bits_u64(a, 64), bits_u64(b, 64)])?;
        right += (o[0][0] == (a > b)) as usize;
    }
    let one = |a, b| -> Result<u8, String> {
        Ok(gt.eval(&[bits_u64(a, 64), bits_u64(b, 64)])?[0][0] as u8)
    };
    println!(
        "    97 > 89: {}   89 > 97: {}   97 > 97: {}",
        one(97, 89)?,
        one(89, 97)?,
        one(97, 97)?
    );
    println!("    {} pairs: {right} right", ps.len());
    wrong += ps.len() - right;
    let most = bristol::who_earns_most(64);
    println!("  who earns most, 64 bits inputs 64,64,64 -> 2");
    println!("    {}", counts(&most));
    let mut r = Random::Seeded(1210);
    let mut right = 0;
    let mut cases = vec![[97u64, 89, 88], [89, 97, 88], [88, 89, 97]];
    cases.extend((0..297).map(|_| [0; 3].map(|_| r.next_u64() % 200)));
    for s in &cases {
        let ins: Vec<Vec<bool>> = s.iter().map(|&x| bits_u64(x, 64)).collect();
        let w = number(&most.eval(&ins)?[0]) as usize;
        // A tie goes to the later friend.
        let want = (0..3).max_by_key(|&k| s[k]).unwrap_or(0);
        right += (w == want) as usize;
    }
    println!("    {} sets of three salaries: {right} right", cases.len());
    wrong += cases.len() - right;
    println!();
    println!("the downloaded circuits in {dir}, SHA-256 of each file checked");
    for (name, _) in bristol::PINNED {
        let path = Path::new(dir).join(name);
        let (c, format) = bristol::load_checked(&path)?;
        let f = match format {
            bristol::Format::Fashion => "",
            bristol::Format::Old => " (old format)",
        };
        println!(
            "  {name}{f}  inputs {} -> {}",
            sizes(&c.inputs),
            sizes(&c.outputs)
        );
        println!("    {}", counts(&c));
        let w = check_one(name, &c)?;
        wrong += w;
    }
    if wrong > 0 {
        return Err(format!("{wrong} wrong answers"));
    }
    println!("every answer right");
    Ok(())
}

/// The known answer for one downloaded circuit; returns how many were
/// wrong.
fn check_one(name: &str, c: &Circuit) -> Result<usize, String> {
    let two = |f: fn(u64, u64) -> u64, op: &str| -> Result<usize, String> {
        let ps = pairs(1000);
        let mut right = 0;
        for &(a, b) in &ps {
            let o = c.eval(&[bits_u64(a, 64), bits_u64(b, 64)])?;
            right += (number(&o[0]) == f(a, b)) as usize;
        }
        let first = number(&c.eval(&[bits_u64(97, 64), bits_u64(89, 64)])?[0]);
        println!(
            "    97 {op} 89 = {first}; {} pairs: {right} right",
            ps.len()
        );
        Ok(ps.len() - right)
    };
    match name {
        "adder64.txt" => two(u64::wrapping_add, "+"),
        "sub64.txt" => two(u64::wrapping_sub, "-"),
        "mult64.txt" => two(u64::wrapping_mul, "*"),
        "zero_equal.txt" => {
            let mut wrong = 0;
            for x in [0, 1, 97, 1 << 63, u64::MAX] {
                let o = c.eval(&[bits_u64(x, 64)])?;
                wrong += (o[0][0] != (x == 0)) as usize;
            }
            println!(
                "    is it zero? 0, 1, 97, 2^63, 2^64-1: {}",
                ok(wrong == 0)
            );
            Ok(wrong)
        }
        "comparator_32bit_unsigned_lt.txt" => {
            let ps: Vec<(u64, u64)> = pairs(1000)
                .into_iter()
                .map(|(a, b)| (a >> 32, b & 0xffff_ffff))
                .chain([(89, 97), (97, 89), (97, 97)])
                .collect();
            let mut right = 0;
            for &(a, b) in &ps {
                let o = c.eval(&[bits_u64(a, 32), bits_u64(b, 32)])?;
                right += (o[0][0] == (a < b)) as usize;
            }
            let lt = c.eval(&[bits_u64(89, 32), bits_u64(97, 32)])?[0][0];
            println!(
                "    89 < 97: {}; {} pairs: {right} right",
                lt as u8,
                ps.len()
            );
            Ok(ps.len() - right)
        }
        "aes_128.txt" => {
            let (key, pt) = (unhex(AES_KEY)?, unhex(AES_PLAIN)?);
            let got =
                hex(&bytes_of(&c.eval(&[bits_of(&key), bits_of(&pt)])?[0]));
            println!(
                "    FIPS-197 C.1: key 000102...0f, plaintext 00112233...ff"
            );
            println!("    gives {got}  {}", ok(got == AES_CIPHER));
            Ok((got != AES_CIPHER) as usize)
        }
        "sha256.txt" => {
            let (block, iv) = (abc_block(), unhex(SHA_IV)?);
            let got =
                hex(&bytes_of(&c.eval(&[bits_of(&block), bits_of(&iv)])?[0]));
            println!("    \"abc\", padded to one block, from SHA-256's start");
            println!("    gives {got}");
            println!(
                "    SHA-256(\"abc\"), FIPS 180-4: {}",
                ok(got == SHA_ABC)
            );
            Ok((got != SHA_ABC) as usize)
        }
        _ => Ok(0),
    }
}

/// `huddle bristol run FILE HEX... [--wrong-order]`: one circuit on the
/// given inputs (big-endian hexadecimal), in the clear.
fn run_file(args: &[String]) -> Result<(), String> {
    let wrong = args.iter().any(|a| a == "--wrong-order");
    let rest: Vec<&String> =
        args.iter().filter(|a| *a != "--wrong-order").collect();
    let [file, inputs @ ..] = &rest[..] else {
        return Err("bristol run FILE HEX...".into());
    };
    let (c, _) = bristol::load_checked(Path::new(file.as_str()))?;
    let mut ins = Vec::new();
    for (k, h) in inputs.iter().enumerate() {
        let b = unhex(h)?;
        if b.len() * 8 != c.inputs.get(k).copied().unwrap_or(0) {
            return Err(format!(
                "input {k}: {} bits, the circuit wants {:?}",
                b.len() * 8,
                c.inputs.get(k)
            ));
        }
        ins.push(if wrong {
            bits_wrong_order(&b)
        } else {
            bits_of(&b)
        });
    }
    let how = if wrong {
        "wire 0 = the top bit of the first byte (the wrong order)"
    } else {
        "wire 0 = the lowest bit of the last byte"
    };
    println!(
        "{}: inputs {} -> {}",
        file,
        sizes(&c.inputs),
        sizes(&c.outputs)
    );
    println!("  bits in     {how}");
    for (k, o) in c.eval(&ins)?.iter().enumerate() {
        let b = if wrong {
            bytes_wrong_order(o)
        } else {
            bytes_of(o)
        };
        println!("  output {k}    {}", hex(&b));
    }
    Ok(())
}

/// `huddle bristol own NAME`: one of huddle's circuits as a file.
fn own(name: &str) -> Result<(), String> {
    let c = match name {
        "greater-than-2" => bristol::greater_than(2),
        "greater-than-64" => bristol::greater_than(64),
        "who-earns-most-64" => bristol::who_earns_most(64),
        _ => {
            return Err(format!(
                "{name}: greater-than-2, greater-than-64 or who-earns-most-64"
            ));
        }
    };
    print!("{}", c.to_text());
    Ok(())
}

pub fn bristol_command(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        Some("check") => check(args.get(1).map(|s| s.as_str()).unwrap_or("lab/circuits")),
        Some("run") => run_file(&args[1..]),
        Some("own") => own(args.get(1).map(|s| s.as_str()).unwrap_or("")),
        _ => Err("bristol check DIR | bristol run FILE HEX... [--wrong-order] | bristol own NAME".into()),
    }
}

/// The options of `huddle gmw`.
#[derive(Default, Clone)]
struct Opts {
    what: String,
    file: Option<String>,
    values: Vec<String>,
    me: Option<usize>, // 0, 1, 2 for A, B, C; 9 for Malini
    friends: Option<usize>,
    seed: Option<u64>,
    log: bool,
}

const MALINI_ME: usize = 9;

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    o.what = it
        .next()
        .cloned()
        .ok_or("gmw who-earns-most | aes FILE | sha256 FILE")?;
    while let Some(a) = it.next() {
        let mut value =
            |n: &str| it.next().cloned().ok_or(format!("{n} needs a value"));
        match a.as_str() {
            "--me" => {
                o.me = Some(match value("--me")?.as_str() {
                    "A" => 0,
                    "B" => 1,
                    "C" => 2,
                    "M" => MALINI_ME,
                    v => {
                        return Err(format!("--me {v}: A, B, C or M (Malini)"));
                    }
                })
            }
            "--friends" => o.friends = Some(num(&value("--friends")?)?),
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--log" => o.log = true,
            v if o.what != "who-earns-most" && o.file.is_none() => {
                o.file = Some(v.to_string())
            }
            v => o.values.push(v.to_string()),
        }
    }
    Ok(o)
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

/// The circuit of a run, and what each friend brings, as text.
fn circuit(o: &Opts, friends: usize) -> Result<(Circuit, String), String> {
    match o.what.as_str() {
        "who-earns-most" => match friends {
            2 => Ok((bristol::greater_than(64), "a > b".into())),
            3 => Ok((bristol::who_earns_most(64), "who earns most".into())),
            n => Err(format!("who-earns-most: 2 or 3 friends, not {n}")),
        },
        "aes" | "sha256" => {
            let f = o.file.as_ref().ok_or("which circuit file?")?;
            let (c, _) = bristol::load_checked(Path::new(f))?;
            let label = if o.what == "aes" {
                "AES-128"
            } else {
                "SHA-256's compression"
            };
            Ok((c, label.into()))
        }
        w => Err(format!("gmw {w}: who-earns-most, aes or sha256")),
    }
}

/// One friend's input bits, and how to say it.
fn input(o: &Opts, me: usize, v: &str) -> Result<(Vec<bool>, String), String> {
    match o.what.as_str() {
        "who-earns-most" => {
            let x: u64 = num(v)?;
            Ok((
                bits_u64(x, 64),
                format!("{x}, as 64 bits (wire 0 the lowest)"),
            ))
        }
        _ => {
            let b = unhex(v)?;
            let what = match (o.what.as_str(), me) {
                ("aes", 0) => "the key",
                ("aes", _) => "the plaintext",
                (_, 0) => "the block",
                _ => "the starting state",
            };
            let short = if v.len() > 16 {
                format!("{}...", &v[..16])
            } else {
                v.to_string()
            };
            Ok((bits_of(&b), format!("{what} {short}")))
        }
    }
}

/// `huddle gmw ...`: starts the friends and Malini, or (with --me) is one of
/// them.
pub fn gmw_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    match o.me {
        None => launch_all(&o).map(|outs| {
            for s in outs {
                print!("\n{s}");
            }
        }),
        Some(MALINI_ME) => malini(&o),
        Some(me) => friend(&o, me),
    }
}

/// The values for each friend, in order.
fn values(o: &Opts) -> Result<Vec<String>, String> {
    match o.what.as_str() {
        "who-earns-most" => {
            if !(2..=3).contains(&o.values.len()) {
                return Err("who-earns-most: two or three salaries".into());
            }
            Ok(o.values.clone())
        }
        "aes" => Ok(vec![AES_KEY.into(), AES_PLAIN.into()]),
        "sha256" => Ok(vec![hex(&abc_block()), SHA_IV.into()]),
        w => Err(format!("gmw {w}: who-earns-most, aes or sha256")),
    }
}

/// Starts every friend's process (each given only her own input), then
/// Malini's; returns what each printed, Malini first.
fn launch_all(o: &Opts) -> Result<Vec<String>, String> {
    let vals = values(o)?;
    let n = vals.len();
    let (c, label) = circuit(o, n)?;
    let ports = if n == 2 {
        "7500 and 7501"
    } else {
        "7500 to 7502"
    };
    let mut head =
        format!("{n} friends on 127.0.0.1, ports {ports}, and Malini\n");
    head += &format!("GMW on the circuit {label}: {}\n", counts(&c));
    head += &match o.seed {
        Some(s) => format!("seed {s}\n"),
        None => "random from the OS\n".into(),
    };
    let mut common: Vec<String> = vec![o.what.clone()];
    if let Some(f) = &o.file {
        common.push(f.clone());
    }
    common.extend(["--friends".into(), n.to_string()]);
    if let Some(s) = o.seed {
        common.extend(["--seed".into(), s.to_string()]);
    }
    if o.log {
        common.push("--log".into());
    }
    let mut jobs: Vec<Vec<String>> = Vec::new();
    for (k, v) in vals.iter().enumerate() {
        let mut a = common.clone();
        a.extend(["--me".into(), ["A", "B", "C"][k].into(), v.clone()]);
        jobs.push(a);
    }
    let mut a = common.clone();
    a.extend(["--me".into(), "M".into()]);
    jobs.push(a);
    let mut outs = launch(&jobs)?;
    let malini = outs.pop().unwrap_or_default();
    let mut all = vec![head, malini];
    all.extend(outs);
    Ok(all)
}

/// Starts one `huddle gmw` process per job, in order, waits for all, and
/// returns what each printed. If one fails, the others are stopped.
fn launch(jobs: &[Vec<String>]) -> Result<Vec<String>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut kids: Vec<Child> = Vec::new();
    for (k, job) in jobs.iter().enumerate() {
        let child = Command::new(&exe)
            .arg("gmw")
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
        thread::sleep(Duration::from_millis(2));
    }
    Ok(readers
        .into_iter()
        .map(|r| r.join().unwrap_or_default())
        .collect())
}

fn coins(o: &Opts, k: u64) -> Random {
    match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    }
}

/// Malini's process: one triple of bits per AND gate, for every friend.
fn malini(o: &Opts) -> Result<(), String> {
    let n = o.friends.ok_or("Malini needs --friends")?;
    let (c, _) = circuit(o, n)?;
    let ands = c.count(Op::And);
    // Malini tosses her coins with seed + 10, as in chapter 5.
    let bytes = gmw::malini_deals(n, ands, FIRST_PORT, &mut coins(o, 10))
        .map_err(|e| format!("Malini: {e}"))?;
    println!("Malini, the dealer, the day before");
    println!("  dealt       {ands} triples of bits (a, b, c = a AND b),");
    println!("              in pieces, to each of {n} friends");
    println!("  sent        {bytes} bytes in all");
    println!("  has seen    the circuit (public); no friend's input");
    Ok(())
}

/// One friend's process.
fn friend(o: &Opts, me: usize) -> Result<(), String> {
    let n = o.friends.ok_or("--me needs --friends")?;
    if me >= n {
        return Err(format!(
            "--friends {n}: no friend {}",
            ["A", "B", "C"][me]
        ));
    }
    let fail = |e: String| format!("{}: {e}", NAMES[me]);
    let (c, _) = circuit(o, n).map_err(fail)?;
    let [v] = &o.values[..] else {
        return Err(fail("one input: her own".into()));
    };
    let (mine, said) = input(o, me, v).map_err(fail)?;
    let mut coins = coins(o, me as u64);
    let mut mesh =
        TcpMesh::connect(me, n, FIRST_PORT, true, false).map_err(fail)?;
    let ands = c.count(Op::And);
    let dealt = mesh
        .from_malini
        .take()
        .ok_or_else(|| fail("no triples from Malini".into()))?;
    let triples = gmw::unpack_triples(&dealt, ands).map_err(fail)?;
    let (outs, count, seen) =
        gmw::run(&c, me, &mut mesh, &mine, &triples, &mut coins)
            .map_err(fail)?;
    println!("{} on 127.0.0.1:{}", NAMES[me], FIRST_PORT + me as u16);
    println!("  own input   {said}");
    println!("  from Malini {ands} triples of bits");
    let others: Vec<&str> =
        (0..n).filter(|&j| j != me).map(|j| SHORT[j]).collect();
    println!(
        "  round 1     a piece of each of {} {} bits to {}",
        ["her", "his", "her"][me],
        mine.len(),
        others.join(" and ")
    );
    let last = count.rounds;
    let label = format!("rounds 2-{}", last - 1);
    if label.len() < 12 {
        print!("  {label:<12}");
    } else {
        // A long label gets its own line, so the columns stay apart.
        print!("  {label}\n              ");
    }
    println!("one layer of AND gates each, {} gates in all:", count.ands);
    println!("              d and e pieces read out, d and e opened");
    if o.log {
        for (k, (d, e)) in seen.opened.iter().enumerate() {
            let s = |v: &[bool]| {
                v.iter()
                    .map(|&b| if b { '1' } else { '0' })
                    .collect::<String>()
            };
            let (d, e) = (s(d), s(e));
            let short = |x: &str| {
                if x.len() > 24 {
                    format!("{}...", &x[..24])
                } else {
                    x.to_string()
                }
            };
            println!(
                "    layer {}   d = {}, e = {}",
                k + 1,
                short(&d),
                short(&e)
            );
        }
    }
    println!(
        "  {:<12}pieces of the answer read out",
        format!("round {last}")
    );
    answer(o, &outs, n)?;
    print_count(&count);
    println!(
        "  has seen    {} own input; random pieces of the others' bits;",
        ["her", "his", "her"][me]
    );
    println!(
        "              {} opened bits (d and e, each under a fresh mask);",
        2 * count.ands
    );
    println!("              the answer");
    Ok(())
}

fn print_count(c: &Count) {
    println!(
        "  counted     {} rounds, {} messages and {} bytes sent,",
        c.rounds, c.messages, c.bytes
    );
    println!(
        "              {:.4} s from the first round to the answer",
        c.seconds
    );
}

fn answer(o: &Opts, outs: &[Vec<bool>], n: usize) -> Result<(), String> {
    match (o.what.as_str(), n) {
        ("who-earns-most", 2) => {
            let a = outs[0][0];
            let who = if a {
                "Ananya earns more"
            } else {
                "Bhuvan earns at least as much"
            };
            println!("  answer      Ananya's > Bhuvan's: {}, {who}", a as u8);
        }
        ("who-earns-most", _) => {
            let w = number(&outs[0]) as usize;
            let who = SHORT.get(w).ok_or("a winner who is not a friend")?;
            println!("  answer      winner {w}: {who} earns most");
        }
        ("aes", _) => {
            let got = hex(&bytes_of(&outs[0]));
            println!("  answer      ciphertext {got}");
            println!("              FIPS-197 C.1: {}", ok(got == AES_CIPHER));
            if got != AES_CIPHER {
                return Err("AES gave the wrong answer".into());
            }
        }
        _ => {
            let got = hex(&bytes_of(&outs[0]));
            println!("  answer      {}...", &got[..32]);
            println!(
                "              SHA-256(\"abc\"), FIPS 180-4: {}",
                ok(got == SHA_ABC)
            );
            if got != SHA_ABC {
                return Err("SHA-256 gave the wrong answer".into());
            }
        }
    }
    Ok(())
}

/// `huddle gmw-speed DIR [--runs N] [--seed S]`: AES-128 and SHA-256 on
/// shared bits, two friends and Malini as processes, N runs each.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let mut dir = "lab/circuits".to_string();
    let mut runs = 5;
    let mut seed = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--runs" => runs = num(it.next().ok_or("--runs N")?)?,
            "--seed" => seed = Some(num::<u64>(it.next().ok_or("--seed S")?)?),
            d => dir = d.to_string(),
        }
    }
    if !(1..=20).contains(&runs) {
        return Err("--runs: 1 to 20".into());
    }
    println!(
        "GMW, 2 friends and Malini as processes on 127.0.0.1, {runs} runs each"
    );
    println!("(time: Ananya's process, from the first round to the answer)");
    for (what, name) in [("aes", "aes_128.txt"), ("sha256", "sha256.txt")] {
        let file = Path::new(&dir).join(name).display().to_string();
        let o = Opts {
            what: what.into(),
            file: Some(file),
            seed,
            ..Opts::default()
        };
        let (c, _) = circuit(&o, 2)?;
        let mut times = Vec::new();
        let mut last = String::new();
        for _ in 0..runs {
            let outs = launch_all(&o)?;
            let a = &outs[2];
            let t: f64 = a
                .lines()
                .find(|l| l.trim_end().ends_with("to the answer"))
                .and_then(|l| l.split_whitespace().next())
                .and_then(|s| s.parse().ok())
                .ok_or("no time in Ananya's output")?;
            times.push(t);
            last = a.clone();
        }
        times.sort_by(f64::total_cmp);
        let med = times[times.len() / 2];
        let line = |key: &str| {
            last.lines()
                .find(|l| l.contains(key))
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let rounds: usize = line("counted")
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        println!();
        println!("  {name}  {}", counts(&c));
        println!(
            "    {}",
            line("  answer  ").trim_start_matches("answer").trim()
        );
        println!("    {}", line(": right").trim());
        println!(
            "    {}",
            line("counted").trim_start_matches("counted").trim()
        );
        println!(
            "    median {:.4} s (min {:.4}, max {:.4})",
            med,
            times[0],
            times[times.len() - 1]
        );
        println!(
            "    {:.1} µs per round ({} rounds)",
            med / rounds.max(1) as f64 * 1e6,
            rounds
        );
    }
    Ok(())
}
