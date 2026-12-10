//! Chapter 2: the five-card trick of Bert den Boer ("More Efficient
//! Match-Making and Satisfiability: The Five Card Trick", EUROCRYPT 1989,
//! LNCS 434, pp. 208-217). Two hearts and three spades tell two friends
//! whether both said yes, and nothing more.
//!
//! This is a simulation of a table: one program that plays everyone, so it
//! "sees" every card. It shows what the cards do; it does not hide anything
//! from anyone.

use crate::random::Random;

/// A playing card. Only the suit matters: all hearts look alike, all
/// spades look alike, and all backs look alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Heart,
    Spade,
}

use Card::{Heart, Spade};

/// Five cards in a row, left to right.
pub type Row = [Card; 5];

/// Ananya's two cards, which sit to the left of the middle spade. den
/// Boer's rule: the heart on the outside, away from the middle, means yes.
pub fn ananya_pair(yes: bool) -> [Card; 2] {
    if yes { [Heart, Spade] } else { [Spade, Heart] }
}

/// Bhuvan's two cards, to the right of the middle spade. The same rule
/// (heart on the outside means yes), so read left to right his order is
/// the reverse of Ananya's.
pub fn bhuvan_pair(yes: bool) -> [Card; 2] {
    if yes { [Spade, Heart] } else { [Heart, Spade] }
}

/// The row on the table, face down: Ananya's pair, the middle spade,
/// Bhuvan's pair.
pub fn lay_out(ananya: bool, bhuvan: bool) -> Row {
    let [a1, a2] = ananya_pair(ananya);
    let [b1, b2] = bhuvan_pair(bhuvan);
    [a1, a2, Spade, b1, b2]
}

/// A cut: the first `k` cards move to the end, keeping their order.
/// Five cuts of one card bring the row back to where it started.
pub fn cut(row: Row, k: usize) -> Row {
    let mut r = row;
    r.rotate_left(k % 5);
    r
}

/// Laid out in a circle, the last card sits next to the first. Are the
/// two hearts next to each other?
pub fn hearts_together(row: &Row) -> bool {
    (0..5).any(|i| row[i] == Heart && row[(i + 1) % 5] == Heart)
}

/// One game: what was laid down, the two cuts, and what was turned up.
pub struct Game {
    pub laid: Row,
    pub cut_a: usize,
    pub cut_b: usize,
    pub shown: Row,
}

/// Plays one game. Each friend cuts with her own coins, so neither knows
/// how far the row has turned in all.
pub fn play(
    ananya: bool,
    bhuvan: bool,
    coins_a: &mut Random,
    coins_b: &mut Random,
) -> Game {
    let laid = lay_out(ananya, bhuvan);
    let cut_a = coins_a.between(0, 4) as usize;
    let cut_b = coins_b.between(0, 4) as usize;
    let shown = cut(cut(laid, cut_a), cut_b);
    Game {
        laid,
        cut_a,
        cut_b,
        shown,
    }
}

/// Bhuvan's shortcut: only Ananya cuts. She knows by how much, so she can
/// turn the circle back and read the row as it was laid down.
pub fn turn_back(shown: Row, k: usize) -> Row {
    let mut r = shown;
    r.rotate_right(k % 5);
    r
}

/// Every circle that can be turned up, in a fixed order for the tables:
/// the five turns of "both yes" (hearts together), then the five turns
/// of "both no" (hearts apart). Two hearts among five places can sit in
/// 5 * 4 / 2 = 10 ways, and these are all ten.
pub fn all_circles() -> Vec<Row> {
    let together = lay_out(true, true);
    let apart = lay_out(false, false);
    (0..5)
        .map(|k| cut(together, k))
        .chain((0..5).map(|k| cut(apart, k)))
        .collect()
}

/// How many games turned up each circle of `all_circles`, over `games`
/// random games of one pair of answers.
pub fn tally(
    ananya: bool,
    bhuvan: bool,
    games: u32,
    coins_a: &mut Random,
    coins_b: &mut Random,
) -> Vec<u32> {
    let circles = all_circles();
    let mut counts = vec![0; circles.len()];
    for _ in 0..games {
        let g = play(ananya, bhuvan, coins_a, coins_b);
        let i = circles.iter().position(|c| *c == g.shown);
        counts[i.expect("every circle is in the list")] += 1;
    }
    counts
}

/// The same table with no luck in it: every pair of cuts (5 for Ananya,
/// 5 for Bhuvan, 25 games) played exactly once.
pub fn every_cut(ananya: bool, bhuvan: bool) -> Vec<u32> {
    let circles = all_circles();
    let mut counts = vec![0; circles.len()];
    for cut_a in 0..5 {
        for cut_b in 0..5 {
            let shown = cut(cut(lay_out(ananya, bhuvan), cut_a), cut_b);
            let i = circles.iter().position(|c| *c == shown);
            counts[i.expect("every circle is in the list")] += 1;
        }
    }
    counts
}

/// The cards as the book prints them: "♥ ♠ ♠ ♠ ♥".
pub fn show(cards: &[Card]) -> String {
    let s: Vec<&str> = cards
        .iter()
        .map(|c| match c {
            Heart => "♥",
            Spade => "♠",
        })
        .collect();
    s.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRS: [(bool, bool); 4] =
        [(true, true), (true, false), (false, true), (false, false)];

    #[test]
    fn the_four_rows_by_hand() {
        // Section 2.2's table: heart on the outside means yes.
        assert_eq!(show(&lay_out(true, true)), "♥ ♠ ♠ ♠ ♥");
        assert_eq!(show(&lay_out(true, false)), "♥ ♠ ♠ ♥ ♠");
        assert_eq!(show(&lay_out(false, true)), "♠ ♥ ♠ ♠ ♥");
        assert_eq!(show(&lay_out(false, false)), "♠ ♥ ♠ ♥ ♠");
    }

    #[test]
    fn hearts_together_means_both_yes_after_any_cuts() {
        for (a, b) in PAIRS {
            for k in 0..5 {
                let r = cut(lay_out(a, b), k);
                assert_eq!(hearts_together(&r), a && b);
            }
        }
    }

    #[test]
    fn a_cut_by_3_then_by_4_is_a_cut_by_2() {
        let r = lay_out(false, true);
        assert_eq!(cut(cut(r, 3), 4), cut(r, 2));
        assert_eq!(cut(r, 5), r);
        assert_eq!(turn_back(cut(r, 3), 3), r);
    }

    #[test]
    fn every_cut_shows_each_circle_five_times() {
        // The three "no" answers turn up the same five circles, five
        // times each in 25 games: the cards cannot tell them apart.
        let yes = every_cut(true, true);
        assert_eq!(yes, [5, 5, 5, 5, 5, 0, 0, 0, 0, 0]);
        for (a, b) in &PAIRS[1..] {
            assert_eq!(every_cut(*a, *b), [0, 0, 0, 0, 0, 5, 5, 5, 5, 5]);
        }
    }

    #[test]
    fn ten_circles_all_different() {
        let c = all_circles();
        for i in 0..c.len() {
            for j in 0..i {
                assert_ne!(c[i], c[j]);
            }
            assert_eq!(c[i].iter().filter(|&&x| x == Heart).count(), 2);
        }
    }

    #[test]
    fn seeded_games_repeat() {
        let t = |s| {
            tally(false, true, 100, &mut Random::Seeded(s), &mut {
                Random::Seeded(s + 1)
            })
        };
        assert_eq!(t(7), t(7));
        assert_eq!(t(7).iter().sum::<u32>(), 100);
    }
}
