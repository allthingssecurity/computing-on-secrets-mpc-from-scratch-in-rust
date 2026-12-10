//! Chapter 13, your turn, exercise 3: the book's answer. The leader's
//! input share for Prio3Histogram with 4 boxes in chunks of 2 is three
//! pieces end to end: the 4 boxes' pieces, the proof's pieces, then the
//! 32-byte blind (draft-irtf-cfrg-vdaf-22, section 7.2.7). Every number is
//! a Field128 number, 16 bytes; the proof is 4 seeds (one per input of
//! the gadget: 2 boxes, 2 inputs each) and the product curve's heights at
//! 7 spots, 11 numbers.

/// The leader's share, cut into (boxes, proof, blind).
pub fn split_leader(b: &[u8]) -> (&[u8], &[u8], &[u8]) {
    let boxes = 4 * 16; // 64 bytes
    let proof = 11 * 16; // 176 bytes
    (
        &b[..boxes],
        &b[boxes..boxes + proof],
        &b[boxes + proof..boxes + proof + 32],
    )
}
