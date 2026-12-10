//! Cut-and-choose for locked boxes (chapter 11): one cuts the cake, the
//! other chooses. Ananya garbles k copies of chapter 8's comparator, each
//! from a seed of its own. Bhuvan keeps one copy, chosen at random after
//! all k are on the table, and asks for the seeds of the others; he
//! garbles each of those again from its seed and compares byte for byte.
//! A garbler who bends one copy (here: a circuit that answers with
//! Bhuvan's lowest bit) gets through only if Bhuvan keeps that copy: 1 in
//! k. The idea goes back at least to Chaum (1983); Evans, Kolesnikov and
//! Rosulek, "A Pragmatic Introduction to Secure Multi-Party Computation"
//! (2018), section 6.1, tell the rest, including the problems this
//! sketch leaves out (the input consistency of section 11.10's box).

use crate::bristol::{self, Builder, Circuit, bits_u64};
use crate::garble::{self, Garbled};
use crate::random::Random;

/// The circuit the friends agreed on: is a > b, for 64-bit numbers.
pub fn agreed() -> Circuit {
    bristol::greater_than(64)
}

/// A bent copy: the same two inputs, and an answer that is Bhuvan's
/// lowest bit (b0 XOR 0), which tells Ananya whether his salary is odd.
pub fn bent() -> Circuit {
    let mut c = Builder::new(&[64, 64]);
    let (a, b) = (c.input(0), c.input(1));
    let zero = c.xor(a[0], a[0]);
    let out = c.xor(b[0], zero);
    c.finish(&[vec![out]])
}

/// Ananya's copies: copy j garbled from seed j. `bend` is the copy she
/// garbles from the bent circuit instead.
pub fn garble_copies(
    k: usize,
    bend: Option<usize>,
    coins: &mut Random,
) -> Result<(Vec<u64>, Vec<Garbled>), String> {
    let (good, bad) = (agreed(), bent());
    let seeds: Vec<u64> = (0..k).map(|_| coins.next_u64()).collect();
    let mut copies = Vec::new();
    for (j, &s) in seeds.iter().enumerate() {
        let c = if bend == Some(j) { &bad } else { &good };
        copies.push(garble::garble(c, &mut Random::Seeded(s))?.0);
    }
    Ok((seeds, copies))
}

/// Bhuvan's check of an opened copy: garble the agreed circuit from its
/// seed and compare every byte.
pub fn is_right(seed: u64, copy: &Garbled) -> Result<bool, String> {
    let again = garble::garble(&agreed(), &mut Random::Seeded(seed))?.0;
    Ok(&again == copy)
}

/// One trial: true if the bent copy got through (Bhuvan kept it).
pub fn trial(k: usize, coins: &mut Random) -> Result<bool, String> {
    let bend = coins.below(k as u64) as usize;
    let (seeds, copies) = garble_copies(k, Some(bend), coins)?;
    let keep = coins.below(k as u64) as usize;
    for j in (0..k).filter(|&j| j != keep) {
        if !is_right(seeds[j], &copies[j])? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `trials` trials: (caught, survived).
pub fn count(
    k: usize,
    trials: usize,
    coins: &mut Random,
) -> Result<(usize, usize), String> {
    let mut survived = 0;
    for _ in 0..trials {
        survived += trial(k, coins)? as usize;
    }
    Ok((trials - survived, survived))
}

/// One trial shown in full, with real salaries for the kept copy.
pub fn one_trial(
    k: usize,
    a: u64,
    b: u64,
    coins: &mut Random,
) -> Result<Vec<String>, String> {
    let bend = coins.below(k as u64) as usize;
    let (seeds, copies) = garble_copies(k, Some(bend), coins)?;
    let keep = coins.below(k as u64) as usize;
    let mut s = vec![format!(
        "Ananya garbles {k} copies of a > b, each from a seed of its own"
    )];
    s.push(format!(
        "  (copy {bend} is bent: it answers Bhuvan's lowest bit)"
    ));
    s.push(format!(
        "Bhuvan keeps copy {keep}, and opens the other {}",
        k - 1
    ));
    let mut caught = false;
    for j in (0..k).filter(|&j| j != keep) {
        let right = is_right(seeds[j], &copies[j])?;
        let verdict = if right {
            "garbled again, the same bytes"
        } else {
            "garbled again, NOT the same"
        };
        let seed = format!("{:016x}", seeds[j]);
        s.push(format!("  copy {j}  seed {}...: {verdict}", &seed[..8]));
        caught |= !right;
    }
    if caught {
        s.push("Bhuvan stops: a copy was bent. He sends nothing more.".into());
        return Ok(s);
    }
    // Bhuvan's keys for the kept copy: Ananya's for her bits, and his own
    // as chapter 8's oblivious transfer would hand them over.
    let c = if keep == bend { bent() } else { agreed() };
    let (g, keys) = garble::garble(&c, &mut Random::Seeded(seeds[keep]))?;
    let bits = [bits_u64(a, 64), bits_u64(b, 64)].concat();
    let mine: Vec<garble::Key> = bits
        .iter()
        .enumerate()
        .map(|(w, &bit)| keys[w][bit as usize])
        .collect();
    let out = garble::evaluate(&c, &copies[keep], &mine)?;
    let ans = garble::decode(&g, &out)[0] as u8;
    if keep == bend {
        s.push(format!(
            "  copy {keep} (kept) answers {ans}: Bhuvan's lowest bit, not a > b"
        ));
        s.push("The bent copy got through.".into());
    } else {
        s.push(format!(
            "  copy {keep} (kept) answers {ans}: {a} > {b} is {ans}"
        ));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_copies_pass_and_the_bent_one_does_not() {
        let mut coins = Random::Seeded(1);
        let (seeds, copies) = garble_copies(4, Some(2), &mut coins).unwrap();
        for j in 0..4 {
            assert_eq!(is_right(seeds[j], &copies[j]).unwrap(), j != 2);
        }
    }

    #[test]
    fn the_bent_circuit_answers_the_lowest_bit() {
        let c = bent();
        for (a, b) in [(97, 89), (89, 97), (97, 88)] {
            let out = c.eval(&[bits_u64(a, 64), bits_u64(b, 64)]).unwrap();
            assert_eq!(out[0][0], b & 1 == 1);
        }
    }

    #[test]
    fn a_bent_copy_gets_through_about_one_time_in_k() {
        // 400 trials with 4 copies: 1 in 4 expected, 100. A fair coin
        // count of 400 at 1/4 stays within 70 to 130 all but about
        // 1 time in 1,000.
        let mut coins = Random::Seeded(20261211);
        let (_, survived) = count(4, 400, &mut coins).unwrap();
        assert!((70..=130).contains(&survived), "{survived}");
    }
}
