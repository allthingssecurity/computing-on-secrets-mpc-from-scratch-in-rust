//! Chapter 9, your turn, exercise 3: the book's answer. Count the bytes
//! of boxes before garbling.

/// Chapter 8: a tray of four 16-byte boxes for every XOR and every AND
/// gate, none for NOT. Free XOR and half-gates: two 16-byte boxes for
/// every AND gate, none for XOR or NOT. Both add the decoding dots, one
/// bit per answer wire, packed eight to a byte.
pub fn count(
    and: usize,
    xor: usize,
    not: usize,
    outputs: usize,
) -> Option<(usize, usize)> {
    let _ = not; // NOT costs nothing in either
    let dots = outputs.div_ceil(8);
    Some((64 * (and + xor) + dots, 32 * and + dots))
}
