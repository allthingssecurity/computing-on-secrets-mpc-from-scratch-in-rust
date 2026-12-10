//! Chapter 11, your turn (exercise 3): make Lalit bend a product. Ananya's
//! x = 3 and Bhuvan's y = 4 are stamped pieces on Field64, held by
//! Ananya, Bhuvan, Chitra and Lalit, with a stamped triple from Malini. Fill in
//! `my_bend`, the piece of d that Lalit reads out instead of the one the
//! recipe gives him, then run, in the code folder,
//!   cargo run -q --release --example ch11_yourturn
//! It opens d and e, checks both, and opens the product only if the
//! checks pass. `-- --answers` runs the book's answer
//! (code/ch11-cheats/answers/bend.rs) instead.

use huddle::field::FIELD64;
use huddle::mac::{Opening, product_at_one_table};
use huddle::random::Random;

#[path = "../../ch11-cheats/answers/bend.rs"]
mod answers;

const LALIT: usize = 3;

/// YOUR TURN. Lalit's piece of d, as he reads it out. The recipe says:
/// read out `d_piece` as it is. Make him bend it (`FIELD64.add`).
fn my_bend(d_piece: u64) -> u64 {
    d_piece // write your code here
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let f = FIELD64;
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} Lalit: 3 × 4 in stamped pieces, four friends, Field64");
    let read = |at: Opening, k: usize, v: u64| {
        if at == Opening::D && k == LALIT {
            if answers {
                answers::bend(v)
            } else {
                my_bend(v)
            }
        } else {
            v
        }
    };
    let mut coins = Random::Seeded(20261211);
    let o = product_at_one_table(&f, 3, 4, 4, &read, &mut coins);
    println!("  opened      d = {}", o.d);
    println!("              e = {}", o.e);
    println!("  checks      d: {}", o.check_de.0);
    println!("              e: {}", o.check_de.1);
    match (o.product, o.answer) {
        (None, _) => {
            println!("  stopped     a check is not 0: someone bent the");
            println!("              recipe. The product is never opened.");
            println!("  right: Lalit was caught before anyone heard a product");
        }
        (Some(_), Some(z)) => {
            println!("  product     {z}, every check 0");
            println!("  not yet: Lalit followed the recipe (3 × 4 = {z})");
        }
        (Some(z), None) => {
            println!("  product     {z}, its check not 0: stopped");
            println!("  not yet: bend d, not the product");
        }
    }
}
