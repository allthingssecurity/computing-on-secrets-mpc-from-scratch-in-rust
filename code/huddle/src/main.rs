//! The `huddle` command. Chapter 1 adds `huddle slips`; chapter 2 adds
//! `huddle cards`; chapter 3 adds `huddle pieces` and `huddle clock`;
//! chapter 4 adds `huddle shamir`; chapter 5 adds `huddle triples`;
//! chapter 6 adds `huddle ot`, `ot-triples`, `ot-views` and `ot-speed`;
//! chapter 7 adds `huddle bristol`, `gmw` and `gmw-speed`; chapter 8 adds
//! `huddle garble` and `garble-speed`; chapter 9 adds `huddle halfgates`
//! and `halfgates-speed`; chapter 10 adds `huddle psi`, `psi-lists`,
//! `psi-crack` and `psi-views`; chapter 11 adds `huddle mac`, `mac-speed`
//! and `cut-and-choose`; chapter 12 adds `huddle prio`, `prio-speed` and
//! `prio-trials`; chapter 13 adds `huddle turboshake`, `vdaf-vectors`,
//! `prio3-walk`, `prio3` and `prio3-speed`; chapter 14 adds `huddle
//! auction` and `auction-speed`; chapter 15 adds `huddle dap` and
//! `dap-speed`; chapter 16 adds `huddle leaks` and `huddle head`.

