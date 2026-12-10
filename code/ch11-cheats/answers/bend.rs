//! Chapter 11, your turn, exercise 3: the book's answer. Lalit adds 1 to
//! the piece of d he reads out. Any change but 0 does as well.

use huddle::field::FIELD64;

/// The piece of d Lalit reads out, given the piece the recipe says.
pub fn bend(d_piece: u64) -> u64 {
    FIELD64.add(d_piece, 1)
}
