//! Chapter 6, your turn (exercise 3): 100 triples with no Malini, then two
//! salaries' worth of products with them. Ananya and Bhuvan each draw
//! their own pieces of the masks; oblivious transfer makes the two mixed
//! tiles (both friends in this one process, the slow OTs skipped). Fill
//! in `my_triple` below, then run, in the code folder,
//!   cargo run -q --release --example ch06_yourturn
//! It checks all 100 triples, then works out 92 × 10 + 78 × 12 (each
//! friend's monthly salary in thousands times her bonus percentage) with
//! two of them. `-- --answers` runs the book's answer
//! (code/ch06-oblivious/answers/triple.rs) instead.

use huddle::field::FIELD64;
use huddle::ot_triples::mixed_local;
use huddle::random::Random;
use huddle::share::{add_up, split};
use huddle::triples::{Triple, disguise, product_piece};

#[path = "../../ch06-oblivious/answers/triple.rs"]
mod answers;

/// YOUR TURN. One friend's share of a triple from her own pieces a and
/// b of the masks and her pieces of the two mixed tiles. Use
/// `FIELD64.mul` and `FIELD64.add`.
fn my_triple(a: u64, b: u64, mixed: [u64; 2]) -> Triple {
    let _ = mixed; // write your code here
    Triple { a, b, c: 0 }
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let make = if answers { answers::triple } else { my_triple };
    let f = FIELD64;
    let mut coins = Random::Seeded(20261210);
    let n = 100;
    let draw = |coins: &mut Random| -> Vec<u64> {
        (0..n).map(|_| coins.below(f.hours())).collect()
    };
    let (a_a, b_a, a_b, b_b) = (
        draw(&mut coins),
        draw(&mut coins),
        draw(&mut coins),
        draw(&mut coins),
    );
    // Mixed tile 1: Ananya offers for her a's, Bhuvan chooses with his b's.
    let (one_a, one_b) = mixed_local(&f, &a_a, &b_b, &mut coins);
    // Mixed tile 2: the other way round.
    let (two_b, two_a) = mixed_local(&f, &a_b, &b_a, &mut coins);
    let ananya: Vec<Triple> = (0..n)
        .map(|k| make(a_a[k], b_a[k], [one_a[k], two_a[k]]))
        .collect();
    let bhuvan: Vec<Triple> = (0..n)
        .map(|k| make(a_b[k], b_b[k], [one_b[k], two_b[k]]))
        .collect();
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} triples: {n} made by Ananya and Bhuvan, no Malini");
    // For checking only: put each triple's two shares together.
    for k in 0..n {
        let (ta, tb) = (&ananya[k], &bhuvan[k]);
        let (a, b) = (f.add(ta.a, tb.a), f.add(ta.b, tb.b));
        if f.add(ta.c, tb.c) != f.mul(a, b) {
            println!("  not yet: triple {k} has c different from a · b");
            return;
        }
    }
    println!("  all {n}: c = a · b");
    // Two salaries' worth: salary × bonus% for each, both in pieces.
    let pairs = [(92, 10), (78, 12)];
    let mut total = [0u64; 2];
    for (k, &(x, y)) in pairs.iter().enumerate() {
        let (xs, ys) =
            (split(&f, x, 2, &mut coins), split(&f, y, 2, &mut coins));
        let (xs, ys) = (xs.unwrap(), ys.unwrap());
        let mine = [&ananya[k], &bhuvan[k]];
        let opened: Vec<(u64, u64)> = (0..2)
            .map(|j| disguise(&f, xs[j], ys[j], mine[j]))
            .collect();
        let d = add_up(&f, &[opened[0].0, opened[1].0]);
        let e = add_up(&f, &[opened[0].1, opened[1].1]);
        for j in 0..2 {
            let z = product_piece(&f, j == 0, d, e, mine[j]);
            total[j] = f.add(total[j], z);
        }
    }
    let sum = add_up(&f, &total);
    println!("  92 × 10 + 78 × 12 in pieces, opened: {sum}");
    if sum == 1856 {
        println!("  right: 920 + 936 = 1856, with triples nobody dealt");
    } else {
        println!("  not yet: the answer should be 1856");
    }
}
