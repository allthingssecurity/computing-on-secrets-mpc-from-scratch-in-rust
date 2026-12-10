// Chapter 1, your turn, exercise 3: one answer. Paste the body into
// `my_totals` in huddle/examples/ch01_yourturn.rs, or run the example with
// `-- --answers`. huddle/tests/ch01_answers.rs checks it.

use huddle::random::Random;
use huddle::slips::{add_up, split};

/// Every friend writes her age as one slip per friend; slip j goes to
/// friend j (so friend i keeps slip i). Then each friend adds the slips
/// she holds. The totals, in order A to E, are what they read out.
pub fn totals(ages: &[i64], coins: &mut Random) -> Vec<i64> {
    let n = ages.len();
    let mut holds: Vec<Vec<i64>> = vec![Vec::new(); n];
    for &age in ages {
        let slips = split(age, n, 1000, coins).expect("small numbers");
        for (j, slip) in slips.into_iter().enumerate() {
            holds[j].push(slip);
        }
    }
    holds
        .iter()
        .map(|h| add_up(h).expect("small numbers"))
        .collect()
}