use huddle::cards::{self, Row};
use huddle::field::{Clock, FIELD64};
use huddle::friend::{self, Friend, NAMES, letter};
use huddle::random::Random;
use huddle::shamir;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const USAGE: &str = "usage:
  huddle slips NUMBER... [--seed S] [--spread R] [--log]
      one process per number (2 to 10 friends: A, B, C, ...), each
      listening on 127.0.0.1, ports 7500 and up
  huddle slips --me A --friends N NUMBER [--seed S] [--spread R] [--log]
      one friend only, for running each friend in a terminal of her own
  huddle cards ANANYA BHUVAN [--seed S] [--one-cut]
      one game of the five-card trick; each answer is yes or no
  huddle cards --games N [--seed S]
      N random games for each of the four pairs of answers
  huddle cards --every-cut
      every pair of cuts once, for each of the four pairs of answers
  huddle pieces NUMBER... [--clock HOURS] [--seed S] [--log]
      like slips, with pieces on a clock: Field64 unless --clock says
      (2 to 10 friends, ports 7500 and up)
  huddle pieces --me A --friends N NUMBER [--clock HOURS] [--seed S] [--log]
      one friend only, in a terminal of her own
  huddle clock --values N [--seed S]
      sums, differences, products and inverses on Field64 for N random
      pairs (and some edge cases), one per line, for a referee to check
  huddle shamir NUMBER... [--threshold T] [--clock HOURS] [--seed S]
         [--kill A..J] [--log]
      pieces on a line (any 2 of the friends finish, unless --threshold
      says), Field64 unless --clock says; --kill C stops Chitra's process
      once her pieces are sent, as if her laptop died
  huddle shamir --me A --friends N NUMBER [--threshold T] [--clock HOURS]
         [--seed S] [--dies-after-pieces] [--log]
      one friend only, in a terminal of her own
  huddle shamir --values N [--seed S]
      N random splits on Field64 and their read-backs, one per line, for
      a referee to check
  huddle triples X Y [--clock HOURS] [--seed S] [--log]
      Ananya's x times Bhuvan's y, in pieces held by Ananya, Bhuvan and
      Chitra (ports 7500 to 7502), with a triple that Malini, a fourth
      process, deals first; x and y are numbers, or yes (1) and no (0)
  huddle triples --me A --friends 3 [X] [--clock HOURS] [--seed S] [--log]
      one friend only (A brings x, B brings y, C brings nothing)
  huddle triples --malini --friends 3 [--clock HOURS] [--seed S] [--log]
      Malini only: deals one triple to the friends and stops
  huddle ot M0 M1 --choice C [--tiny] [--seed S] [--log]
      one oblivious transfer: Ananya (port 7500) offers the numbers M0
      and M1, Bhuvan takes message C (0 or 1) and Ananya never learns
      which; on RFC 7919's clock, or the 23-hour clock with --tiny
  huddle ot-triples X Y [--count N] [--seed S] [--log]
      Ananya and Bhuvan make N triples (1000 unless --count says) with
      oblivious transfer and no Malini, then multiply Ananya's x by
      Bhuvan's y with one of them; x and y are numbers, or yes and no
  huddle ot-views [--runs N] [--seed S]
      what Ananya sees in N OTs for each choice, counted
  huddle ot-speed [--runs N] [--count M] [--seed S]
      slow (clock-trick) and fast (extended) OTs, timed
  huddle bristol check DIR
      huddle's own circuits and the downloaded Bristol Fashion files in
      DIR (lab/circuits), each run in the clear against known answers
  huddle bristol run FILE HEX... [--wrong-order]
      one downloaded circuit on the given inputs (big-endian hex)
  huddle bristol own greater-than-2|greater-than-64|who-earns-most-64
      one of huddle's own circuits, as a Bristol Fashion file
  huddle gmw who-earns-most A B [C] [--seed S] [--log]
      GMW among 2 or 3 friends (ports 7500 and up), each a process
      given only her own salary, with Malini's triples of bits
  huddle gmw aes FILE [--seed S]  |  huddle gmw sha256 FILE [--seed S]
      the AES-128 or SHA-256 circuit on shared bits, 2 friends
  huddle gmw-speed DIR [--runs N] [--seed S]
      AES-128 and SHA-256 under GMW, timed
  huddle garble gate X Y
      the book's AND gate with one-byte keys: Ananya's bit X, Bhuvan's
      bit Y, the tray of four boxes and the one Bhuvan opens
  huddle garble who-earns-most A B [--seed S] [--log]
      a garbled comparator: Ananya (port 7500) locks the boxes, Bhuvan
      gets his keys by oblivious transfer and opens one box per tray
  huddle garble aes FILE [--seed S]
      the AES-128 circuit garbled: Ananya's key, Bhuvan's plaintext
  huddle garble-speed DIR [--runs N] [--seed S]
      the garbled comparator and AES-128, timed
  huddle halfgates gate X Y
      the book's XOR and AND gates with one offset and one-byte keys:
      XOR for free, AND as two half-gates
  huddle halfgates who-earns-most A B [--seed S] [--log]
  huddle halfgates aes FILE [--seed S]
      chapter 8's two processes with free XOR and half-gates
  huddle halfgates-speed DIR [--runs N]
      garbling and opening AES-128 in one process, timed
  huddle psi CHITRA_FILE BHUVAN_FILE [--tiny] [--seed S] [--keep-order]
         [--log]
      the contacts on both lists, and nothing else: Chitra (port 7502)
      and Bhuvan, each with her own file, one contact per line
  huddle psi --me C FILE [...] / huddle psi --me B FILE [...]
      one friend only, in a terminal of her own (start Chitra first)
  huddle psi-lists N_C N_B --shared K --out DIR [--seed S]
      made-up ten-digit phone numbers, two lists with K in common
  huddle psi-crack FILE --prefix DIGITS
      Bhuvan's shortcut (SHA-256 of each contact) reversed, by hashing
      every ten-digit number that starts with DIGITS
  huddle psi-views [--seed S]
      the bytes for different overlaps, and where a shared contact sits
  huddle psi-speed
      one lock on RFC 7919's clock, with a long key and a 256-bit one
  huddle mac average NUMBER... [--cheat add N] [--seed S] [--log]
      the friends' sum with a stamp on every piece: Ananya, Bhuvan,
      Chitra and Lalit (2 to 4 numbers, ports 7500 to 7503), after Malini
      deals stamped pieces; --cheat add N makes Lalit's process add N to
      the piece he reads out
  huddle mac-speed [--runs N]
      chapter 3's plain pieces against the stamped sum, timed
  huddle cut-and-choose [--copies K] [--trials T] [--seed S]
      Ananya garbles K copies, one bent; Bhuvan opens all but one
  huddle prio count|sum|histogram VALUE... [--bits N] [--buckets N]
         [--seed S] [--forge] [--log]
      a survey: one phone per value (Ananya, Bhuvan, Chitra, Dev, Esha,
      Lalit) sends it with a proof, in pieces, to Ananya's server (port
      7500) and Chitra's (7502), which check every report without
      seeing it; Lalit's phone sends values the rule refuses, and with
      --forge a forged proof for a count
  huddle prio --values N [--seed S]
      reports, pieces and verdicts, one per line, for a referee to check
  huddle prio-speed [--runs N]
      sizes, and one report's proof and check, timed
  huddle turboshake [FILE]
      RFC 9861's TurboSHAKE vectors (lab/rfc9861-turboshake.txt)
  huddle vdaf-vectors [DIR]
      the CFRG's Prio3Count, Prio3Sum and Prio3Histogram test vectors
      (lab/vdaf/test_vec), byte for byte, bad reports included
  huddle prio3-walk FILE
      one Prio3Count vector, step by step, beside the file's bytes
  huddle prio3 count|sum|histogram VALUE... [--max N] [--length N]
         [--chunk N] [--seed S] [--prio-reports FILE] [--tamper] [--log]
      the club's vote in Prio3 bytes: one phone per value, and one per
      line of FILE (reports the prio crate made), to Ananya's server
      (the leader, port 7500) and Chitra's (the helper, 7502); with
      --tamper the last phone changes one byte of the leader's share
  huddle prio3 --values N [--seed S]
      random reports and every byte made, for the draft's Python
      reference to check
  huddle prio3-speed [--runs N]
      sizes, and one report's shard and checks, timed
  huddle prio-trials [--trials N] [--seed S]
      valid and invalid reports counted on the 11-hour clock and Field64
  huddle auction [--bidders N] [--levels P] [--bids FILE] [--seed S]
         [--kill A|B|C] [--dies-after K] [--log]
      the rebuilt sugar-beet auction: three servers on ports 7500 to
      7502, Malini and the bid box (huddle auction --help for more)
  huddle auction-speed [--runs N]
      the whole auction N times, timed
  huddle dap [--seed S] [--min-batch N] [--lalit]
      three hospitals' month, DAP-shaped: a Client per hospital, the
      Leader (7500), the Helper (7502) and the Collector as processes;
      --lalit adds a Client whose one report counts twice
  huddle dap-speed [--runs N]
      one report's costs for a Client, the Leader and the Helper, timed
  huddle leaks timing|seed|collude|padding [--runs N] [--seed S]
      four leaks around the maths: a lock's time, a guessable seed,
      two servers that add their pieces, and Lalit's made-up reports
  huddle head [--clock N | --field64] [--secret X] [--rounds K]
         [--seed S] [--cheat] [--trials T]
      MPC in the head: Pallavi proves she knows x with x · x = y by
      running three imagined friends; Vikram opens two of three views
  huddle --version";

