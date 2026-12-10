//! Chapter 15, your turn: the answers in code/ch15-hospitals/answers/ are
//! right.

use huddle::dap::{Interval, Month, Task};
use huddle::dap_cmd::{MONTH, NOVEMBER, patients};
use huddle::field::FIELD64;

#[path = "../../ch15-hospitals/answers/bands.rs"]
mod bands;

const ANSWERS: &str = include_str!("../../ch15-hospitals/answers/README.md");

#[test]
fn exercise_1_the_count_and_the_average_from_two_shares() {
    let (l, h) = (3587489620358752541u64, 14859254449055832021u64);
    assert_eq!(FIELD64.add(l, h), 241);
    assert!(ANSWERS.contains("= 241"));
    // the two sugar shares Dr Seema opened in the book's run
    let (l, h) = (15552936609616248885u64, 2893807459798485150u64);
    assert_eq!(FIELD64.add(l, h), 149714);
    assert_eq!((149714 * 10 + 1272 / 2) / 1272, 1177); // 117.7 mg/dL
    assert!(ANSWERS.contains("117.7"));
}

#[test]
fn exercise_2_a_batch_of_two() {
    // two patients, average 150; Lalit was one of them, with 110
    assert_eq!(2 * 150 - 110, 190);
    assert!(ANSWERS.contains("190"));
}

#[test]
fn exercise_3_age_bands() {
    for (age, b) in [(18, 0), (39, 0), (40, 1), (59, 1), (60, 2), (74, 2)] {
        assert_eq!(bands::band(age), b);
    }
    assert_eq!(bands::band(75), 3);
    assert_eq!(bands::band(90), 3);
    // Hyderabad's month through a Leader, a Helper and the Collector
    let ages: Vec<u64> = patients(MONTH, 2).iter().map(|p| p.age).collect();
    let mut plain = vec![0u128; 4];
    let task = Task::new("age band, Hyderabad", bands::KIND, 100);
    let mut m = Month::new(&task, 15);
    let mut reports = Vec::new();
    for (i, &a) in ages.iter().enumerate() {
        plain[bands::band(a)] += 1;
        let day = NOVEMBER.start + i as u64 % 30;
        reports.push(m.report(bands::band(a) as u128, day, false).unwrap());
    }
    assert_eq!(m.aggregate(&reports), 0);
    let q = Interval {
        start: NOVEMBER.start,
        days: 30,
    };
    assert_eq!(m.collect(q), Ok((ages.len() as u64, plain)));
}

#[test]
fn exercise_4_the_puzzle() {
    assert!(ANSWERS.contains("one company"));
}
