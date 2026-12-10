// Chapter 3, your turn, exercise 3: one answer. Paste the body into
// `my_thirds` in huddle/examples/ch03_yourturn.rs, or run the example with
// `-- --answers`. huddle/tests/ch03_answers.rs checks it.

use huddle::field::FIELD64;

/// Each friend divides her own total by 3 on Field64: she multiplies it
/// by one third, the hour that times 3 gives 1. The three thirds are
/// pieces of the average: they add up to the sum divided by 3.
pub fn thirds(totals: &[u64]) -> Vec<u64> {
    let one_third = FIELD64.inv(3).expect("Field64 is a prime clock");
    totals.iter().map(|&t| FIELD64.mul(t, one_third)).collect()
}
