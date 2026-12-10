//! MPC in the head (chapter 16): Pallavi convinces Vikram that she knows
//! a hidden x with x × x = y, without showing x. After Ishai, Kushilevitz,
//! Ostrovsky and Sahai, "Zero-knowledge from secure multiparty
//! computation" (STOC 2007), in the three-friend shape of ZKBoo (Giacomelli,
//! Madsen and Orlandi, USENIX Security 2016).
//!
//! In her head, Pallavi cuts x into three pieces, one each for an imagined
//! Ananya, Bhuvan and Chitra, and gives each a random number. Each friend
//! works out her result from her own piece and random number and the next
//! friend's (Ananya reads Bhuvan's, Bhuvan reads Chitra's, Chitra reads
//! Ananya's):
//!
//!   result = mine × mine + 2 × mine × next + my random - next's random.
//!
//! The three results add up to x × x: the nine tiles of the square
//! (a + b + c) × (a + b + c), three tiles per friend, and the random
//! numbers cancel. A friend's view is her piece, her random number and her
//! result. Pallavi seals all three views (chapter 11's seal: SHA-256 of 16
//! random bytes and the view) and shows the three results; Vikram picks a
//! pair of neighbours; she opens those two views; he checks both seals,
//! recomputes the first friend's result from the two views, and checks
//! that the three results add up to y. Two views are two pieces and two
//! random numbers, all random, so they say nothing about x; a Pallavi who
//! does not know x must get at least one result wrong, and Vikram's pair
//! checks it with a chance of 1 in 3 per round.
//!
//! For learning: on huddle's clocks, square roots are easy to find, so the
//! statement itself proves little; ZKBoo and Picnic run the same idea over
//! a hash or a block cipher, where going backwards is hopeless.

use crate::field::Clock;
use crate::json::hex;
use crate::mac;
use crate::random::Random;

/// The imagined friends, in the order each reads the next one's slips.
pub const FRIENDS: [&str; 3] = ["Ananya", "Bhuvan", "Chitra"];

/// One imagined friend's view: everything she holds and works out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub piece: u64,
    pub random: u64,
    pub result: u64,
}

/// A friend's result from her own (piece, random) and the next friend's.
pub fn result(clock: &Clock, mine: (u64, u64), next: (u64, u64)) -> u64 {
    let (a, ra) = mine;
    let (b, rb) = next;
    // her three tiles of the square: a × a, a × b and b × a
    let tiles = clock.add(clock.mul(a, a), clock.mul(2, clock.mul(a, b)));
    clock.sub(clock.add(tiles, ra), rb)
}

/// The three views, every result worked out as the recipe says.
pub fn views(clock: &Clock, pieces: [u64; 3], randoms: [u64; 3]) -> [View; 3] {
    let mut v = [View {
        piece: 0,
        random: 0,
        result: 0,
    }; 3];
    for i in 0..3 {
        let j = (i + 1) % 3;
        v[i] = View {
            piece: pieces[i],
            random: randoms[i],
            result: result(
                clock,
                (pieces[i], randoms[i]),
                (pieces[j], randoms[j]),
            ),
        };
    }
    v
}

/// The bytes a seal covers: which friend, then her three numbers.
pub fn view_bytes(friend: usize, v: &View) -> Vec<u8> {
    let mut b = vec![friend as u8];
    for n in [v.piece, v.random, v.result] {
        b.extend_from_slice(&n.to_be_bytes());
    }
    b
}

/// Chapter 11's seal: SHA-256 of 16 random bytes and what is sealed.
pub fn seal(friend: usize, v: &View, salt: &[u8; 16]) -> [u8; 32] {
    let mut b = salt.to_vec();
    b.extend(view_bytes(friend, v));
    veil::sha256::sha256(&b)
}

/// What Pallavi keeps to herself in one round.
#[derive(Clone, Debug)]
pub struct Round {
    pub views: [View; 3],
    pub salts: [[u8; 16]; 3],
    /// The friend whose result a cheating Pallavi changed, and by how much.
    pub patched: Option<(usize, u64)>,
}

/// Her first message: three seals and the three results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sealed {
    pub seals: [[u8; 32]; 3],
    pub results: [u64; 3],
}

/// Her answer to Vikram's pick: two views, each with its salt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub first: (View, [u8; 16]),
    pub second: (View, [u8; 16]),
}

/// The bytes of one round on the wire: 3 seals and 3 results of 8 bytes,
/// Vikram's 1-byte pick, then 2 views of 24 bytes with 16-byte salts.
pub const ROUND_BYTES: usize = 3 * 32 + 3 * 8 + 1 + 2 * (24 + 16);

/// Who Pallavi is: she knows x, or she only says she does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pallavi {
    Knows(u64),
    Guesses,
}

