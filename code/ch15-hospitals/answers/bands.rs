//! Chapter 15, exercise 3: the book's answer. Four age bands, and the
//! Prio3 that counts one band per patient.

use huddle::prio3::Kind;

/// 18 to 39, 40 to 59, 60 to 74, and 75 or more.
pub fn band(age: u64) -> usize {
    match age {
        0..=39 => 0,
        40..=59 => 1,
        60..=74 => 2,
        _ => 3,
    }
}

/// One box out of four: a histogram, its check two boxes at a time.
pub const KIND: Kind = Kind::Histogram {
    length: 4,
    chunk: 2,
};
