//! Pieces on a line (Shamir, "How to Share a Secret", 1979): the secret is
//! where a hidden line, or a curve, meets the wall at x = 0, and each
//! friend holds one point on it, at her own x (1 for Ananya, 2 for Bhuvan,
//! 3 for Chitra, ...). A line needs two points, so any two friends can
//! find the secret; one point fits a line to every height on the wall, so
//! one friend alone learns nothing. "Any t of n" uses a curve with
//! x^(t-1) as its highest power: t points fix it, t - 1 say nothing.
//!
//! For learning: plain arithmetic on the clock, not constant-time.

use crate::field::Clock;
use crate::random::Random;
use std::fmt;

/// What can go wrong when splitting or reading back a secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// The secret is not an hour of the clock.
    DoesNotFit { number: u64, hours: u64 },
    /// t must be at least 1 and at most n.
    BadThreshold { t: usize, n: usize },
    /// Every friend needs her own x, from 1 to n, below the clock's hours.
    TooManyFriends { n: usize, hours: u64 },
    /// x = 0 is the wall: a point there is the secret itself.
    OnTheWall,
    /// Two points at the same x: one of them adds nothing.
    SameX(u64),
    /// A difference of two x's has no inverse: the clock is not a prime.
    NoInverse(u64),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LineError::DoesNotFit { number, hours } => write!(
                f,
                "{number} does not fit on a clock of {hours} hours (0 to {})",
                hours - 1
            ),
            LineError::BadThreshold { t, n } => {
                write!(f, "any {t} of {n}: t must be from 1 to n")
            }
            LineError::TooManyFriends { n, hours } => write!(
                f,
                "{n} friends need the x's 1 to {n}, on a clock of {hours} hours"
            ),
            LineError::OnTheWall => {
                write!(f, "a point at x = 0 is on the wall: it is the secret")
            }
            LineError::SameX(x) => {
                write!(f, "two points at x = {x}: every x must differ")
            }
            LineError::NoInverse(d) => write!(
                f,
                "{d} has no inverse on this clock: is its number of hours \
                 a prime?"
            ),
        }
    }
}

/// A random line (t = 2) or curve through the wall at `secret`: the
/// numbers in front of 1, x, x^2, ..., x^(t-1). The first is the secret;
/// the others are random hours, every hour equally likely.
pub fn random_curve(
    clock: &Clock,
    secret: u64,
    t: usize,
    coins: &mut Random,
) -> Result<Vec<u64>, LineError> {
    if secret >= clock.hours() {
        return Err(LineError::DoesNotFit {
            number: secret,
            hours: clock.hours(),
        });
    }
    if t == 0 {
        return Err(LineError::BadThreshold { t, n: 0 });
    }
    let mut curve = vec![secret];
    curve.extend((1..t).map(|_| coins.below(clock.hours())));
    Ok(curve)
}

/// The curve's height at `x`: 7 + 3x at x = 2 is 7 + 3 × 2 = 13. Worked
/// from the highest power down: 7 + 3x + 5x^2 is (5x + 3)x + 7, so no
/// power of x is ever needed on its own.
pub fn height(clock: &Clock, curve: &[u64], x: u64) -> u64 {
    curve
        .iter()
        .rev()
        .fold(0, |h, &c| clock.add(clock.mul(h, x), c))
}

/// "Any t of n" makes sense: t from 1 to n, and an x of her own for each
/// friend, 1 to n, all below the clock's number of hours.
pub fn check_plan(clock: &Clock, t: usize, n: usize) -> Result<(), LineError> {
    if t == 0 || t > n {
        return Err(LineError::BadThreshold { t, n });
    }
    if n as u64 >= clock.hours() {
        return Err(LineError::TooManyFriends {
            n,
            hours: clock.hours(),
        });
    }
    Ok(())
}

/// The curve written out: "92 + 412x", "7 + 3x + 5x^2".
pub fn written(curve: &[u64]) -> String {
    let mut s = curve[0].to_string();
    for (i, c) in curve.iter().enumerate().skip(1) {
        let power = if i == 1 {
            String::new()
        } else {
            format!("^{i}")
        };
        s.push_str(&format!(" + {c}x{power}"));
    }
    s
}

/// Splits `secret` for `n` friends so that any `t` of them can read it
/// back: friend k (0 for Ananya) gets the height at x = k + 1.
pub fn split(
    clock: &Clock,
    secret: u64,
    t: usize,
    n: usize,
    coins: &mut Random,
) -> Result<Vec<u64>, LineError> {
    check_plan(clock, t, n)?;
    let curve = random_curve(clock, secret, t, coins)?;
    Ok((1..=n as u64).map(|x| height(clock, &curve, x)).collect())
}

