//! Chapter 4, your turn (exercise 3): any three of five.
//! Fill in `my_pieces` and `my_read_back` below, then run, in the code
//! folder,
//!   cargo run -q --release --example ch04_yourturn
//! It tells you whether every three of the five friends find the salary,
//! and every two do not. `-- --answers` runs the book's answer
//! (code/ch04-shamir/answers/three_of_five.rs) instead.

use huddle::random::Random;

#[path = "../../ch04-shamir/answers/three_of_five.rs"]
mod answers;

const SALARY: u64 = 92;
const NAMES: [&str; 5] = ["Ananya", "Bhuvan", "Chitra", "Dev", "Esha"];

/// YOUR TURN. Split `salary` on Field64 for five friends so that any three
/// can read it back, and return the five pieces, Ananya's (x = 1) first.
/// `huddle::shamir::split(&huddle::field::FIELD64, salary, t, n, coins)`
/// does it: what are t and n?
fn my_pieces(salary: u64, coins: &mut Random) -> Vec<u64> {
    let _ = (salary, coins); // write your code here
    Vec::new()
}

/// YOUR TURN. Read the salary back from some friends' points, each
/// (x, piece): `huddle::shamir::recover(&huddle::field::FIELD64, points)`.
fn my_read_back(points: &[(u64, u64)]) -> u64 {
    let _ = points; // write your code here
    0
}

/// Every group of `size` friends out of five, as lists of party numbers.
fn groups(size: usize) -> Vec<Vec<usize>> {
    let mut all = Vec::new();
    for mask in 0u32..32 {
        if mask.count_ones() as usize == size {
            all.push((0..5).filter(|k| mask >> k & 1 == 1).collect());
        }
    }
    all
}

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let split = |coins: &mut Random| {
        if answers {
            answers::pieces(SALARY, coins)
        } else {
            my_pieces(SALARY, coins)
        }
    };
    let read = |pts: &[(u64, u64)]| {
        if answers {
            answers::read_back(pts)
        } else {
            my_read_back(pts)
        }
    };
    let name = if answers { "The book's" } else { "Your" };
    println!("{name} pieces of {SALARY}, any 3 of 5 (seed 20261210)");
    let pieces = split(&mut Random::Seeded(20261210));
    if pieces.len() != 5 {
        println!("  not yet: {} pieces, one per friend wanted", pieces.len());
        return;
    }
    for (k, p) in pieces.iter().enumerate() {
        println!("  {:<7} x = {}  {p}", NAMES[k], k + 1);
    }
    let point = |k: usize| (k as u64 + 1, pieces[k]);
    let threes = groups(3);
    let found = |g: &Vec<usize>| {
        let pts: Vec<(u64, u64)> = g.iter().map(|&k| point(k)).collect();
        read(&pts) == SALARY
    };
    let three_ok = threes.iter().filter(|g| found(g)).count();
    let twos = groups(2);
    let two_ok = twos.iter().filter(|g| found(g)).count();
    println!(
        "  any 3 of the 5: {three_ok} of {} groups find {SALARY}",
        threes.len()
    );
    println!(
        "  any 2 of the 5: {two_ok} of {} pairs find {SALARY}",
        twos.len()
    );
    let again = split(&mut Random::Seeded(20261211));
    let fresh = again.len() == 5 && again != pieces;
    if three_ok == threes.len() && two_ok == 0 && fresh {
        println!("  right: every three find the salary, no two do, and");
        println!("  other coins give other pieces");
    } else if three_ok < threes.len() {
        println!("  not yet: some three friends do not find {SALARY}");
    } else if two_ok > 0 {
        println!("  not yet: two friends found {SALARY}: is the curve a bend?");
    } else {
        println!("  not yet: the pieces do not change with the coins");
    }
}