/// The book's runs use this first port; Ananya listens on it.
const FIRST_PORT: u16 = 7500;

struct Options {
    numbers: Vec<i64>,
    me: Option<usize>,
    friends: Option<usize>,
    seed: Option<u64>,
    spread: Option<i64>,
    clock: Option<u64>,
    threshold: Option<usize>,
    kill: Option<usize>,
    dies: bool,
    log: bool,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        numbers: Vec::new(),
        me: None,
        friends: None,
        seed: None,
        spread: None,
        clock: None,
        threshold: None,
        kill: None,
        dies: false,
        log: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--seed" => o.seed = Some(number(&value("--seed")?)?),
            "--spread" => o.spread = Some(number(&value("--spread")?)?),
            "--clock" => o.clock = Some(number(&value("--clock")?)?),
            "--friends" => o.friends = Some(number(&value("--friends")?)?),
            "--me" => o.me = Some(party(&value("--me")?)?),
            "--kill" => o.kill = Some(party(&value("--kill")?)?),
            "--threshold" => {
                o.threshold = Some(number(&value("--threshold")?)?)
            }
            "--dies-after-pieces" => o.dies = true,
            "--log" => o.log = true,
            _ => o.numbers.push(number(a)?),
        }
    }
    if o.spread.is_some_and(|s| s < 0) {
        return Err("--spread must be 0 or more".into());
    }
    Ok(o)
}

/// A party letter, A to J, as a friend's number: 0 for A.
fn party(v: &str) -> Result<usize, String> {
    let k = (0..NAMES.len()).find(|&k| v == letter(k).to_string());
    k.ok_or(format!("{v}: a party letter, A to J"))
}