/// One round's views from Pallavi's coins. A Pallavi who knows x cuts it
/// into three pieces. One who does not cuts a wrong guess, works every
/// result out properly, then changes one friend's result so that the
/// three add up to y: the least she can get wrong.
pub fn make_round(
    clock: &Clock,
    who: Pallavi,
    y: u64,
    coins: &mut Random,
) -> Round {
    let n = clock.hours();
    let x = match who {
        Pallavi::Knows(x) => x,
        // a guess that is not a root: she does not know one
        Pallavi::Guesses => loop {
            let g = coins.below(n);
            if clock.mul(g, g) != y {
                break g;
            }
        },
    };
    let (a, b) = (coins.below(n), coins.below(n));
    let pieces = [a, b, clock.sub(x, clock.add(a, b))];
    let randoms = [coins.below(n), coins.below(n), coins.below(n)];
    let mut v = views(clock, pieces, randoms);
    let mut patched = None;
    if who == Pallavi::Guesses {
        let sum = v.iter().fold(0, |s, w| clock.add(s, w.result));
        let fix = clock.sub(y, sum);
        let j = coins.below(3) as usize;
        v[j].result = clock.add(v[j].result, fix);
        patched = Some((j, fix));
    }
    let salts = [mac::salt(coins), mac::salt(coins), mac::salt(coins)];
    Round {
        views: v,
        salts,
        patched,
    }
}

impl Round {
    pub fn sealed(&self) -> Sealed {
        let s = |i: usize| seal(i, &self.views[i], &self.salts[i]);
        Sealed {
            seals: [s(0), s(1), s(2)],
            results: [
                self.views[0].result,
                self.views[1].result,
                self.views[2].result,
            ],
        }
    }

    /// Opens friend `pick` and the next one.
    pub fn open(&self, pick: usize) -> Opened {
        let j = (pick + 1) % 3;
        Opened {
            first: (self.views[pick], self.salts[pick]),
            second: (self.views[j], self.salts[j]),
        }
    }
}

/// Vikram's checks on one round, in order; the first that fails is the
/// reason he refuses.
pub fn check(
    clock: &Clock,
    y: u64,
    sealed: &Sealed,
    pick: usize,
    opened: &Opened,
) -> Result<(), String> {
    let j = (pick + 1) % 3;
    for (k, (v, salt)) in [(pick, &opened.first), (j, &opened.second)] {
        if seal(k, v, salt) != sealed.seals[k] {
            return Err(format!(
                "{}'s view does not match its seal",
                FRIENDS[k]
            ));
        }
        if v.result != sealed.results[k] {
            return Err(format!(
                "{}'s result is not the one shown",
                FRIENDS[k]
            ));
        }
    }
    let (v, w) = (&opened.first.0, &opened.second.0);
    let want = result(clock, (v.piece, v.random), (w.piece, w.random));
    if want != v.result {
        return Err(format!(
            "{}'s result should be {want}, the seal holds {}",
            FRIENDS[pick], v.result
        ));
    }
    let total = sealed.results.iter().fold(0, |s, &r| clock.add(s, r));
    if total != y {
        return Err(format!("the results add up to {total}, not {y}"));
    }
    Ok(())
}

/// One whole round, Pallavi and Vikram each with their own coins: the
/// round, Vikram's pick and his verdict.
pub fn play_round(
    clock: &Clock,
    who: Pallavi,
    y: u64,
    pallavi: &mut Random,
    vikram: &mut Random,
) -> (Round, usize, Result<(), String>) {
    let round = make_round(clock, who, y, pallavi);
    let sealed = round.sealed();
    // Vikram picks only after the seals are on the table.
    let pick = vikram.below(3) as usize;
    let verdict = check(clock, y, &sealed, pick, &round.open(pick));
    (round, pick, verdict)
}

/// Does a Pallavi who does not know x pass `rounds` rounds in a row?
pub fn cheat_survives(
    clock: &Clock,
    y: u64,
    rounds: usize,
    pallavi: &mut Random,
    vikram: &mut Random,
) -> bool {
    (0..rounds).all(|_| {
        play_round(clock, Pallavi::Guesses, y, pallavi, vikram)
            .2
            .is_ok()
    })
}

/// Pairs by name: "Ananya and Bhuvan", ...
pub fn pair_name(pick: usize) -> String {
    format!("{} and {}", FRIENDS[pick], FRIENDS[(pick + 1) % 3])
}

