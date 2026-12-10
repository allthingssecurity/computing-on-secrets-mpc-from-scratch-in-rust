//! Chapter 10, your turn, exercise 3: the book's answer. Bhuvan locks
//! Chitra's values again, as in the full recipe, and then shuffles them
//! before he sends them back. Every double-locked value is still there,
//! so Chitra can count the matches; but they no longer come back in her
//! order, so she cannot tell which of her contacts each one was.

use huddle::dh::Setting;
use huddle::psi::{self, Side};
use huddle::random::Random;
use veil::bignum::Big;

pub fn reply(
    s: &Setting,
    bhuvan: &Side,
    chitra_locked: &[Big],
    coins: &mut Random,
) -> Option<Vec<Big>> {
    let twice = bhuvan.lock_again(s, chitra_locked);
    let order = psi::shuffled(twice.len(), coins);
    Some(order.iter().map(|&i| twice[i].clone()).collect())
}
