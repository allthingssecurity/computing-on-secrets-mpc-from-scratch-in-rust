//! Chapter 4, your turn, exercise 3: the book's answer. Any three of five
//! friends can read the salary back; two cannot.

use huddle::field::FIELD64;
use huddle::random::Random;
use huddle::shamir::{recover, split};

/// Five pieces of `salary` on Field64, any 3 of 5: the heights of a random
/// curve salary + a·x + b·x^2 at x = 1 to 5 (a bend: three points fix it).
pub fn pieces(salary: u64, coins: &mut Random) -> Vec<u64> {
    split(&FIELD64, salary, 3, 5, coins).expect("92 fits on Field64")
}

/// The wall's height from some friends' points: Lagrange's weighted mix.
pub fn read_back(points: &[(u64, u64)]) -> u64 {
    recover(&FIELD64, points).expect("five different x's, none of them 0")
}
