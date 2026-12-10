//! Chapter 14, your turn (exercise 3): Lalit wants to sell his contracts at
//! the clearing price exactly, which only makes sense if he knows where
//! the auction will clear. Chitra, running server C, shows him all she
//! has: her points of demand - supply at every level. Fill in `my_guess`,
//! Lalit's guess of the clearing level (1 to 5) from her points, then run,
//! in the code folder,
//!   cargo run -q --release --example ch14_yourturn
//! It builds two books of bids that clear at different levels and shows
//! what Chitra's server holds for each. `-- --answers` runs the book's
//! answer (code/ch14-auction/answers/lalit.rs) instead.

use huddle::auction::{self, Bid, P, add, mul, sub};
use huddle::field::FIELD64;
use huddle::random::Random;

#[path = "../../ch14-auction/answers/lalit.rs"]
mod answers;

/// YOUR TURN. Chitra's points of demand - supply at levels 1 to 5 (on
/// Field64). Return Lalit's guess of the clearing level, or None.
fn my_guess(chitra: &[u64]) -> Option<usize> {
    let _ = chitra;
    None // write your code here
}

/// Section 14.2's five farms; with `greedy`, farm 1 wants 9 tons at
/// every price.
fn book(greedy: bool) -> Vec<Bid> {
    let b = |buy: [u64; 5], sell: [u64; 5]| Bid {
        buy: buy.to_vec(),
        sell: sell.to_vec(),
    };
    let first = if greedy { [9; 5] } else { [4, 4, 2, 2, 0] };
    vec![
        b(first, [0; 5]),
        b([3, 3, 3, 1, 1], [0; 5]),
        b([0; 5], [0, 1, 2, 3, 4]),
        b([0; 5], [1, 1, 2, 2, 3]),
        b([2, 2, 0, 0, 0], [0, 0, 1, 2, 2]),
    ]
}

/// Chitra's points (x = 3) of every amount in a book, where her point of
/// each amount is `her[k]`: the line through the amount at the wall and
/// her point is the one with slope (her point - amount) / 3, so any
/// amount fits any point she holds (chapter 4). Summed into her points
/// of demand - supply at each level.
fn chitra_points(bids: &[Bid], her: &[u64]) -> Vec<u64> {
    let mut z = vec![0; 5];
    let mut k = 0;
    for b in bids {
        for (j, (&q_buy, &q_sell)) in b.buy.iter().zip(&b.sell).enumerate() {
            for (q, sign) in [(q_buy, true), (q_sell, false)] {
                let m =
                    FIELD64.div(sub(her[k], q), 3).expect("3 has an inverse");
                let point = add(q, mul(3, m)); // her height at x = 3
                assert_eq!(point, her[k]);
                z[j] = if sign {
                    add(z[j], point)
                } else {
                    sub(z[j], point)
                };
                k += 1;
            }
        }
    }
    z
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} Lalit: his guess from Chitra's points, two books of bids");
    let (one, two) = (book(false), book(true));
    let (c1, c2) = (
        auction::clear_plain(&one, 5).level.map(|j| j + 1),
        auction::clear_plain(&two, 5).level.map(|j| j + 1),
    );
    println!(
        "  book 1      section 14.2's farms: clears at level {}",
        c1.unwrap()
    );
    println!(
        "  book 2      farm 1 wants 9 tons at every price: level {}",
        c2.unwrap()
    );
    let mut coins = Random::Seeded(20261214);
    let her: Vec<u64> = (0..50).map(|_| coins.below(P)).collect();
    let (z1, z2) = (chitra_points(&one, &her), chitra_points(&two, &her));
    println!("  Chitra's points of demand - supply, levels 1 to 5:");
    for (j, (a, b)) in z1.iter().zip(&z2).enumerate() {
        let same = if a == b {
            "same in both books"
        } else {
            "DIFFER"
        };
        println!("    level {}  {a:>20}  {same}", j + 1);
    }
    let (g1, g2) = if answers {
        (answers::guess(&z1), answers::guess(&z2))
    } else {
        (my_guess(&z1), my_guess(&z2))
    };
    match (g1, g2) {
        (Some(a), Some(b)) => {
            println!(
                "  Lalit guesses level {a} for book 1 and level {b} for book 2"
            );
            let right = [a == c1.unwrap(), b == c2.unwrap()];
            let n = right.iter().filter(|&&r| r).count();
            println!("  right for {n} of the 2 books");
            if a == b && z1 == z2 && n <= 1 {
                println!(
                    "  right: the same points give the same guess, so Lalit \
                     misses at least one book"
                );
            } else {
                println!("  not yet: a guess must come from the points alone");
            }
        }
        _ => println!("  not yet: Lalit has no guess (my_guess returns None)"),
    }
}
