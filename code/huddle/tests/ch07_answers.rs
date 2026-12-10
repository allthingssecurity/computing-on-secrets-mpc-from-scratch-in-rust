//! Chapter 7, your turn: the answers in code/ch07-circuits/answers/ are
//! right.

use huddle::bristol::{Op, bits_u64, greater_than, number, who_earns_most};
use huddle::gmw::{BitTriple, and_piece, run_local};

#[path = "../../ch07-circuits/answers/winner.rs"]
mod winner;

const ANSWERS: &str = include_str!("../../ch07-circuits/answers/README.md");

#[test]
fn exercise_1_two_bit_comparator() {
    let c = greater_than(2);
    let mut w = c.load(&[bits_u64(1, 2), bits_u64(2, 2)]).unwrap();
    for g in &c.gates {
        w[g.out] = match g.op {
            Op::Xor => w[g.a] ^ w[g.b],
            _ => w[g.a] & w[g.b],
        };
    }
    let mid: Vec<u8> = w[4..].iter().map(|&b| b as u8).collect();
    assert_eq!(mid, [1, 1, 1, 1, 1, 0]);
    assert!(ANSWERS.contains("Wires 4 to 9 are 1 1 1 1 1 0"));
}

#[test]
fn exercise_2_one_shared_and() {
    let ta = BitTriple {
        a: true,
        b: false,
        c: true,
    };
    let tb = BitTriple {
        a: true,
        b: true,
        c: true,
    };
    let (xa, xb, ya, yb) = (true, false, true, true);
    let d = xa ^ ta.a ^ xb ^ tb.a;
    let e = ya ^ ta.b ^ yb ^ tb.b;
    assert_eq!((d, e), (true, true));
    let (za, zb) = (and_piece(true, d, e, &ta), and_piece(false, d, e, &tb));
    assert_eq!((za, zb), (true, true));
    assert!(!(za ^ zb));
    assert!(ANSWERS.contains("Together: 1 ^ 1 = 0, and 1 AND 0 = 0."));
}

#[test]
fn exercise_3_the_comparator_twice() {
    let gt = greater_than(64);
    let most = who_earns_most(64);
    let sets = [[97, 89, 88], [88, 89, 97], [89, 97, 88], [90, 90, 80]];
    for s in sets {
        let mut greater = |i: usize, j: usize| {
            let ins = [bits_u64(s[i], 64), bits_u64(s[j], 64)];
            run_local(&gt, &ins, 1).unwrap().0[0][0]
        };
        let w = winner::winner(&mut greater);
        let ins: Vec<Vec<bool>> = s.iter().map(|&x| bits_u64(x, 64)).collect();
        assert_eq!(w, number(&most.eval(&ins).unwrap()[0]) as usize);
    }
    // Every order of three distinct salaries, and every tie, in the clear.
    for a in 0..4u64 {
        for b in 0..4u64 {
            for c in 0..4u64 {
                let s = [a, b, c];
                let mut greater = |i: usize, j: usize| s[i] > s[j];
                let w = winner::winner(&mut greater);
                let ins: Vec<Vec<bool>> =
                    s.iter().map(|&x| bits_u64(x, 64)).collect();
                let want = number(&most.eval(&ins).unwrap()[0]) as usize;
                assert_eq!(w, want, "{s:?}");
            }
        }
    }
}
