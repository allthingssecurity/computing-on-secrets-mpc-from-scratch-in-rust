//! Chapter 13, your turn (exercise 3): the club's favourite kind of
//! Sudoku, as a Prio3Histogram of 4 boxes (classic, killer, jigsaw,
//! samurai) in chunks of 2, on Field128. Four phones run huddle; Esha's
//! runs an app built on divviup's `prio` crate, and her report below is
//! the bytes that app made. Ananya's server is the leader: fill in
//! `split_leader`, which cuts the leader's input share into its three
//! parts, then run, in the code folder,
//!   cargo run -q --release --example ch13_yourturn
//! `-- --answers` runs the book's answer
//! (code/ch13-prio3/answers/split.rs) instead.

use huddle::json::unhex;
use huddle::prio3::{InputShare, Kind, Prio3};
use huddle::prio3_cmd::{CTX, random_bytes};
use huddle::random::Random;

#[path = "../../ch13-prio3/answers/split.rs"]
mod answers;

/// YOUR TURN. The leader's input share, as it arrives, cut into the
/// boxes' pieces, the proof's pieces and the blind. Hints: a Field128
/// number is 16 bytes; there are 4 boxes; the proof is 4 seeds and 7
/// heights; a blind is 32 bytes.
fn split_leader(b: &[u8]) -> (&[u8], &[u8], &[u8]) {
    let _ = b;
    (&[], &[], &[]) // write your code here
}

/// Esha's report, made by the prio crate (0.18.1) with the club's
/// context: nonce, public share, leader's share, helper's share.
const ESHA: [&str; 4] = [
    "405e8d464e64522dc9d3037986cb84dc",
    "a9a3b31716e6d7a071d9aeb0a0e57c09c48a00759c2987262ef3a58e01bbc41d\
     11e2edef9c5702399218b602b2435144ba91bc9741c304459bb0a7de3a07d068",
    "6fb1fb4784f45c04730cb207839199ae65192acdff3d9aa11158331eeeee01eb\
     100b8d83b0fdf330068c6a5c4fc54cc97d7092687eabdf6cb0a2d7183e5ca28f\
     31243c3f156b605b44a9e45e3347ddf18fb581c8e4322970857f4f803285ad0e\
     f4c7d671eb1a2845c7d81530d206a0d15f4c0b0e3c87cbfa575cfc203e196ed3\
     ff738a42b4a5664fb560575717c3135739c169c7ba0c8e685c474640e8c7615b\
     15707bda07109790a385027ebb36917e71b68acdff3049dae2d9b77307a2995a\
     4cba6c6699e5b8f239866b7e07da1758b1a92ef994aa821edc50458d1a9eb8bb\
     0f9d38019db755ea48f377906f19c6bde113c518432ee89393c27f8400dd5098\
     95c338f016c85ba9db161629cb90b49c",
    "89377ff9b1e40a7abecc330825b150b7d556b904289d78e0695d73f231ccd7ea\
     7038c0714d66ca4c9be133769f9d3d06c3965150a0a9b84c828af56af3f272c5",
];

/// A way to cut the Leader's share: (boxes, proof, blind).
type Split = fn(&[u8]) -> (&[u8], &[u8], &[u8]);

const KINDS: [&str; 4] = ["classic", "killer", "jigsaw", "samurai"];

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let split: Split = if answers {
        answers::split_leader
    } else {
        split_leader
    };
    let who = if answers { "The book's" } else { "Your" };
    println!("{who} Leader: the club's favourite Sudoku, Prio3Histogram");
    let v = Prio3::new(
        Kind::Histogram {
            length: 4,
            chunk: 2,
        },
        2,
    )
    .unwrap();
    let f = v.field();
    let key = [9u8; 32];
    // Four huddle phones (seeded, so every run is the same) and Esha's.
    let mut reports = Vec::new();
    let mut c = Random::Seeded(20261213);
    for (name, choice) in
        [("Ananya", 1), ("Bhuvan", 0), ("Chitra", 2), ("Dev", 1)]
    {
        let nonce = random_bytes(&mut c, 16);
        let rand = random_bytes(&mut c, v.rand_size());
        let (public, s) = v.shard(CTX, choice, &nonce, &rand).unwrap();
        let p = v.encode_public_share(&public);
        let l = v.encode_input_share(&s[0]);
        let h = v.encode_input_share(&s[1]);
        reports.push((name, nonce, p, l, h));
    }
    let e: Vec<Vec<u8>> = ESHA.iter().map(|x| unhex(x).unwrap()).collect();
    reports.push((
        "Esha",
        e[0].clone(),
        e[1].clone(),
        e[2].clone(),
        e[3].clone(),
    ));
    let (mut lead, mut help) = (Vec::new(), Vec::new());
    for (name, nonce, p, l, h) in &reports {
        let public = v.decode_public_share(p).unwrap();
        let (boxes, proof, blind) = split(l);
        let lens = (boxes.len(), proof.len(), blind.len());
        if lens != (64, 176, 32) {
            println!(
                "  not yet: {name}'s Leader share cut into {} + {} + {} \
                 bytes; 64 + 176 + 32 wanted",
                lens.0, lens.1, lens.2
            );
            return;
        }
        let share = InputShare::Leader {
            meas: f.decode_vec(boxes).unwrap(),
            proof: f.decode_vec(proof).unwrap(),
            blind: Some(blind.to_vec()),
        };
        let hs = v.decode_input_share(1, h).unwrap();
        let (s0, v0) =
            v.verify_init(&key, CTX, 0, nonce, &public, &share).unwrap();
        let (s1, v1) =
            v.verify_init(&key, CTX, 1, nonce, &public, &hs).unwrap();
        match v.verifier_shares_to_message(CTX, &[v0, v1]) {
            Ok(m) => {
                lead.push(v.verify_next(&s0, &m).unwrap());
                help.push(v.verify_next(&s1, &m).unwrap());
            }
            Err(e) => {
                println!("  not yet: {name}'s report fails: {e}");
                return;
            }
        }
    }
    let answer = v.unshard(&[v.aggregate(&lead), v.aggregate(&help)]);
    let shown: Vec<String> = KINDS
        .iter()
        .zip(&answer)
        .map(|(k, n)| format!("{k} {n}"))
        .collect();
    println!(
        "  right: {} (5 valid reports, Esha's made by the prio crate)",
        shown.join(", ")
    );
}
