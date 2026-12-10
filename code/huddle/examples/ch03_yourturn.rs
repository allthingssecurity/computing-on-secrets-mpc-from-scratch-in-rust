//! Chapter 3, your turn (exercise 3): the average, divided on the clock.
//! Fill in `my_thirds` below, then run, in the code folder,
//!   cargo run -q --release --example ch03_yourturn
//! It tells you whether your thirds are right. To let the CFRG reference
//! code check your arithmetic too, send its output to the referee:
//!   cargo run -q --release --example ch03_yourturn \
//!       | lab/vdaf-venv/bin/python ch03-clock/referee.py
//! `-- --answers` runs the book's answer (code/ch03-clock/answers/
//! thirds.rs) instead.

use huddle::field::FIELD64;
use huddle::share::add_up;

#[path = "../../ch03-clock/answers/thirds.rs"]
mod answers;

/// The totals the three friends read out in section 3.9's run (Field64,
/// seed 20261210). They add up to 258 on the clock.
const TOTALS: [u64; 3] = [
    18239245476553044349,
    10739401430558166530,
    7914841231717958021,
];

/// YOUR TURN. Each friend divides her own total by 3 on Field64, without
/// anyone adding the totals first. Dividing by 3 on the clock is
/// multiplying by one third: `FIELD64.inv(3)` gives it (an Option, since
/// 0 has none), and `FIELD64.mul(a, b)` multiplies. Return the three
/// thirds, in the friends' order.
fn my_thirds(totals: &[u64]) -> Vec<u64> {
    let _ = totals; // write your code here
    Vec::new()
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let (name, thirds) = if answers {
        ("The book's thirds", answers::thirds(&TOTALS))
    } else {
        ("Your thirds", my_thirds(&TOTALS))
    };
    // What you read goes to stderr; what the referee checks goes to
    // stdout, so that a pipe into referee.py carries only the arithmetic.
    eprintln!("{name}");
    if thirds.len() != 3 {
        eprintln!("  not yet: {} thirds, one per friend wanted", thirds.len());
        return;
    }
    let f = FIELD64;
    let sum = add_up(&f, &thirds);
    for (k, &third) in thirds.iter().enumerate() {
        eprintln!("  {} {third}", ["A", "B", "C"][k]);
        // A third, times 3, must give the total back.
        println!("mul {third} 3 = {}", f.mul(third, 3));
    }
    if let Some(i) = f.inv(3) {
        println!("inv 3 = {i}");
    }
    println!(
        "add {} {} = {}",
        thirds[0],
        thirds[1],
        f.add(thirds[0], thirds[1])
    );
    println!("add {} {} = {sum}", f.add(thirds[0], thirds[1]), thirds[2]);
    let back = TOTALS.iter().zip(&thirds).all(|(&t, &h)| f.mul(h, 3) == t);
    if back && sum == 86 {
        eprintln!("  right: each third times 3 is her total, and the thirds");
        eprintln!("  add up to {sum}, the average, on the clock");
    } else if !back {
        eprintln!("  not yet: a third times 3 should give her total back");
    } else {
        eprintln!("  not yet: the thirds add up to {sum}, not 86");
    }
}
