//! Chapter 9, your turn (exercise 3): count before you measure. Three
//! friends' "who earns most?" (chapter 7's circuit, 64-bit salaries) as a
//! garbled circuit, with chapter 8's trays and with this chapter's free
//! XOR and half-gates. Fill in `my_count` below, then run, in the code
//! folder,
//!   cargo run -q --release --example ch09_yourturn
//! The example garbles the circuit both ways, measures the bytes Ananya
//! would send for the boxes, and compares them with your count; then it
//! opens the half-gates circuit for 97, 89 and 88. `-- --answers` runs
//! the book's answer (code/ch09-half-gates/answers/count.rs) instead.

use huddle::bristol::{Op, bits_u64, number, who_earns_most};
use huddle::garble;
use huddle::halfgates::{self, Hash, Hasher};
use huddle::random::Random;

#[path = "../../ch09-half-gates/answers/count.rs"]
mod answers;

/// YOUR TURN. A circuit has `and` AND gates, `xor` XOR gates, `not` NOT
/// gates and `outputs` answer wires. Return the bytes of boxes and
/// decoding dots (packed eight to a byte) that Ananya sends: first with
/// chapter 8's trays, then with free XOR and half-gates.
fn my_count(
    and: usize,
    xor: usize,
    not: usize,
    outputs: usize,
) -> Option<(usize, usize)> {
    let _ = (and, xor, not, outputs); // write your code here
    None
}

type Count = fn(usize, usize, usize, usize) -> Option<(usize, usize)>;

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let count: Count = if answers { answers::count } else { my_count };
    let c = who_earns_most(64);
    let (and, xor, not) =
        (c.count(Op::And), c.count(Op::Xor), c.count(Op::Inv));
    let outputs: usize = c.outputs.iter().sum();
    println!("Who earns most among three, 64-bit salaries:");
    println!("  {and} AND, {xor} XOR, {not} NOT, {outputs} answer wires");
    let Some((eight, nine)) = count(and, xor, not, outputs) else {
        println!("  not yet: no count (my_count returned None)");
        return;
    };
    let mut coins = Random::Seeded(20261210);
    let (g8, _) = garble::garble(&c, &mut coins).expect("garble");
    let h = Hasher::new(Hash::Aes);
    let (g9, nb) = halfgates::garble(&c, &h, &mut coins).expect("garble");
    let got = [garble::to_bytes(&g8).len(), halfgates::to_bytes(&g9).len()];
    for (name, want, got) in
        [("chapter 8 ", eight, got[0]), ("half-gates", nine, got[1])]
    {
        let verdict = if want == got { "right" } else { "not yet" };
        println!(
            "  {name}  your count {want:>6}, measured {got:>6}: {verdict}"
        );
        if want != got {
            return;
        }
    }
    let ins = [bits_u64(97, 64), bits_u64(89, 64), bits_u64(88, 64)];
    let held: Vec<_> = ins
        .concat()
        .iter()
        .enumerate()
        .map(|(w, &b)| nb.key(w, b))
        .collect();
    let outs = halfgates::evaluate(&c, &g9, &h, &held).expect("evaluate");
    let who = number(&halfgates::decode(&g9.decode, &outs));
    let name = ["Ananya", "Bhuvan", "Chitra"][who as usize];
    println!(
        "  97, 89 and 88 garbled with half-gates: {who}, {name} earns most"
    );
    println!(
        "  right: both counts match, {:.1} times fewer bytes",
        eight as f64 / nine as f64
    );
}
