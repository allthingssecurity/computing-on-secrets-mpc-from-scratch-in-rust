//! Chapter 5, your turn (exercise 3): the friends' bonuses, added up.
//! Each friend's monthly salary (in thousands) and bonus percentage are in
//! pieces on Field64, and Malini has dealt three triples, one per product.
//! Fill in `my_disguise` and `my_product_piece` below, then run, in the
//! code folder,
//!   cargo run -q --release --example ch05_yourturn
//! It opens d and e for all three products in one round, adds the three
//! products' pieces, and says whether the friends get
//! 92 × 10 + 78 × 12 + 88 × 8 = 2560. `-- --answers` runs the book's
//! answer (code/ch05-triples/answers/bonus.rs) instead.

use huddle::field::FIELD64;
use huddle::random::Random;
use huddle::share::{add_up, split};
use huddle::triples::{Triple, deal};

#[path = "../../ch05-triples/answers/bonus.rs"]
mod answers;

const SALARY: [u64; 3] = [92, 78, 88];
const BONUS: [u64; 3] = [10, 12, 8];
const NAMES: [&str; 3] = ["Ananya", "Bhuvan", "Chitra"];

/// YOUR TURN. One friend's pieces of d = x - a and e = y - b, from her
/// pieces of x, y and the triple. Use `FIELD64.sub`.
fn my_disguise(x: u64, y: u64, t: &Triple) -> (u64, u64) {
    let _ = (x, y, t); // write your code here
    (0, 0)
}

/// YOUR TURN. Her piece of x × y once d and e are open: the rectangle's
/// tiles that she can make. `first` is true for Ananya only: she alone
/// adds the public tile. Use `FIELD64.add` and `FIELD64.mul`.
fn my_product_piece(first: bool, d: u64, e: u64, t: &Triple) -> u64 {
    let _ = (first, d, e, t); // write your code here
    0
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let f = FIELD64;
    let mut coins = Random::Seeded(20261210);
    // Salary k and bonus k in pieces: one piece in each friend's hands.
    let mut pieces = Vec::new();
    for k in 0..3 {
        let x = split(&f, SALARY[k], 3, &mut coins).unwrap();
        let y = split(&f, BONUS[k], 3, &mut coins).unwrap();
        pieces.push((x, y));
    }
    // Malini, the day before: one triple for each of the three products.
    let triples: Vec<Vec<Triple>> =
        (0..3).map(|_| deal(&f, 3, &mut coins).shares).collect();
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} bonuses: salary × bonus% for three friends, on Field64");
    // One round: every friend reads out her d and e pieces for all three
    // products at once; nothing in one product waits for another.
    let mut opened = Vec::new();
    for k in 0..3 {
        let (xs, ys) = &pieces[k];
        let mut ds = Vec::new();
        let mut es = Vec::new();
        for j in 0..3 {
            let t = &triples[k][j];
            let (d, e) = if answers {
                answers::disguise(xs[j], ys[j], t)
            } else {
                my_disguise(xs[j], ys[j], t)
            };
            ds.push(d);
            es.push(e);
        }
        opened.push((add_up(&f, &ds), add_up(&f, &es)));
    }
    // Each friend adds her pieces of the three products: a piece of the
    // sum (chapter 3), read out at the end.
    let mut total = vec![0u64; 3];
    for k in 0..3 {
        let (d, e) = opened[k];
        let want_d = f.sub(SALARY[k], add_up(&f, &triple_a(&triples[k])));
        if d != want_d {
            println!("  not yet: the d of {}'s product is wrong", NAMES[k]);
            return;
        }
        for j in 0..3 {
            let t = &triples[k][j];
            let z = if answers {
                answers::product_piece(j == 0, d, e, t)
            } else {
                my_product_piece(j == 0, d, e, t)
            };
            total[j] = f.add(total[j], z);
        }
    }
    for j in 0..3 {
        println!("  {:<7} reads out {}", NAMES[j], total[j]);
    }
    let sum = add_up(&f, &total);
    println!("  3 products, 3 triples, 1 round of d and e");
    println!("  sum of salary × bonus%: {sum}");
    if sum == 2560 {
        println!("  right: 920 + 936 + 704 = 2560, ₹25,600 a month");
    } else {
        println!("  not yet: the pieces do not add up to 2560");
    }
}

/// Malini's a, whole: only for the check above, which the friends could not
/// make themselves.
fn triple_a(t: &[Triple]) -> Vec<u64> {
    t.iter().map(|s| s.a).collect()
}
