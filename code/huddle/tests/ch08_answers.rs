//! Chapter 8, your turn: the answers in code/ch08-garbled/answers/ are
//! right.

use huddle::bristol::{Builder, bits_u64};
use huddle::garble::{self, Key, tiny};
use huddle::random::Random;

#[path = "../../ch08-garbled/answers/threshold.rs"]
mod threshold;

const ANSWERS: &str = include_str!("../../ch08-garbled/answers/README.md");

#[test]
fn exercise_1_garble_one_and_by_hand() {
    // x's keys 13 and 90, y's 8 and 251, the output's 146 and 61.
    let keys = [[13, 90], [8, 251], [146, 61]];
    for (l, r, p) in [(13, 8, 49), (13, 251, 136), (90, 8, 102), (90, 251, 221)]
    {
        assert_eq!(tiny::pad(l, r, 0, 1), [p]);
    }
    let tray = tiny::tray_with_dots(keys, 0, |a, b| a & b);
    assert_eq!(tray, [244, 224, 163, 26]);
    // Ananya's x = 0 (key 13), Bhuvan's y = 1 (key 251).
    assert_eq!(tiny::open(&tray, 13, 251, 0), (3, 146));
    assert!(ANSWERS.contains("The tray, box 0 to box 3: 244, 224, 163, 26."));
    assert!(ANSWERS.contains("26 ^ 136 = 146, the 0-key"));
}

#[test]
fn exercise_2_one_box_says_nothing() {
    // Whatever x and y are, the box Bhuvan opens is the one his dots name,
    // and the dots are coin tosses: over the four ways Ananya's coins can
    // give the two input wires' 0-keys their dots, each input pair sends
    // him to every box exactly once.
    for x in [false, true] {
        for y in [false, true] {
            let mut seen = [0; 4];
            for (dx, dy) in [(0u8, 0u8), (0, 1), (1, 0), (1, 1)] {
                // The 0-key's dot is d; the 1-key's is the other one.
                let held_x = dx ^ x as u8;
                let held_y = dy ^ y as u8;
                seen[2 * held_x as usize + held_y as usize] += 1;
            }
            assert_eq!(seen, [1, 1, 1, 1]);
        }
    }
    assert!(ANSWERS.contains("Nothing about x or y."));
}

#[test]
fn exercise_3_above_the_line() {
    for salary in [0, 1, 89, 90, 91, 97, 1 << 40, u64::MAX] {
        let mut c = Builder::new(&[64, 64]);
        let (line, his) = (c.input(0), c.input(1));
        let out = threshold::above(&mut c, &line, &his).unwrap();
        let circuit = c.finish(&[vec![out]]);
        let ins = [bits_u64(90, 64), bits_u64(salary, 64)];
        assert_eq!(circuit.eval(&ins).unwrap()[0], vec![salary > 90]);
        let (g, keys) =
            garble::garble(&circuit, &mut Random::Seeded(salary)).unwrap();
        assert_eq!(g.trays.len(), 254);
        let held: Vec<Key> = ins
            .concat()
            .iter()
            .enumerate()
            .map(|(w, &b)| keys[w][b as usize])
            .collect();
        let outs = garble::evaluate(&circuit, &g, &held).unwrap();
        assert_eq!(garble::decode(&g, &outs), vec![salary > 90]);
    }
}

#[test]
fn exercise_4_an_unshuffled_tray_gives_the_bits_away() {
    // Without the shuffle, the boxes sit in the order of the table, box
    // 2 × x + y for row (x, y): the box Bhuvan's keys open names both
    // input bits, Ananya's included.
    let keys = [[37, 200], [114, 91], [58, 163]];
    let natural = [(false, false), (false, true), (true, false), (true, true)];
    let tray = tiny::tray_with_zeros(keys, 0, natural, |a, b| a & b);
    for (x, y) in natural {
        let (l, r) = (keys[0][x as usize], keys[1][y as usize]);
        let opened = tiny::try_all(&tray, l, r, 0);
        assert_eq!(opened[0].0, 2 * x as usize + y as usize);
    }
    assert!(ANSWERS.contains("box 3 can only be (1, 1)"));
}
