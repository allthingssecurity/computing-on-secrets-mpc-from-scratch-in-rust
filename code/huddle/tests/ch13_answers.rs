//! Chapter 13, your turn: the answers in code/ch13-prio3/answers/ are
//! right.

use huddle::field128::F64;
use huddle::prio3::{InputShare, Kind, Prio3, USAGE_MEAS_SHARE, dst};

#[path = "../../ch13-prio3/answers/split.rs"]
mod split;

const ANSWERS: &str = include_str!("../../ch13-prio3/answers/README.md");

#[test]
fn exercise_1_the_first_number_of_prio3sum_0() {
    // Prio3Sum_0.json's leader share starts 6d cf c8 78 dd 3e ac ab.
    let b = [0x6d, 0xcf, 0xc8, 0x78, 0xdd, 0x3e, 0xac, 0xab];
    let x = F64.decode_vec(&b).unwrap()[0];
    assert_eq!(x, 0xabac3edd78c8cf6d);
    assert_eq!(x, 12370331397415030637);
    assert!(ANSWERS.contains("12370331397415030637"));
}

#[test]
fn exercise_2_the_dst_bytes_that_change() {
    let c = dst(Kind::Count.id(), USAGE_MEAS_SHARE, b"");
    let s = dst(Kind::Sum { max: 255 }.id(), USAGE_MEAS_SHARE, b"");
    let differ: Vec<usize> = (0..c.len()).filter(|&i| c[i] != s[i]).collect();
    assert_eq!(differ, vec![5]);
    assert_eq!((c[5], s[5]), (1, 2));
    // Index 5, counted from 0, is byte 6 counted from 1, as the chapter's
    // table and the answer count.
    assert!(ANSWERS.contains("byte 6"));
}

#[test]
fn exercise_3_the_leader_share_cut_in_three() {
    let v = Prio3::new(
        Kind::Histogram {
            length: 4,
            chunk: 2,
        },
        2,
    )
    .unwrap();
    let rand: Vec<u8> = (0..v.rand_size()).map(|i| i as u8).collect();
    let (_, s) = v.shard(b"sudoku club", 2, &[0; 16], &rand).unwrap();
    let b = v.encode_input_share(&s[0]);
    assert_eq!(b.len(), 272);
    let (boxes, proof, blind) = split::split_leader(&b);
    let f = v.field();
    let InputShare::Leader {
        meas,
        proof: p,
        blind: bl,
    } = &s[0]
    else {
        panic!("the leader's share");
    };
    assert_eq!(&f.decode_vec(boxes).unwrap(), meas);
    assert_eq!(&f.decode_vec(proof).unwrap(), p);
    assert_eq!(Some(blind.to_vec()), *bl);
}

#[test]
fn exercise_4_a_seed_used_twice() {
    // Two votes with the same helper seed: the helper's pieces are the
    // same, so the leader's two pieces differ by exactly the difference
    // of the votes. The leader learns whether they were equal.
    let v = Prio3::new(Kind::Count, 2).unwrap();
    let mut rand = vec![7u8; 64];
    let (_, a) = v.shard(b"", 1, &[1; 16], &rand).unwrap();
    rand[40] = 8; // a different proof seed, the same helper seed
    let (_, b) = v.shard(b"", 0, &[2; 16], &rand).unwrap();
    let lead = |s: &InputShare| match s {
        InputShare::Leader { meas, .. } => meas[0],
        _ => panic!(),
    };
    assert_eq!(F64.sub(lead(&a[0]), lead(&b[0])), 1);
    let (_, c) = v.shard(b"", 1, &[3; 16], &rand).unwrap();
    assert_eq!(F64.sub(lead(&a[0]), lead(&c[0])), 0);
    assert!(ANSWERS.contains("difference"));
}
