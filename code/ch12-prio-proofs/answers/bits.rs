//! Chapter 12, your turn, exercise 3: the book's answer. A score from 0
//! to 15 as its four bits, lowest first: 12 = 0 + 0 × 2 + 1 × 4 + 1 × 8,
//! so 0, 0, 1, 1.

pub fn bits(score: u64) -> Vec<u64> {
    (0..4).map(|i| (score >> i) & 1).collect()
}