fn number<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse()
        .map_err(|_| format!("not a whole number we can use: {s}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("huddle {}", huddle::VERSION);
            Ok(())
        }
        Some("slips") => parse(&args[1..]).and_then(|o| {
            if o.clock.is_some() {
                return Err("slips: no --clock; try huddle pieces".into());
            }
            match o.me {
                Some(me) => one_friend(&o, me, "slips"),
                None => launch(&o, "slips"),
            }
        }),
        Some("cards") => cards_command(&args[1..]),
        Some("pieces") => parse(&args[1..]).and_then(|o| {
            if o.spread.is_some() {
                return Err("pieces: no --spread on a clock: every piece \
                            is any hour"
                    .into());
            }
            match o.me {
                Some(me) => one_friend(&o, me, "pieces"),
                None => launch(&o, "pieces"),
            }
        }),
        Some("clock") => clock_command(&args[1..]),
        Some("triples") => triples_command(&args[1..]),
        Some("ot") => huddle::ot_cmd::ot_command(&args[1..]),
        Some("ot-triples") => huddle::ot_cmd::triples_command(&args[1..]),
        Some("ot-views") => huddle::ot_cmd::views_command(&args[1..]),
        Some("ot-speed") => huddle::ot_cmd::speed_command(&args[1..]),
        Some("bristol") => huddle::gmw_cmd::bristol_command(&args[1..]),
        Some("gmw") => huddle::gmw_cmd::gmw_command(&args[1..]),
        Some("gmw-speed") => huddle::gmw_cmd::speed_command(&args[1..]),
        Some("garble") => huddle::garble_cmd::garble_command(&args[1..]),
        Some("garble-speed") => huddle::garble_cmd::speed_command(&args[1..]),
        Some("halfgates") => {
            huddle::halfgates_cmd::halfgates_command(&args[1..])
        }
        Some("halfgates-speed") => {
            huddle::halfgates_cmd::speed_command(&args[1..])
        }
        Some("psi") => huddle::psi_cmd::psi_command(&args[1..]),
        Some("psi-lists") => huddle::psi_cmd::lists_command(&args[1..]),
        Some("psi-crack") => huddle::psi_cmd::crack_command(&args[1..]),
        Some("psi-speed") => huddle::psi_cmd::speed_command(&args[1..]),
        Some("psi-views") => huddle::psi_cmd::views_command(&args[1..]),
        Some("mac") => huddle::mac_cmd::mac_command(&args[1..]),
        Some("mac-speed") => huddle::mac_cmd::speed_command(&args[1..]),
        Some("cut-and-choose") => huddle::mac_cmd::cut_command(&args[1..]),
        Some("prio") => huddle::prio_cmd::prio_command(&args[1..]),
        Some("prio-speed") => huddle::prio_cmd::speed_command(&args[1..]),
        Some("prio-trials") => huddle::prio_cmd::trials_command(&args[1..]),
        Some("turboshake") => huddle::prio3_cmd::turboshake_command(&args[1..]),
        Some("vdaf-vectors") => huddle::prio3_cmd::vectors_command(&args[1..]),
        Some("prio3-walk") => huddle::prio3_cmd::walk_command(&args[1..]),
        Some("prio3") => huddle::prio3_cmd::prio3_command(&args[1..]),
        Some("prio3-speed") => huddle::prio3_cmd::speed_command(&args[1..]),
        Some("auction") => huddle::auction_cmd::auction_command(&args[1..]),
        Some("auction-speed") => huddle::auction_cmd::speed_command(&args[1..]),
        Some("dap") => huddle::dap_cmd::dap_command(&args[1..]),
        Some("dap-speed") => huddle::dap_cmd::speed_command(&args[1..]),
        Some("leaks") => huddle::leaks::leaks_command(&args[1..]),
        Some("head") => huddle::head_cmd::head_command(&args[1..]),
        Some("shamir") if args.iter().any(|a| a == "--values") => {
            values_command(&args[1..])
        }
        Some("shamir") => parse(&args[1..]).and_then(|o| {
            if o.spread.is_some() {
                return Err("shamir: no --spread on a clock".into());
            }
            match o.me {
                Some(me) => one_friend(&o, me, "shamir"),
                None => launch(&o, "shamir"),
            }
        }),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("huddle: error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// One friend's process: the evening, from her side of the table.
fn one_friend(o: &Options, me: usize, what: &str) -> Result<(), String> {
    let friends = o.friends.ok_or("--me needs --friends N")?;
    if !(2..=NAMES.len()).contains(&friends) || me >= friends {
        return Err(format!("--friends {friends} --me {}", letter(me)));
    }
    let [secret] = o.numbers[..] else {
        return Err("--me takes exactly one number: her own".into());
    };
    let friend = Friend {
        me,
        friends,
        secret,
        spread: o.spread.unwrap_or(1000),
        first_port: FIRST_PORT,
        log: o.log,
    };
    // Each friend tosses her own coins: seed + 0 for A, seed + 1 for B, ...
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s + me as u64),
        None => Random::Os,
    };
    if what == "shamir" {
        let t = o.threshold.unwrap_or(2);
        let evening = friend.run_shamir(&clock(o)?, t, o.dies, &mut coins)?;
        for line in evening.story {
            println!("{line}");
        }
        return Ok(());
    }
    if what == "pieces" {
        let evening = friend.run_on_clock(&clock(o)?, &mut coins)?;
        for line in evening.story {
            println!("{line}");
        }
        return Ok(());
    }
    let evening = friend.run(&mut coins)?;
    for line in evening.story {
        println!("{line}");
    }
    println!("  has seen    {}", evening.seen);
    Ok(())
}

/// The clock for `huddle pieces`: Field64 unless --clock names another.
fn clock(o: &Options) -> Result<Clock, String> {
    o.clock.map_or(Ok(FIELD64), Clock::new)
}

