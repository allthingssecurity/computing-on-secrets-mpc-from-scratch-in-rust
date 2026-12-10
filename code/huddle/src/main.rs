//! The `huddle` command. Chapter 1 adds `huddle slips`.

use huddle::friend::{Friend, NAMES, letter};
use huddle::random::Random;
use std::process::{Child, Command, ExitCode, Stdio};
use std::thread;
use std::time::Duration;

const USAGE: &str = "usage:
  huddle slips NUMBER... [--seed S] [--spread R] [--log]
      one process per number (2 to 10 friends: A, B, C, ...), each
      listening on 127.0.0.1, ports 7500 and up
  huddle slips --me A --friends N NUMBER [--seed S] [--spread R] [--log]
      one friend only, for running each friend in a terminal of her own
  huddle --version";

/// The book's runs use this first port; Ananya listens on it.
const FIRST_PORT: u16 = 7500;

struct Options {
    numbers: Vec<i64>,
    me: Option<usize>,
    friends: Option<usize>,
    seed: Option<u64>,
    spread: i64,
    log: bool,
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        numbers: Vec::new(),
        me: None,
        friends: None,
        seed: None,
        spread: 1000,
        log: false,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| {
            it.next().cloned().ok_or(format!("{name} needs a value"))
        };
        match a.as_str() {
            "--seed" => o.seed = Some(number(&value("--seed")?)?),
            "--spread" => o.spread = number(&value("--spread")?)?,
            "--friends" => o.friends = Some(number(&value("--friends")?)?),
            "--me" => {
                let v = value("--me")?;
                let k = (0..NAMES.len()).find(|&k| v == letter(k).to_string());
                o.me = Some(k.ok_or(format!("--me {v}: a letter, A to J"))?);
            }
            "--log" => o.log = true,
            _ => o.numbers.push(number(a)?),
        }
    }
    if o.spread < 0 {
        return Err("--spread must be 0 or more".into());
    }
    Ok(o)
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
        Some("slips") => parse(&args[1..]).and_then(|o| match o.me {
            Some(me) => one_friend(&o, me),
            None => launch(&o),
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
fn one_friend(o: &Options, me: usize) -> Result<(), String> {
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
        spread: o.spread,
        first_port: FIRST_PORT,
        log: o.log,
    };
    // Each friend tosses her own coins: seed + 0 for A, seed + 1 for B, ...
    let mut coins = match o.seed {
        Some(s) => Random::Seeded(s + me as u64),
        None => Random::Os,
    };
    let evening = friend.run(&mut coins)?;
    for line in evening.story {
        println!("{line}");
    }
    println!("  has seen    {}", evening.seen);
    Ok(())
}

/// Starts one process per number, each given only its own number, and
/// prints what each printed, friend by friend.
fn launch(o: &Options) -> Result<(), String> {
    let n = o.numbers.len();
    if !(2..=NAMES.len()).contains(&n) {
        return Err(format!(
            "give 2 to {} numbers, one per friend",
            NAMES.len()
        ));
    }
    let last = FIRST_PORT + n as u16 - 1;
    println!("{n} friends on 127.0.0.1, ports {FIRST_PORT} to {last}");
    println!(
        "random slips from -{} to {}, {}",
        o.spread,
        o.spread,
        match o.seed {
            Some(s) => format!("seed {s}"),
            None => "random from the OS".to_string(),
        }
    );
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut flags = vec!["--spread".to_string(), o.spread.to_string()];
    if let Some(s) = o.seed {
        flags.extend(["--seed".to_string(), s.to_string()]);
    }
    if o.log {
        flags.push("--log".to_string());
    }
    let mut children: Vec<Child> = Vec::new();
    for (k, x) in o.numbers.iter().enumerate() {
        let child = Command::new(&me)
            .arg("slips")
            .args(["--me", &letter(k).to_string()])
            .args(["--friends", &n.to_string()])
            .args(&flags)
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
    // Wait for all; if one fails, the others would wait for her in vain.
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
    for c in children.iter_mut() {
        print!("\n{}", output(c.stdout.take()));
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
