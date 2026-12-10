//! Pieces on a clock (additive secret sharing): chapter 1's slips, moved
//! onto a clock. A number is written as n pieces that add up to it on the
//! clock. The first n - 1 are random hours, every hour equally likely; the
//! last is what is left. Any n - 1 of the pieces, alone or together, are
//! equally likely to be any hours at all, whatever the number was.

use crate::field::Clock;
use crate::random::Random;
use std::fmt;

/// A number that is not an hour of the clock: it would wrap round, and
/// the sum would come out wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoesNotFit {
    pub number: u64,
    pub hours: u64,
}

impl fmt::Display for DoesNotFit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (x, n) = (self.number, self.hours);
        write!(
            f,
            "{x} does not fit on a clock of {n} hours (0 to {})",
            n - 1
        )
    }
}

/// Writes `x` as `n` pieces (n at least 1) that add up to it on the
/// clock. Its owner keeps the last piece and hands the random ones to
/// her friends.
pub fn split(
    clock: &Clock,
    x: u64,
    n: usize,
    coins: &mut Random,
) -> Result<Vec<u64>, DoesNotFit> {
    if x >= clock.hours() {
        return Err(DoesNotFit {
            number: x,
            hours: clock.hours(),
        });
    }
    let mut pieces: Vec<u64> =
        (1..n).map(|_| coins.below(clock.hours())).collect();
    let others = add_up(clock, &pieces);
    pieces.push(clock.sub(x, others));
    Ok(pieces)
}

/// Adds hours up on the clock. Nothing can overflow: every step wraps
/// round, on purpose. Putting a number's pieces back together is the
/// same sum.
pub fn add_up(clock: &Clock, hours: &[u64]) -> u64 {
    hours.iter().fold(0, |sum, &h| clock.add(sum, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;

    fn clock(n: u64) -> Clock {
        Clock::new(n).unwrap()
    }

    #[test]
    fn tiny_pieces() {
        // Section 3.2 by hand, on the friends' 997-hour clock. Each array
        // is one friend's pieces, listed by who ends up holding them.
        let c = clock(997);
        let ananya = [801, 412, 873]; // 92: keeps 801
        let bhuvan = [655, 130, 290]; // 78: keeps 130
        let chitra = [506, 723, 853]; // 88: keeps 853
        assert_eq!(add_up(&c, &ananya), 92);
        assert_eq!(add_up(&c, &bhuvan), 78);
        assert_eq!(add_up(&c, &chitra), 88);
        let holds = |k: usize| [ananya[k], bhuvan[k], chitra[k]];
        let totals = [0, 1, 2].map(|k| add_up(&c, &holds(k)));
        assert_eq!(totals, [965, 268, 22]);
        assert_eq!(add_up(&c, &totals), 258);
    }

    #[test]
    fn pieces_add_up_to_the_number() {
        let mut coins = Random::Seeded(20261210);
        for c in [clock(7), clock(997), FIELD64] {
            for x in [0, 1, 5, c.hours() - 1] {
                for n in 1..=10 {
                    let pieces = split(&c, x, n, &mut coins).unwrap();
                    assert_eq!(pieces.len(), n);
                    assert_eq!(add_up(&c, &pieces), x);
                }
            }
        }
        let big = split(&clock(101), 105, 3, &mut coins);
        assert_eq!(big.unwrap_err().to_string().as_str(), TOO_BIG);
    }
    const TOO_BIG: &str = "105 does not fit on a clock of 101 hours (0 to 100)";

    #[test]
    fn a_kept_piece_is_any_hour() {
        // Section 3.2's table: on the 7-hour clock, for every salary s and
        // every piece r handed away, the kept piece is s - r. Each row
        // (one salary) and each column (one piece) holds every hour once.
        let c = clock(7);
        for s in 0..7 {
            let mut row: Vec<u64> = (0..7).map(|r| c.sub(s, r)).collect();
            row.sort();
            assert_eq!(row, [0, 1, 2, 3, 4, 5, 6]);
        }
        for r in 0..7 {
            let mut col: Vec<u64> = (0..7).map(|s| c.sub(s, r)).collect();
            col.sort();
            assert_eq!(col, [0, 1, 2, 3, 4, 5, 6]);
        }
    }

    #[test]
    fn every_view_equally_often() {
        // Section 3.4: three friends on the 7-hour clock. Ananya earns 3
        // and hands 2 to Bhuvan and 6 to Chitra (she keeps 2); the answer
        // is 6. For every salary Bhuvan might have (Chitra's is then
        // 6 - 3 - b), go through all 7^4 = 2,401 ways Bhuvan and Chitra
        // could pick their pieces, and count what Ananya sees: the pieces
        // she receives and the three totals read out.
        let c = clock(7);
        let (a, to_b, to_c) = (3, 2, 6);
        let kept_a = c.sub(c.sub(a, to_b), to_c);
        assert_eq!(kept_a, 2);
        let answer = 6;
        let mut tables = Vec::new();
        for b in 0..7 {
            let cc = c.sub(c.sub(answer, a), b);
            let mut seen = std::collections::BTreeMap::new();
            for (b_to_a, b_to_c, c_to_a, c_to_b) in four_hours() {
                let kept_b = c.sub(c.sub(b, b_to_a), b_to_c);
                let kept_c = c.sub(c.sub(cc, c_to_a), c_to_b);
                let total_a = add_up(&c, &[kept_a, b_to_a, c_to_a]);
                let total_b = add_up(&c, &[to_b, kept_b, c_to_b]);
                let total_c = add_up(&c, &[to_c, b_to_c, kept_c]);
                assert_eq!(add_up(&c, &[total_a, total_b, total_c]), 6);
                let view = (b_to_a, c_to_a, total_a, total_b, total_c);
                *seen.entry(view).or_insert(0) += 1;
            }
            assert_eq!(seen.len(), 343);
            assert!(seen.values().all(|&k| k == 7));
            // The view of section 3.4: 4 from Bhuvan, 1 from Chitra.
            assert_eq!(seen[&(4, 1, 0, 5, 1)], 7);
            tables.push(seen);
        }
        // The same table for every salary Bhuvan might have.
        assert!(tables.iter().all(|t| *t == tables[0]));
    }

    fn four_hours() -> impl Iterator<Item = (u64, u64, u64, u64)> {
        (0..7u64.pow(4)).map(|i| (i % 7, i / 7 % 7, i / 49 % 7, i / 343))
    }
}