/// The first 8 bytes of a seal, in hexadecimal, for printing.
pub fn short(seal: &[u8; 32]) -> String {
    format!("{}...", hex(&seal[..4]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::FIELD64;

    fn eleven() -> Clock {
        Clock::new(11).unwrap()
    }

    #[test]
    fn tiny_clock() {
        // The chapter's round by hand: x = 9 = 3 + 5 + 1, random 7, 2, 6.
        let c = eleven();
        let v = views(&c, [3, 5, 1], [7, 2, 6]);
        let r: Vec<u64> = v.iter().map(|w| w.result).collect();
        assert_eq!(r, vec![0, 9, 6]);
        assert_eq!(c.add(c.add(r[0], r[1]), r[2]), 4);
        assert_eq!(c.mul(9, 9), 4);
        // The cheat by hand: 3 + 5 + 2 = 10, results 0, 8, 4, Chitra's
        // changed by 3 to 7.
        let v = views(&c, [3, 5, 2], [7, 2, 6]);
        let r: Vec<u64> = v.iter().map(|w| w.result).collect();
        assert_eq!(r, vec![0, 8, 4]);
        assert_eq!(c.sub(4, c.add(c.add(0, 8), 4)), 3);
    }

    #[test]
    fn results_add_up_to_the_square_on_any_pieces() {
        let c = eleven();
        let mut coins = Random::Seeded(16);
        for _ in 0..2000 {
            let p = [coins.below(11), coins.below(11), coins.below(11)];
            let r = [coins.below(11), coins.below(11), coins.below(11)];
            let x = c.add(c.add(p[0], p[1]), p[2]);
            let v = views(&c, p, r);
            let sum = v.iter().fold(0, |s, w| c.add(s, w.result));
            assert_eq!(sum, c.mul(x, x));
        }
    }

    #[test]
    fn pallavi_who_knows_x_always_passes() {
        for (clock, x) in [(eleven(), 9), (FIELD64, 1_234_567_890_123)] {
            let y = clock.mul(x, x);
            let (mut p, mut v) = (Random::Seeded(1), Random::Seeded(2));
            for _ in 0..300 {
                let (_, _, verdict) =
                    play_round(&clock, Pallavi::Knows(x), y, &mut p, &mut v);
                assert_eq!(verdict, Ok(()));
            }
        }
    }

    #[test]
    fn a_cheat_is_caught_exactly_when_her_wrong_friend_is_checked() {
        let c = eleven();
        let (mut p, mut v) = (Random::Seeded(3), Random::Seeded(4));
        let mut caught = 0;
        for _ in 0..3000 {
            let (round, pick, verdict) =
                play_round(&c, Pallavi::Guesses, 4, &mut p, &mut v);
            let checked = round.patched.map(|(j, _)| j) == Some(pick);
            assert_eq!(verdict.is_err(), checked);
            caught += usize::from(checked);
        }
        // about 1 in 3
        assert!((900..1100).contains(&caught), "{caught}");
    }

    #[test]
    fn two_views_look_the_same_for_both_roots() {
        // 2 × 2 = 4 and 9 × 9 = 81 = 4 on the 11-hour clock. For each pair
        // Vikram may open, count every possible opening (two views and the
        // third result) over all pieces and random numbers: the counts
        // for x = 2 and x = 9 are the same, so the views cannot tell.
        use std::collections::HashMap;
        let c = eleven();
        for pick in 0..3 {
            let mut seen: [HashMap<[u64; 7], u32>; 2] =
                [HashMap::new(), HashMap::new()];
            for (k, x) in [2u64, 9].into_iter().enumerate() {
                for a in 0..11 {
                    for b in 0..11 {
                        let p = [a, b, c.sub(x, c.add(a, b))];
                        for r0 in 0..11 {
                            for r1 in 0..11 {
                                for r2 in 0..11 {
                                    let v = views(&c, p, [r0, r1, r2]);
                                    let (i, j) = (pick, (pick + 1) % 3);
                                    let key = [
                                        v[i].piece,
                                        v[i].random,
                                        v[i].result,
                                        v[j].piece,
                                        v[j].random,
                                        v[j].result,
                                        v[(pick + 2) % 3].result,
                                    ];
                                    *seen[k].entry(key).or_default() += 1;
                                }
                            }
                        }
                    }
                }
            }
            assert_eq!(seen[0], seen[1]);
        }
    }

    #[test]
    fn a_changed_view_breaks_its_seal() {
        let c = eleven();
        let round =
            make_round(&c, Pallavi::Knows(9), 4, &mut Random::Seeded(5));
        let sealed = round.sealed();
        let mut opened = round.open(1);
        opened.first.0.piece = c.add(opened.first.0.piece, 1);
        let e = check(&c, 4, &sealed, 1, &opened).unwrap_err();
        assert!(e.contains("does not match its seal"), "{e}");
    }

    #[test]
    fn round_bytes() {
        assert_eq!(ROUND_BYTES, 201);
    }
}
