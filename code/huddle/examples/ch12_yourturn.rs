//! Chapter 12, your turn (exercise 3): a survey of happiness with pay,
//! scores from 0 to 15, as a sum on Field64. Five phones follow the
//! recipe; Lalit's sends 99. Fill in `my_bits`, which writes a score as the
//! four numbers a phone sends (each 0 or 1, the lowest first), then run,
//! in the code folder,
//!   cargo run -q --release --example ch12_yourturn
//! Each report is proved, split for the two servers, checked on its
//! pieces and added to the total only if it is valid. `-- --answers` runs
//! the book's answer (code/ch12-prio-proofs/answers/bits.rs) instead.

use huddle::field::FIELD64;
use huddle::flp::{self, Rule};
use huddle::prio_cmd::lalit_encode;
use huddle::random::Random;
use huddle::share;

#[path = "../../ch12-prio-proofs/answers/bits.rs"]
mod answers;

/// YOUR TURN. A score from 0 to 15 as four numbers, each 0 or 1, the
/// lowest first: 12 is 8 + 4, so 0, 0, 1, 1. (`>>` and `& 1` help.)
fn my_bits(score: u64) -> Vec<u64> {
    let _ = score;
    Vec::new() // write your code here
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let f = FIELD64;
    let rule = Rule::Sum { bits: 4 };
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} survey: happiness with pay, 0 to 15, on Field64");
    let team = [("Ananya", 12), ("Bhuvan", 7), ("Chitra", 15), ("Dev", 9)];
    let team = [team.as_slice(), &[("Esha", 3)]].concat();
    let mut coins = Random::Seeded(20261212);
    let (mut total, mut valid) = (0, 0);
    let mut lalit_in = false;
    for (name, score) in team.iter().copied().chain([("Lalit", 99)]) {
        let meas = if name == "Lalit" {
            lalit_encode(rule, "99").expect("Lalit's 99")
        } else if answers {
            answers::bits(score)
        } else {
            my_bits(score)
        };
        if meas.len() != 4 {
            println!(
                "  not yet: {name}'s {score} gave {} numbers, 4 wanted",
                meas.len()
            );
            return;
        }
        let seeds = [coins.below(f.hours())];
        let proof = flp::prove(&f, rule, &meas, &seeds).expect("a proof");
        // The pieces: Ananya's server gets random numbers, Chitra's the
        // rest.
        let mut a = Vec::new();
        let mut c = Vec::new();
        for &h in meas.iter().chain(&proof) {
            let p = share::split(&f, h, 2, &mut coins).expect("an hour");
            a.push(p[0]);
            c.push(p[1]);
        }
        let rand: Vec<u64> = (0..rule.rand_len())
            .map(|_| coins.below(f.hours()))
            .collect();
        let va =
            flp::query(&f, rule, &a[..4], &a[4..], &rand, true).expect("A");
        let vc =
            flp::query(&f, rule, &c[..4], &c[4..], &rand, false).expect("C");
        let ok = flp::decide(&f, rule, &flp::open(&f, &[va, vc]));
        let shown: Vec<String> = meas.iter().map(|b| b.to_string()).collect();
        println!(
            "  {name:<8} {score:>3} as {:<10} {}",
            shown.join(" "),
            if ok { "valid" } else { "NOT valid: left out" }
        );
        if ok {
            total = f.add(total, rule.output(&f, &meas)[0]);
            valid += 1;
            lalit_in |= name == "Lalit";
        }
    }
    println!("  total    {total} from {valid} valid scores");
    let want: u64 = team.iter().map(|t| t.1).sum();
    if lalit_in {
        println!("  not yet: Lalit's 99 got in");
    } else if valid != team.len() || total != want {
        println!("  not yet: the five scores add up to {want}, not {total}");
    } else {
        println!(
            "  right: five valid scores add up to {want}, and Lalit's 99 was left out"
        );
    }
}