/// Starts one process per number, each given only its own number, and
/// prints what each printed, friend by friend. `what` is "slips",
/// "pieces" or "shamir". With --kill, one friend's process is stopped
/// (SIGKILL, as `kill -9` sends) as soon as she says her pieces are out.
fn launch(o: &Options, what: &str) -> Result<(), String> {
    let n = o.numbers.len();
    if !(2..=NAMES.len()).contains(&n) {
        return Err(format!(
            "give 2 to {} numbers, one per friend",
            NAMES.len()
        ));
    }
    let last = FIRST_PORT + n as u16 - 1;
    println!("{n} friends on 127.0.0.1, ports {FIRST_PORT} to {last}");
    let coins = match o.seed {
        Some(s) => format!("seed {s}"),
        None => "random from the OS".to_string(),
    };
    let mut flags = Vec::new();
    if o.kill.is_some() && what != "shamir" {
        return Err("--kill is for huddle shamir".into());
    }
    if o.kill.is_some_and(|k| k >= n) {
        return Err("--kill: no such friend".into());
    }
    if what == "shamir" {
        let c = clock(o)?;
        let t = o.threshold.unwrap_or(2);
        shamir::check_plan(&c, t, n).map_err(|e| e.to_string())?;
        let name = if c == FIELD64 { "Field64, " } else { "" };
        let shape = if t == 2 { "a line" } else { "a curve" };
        println!("pieces on {shape}, any {t} of {n} finish, {coins}");
        println!("on {name}a clock of {} hours", c.hours());
        flags.extend(["--clock".to_string(), c.hours().to_string()]);
        flags.extend(["--threshold".to_string(), t.to_string()]);
    } else if what == "pieces" {
        let c = clock(o)?;
        let name = if c == FIELD64 { "Field64, " } else { "" };
        println!("pieces on {name}a clock of {} hours, {coins}", c.hours());
        flags.extend(["--clock".to_string(), c.hours().to_string()]);
    } else {
        let spread = o.spread.unwrap_or(1000);
        println!("random slips from -{spread} to {spread}, {coins}");
        flags.extend(["--spread".to_string(), spread.to_string()]);
    }
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(s) = o.seed {
        flags.extend(["--seed".to_string(), s.to_string()]);
    }
    if o.log {
        flags.push("--log".to_string());
    }
    let mut children: Vec<Child> = Vec::new();
    for (k, x) in o.numbers.iter().enumerate() {
        let mut cmd = Command::new(&me);
        cmd.arg(what)
            .args(["--me", &letter(k).to_string()])
            .args(["--friends", &n.to_string()])
            .args(&flags);
        if o.kill == Some(k) {
            cmd.arg("--dies-after-pieces");
        }
        let child = cmd
            .arg(x.to_string())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match child {
            Ok(c) => children.push(c),
            Err(e) => {
                stop(&mut children);
                return Err(format!("starting {}: {e}", NAMES[k]));
            }
        }
    }
    // The friend whose laptop dies: read what she prints as she prints
    // it, and stop her process when she says it dies.
    let dying: Option<(usize, Arc<Mutex<Vec<String>>>)> = o.kill.map(|k| {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let out = children[k].stdout.take();
        let keep = Arc::clone(&lines);
        thread::spawn(move || {
            if let Some(out) = out {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    keep.lock().unwrap().push(line);
                }
            }
        });
        (k, lines)
    });
    let mut killed = false;
    // Wait for all; if one fails, the others would wait for her in vain.
    loop {
        let mut done = 0;
        if let Some((k, lines)) = &dying {
            let said = lines.lock().unwrap().iter().any(|l| l.contains("dies"));
            if said && !killed {
                let _ = children[*k].kill();
                let _ = children[*k].wait();
                killed = true;
            }
        }
        for (k, c) in children.iter_mut().enumerate() {
            if killed && dying.as_ref().is_some_and(|d| d.0 == k) {
                done += 1;
                continue;
            }
            match c.try_wait() {
                Ok(Some(s)) if !s.success() => {
                    let msg = output(c.stderr.take());
                    stop(&mut children);
                    return Err(msg
                        .trim()
                        .trim_start_matches("huddle: error: ")
                        .to_string());
                }
                Ok(Some(_)) => done += 1,
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if done == children.len() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    for (k, c) in children.iter_mut().enumerate() {
        match &dying {
            Some((d, lines)) if *d == k => {
                // Give the reader thread a moment to take the last lines.
                thread::sleep(Duration::from_millis(50));
                println!();
                for line in lines.lock().unwrap().iter() {
                    println!("{line}");
                }
                println!("  (stopped by the launcher, as kill -9 would)");
            }
            _ => print!("\n{}", output(c.stdout.take())),
        }
    }
    Ok(())
}

fn output<R: std::io::Read>(pipe: Option<R>) -> String {
    let mut s = String::new();
    if let Some(mut p) = pipe {
        let _ = p.read_to_string(&mut s);
    }
    s
}

fn stop(children: &mut [Child]) {
    for c in children.iter_mut() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

/// `huddle cards`: the five-card trick on a table that the program plays
/// for everyone (chapter 2).
fn cards_command(args: &[String]) -> Result<(), String> {
    let mut answers = Vec::new();
    let (mut seed, mut games) = (None, None);
    let (mut one_cut, mut every) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--seed" => seed = Some(number::<u64>(&value("--seed")?)?),
            "--games" => games = Some(number::<u32>(&value("--games")?)?),
            "--one-cut" => one_cut = true,
            "--every-cut" => every = true,
            "yes" => answers.push(true),
            "no" => answers.push(false),
            _ => return Err(format!("cards: yes or no, not {a}")),
        }
    }
    // Each friend cuts with her own coins: seed + 0 for A, seed + 1 for B.
    let coins = |k: u64| match seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    };
    let seed_text = match seed {
        Some(s) => format!("seed {s}"),
        None => "random from the OS".to_string(),
    };
    match (&answers[..], games, every) {
        ([a, b], None, false) => {
            one_game(*a, *b, one_cut, &seed_text, coins(0), coins(1));
            Ok(())
        }
        ([], Some(n), false) => {
            println!(
                "the five-card trick, {n} games for each pair of \
                 answers, {seed_text}"
            );
            let (mut ca, mut cb) = (coins(0), coins(1));
            let table: Vec<Vec<u32>> = PAIRS
                .iter()
                .map(|&(a, b)| cards::tally(a, b, n, &mut ca, &mut cb))
                .collect();
            print_tables(&table);
            Ok(())
        }
        ([], None, true) => {
            println!(
                "the five-card trick, every pair of cuts once \
                 (5 by Ananya, 5 by Bhuvan):\n\
                 25 games for each pair of answers"
            );
            let table: Vec<Vec<u32>> =
                PAIRS.iter().map(|&(a, b)| cards::every_cut(a, b)).collect();
            print_tables(&table);
            Ok(())
        }
        _ => Err("cards: two answers, or --games N, or --every-cut".into()),
    }
}

