//! Slips of paper: a number written as random slips that add up to it.
//!
//! The slips are ordinary whole numbers (i64), and every sum is checked:
//! a sum that runs past the end of an i64 is an error, never a wrong
//! answer.

use crate::random::Random;
use std::fmt;

/// A sum too big (or too far below zero) for an i64, whose numbers run
/// from -9223372036854775808 to 9223372036854775807.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overflow;

impl fmt::Display for Overflow {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a sum ran past the largest i64, {}", i64::MAX)
    }
}

/// Adds the numbers up. Rust's plain `+` would stop the program at an
/// overflow in a debug build and quietly wrap round in a release build;
/// `checked_add` says so instead, every time.
pub fn add_up(numbers: &[i64]) -> Result<i64, Overflow> {
    let mut sum: i64 = 0;
    for &x in numbers {
        sum = sum.checked_add(x).ok_or(Overflow)?;
    }
    Ok(sum)
}

/// Writes `x` as `n` slips (n at least 1) that add up to it. The first
/// n - 1 slips are random, each a whole number from -spread to spread; the
/// last is what is left: x minus all the others. Its owner keeps the last
/// slip and hands the random ones to her friends.
pub fn split(
    x: i64,
    n: usize,
    spread: i64,
    coins: &mut Random,
) -> Result<Vec<i64>, Overflow> {
    let mut slips: Vec<i64> =
        (1..n).map(|_| coins.between(-spread, spread)).collect();
    let others = add_up(&slips)?;
    let left = x.checked_sub(others).ok_or(Overflow)?;
    slips.push(left);
    Ok(slips)
}

/// A sum written out the way you would on paper: "641 - 112 + 35".
pub fn written(numbers: &[i64]) -> String {
    let mut s = String::new();
    for (i, &x) in numbers.iter().enumerate() {
        match (i, x < 0) {
            (0, _) => s += &x.to_string(),
            (_, true) => s += &format!(" - {}", x.unsigned_abs()),
            (_, false) => s += &format!(" + {x}"),
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_slips() {
        // Section 1.2 by hand, in thousands of rupees a month. Each array
        // is one friend's slips, listed by who ends up holding them: A,
        // B, C. holds(k) is what friend k holds after the swap.
        let ananya = [17, 40, 35]; // 92: keeps 17, 40 to B, 35 to C
        let bhuvan = [22, 31, 25]; // 78: 22 to A, keeps 31, 25 to C
        let chitra = [51, 18, 19]; // 88: 51 to A, 18 to B, keeps 19
        assert_eq!(add_up(&ananya), Ok(92));
        assert_eq!(add_up(&bhuvan), Ok(78));
        assert_eq!(add_up(&chitra), Ok(88));
        let holds = |k: usize| [ananya[k], bhuvan[k], chitra[k]];
        let totals = [add_up(&holds(0)), add_up(&holds(1)), add_up(&holds(2))];
        assert_eq!(totals, [Ok(90), Ok(89), Ok(79)]);
        assert_eq!(add_up(&[90, 89, 79]), Ok(258));
        assert_eq!(258 / 3, 86);
    }

    #[test]
    fn slips_add_up_to_the_number() {
        let mut coins = Random::Seeded(20261210);
        for x in [-5, 0, 7, 92, 1_000_000] {
            for n in 1..=10 {
                let slips = split(x, n, 1000, &mut coins).unwrap();
                assert_eq!(slips.len(), n);
                assert_eq!(add_up(&slips), Ok(x));
                assert!(slips[..n - 1].iter().all(|s| s.abs() <= 1000));
            }
        }
    }

    #[test]
    fn the_end_of_an_i64_is_an_error() {
        assert_eq!(add_up(&[i64::MAX, 1]), Err(Overflow));
        assert_eq!(add_up(&[i64::MIN, -1]), Err(Overflow));
        assert_eq!(add_up(&[i64::MAX, 1, -1]), Err(Overflow));
        assert_eq!(add_up(&[i64::MAX, -1, 1]), Ok(i64::MAX));
        // Slips nearly as big as an i64 overflow when they are added up.
        let mut coins = Random::Seeded(20261210);
        let err = (0..20)
            .map(|_| split(92, 3, i64::MAX / 2 + i64::MAX / 4, &mut coins))
            .any(|r| r.is_err());
        assert!(err);
    }

    #[test]
    fn written_like_on_paper() {
        assert_eq!(written(&[17, 40, 35]), "17 + 40 + 35");
        assert_eq!(written(&[641, -112, -437]), "641 - 112 - 437");
        assert_eq!(written(&[-5]), "-5");
    }
}