/// Lagrange's weights for reading the wall: with points at these x's, the
/// height at x = 0 is weight 1 × height 1 + weight 2 × height 2 + ....
/// Friend j's weight is the product, over every other friend k, of
/// x_k / (x_k - x_j). For x = 1 and 2: 2 / (2 - 1) = 2 and
/// 1 / (1 - 2) = -1.
pub fn weights(clock: &Clock, xs: &[u64]) -> Result<Vec<u64>, LineError> {
    for (i, &xj) in xs.iter().enumerate() {
        if clock.hour(xj as u128) == 0 {
            return Err(LineError::OnTheWall);
        }
        if xs[..i].iter().any(|&xk| clock.sub(xk, xj) == 0) {
            return Err(LineError::SameX(xj));
        }
    }
    let mut w = Vec::new();
    for &xj in xs {
        let mut top = 1;
        let mut bottom = 1;
        for &xk in xs.iter().filter(|&&xk| xk != xj) {
            top = clock.mul(top, xk);
            bottom = clock.mul(bottom, clock.sub(xk, xj));
        }
        let d = clock.inv(bottom).ok_or(LineError::NoInverse(bottom))?;
        w.push(clock.mul(top, d));
    }
    Ok(w)
}

/// Reads the secret back from points (x, height): the weighted mix of the
/// heights. With fewer points than the curve needs, this still returns an
/// hour, and it is the wrong one: the points do not say how many they need.
pub fn recover(clock: &Clock, points: &[(u64, u64)]) -> Result<u64, LineError> {
    let xs: Vec<u64> = points.iter().map(|&(x, _)| x).collect();
    let w = weights(clock, &xs)?;
    Ok(points
        .iter()
        .zip(&w)
        .fold(0, |s, (&(_, h), &wj)| clock.add(s, clock.mul(wj, h))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;

    fn eleven() -> Clock {
        Clock::new(11).unwrap()
    }

    #[test]
    fn tiny_line() {
        // Section 4.2: secret 7, line 7 + 3x on the 11-hour clock.
        let c = eleven();
        let line = [7, 3];
        let pts: Vec<u64> = (1..=3).map(|x| height(&c, &line, x)).collect();
        assert_eq!(pts, [10, 2, 5]);
        // Section 4.4: read back from any two, and from all three.
        assert_eq!(recover(&c, &[(1, 10), (2, 2)]), Ok(7));
        assert_eq!(recover(&c, &[(1, 10), (3, 5)]), Ok(7));
        assert_eq!(recover(&c, &[(2, 2), (3, 5)]), Ok(7));
        assert_eq!(recover(&c, &[(1, 10), (2, 2), (3, 5)]), Ok(7));
        // The weights table: 2 and -1; 3/2 and -1/2; 3 and -2; 3, -3, 1.
        assert_eq!(weights(&c, &[1, 2]), Ok(vec![2, 10]));
        assert_eq!(weights(&c, &[1, 3]), Ok(vec![7, 5]));
        assert_eq!(weights(&c, &[2, 3]), Ok(vec![3, 9]));
        assert_eq!(weights(&c, &[1, 2, 3]), Ok(vec![3, 8, 1]));
    }

    #[test]
    fn tiny_bend() {
        // Section 4.3: any three of five, 7 + 3x + 5x^2 on the 11-hour
        // clock. Three points find 7; the weights for x = 1, 2, 3 are
        // 3, -3 and 1.
        let c = eleven();
        let bend = [7, 3, 5];
        let pts: Vec<u64> = (1..=5).map(|x| height(&c, &bend, x)).collect();
        assert_eq!(pts, [4, 0, 6, 0, 4]);
        assert_eq!(recover(&c, &[(1, 4), (2, 0), (3, 6)]), Ok(7));
        assert_eq!(recover(&c, &[(2, 0), (4, 0), (5, 4)]), Ok(7));
        // Two points of a bend, read as if they were a line: wrong.
        assert_eq!(recover(&c, &[(1, 4), (2, 0)]), Ok(8));
    }

    #[test]
    fn one_point_says_nothing() {
        // Section 4.2's table: on the 11-hour clock, for every secret,
        // Ananya's height at x = 1 over all 11 slopes is every hour once.
        // So her point fits every secret, each through exactly one line.
        let c = eleven();
        for secret in 0..11 {
            for x in 1..11 {
                let mut seen: Vec<u64> =
                    (0..11).map(|m| height(&c, &[secret, m], x)).collect();
                seen.sort();
                assert_eq!(seen, (0..11).collect::<Vec<u64>>());
            }
        }
        // Ananya holds (1, 10): exactly one slope for each secret.
        for secret in 0..11 {
            let fits: Vec<u64> = (0..11)
                .filter(|&m| height(&c, &[secret, m], 1) == 10)
                .collect();
            assert_eq!(fits, [c.sub(10, secret)]);
        }
    }

    #[test]
    fn two_points_of_a_bend_say_nothing() {
        // Any three of five on the 11-hour clock: for every secret and
        // every two friends, the 11 × 11 = 121 bends give every pair of
        // heights exactly once.
        let c = eleven();
        for secret in 0..11 {
            for (xa, xb) in [(1, 2), (1, 5), (3, 4), (2, 5)] {
                let mut count = [[0u32; 11]; 11];
                for a in 0..11 {
                    for b in 0..11 {
                        let bend = [secret, a, b];
                        let ha = height(&c, &bend, xa) as usize;
                        let hb = height(&c, &bend, xb) as usize;
                        count[ha][hb] += 1;
                    }
                }
                assert!(count.iter().flatten().all(|&k| k == 1));
            }
        }
    }

    #[test]
    fn any_t_of_n_on_field64() {
        let f = FIELD64;
        let mut coins = Random::Seeded(20261210);
        for (t, n) in [(1, 1), (2, 3), (3, 5), (5, 10), (10, 10)] {
            for secret in [0, 1, 258, f.hours() - 1] {
                let ys = split(&f, secret, t, n, &mut coins).unwrap();
                // Every window of t friends finds the secret.
                for start in 0..=n - t {
                    let pts: Vec<(u64, u64)> = (start..start + t)
                        .map(|k| (k as u64 + 1, ys[k]))
                        .collect();
                    assert_eq!(recover(&f, &pts), Ok(secret));
                }
            }
        }
    }

    #[test]
    fn adding_lines() {
        // Section 4.5 on the friends' 997-hour clock: three salary lines,
        // each friend adds the heights at her own x, and the totals lie on
        // the line of the sum, 258 + 576x.
        let c = Clock::new(997).unwrap();
        let lines = [[92, 412], [78, 655], [88, 506]];
        let totals: Vec<u64> = (1..=3)
            .map(|x| {
                let hs: Vec<u64> =
                    lines.iter().map(|l| height(&c, l, x)).collect();
                crate::share::add_up(&c, &hs)
            })
            .collect();
        assert_eq!(totals, [834, 413, 989]);
        assert_eq!(recover(&c, &[(1, 834), (2, 413)]), Ok(258));
        assert_eq!(recover(&c, &[(1, 834), (3, 989)]), Ok(258));
        assert_eq!(recover(&c, &[(2, 413), (3, 989)]), Ok(258));
    }

    #[test]
    fn products_need_all_three() {
        // Section 4.11: multiplying the points of 7 + 3x and 4 + 2x gives
        // points on a bend; any two read back wrong, all three right.
        let c = eleven();
        let p: Vec<(u64, u64)> = (1..=3)
            .map(|x| (x, c.mul(height(&c, &[7, 3], x), height(&c, &[4, 2], x))))
            .collect();
        assert_eq!(p, [(1, 5), (2, 5), (3, 6)]);
        assert_eq!(recover(&c, &[p[0], p[1]]), Ok(5));
        assert_eq!(recover(&c, &[p[0], p[2]]), Ok(10));
        assert_eq!(recover(&c, &[p[1], p[2]]), Ok(3));
        assert_eq!(recover(&c, &p), Ok(6)); // 7 × 4 = 28 = 2 × 11 + 6
    }

    #[test]
    fn mistakes_are_errors() {
        let c = eleven();
        assert_eq!(recover(&c, &[(1, 10), (1, 4)]), Err(LineError::SameX(1)));
        assert_eq!(recover(&c, &[(0, 7), (1, 10)]), Err(LineError::OnTheWall));
        let mut coins = Random::Seeded(1);
        assert!(split(&c, 11, 2, 3, &mut coins).is_err());
        assert!(split(&c, 7, 4, 3, &mut coins).is_err());
        assert!(split(&c, 7, 2, 11, &mut coins).is_err());
        // On the 12-hour clock 2 has no inverse: x = 1 and 3 differ by 2.
        let twelve = Clock::new(12).unwrap();
        assert_eq!(weights(&twelve, &[1, 3]), Err(LineError::NoInverse(2)));
    }
}