const PAIRS: [(bool, bool); 4] =
    [(true, true), (true, false), (false, true), (false, false)];

fn yes_no(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

/// One game, told step by step. The column on the right is what a table
/// with eyes would see; the friends see only the backs until the end.
fn one_game(
    a: bool,
    b: bool,
    one_cut: bool,
    seed_text: &str,
    mut coins_a: Random,
    mut coins_b: Random,
) {
    let mut g = cards::play(a, b, &mut coins_a, &mut coins_b);
    if one_cut {
        // Bhuvan's shortcut: Ananya cuts, Bhuvan does not.
        g.cut_b = 0;
        g.shown = cards::cut(g.laid, g.cut_a);
    }
    // The cards come last on every line: card symbols may be drawn
    // narrower or wider than the letters, and nothing should follow them.
    let backs = "? ? ? ? ?";
    let side = |yes| {
        if yes {
            "heart outside (yes)"
        } else {
            "heart inside (no)"
        }
    };
    let pa = cards::show(&g.laid[..2]);
    let pb = cards::show(&g.laid[3..]);
    println!("the five-card trick (den Boer, 1989), {seed_text}");
    println!("Ananya says {}, Bhuvan says {}\n", yes_no(a), yes_no(b));
    println!("{:<48}{pa}", format!("Ananya lays her pair, {}", side(a)));
    println!("{:<48}♠", "Chitra lays the middle spade");
    println!("{:<48}{pb}", format!("Bhuvan lays his pair, {}", side(b)));
    let step = |what: String, r: &Row| {
        println!("{what:<20}{backs}   the table sees  {}", cards::show(r));
    };
    step("  on the table".into(), &g.laid);
    step(
        format!("Ananya cuts {}", g.cut_a),
        &cards::cut(g.laid, g.cut_a),
    );
    if one_cut {
        println!("Bhuvan does not cut");
    } else {
        step(format!("Bhuvan cuts {}", g.cut_b), &g.shown);
    }
    let circle = cards::show(&g.shown);
    println!("{:<48}{circle}", "  turned up, a circle");
    println!(
        "  hearts together?  {}",
        if cards::hearts_together(&g.shown) {
            "yes: both said yes"
        } else {
            "no: not both said yes"
        }
    );
    if one_cut {
        let back = cards::turn_back(g.shown, g.cut_a);
        let heart_out = back[4] == cards::Card::Heart;
        println!("\nAnanya turns the circle back by her {}:", g.cut_a);
        println!(
            "{:<48}{}",
            "  the row as it was laid down",
            cards::show(&back)
        );
        println!(
            "{:<48}{}",
            format!("  Bhuvan's pair, {}", side(heart_out)),
            cards::show(&back[3..])
        );
    }
    println!("\nhas seen");
    println!(
        "  Ananya  her cut {}; her pair {pa}; circle {circle}",
        g.cut_a
    );
    if one_cut {
        println!("  Bhuvan  no cut; his pair {pb}; circle {circle}");
    } else {
        println!(
            "  Bhuvan  his cut {}; his pair {pb}; circle {circle}",
            g.cut_b
        );
    }
    println!("  Chitra  circle {circle}");
}

/// Two tables from the same counts: the answer each game gave, then how
/// often each of the ten circles was turned up.
fn print_tables(table: &[Vec<u32>]) {
    let circles = cards::all_circles();
    let heads = ["yes,yes", "yes,no", "no,yes", "no,no"];
    println!("\n  Ananya,Bhuvan   hearts together   hearts apart");
    for (k, counts) in table.iter().enumerate() {
        let together: u32 = counts[..5].iter().sum();
        let apart: u32 = counts[5..].iter().sum();
        println!("  {:<14}{together:>17}{apart:>15}", heads[k]);
    }
    let heads: String = heads.iter().map(|h| format!("{h:>8}")).collect();
    println!("\n  {heads}   turned up");
    for (i, c) in circles.iter().enumerate() {
        let row: String = table
            .iter()
            .map(|counts| format!("{:>8}", counts[i]))
            .collect();
        println!("  {row}   {}", cards::show(c));
    }
}

/// `huddle clock --values N`: pairs of hours on Field64, the edge cases
/// first (0, 1, the last hour, 2^32, ...) and then N random pairs, each
/// with its sum, difference, product and the first hour's inverse, one
/// line each. code/ch03-clock/referee.py checks every line against the
/// CFRG reference code.
fn clock_command(args: &[String]) -> Result<(), String> {
    let (mut values, mut seed) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--values" => values = Some(number::<u32>(&value("--values")?)?),
            "--seed" => seed = Some(number::<u64>(&value("--seed")?)?),
            _ => return Err(format!("clock: unknown argument {a}")),
        }
    }
    let n = values.ok_or("clock: --values N")?;
    let mut coins = seed.map_or(Random::Os, Random::Seeded);
    let f = FIELD64;
    let p = f.hours();
    let edges = [0, 1, 2, 3, 1 << 32, (1 << 32) - 1, 1 << 63, p - 2, p - 1];
    let mut pairs: Vec<(u64, u64)> = Vec::new();
    for &a in &edges {
        pairs.extend(edges.iter().map(|&b| (a, b)));
    }
    for _ in 0..n {
        pairs.push((coins.below(p), coins.below(p)));
    }
    // Written by hand rather than with println!, so that a reader who
    // pipes this into `head` gets a quiet stop, not a panic.
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let _ = (|| -> std::io::Result<()> {
        writeln!(out, "# clock {p} (Field64), {} pairs", pairs.len())?;
        for (a, b) in pairs {
            writeln!(out, "add {a} {b} = {}", f.add(a, b))?;
            writeln!(out, "sub {a} {b} = {}", f.sub(a, b))?;
            writeln!(out, "mul {a} {b} = {}", f.mul(a, b))?;
            match f.inv(a) {
                Some(i) => writeln!(out, "inv {a} = {i}")?,
                None => writeln!(out, "inv {a} = none")?,
            }
        }
        out.flush()
    })();
    Ok(())
}

