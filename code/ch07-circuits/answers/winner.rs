//! Chapter 7, your turn, exercise 3: the book's answer. Who earns most
//! among three friends, with the two-friend comparator used twice.
//! `greater(i, j)` runs "is friend i's salary > friend j's?" on shared
//! bits between friends i and j, and returns the opened answer.

/// The winner: 0 Ananya, 1 Bhuvan, 2 Chitra (a tie goes to the later
/// friend, as in huddle's one-circuit version).
pub fn winner(greater: &mut dyn FnMut(usize, usize) -> bool) -> usize {
    // First Ananya against Bhuvan; the answer is opened, so everyone
    // knows who goes on to meet Chitra.
    let first = if greater(0, 1) { 0 } else { 1 };
    if greater(first, 2) { first } else { 2 }
}
