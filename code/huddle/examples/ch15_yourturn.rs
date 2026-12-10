//! Chapter 15, your turn (exercise 3): Dr Seema wants a third task, how
//! many patients fall in each of four age bands (18 to 39, 40 to 59, 60
//! to 74, 75 and over), without any hospital sharing an age. Fill in
//! `my_band` and `MY_KIND`, then run, in the code folder,
//!   cargo run -q --release --example ch15_yourturn
//! It makes one report per patient of the three hospitals' November,
//! runs them through a Leader, a Helper and the Collector (in one
//! process: huddle's dap::Month), and compares the answer with the ages
//! counted in the clear. `-- --answers` runs the book's answer
//! (code/ch15-hospitals/answers/bands.rs) instead.

use huddle::dap::{Interval, Month, Task};
use huddle::dap_cmd::{HOSPITALS, MONTH, NOVEMBER, patients};
use huddle::prio3::Kind;

#[path = "../../ch15-hospitals/answers/bands.rs"]
mod answers;

/// YOUR TURN. The band of an age: 0, 1, 2 or 3.
fn my_band(age: u64) -> usize {
    let _ = age;
    0 // write your code here
}

/// YOUR TURN. Which Prio3 counts one band per patient? Chapter 13 has
/// three, written in huddle as
///   Kind::Count
///   Kind::Sum { max: 511 }
///   Kind::Histogram { length: 4, chunk: 2 }   (chapter 13's chunks)
/// Count is a guess to be replaced.
const MY_KIND: Kind = Kind::Count;

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let (band, kind): (fn(u64) -> usize, Kind) = if answers {
        (answers::band, answers::KIND)
    } else {
        (my_band, MY_KIND)
    };
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} age bands: the three hospitals' November");
    let ages: Vec<u64> = (0..HOSPITALS.len())
        .flat_map(|k| patients(MONTH, k))
        .map(|p| p.age)
        .collect();
    let mut plain = [0u64; 4];
    for &a in &ages {
        plain[answers::band(a)] += 1;
    }
    let task = Task::new("age band, three hospitals", kind, 100);
    let mut m = Month::new(&task, 15);
    let mut reports = Vec::new();
    for (i, &a) in ages.iter().enumerate() {
        let b = band(a);
        let measurement = match kind {
            Kind::Count => u128::from(b > 0),
            _ => b as u128,
        };
        match m.report(measurement, NOVEMBER.start + (i as u64 % 30), false) {
            Ok(r) => reports.push(r),
            Err(e) => {
                println!("  not yet: an age of {a} gave band {b}: {e}");
                return;
            }
        }
    }
    let dropped = m.aggregate(&reports);
    let month = Interval {
        start: NOVEMBER.start,
        days: 30,
    };
    let (n, answer) = match m.collect(month) {
        Ok(x) => x,
        Err(e) => {
            println!("  not yet: the collection was refused: {e}");
            return;
        }
    };
    println!(
        "  {} reports, {dropped} rejected, {n} counted",
        reports.len()
    );
    println!("  {:<10}{:?}", "the task", kind);
    println!("  {:<10}{answer:?}", "answer");
    println!("  {:<10}{plain:?}", "in clear");
    if answer.len() == 4
        && answer.iter().zip(plain).all(|(&x, y)| x == y as u128)
    {
        println!("right: 18-39, 40-59, 60-74 and 75+ hold {plain:?}");
    } else {
        println!("not yet: the answer is not the four counts in the clear");
    }
}
