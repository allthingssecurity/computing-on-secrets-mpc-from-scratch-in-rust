//! Chapter 8, your turn (exercise 3): "is Bhuvan's salary above
//! ₹90,000?", as a garbled circuit. Ananya brings the line, 90 (in
//! thousands), as her input; Bhuvan brings his salary. Fill in `my_above`
//! below, then run, in the code folder,
//!   cargo run -q --release --example ch08_yourturn
//! The example builds your circuit, garbles it as Ananya would, hands
//! Bhuvan the keys for his salary's bits (as chapter 6's oblivious
//! transfer would; both sides are in this one process), lets him open one
//! box per tray, and compares the answer with the clear for several
//! salaries. `-- --answers` runs the book's answer
//! (code/ch08-garbled/answers/threshold.rs) instead.

use huddle::bristol::{Builder, bits_u64};
use huddle::garble::{self, Key};
use huddle::random::Random;

#[path = "../../ch08-garbled/answers/threshold.rs"]
mod answers;

/// YOUR TURN. `line` holds the wires of Ananya's input (the line, 90),
/// `salary` the wires of Bhuvan's, each lowest bit first. Add gates with
/// `c` (chapter 7's `greater_than`, `xor`, `and`, `inv`) and return the
/// wire that is 1 exactly when the salary is above the line.
fn my_above(
    c: &mut Builder,
    line: &[usize],
    salary: &[usize],
) -> Option<usize> {
    let _ = (c, line, salary); // write your code here
    None
}

type Above = fn(&mut Builder, &[usize], &[usize]) -> Option<usize>;

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let pick: Above = if answers { answers::above } else { my_above };
    println!("Your circuit: is Bhuvan's salary above 90 (thousand rupees)?");
    for (k, salary) in [89u64, 90, 91, 97, 0, u64::MAX].into_iter().enumerate()
    {
        let mut c = Builder::new(&[64, 64]);
        let (line, his) = (c.input(0), c.input(1));
        let Some(out) = pick(&mut c, &line, &his) else {
            println!("  not yet: no circuit (my_above returned None)");
            return;
        };
        let circuit = c.finish(&[vec![out]]);
        let mut coins = Random::Seeded(20261210 + k as u64);
        let (g, keys) = garble::garble(&circuit, &mut coins).expect("garble");
        let bits = [bits_u64(90, 64), bits_u64(salary, 64)].concat();
        let held: Vec<Key> = bits
            .iter()
            .enumerate()
            .map(|(w, &b)| keys[w][b as usize])
            .collect();
        let outs = garble::evaluate(&circuit, &g, &held).expect("evaluate");
        let got = garble::decode(&g, &outs)[0];
        if got != (salary > 90) {
            println!(
                "  not yet: for {salary} your circuit says {}, the clear says {}",
                got as u8,
                (salary > 90) as u8
            );
            return;
        }
        println!(
            "  {salary:>20}: above 90? {}  ({} trays; Bhuvan opened {} boxes)",
            got as u8,
            g.trays.len(),
            g.trays.len()
        );
    }
    println!("  right: the same answer as the clear, every time");
}
