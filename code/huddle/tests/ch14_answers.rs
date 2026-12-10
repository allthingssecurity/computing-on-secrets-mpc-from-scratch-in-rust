//! Chapter 14, your turn: the answers in code/ch14-auction/answers/ are
//! right.

use huddle::auction::{self, Bid};

#[path = "../../ch14-auction/answers/lalit.rs"]
mod lalit;

const ANSWERS: &str = include_str!("../../ch14-auction/answers/README.md");

fn bid(buy: &[u64], sell: &[u64]) -> Bid {
    Bid {
        buy: buy.to_vec(),
        sell: sell.to_vec(),
    }
}

#[test]
fn exercise_1_three_bidders_four_levels() {
    let bids = [
        bid(&[5, 4, 2, 1], &[0; 4]),
        bid(&[0; 4], &[1, 2, 4, 5]),
        bid(&[2, 1, 0, 0], &[0, 0, 1, 2]),
    ];
    bids.iter().for_each(|b| auction::check_bid(b, 4).unwrap());
    let (d, s) = auction::totals(&bids, 4);
    assert_eq!((d, s), (vec![7, 5, 2, 1], vec![1, 2, 5, 7]));
    let got = auction::clear_plain(&bids, 4);
    assert_eq!(got.level, Some(1)); // level 2, counted from 1
    assert_eq!(got.asked, vec![(1, true), (2, false)]);
    assert!(ANSWERS.contains("clears at level 2"));
}

#[test]
fn exercise_2_what_the_search_reveals() {
    let s = auction::search(16, |j| Ok::<bool, ()>(j < 11)).unwrap();
    let asked: Vec<(usize, bool)> =
        s.asked.iter().map(|&(j, y)| (j + 1, y)).collect();
    assert_eq!(asked, vec![(8, true), (12, false), (10, true), (11, true)]);
    assert!(ANSWERS.contains("level 12  no"));
}

#[test]
fn exercise_3_one_guess_for_two_books() {
    let points = [1u64, 2, 3, 4, 5];
    let g = lalit::guess(&points).unwrap();
    assert!((1..=5).contains(&g));
    assert_eq!(lalit::guess(&points), lalit::guess(&points));
    assert_eq!(lalit::guess(&[auction::P - 1; 5]), Some(1));
}

#[test]
fn exercise_4_the_puzzle() {
    assert!(ANSWERS.contains("monopolist"));
}
