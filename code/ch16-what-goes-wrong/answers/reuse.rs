//! Chapter 16, exercise 3: the book's answer. Esha hid two numbers with
//! the same mask: hidden = number + mask, on Field64. Bhuvan saw both
//! hidden numbers and knows one of the two numbers.

use huddle::field::FIELD64;

/// (first + mask) - (second + mask) = first - second: the mask drops out
/// (chapter 3's pad, used twice). Add the second back, and the first is
/// there.
pub fn recover(hidden_first: u64, hidden_second: u64, second: u64) -> u64 {
    let gap = FIELD64.sub(hidden_first, hidden_second);
    FIELD64.add(gap, second)
}
