//! The chapter 16 command `huddle head`: Pallavi proves to Vikram that she
//! knows x with x × x = y, by running three imagined friends in her head
//! (huddle::head). Both live in one process; each has her own coins.

use crate::field::{Clock, FIELD64};
use crate::head::{
    self, FRIENDS, Pallavi, ROUND_BYTES, check, make_round, pair_name, short,
};
use crate::random::Random;

struct Opts {
    clock: Option<u64>,
    secret: Option<u64>,
    rounds: usize,
    seed: Option<u64>,
    cheat: bool,
    trials: Option<usize>,
    field64: bool,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts {
        clock: None,
        secret: None,
        rounds: 20,
        seed: None,
        cheat: false,
        trials: None,
        field64: false,
    };
    let num = |s: &str| {
        s.parse::<u64>()
            .map_err(|_| format!("not a whole number we can use: {s}"))
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value =
            |n: &str| it.next().cloned().ok_or(format!("{n} needs a value"));
        match a.as_str() {
            "--clock" => o.clock = Some(num(&value("--clock")?)?),
            "--secret" => o.secret = Some(num(&value("--secret")?)?),
            "--rounds" => o.rounds = num(&value("--rounds")?)? as usize,
            "--seed" => o.seed = Some(num(&value("--seed")?)?),
            "--trials" => o.trials = Some(num(&value("--trials")?)? as usize),
            "--cheat" => o.cheat = true,
            "--field64" => o.field64 = true,
            _ => return Err(format!("huddle head: what is {a}?")),
        }
    }
    Ok(o)
}

/// (2/3)^k as "1 in N", N = 3^k / 2^k rounded down; exact while 3^k
/// fits a u128 (k up to 80), else rounded to three figures.
pub fn one_in(k: usize) -> String {
    if k <= 1 {
        return "2/3".into();
    }
    if k <= 80 {
        let n = 3u128.pow(k as u32) / 2u128.pow(k as u32);
        return format!("1 in {n}");
    }
    let e = (k as f64 * 1.5f64.log10()).floor();
    let m = 1.5f64.powi(k as i32) / 10f64.powf(e);
    format!("1 in about {m:.2} · 10^{e}")
}

