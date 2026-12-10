//! Chapter 14, your turn, exercise 3: the book's answer. Lalit reads each of
//! Chitra's points as if it were demand - supply itself: an hour in the
//! lower half of the clock as a positive number, in the upper half as a
//! negative one, and guesses the highest level that looks positive (1 if
//! none does). Any other rule does as well and as badly: the points are
//! random hours, the same for both books.

pub fn guess(chitra: &[u64]) -> Option<usize> {
    let half = huddle::auction::P / 2;
    let looks_positive = |&z: &u64| z < half;
    Some(chitra.iter().rposition(looks_positive).map_or(1, |j| j + 1))
}
