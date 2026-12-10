//! Chapter 6, your turn, exercise 3: the book's answer.
//! One friend's share of a triple: her own tile a × b, plus her pieces of
//! the two mixed tiles that oblivious transfer made (section 6.7).

use huddle::field::FIELD64;
use huddle::triples::Triple;

pub fn triple(a: u64, b: u64, mixed: [u64; 2]) -> Triple {
    let f = FIELD64;
    let own = f.mul(a, b);
    let c = f.add(own, f.add(mixed[0], mixed[1]));
    Triple { a, b, c }
}