/// `huddle shamir --values N`: N random splits on Field64 (with the edge
/// secrets 0, 1 and the last hour first), each followed by read-backs
/// from three groups of t friends. code/ch04-shamir/referee.py checks
/// every line with the CFRG reference code's own interpolation. Lines:
///   split T N | secret c1 c2 ... | y1 y2 ... yN
///   recover x1 x2 ... | y1 y2 ... | secret
fn values_command(args: &[String]) -> Result<(), String> {
    let (mut values, mut seed) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--values" => values = Some(number::<u32>(&value("--values")?)?),
            "--seed" => seed = Some(number::<u64>(&value("--seed")?)?),
            _ => return Err(format!("shamir --values: unknown argument {a}")),
        }
    }
    let count = values.ok_or("shamir: --values N")?;
    let mut coins = seed.map_or(Random::Os, Random::Seeded);
    let f = FIELD64;
    let p = f.hours();
    let list = |v: &[u64]| {
        let s: Vec<String> = v.iter().map(|h| h.to_string()).collect();
        s.join(" ")
    };
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut lines = vec![format!("# Field64, {count} splits and 3 edge cases")];
    for i in 0..count as u64 + 3 {
        let secret = match i {
            0 => 0,
            1 => 1,
            2 => p - 1,
            _ => coins.below(p),
        };
        // t from 1 to 5, n from t to 10, chosen by the coins too.
        let t = 1 + coins.below(5) as usize;
        let n = t + coins.below(11 - t as u64) as usize;
        let curve = shamir::random_curve(&f, secret, t, &mut coins)
            .map_err(|e| e.to_string())?;
        let ys: Vec<u64> = (1..=n as u64)
            .map(|x| shamir::height(&f, &curve, x))
            .collect();
        lines.push(format!("split {t} {n} | {} | {}", list(&curve), list(&ys)));
        // The first t friends, the last t, and t picked by the coins.
        let mut picked: Vec<usize> = (0..n).collect();
        for j in 0..t {
            let r = j + coins.below((n - j) as u64) as usize;
            picked.swap(j, r);
        }
        let groups = [
            (0..t).collect::<Vec<_>>(),
            (n - t..n).collect(),
            picked[..t].to_vec(),
        ];
        for g in groups {
            let pts: Vec<(u64, u64)> =
                g.iter().map(|&k| (k as u64 + 1, ys[k])).collect();
            let s = shamir::recover(&f, &pts).map_err(|e| e.to_string())?;
            let xs: Vec<u64> = pts.iter().map(|&(x, _)| x).collect();
            let hs: Vec<u64> = pts.iter().map(|&(_, h)| h).collect();
            lines.push(format!("recover {} | {} | {s}", list(&xs), list(&hs)));
        }
    }
    // Written by hand, so that a pipe into `head` stops quietly.
    let _ = (|| -> std::io::Result<()> {
        for l in lines {
            writeln!(out, "{l}")?;
        }
        out.flush()
    })();
    Ok(())
}