pub fn head_command(args: &[String]) -> Result<(), String> {
    let o = parse(args)?;
    let clock = if o.field64 {
        FIELD64
    } else {
        Clock::new(o.clock.unwrap_or(11))?
    };
    let name = if o.field64 {
        "Field64".to_string()
    } else {
        format!("the {}-hour clock", clock.hours())
    };
    let mut pallavi = match o.seed {
        Some(s) => Random::Seeded(s),
        None => Random::Os,
    };
    let mut vikram = match o.seed {
        Some(s) => Random::Seeded(s + 1),
        None => Random::Os,
    };
    let x = match o.secret {
        Some(x) if x < clock.hours() => x,
        Some(x) => return Err(format!("{x} is not an hour of {name}")),
        None if o.field64 => pallavi.below(clock.hours()),
        None => 9,
    };
    let y = clock.mul(x, x);
    if let Some(trials) = o.trials {
        return trials_run(&clock, &name, y, o.rounds, trials, o.seed);
    }
    let who = if o.cheat {
        Pallavi::Guesses
    } else {
        Pallavi::Knows(x)
    };
    match who {
        Pallavi::Knows(_) => println!(
            "Pallavi knows x with x · x = {y} on {name}; Vikram sees only the {y}"
        ),
        Pallavi::Guesses => println!(
            "Pallavi says she knows x with x · x = {y} on {name}; she does not"
        ),
    }
    match o.seed {
        Some(s) => println!(
            "up to {} rounds; Pallavi's coins from seed {s}, Vikram's from {}",
            o.rounds,
            s + 1
        ),
        None => println!("up to {} rounds; coins from the OS", o.rounds),
    }
    for k in 1..=o.rounds {
        let round = make_round(&clock, who, y, &mut pallavi);
        let sealed = round.sealed();
        let pick = vikram.below(3) as usize;
        let opened = round.open(pick);
        let verdict = check(&clock, y, &sealed, pick, &opened);
        if k == 1 {
            println!();
            println!("round 1, in full");
            let v = &round.views;
            let p: Vec<u64> = v.iter().map(|w| w.piece).collect();
            let r: Vec<u64> = v.iter().map(|w| w.random).collect();
            let z: Vec<u64> = v.iter().map(|w| w.result).collect();
            let sum = |n: &[u64]| n.iter().fold(0, |s, &a| clock.add(s, a));
            println!(
                "  pieces of x     A {}, B {}, C {}  (they add up to {})",
                p[0],
                p[1],
                p[2],
                sum(&p)
            );
            println!("  random numbers  A {}, B {}, C {}", r[0], r[1], r[2]);
            if let Some((j, fix)) = round.patched {
                println!(
                    "  changed         {}'s result, by {fix}, so they add up to {y}",
                    FRIENDS[j]
                );
            }
            println!(
                "  results         A {}, B {}, C {}  (they add up to {})",
                z[0],
                z[1],
                z[2],
                sum(&z)
            );
            for (i, s) in sealed.seals.iter().enumerate() {
                println!("  seal of {:<7} {}", FRIENDS[i], short(s));
            }
            println!("  Vikram picks    {}", pair_name(pick));
            for (i, (w, salt)) in
                [(pick, &opened.first), ((pick + 1) % 3, &opened.second)]
            {
                println!(
                    "  opens {:<9} piece {}, random {}, result {}, salt {}",
                    FRIENDS[i],
                    w.piece,
                    w.random,
                    w.result,
                    short_salt(salt)
                );
            }
            let (a, b) = (&opened.first.0, &opened.second.0);
            if !o.field64 {
                println!(
                    "  {:<15} {}·{} + 2·{}·{} + {} - {} = {}",
                    format!("{} again", FRIENDS[pick]),
                    a.piece,
                    a.piece,
                    a.piece,
                    b.piece,
                    a.random,
                    b.random,
                    head::result(
                        &clock,
                        (a.piece, a.random),
                        (b.piece, b.random)
                    )
                );
            }
            match &verdict {
                Ok(()) => println!(
                    "  Vikram checks   both seals, {}'s result, the sum {y}: all pass",
                    FRIENDS[pick]
                ),
                Err(e) => println!("  Vikram checks   {e}: he refuses"),
            }
            if o.rounds > 1 {
                println!();
            }
            if verdict.is_err() {
                return Ok(());
            }
            continue;
        }
        match verdict {
            Ok(()) if k <= 6 || k == o.rounds => {
                println!("  round {k:>3}  opens {}: all pass", pair_name(pick))
            }
            Ok(()) => {
                if k == 7 {
                    println!("  ...");
                }
            }
            Err(e) => {
                println!("  round {k:>3}  opens {}: {e}", pair_name(pick));
                println!("Vikram refuses after {k} rounds");
                return Ok(());
            }
        }
    }
    println!(
        "Vikram accepts after {} rounds: {} bytes, {} per round",
        o.rounds,
        o.rounds * ROUND_BYTES,
        ROUND_BYTES
    );
    println!(
        "a Pallavi who did not know x would pass all {} with chance (2/3)^{}, {}",
        o.rounds,
        o.rounds,
        one_in(o.rounds)
    );
    Ok(())
}

fn short_salt(s: &[u8; 16]) -> String {
    format!("{}...", crate::json::hex(&s[..4]))
}

fn trials_run(
    clock: &Clock,
    name: &str,
    y: u64,
    rounds: usize,
    trials: usize,
    seed: Option<u64>,
) -> Result<(), String> {
    // Without --seed, one seed from the OS for the whole run: asking the
    // OS for every coin of 100,000 trials takes minutes, and a count of
    // cheats keeps no secret, so seeded coins are fine here.
    let s = seed.unwrap_or_else(|| Random::Os.next_u64());
    let (mut p, mut v) = (Random::Seeded(s), Random::Seeded(s.wrapping_add(1)));
    println!(
        "{trials} Pallavis who do not know x, {rounds} rounds each, on {name}"
    );
    let mut survived = 0usize;
    for _ in 0..trials {
        if head::cheat_survives(clock, y, rounds, &mut p, &mut v) {
            survived += 1;
        }
    }
    let expected = trials as f64 * (2.0f64 / 3.0).powi(rounds as i32);
    println!(
        "  survived {survived}; expected {trials} · (2/3)^{rounds} = {expected:.1}"
    );
    Ok(())
}
