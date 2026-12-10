//! Chapter 5, your turn, exercise 3: the book's answer. A friend's two
//! steps of a product with a triple, written with the clock's own add,
//! sub and mul.

use huddle::field::FIELD64;
use huddle::triples::Triple;

/// Step 1: her pieces of d = x - a and e = y - b.
pub fn disguise(x: u64, y: u64, t: &Triple) -> (u64, u64) {
    (FIELD64.sub(x, t.a), FIELD64.sub(y, t.b))
}

/// Step 2: her piece of x × y, once d and e are open: c + d × b + e × a,
/// and the first friend (Ananya) adds the public tile d × e as well.
pub fn product_piece(first: bool, d: u64, e: u64, t: &Triple) -> u64 {
    let f = FIELD64;
    let mut z = f.add(t.c, f.add(f.mul(d, t.b), f.mul(e, t.a)));
    if first {
        z = f.add(z, f.mul(d, e));
    }
    z
}
