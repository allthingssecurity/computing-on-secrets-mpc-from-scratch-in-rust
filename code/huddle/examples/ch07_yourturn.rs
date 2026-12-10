//! Chapter 7, your turn (exercise 3): who earns most among three friends,
//! with huddle's two-friend comparator used twice. Fill in `my_winner`
//! below, then run, in the code folder,
//!   cargo run -q --release --example ch07_yourturn
//! `greater(i, j)` runs "is friend i's salary > friend j's?" on shared
//! bits between friends i and j (both in this one process, with Malini's
//! triples), and returns the opened answer; your code never sees a
//! salary. The example checks your winner against huddle's one-circuit
//! version for several sets of salaries, and prints what each
//! comparison opened. `-- --answers` runs the book's answer
//! (code/ch07-circuits/answers/winner.rs) instead.

use huddle::bristol::{bits_u64, greater_than, number, who_earns_most};
use huddle::gmw::run_local;

#[path = "../../ch07-circuits/answers/winner.rs"]
mod answers;

const NAMES: [&str; 3] = ["Ananya", "Bhuvan", "Chitra"];

/// YOUR TURN. The winner (0 Ananya, 1 Bhuvan, 2 Chitra), with a tie going
/// to the later friend. Call `greater(i, j)` at most twice.
fn my_winner(greater: &mut dyn FnMut(usize, usize) -> bool) -> usize {
    let _ = greater; // write your code here
    0
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let pick = if answers { answers::winner } else { my_winner };
    let gt = greater_than(64);
    let most = who_earns_most(64);
    println!("Your winner: the comparator twice, three friends");
    let sets = [[97, 89, 88], [88, 89, 97], [89, 97, 88], [90, 90, 80]];
    for (k, s) in sets.iter().enumerate() {
        let mut opened = Vec::new();
        let mut calls = 0;
        let mut greater = |i: usize, j: usize| -> bool {
            calls += 1;
            let ins = [bits_u64(s[i], 64), bits_u64(s[j], 64)];
            let (out, _) = run_local(&gt, &ins, 20261210 + k as u64)
                .expect("a comparison");
            let bit = out[0][0];
            opened.push(format!("{} > {}: {}", NAMES[i], NAMES[j], bit as u8));
            bit
        };
        let yours = pick(&mut greater);
        let ins: Vec<Vec<bool>> = s.iter().map(|&x| bits_u64(x, 64)).collect();
        let (out, _) = run_local(&most, &ins, 20261210).expect("the circuit");
        let want = number(&out[0]) as usize;
        if calls == 0 {
            println!("  not yet: no comparison made (call greater)");
            return;
        }
        if calls > 2 || yours != want {
            println!(
                "  not yet: for {} {} {} you say {}, the circuit says {}",
                s[0],
                s[1],
                s[2],
                NAMES[yours.min(2)],
                NAMES[want]
            );
            return;
        }
        println!(
            "  {} {} {}: {} earns most; opened {}",
            s[0],
            s[1],
            s[2],
            NAMES[yours],
            opened.join(", then ")
        );
    }
    println!("  right: the same winner as the one circuit, every time");
}