/// `huddle triples`: one product in pieces (chapter 5). Without --me or
/// --malini it starts the three friends, then Malini, each as a process of its
/// own, and prints Malini's story first (she deals before the friends have
/// any number in pieces), then each friend's.
fn triples_command(args: &[String]) -> Result<(), String> {
    let mut numbers = Vec::new();
    let mut rest = Vec::new();
    let mut malini = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "yes" => numbers.push(1),
            "no" => numbers.push(0),
            "--malini" => malini = true,
            "--log" => rest.push(a.clone()),
            "--seed" | "--clock" | "--friends" | "--me" => {
                rest.push(a.clone());
                rest.push(
                    it.next().cloned().ok_or(format!("{a} needs a value"))?,
                );
            }
            _ if a.starts_with("--") => {
                return Err(format!("triples: unknown argument {a}"));
            }
            _ => numbers.push(number::<u64>(a)?),
        }
    }
    let o = parse(&rest)?;
    let c = clock(&o)?;
    // Each friend tosses her own coins (seed + 0 for A, + 1 for B, ...);
    // Malini tosses hers with seed + 10, so that no friend shares them.
    let coins = |k: u64| match o.seed {
        Some(s) => Random::Seeded(s + k),
        None => Random::Os,
    };
    if malini {
        let friends = o.friends.ok_or("--malini needs --friends N")?;
        if !(2..=NAMES.len()).contains(&friends) {
            return Err(format!("--friends {friends}"));
        }
        let story = friend::deal_triple(
            &c,
            friends,
            FIRST_PORT,
            o.log,
            &mut coins(10),
        )?;
        for line in story {
            println!("{line}");
        }
        return Ok(());
    }
    for &v in &numbers {
        if v >= c.hours() {
            return Err(format!(
                "{v} does not fit on a clock of {} hours",
                c.hours()
            ));
        }
    }
    if let Some(me) = o.me {
        let friends = o.friends.ok_or("--me needs --friends N")?;
        if !(2..=NAMES.len()).contains(&friends) || me >= friends {
            return Err(format!("--friends {friends} --me {}", letter(me)));
        }
        let input = match (me, &numbers[..]) {
            (0 | 1, [v]) => Some(*v),
            (0 | 1, _) => {
                return Err("Ananya and Bhuvan bring one number".into());
            }
            (_, []) => None,
            _ => {
                return Err(
                    "only Ananya (x) and Bhuvan (y) bring a number".into()
                );
            }
        };
        let f = Friend {
            me,
            friends,
            secret: 0,
            spread: 0,
            first_port: FIRST_PORT,
            log: o.log,
        };
        let evening = f.run_triples(&c, input, &mut coins(me as u64))?;
        for line in evening.story {
            println!("{line}");
        }
        return Ok(());
    }
    let [x, y] = numbers[..] else {
        return Err("triples: two numbers, Ananya's x and Bhuvan's y".into());
    };
    println!("3 friends on 127.0.0.1, ports 7500 to 7502, and Malini");
    let name = if c == FIELD64 { "Field64, " } else { "" };
    let seed = match o.seed {
        Some(s) => format!("seed {s}"),
        None => "random from the OS".to_string(),
    };
    println!("one product in pieces, {seed}");
    println!("on {name}a clock of {} hours", c.hours());
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut flags = vec!["--clock".to_string(), c.hours().to_string()];
    if let Some(s) = o.seed {
        flags.extend(["--seed".to_string(), s.to_string()]);
    }
    if o.log {
        flags.push("--log".to_string());
    }
    let mut children: Vec<Child> = Vec::new();
    // The friends first, so that they are listening when Malini deals.
    let inputs = [Some(x), Some(y), None];
    let mut jobs: Vec<Vec<String>> = Vec::new();
    for (k, input) in inputs.iter().enumerate() {
        let mut a = vec!["triples".to_string(), "--me".to_string()];
        a.extend([letter(k).to_string(), "--friends".into(), "3".into()]);
        a.extend(flags.iter().cloned());
        if let Some(v) = input {
            a.push(v.to_string());
        }
        jobs.push(a);
    }
    let mut a = vec!["triples".to_string(), "--malini".to_string()];
    a.extend(["--friends".to_string(), "3".to_string()]);
    a.extend(flags.iter().cloned());
    jobs.push(a);
    for (k, job) in jobs.iter().enumerate() {
        let child = Command::new(&me)
            .args(job)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match child {
            Ok(c) => children.push(c),
            Err(e) => {
                stop(&mut children);
                return Err(format!("starting process {k}: {e}"));
            }
        }
    }
    // Wait for all four; if one fails, the others would wait in vain.
    loop {
        let mut done = 0;
        for c in children.iter_mut() {
            match c.try_wait() {
                Ok(Some(s)) if !s.success() => {
                    let msg = output(c.stderr.take());
                    stop(&mut children);
                    return Err(msg
                        .trim()
                        .trim_start_matches("huddle: error: ")
                        .to_string());
                }
                Ok(Some(_)) => done += 1,
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if done == children.len() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    // Malini's story first: she dealt before anything else happened.
    print!("\n{}", output(children[3].stdout.take()));
    for c in children.iter_mut().take(3) {
        print!("\n{}", output(c.stdout.take()));
    }
    Ok(())
}
