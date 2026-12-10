//! Chapter 9, your turn: the answers in code/ch09-half-gates/answers/ are
//! right.

use huddle::bristol::{Op, who_earns_most};
use huddle::garble;
use huddle::halfgates::{self, Hash, Hasher, tiny};
use huddle::random::Random;

#[path = "../../ch09-half-gates/answers/count.rs"]
mod count;

const ANSWERS: &str = include_str!("../../ch09-half-gates/answers/README.md");

#[test]
fn exercise_1_xor_for_free_by_hand() {
    let d = 105;
    let (x0, y0) = (66u8, 141u8);
    assert_eq!((x0 ^ d, y0 ^ d), (43, 228));
    let z = x0 ^ y0;
    assert_eq!((z, z ^ d), (207, 166));
    assert_eq!(43 ^ 141, 166);
    assert!(ANSWERS.contains("43 ^ 141 = 0010 1011 ^ 1000 1101"));
}

#[test]
fn exercise_2_her_half_gate_by_hand() {
    let d = 237;
    assert_eq!((tiny::hash(37, 2), tiny::hash(200, 2)), (186, 255));
    let her_box = tiny::hash(37, 2) ^ tiny::hash(200, 2) ^ d;
    assert_eq!(her_box, 168);
    // The same box as huddle's half-gates, for a gate number 1 whose
    // second input's 0-key is odd (r = 1).
    let (boxes, halves) = tiny::and_boxes(37, 115, d, 1);
    assert_eq!(boxes[0], 168);
    assert_eq!(halves[0], 18);
    assert_eq!(tiny::hash(37, 2) ^ her_box, 18);
    assert_eq!(18 ^ 255, d);
    assert!(
        ANSWERS
            .contains("186 ^ 168 =\n  1011 1010 ^ 1010 1000 = 0001 0010 = 18")
    );
}

#[test]
fn exercise_3_count_before_you_measure() {
    let c = who_earns_most(64);
    let (and, xor, not) =
        (c.count(Op::And), c.count(Op::Xor), c.count(Op::Inv));
    let outs: usize = c.outputs.iter().sum();
    let (eight, nine) = count::count(and, xor, not, outs).unwrap();
    assert_eq!((and, xor, not, outs), (193, 509, 1, 2));
    assert_eq!((eight, nine), (44929, 6177));
    let mut coins = Random::Seeded(1);
    let (g8, _) = garble::garble(&c, &mut coins).unwrap();
    let h = Hasher::new(Hash::Aes);
    let (g9, _) = halfgates::garble(&c, &h, &mut coins).unwrap();
    assert_eq!(garble::to_bytes(&g8).len(), eight);
    assert_eq!(halfgates::to_bytes(&g9).len(), nine);
}

#[test]
fn exercise_4_the_offset_flips_any_wire() {
    // With the offset, the other key of any wire is one XOR away.
    let c = who_earns_most(8);
    let h = Hasher::new(Hash::Aes);
    let (_, nb) = halfgates::garble(&c, &h, &mut Random::Seeded(2)).unwrap();
    for w in 0..c.wires {
        let k = nb.key(w, false);
        assert_eq!(garble::xor(&k, &nb.offset), nb.key(w, true));
    }
    assert!(ANSWERS.contains("he holds both keys of every wire"));
}
