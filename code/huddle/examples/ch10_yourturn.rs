//! Chapter 10, your turn (exercise 3): only the count. Chitra and Bhuvan
//! want to know how many contacts they share, and not which. Fill in
//! `my_reply` below, Bhuvan's answer to Chitra's locked contacts, then
//! run, in the code folder,
//!   cargo run -q --release --example ch10_yourturn
//! The example runs both friends in one process on RFC 7919's clock, with
//! lists of 100 and 100 that share 10, and checks Chitra's count and what
//! the order of your reply still tells her. `-- --answers` runs the
//! book's answer (code/ch10-psi/answers/count_only.rs) instead.

use huddle::dh::Setting;
use huddle::psi::{self, Side};
use huddle::random::Random;
use std::collections::HashSet;
use veil::bignum::Big;

#[path = "../../ch10-psi/answers/count_only.rs"]
mod answers;

/// YOUR TURN. Bhuvan has received Chitra's contacts, each locked once
/// with her key, in the order she sent them. Return what he sends back,
/// so that she can count the shared contacts but not tell which they are.
/// `bhuvan.lock_again(s, values)` locks values with his key;
/// `psi::shuffled(n, coins)` gives a shuffled order of 0..n.
fn my_reply(
    s: &Setting,
    bhuvan: &Side,
    chitra_locked: &[Big],
    coins: &mut Random,
) -> Option<Vec<Big>> {
    let _ = (s, bhuvan, chitra_locked, coins); // write your code here
    None
}

type Reply = fn(&Setting, &Side, &[Big], &mut Random) -> Option<Vec<Big>>;

fn main() {
    let answers = std::env::args().any(|a| a == "--answers");
    let reply: Reply = if answers { answers::reply } else { my_reply };
    let s = Setting::ffdhe2048();
    let (c, b, both) = psi::make_lists(100, 100, 10, &mut Random::Seeded(10));
    let text = |v: &[u64]| -> Vec<Vec<u8>> {
        v.iter().map(|x| x.to_string().into_bytes()).collect()
    };
    let mut coins_c = Random::Seeded(11);
    let mut coins_b = Random::Seeded(12);
    let chitra = Side::new(&s, &text(&c), &mut coins_c, false);
    let bhuvan = Side::new(&s, &text(&b), &mut coins_b, false);
    println!(
        "Only the count: lists of 100 and 100, {} shared",
        both.len()
    );
    let sent = chitra.locked(&s);
    let Some(back) = reply(&s, &bhuvan, &sent, &mut coins_b) else {
        println!("  not yet: no reply (my_reply returned None)");
        return;
    };
    // Chitra locks Bhuvan's list again, as in the full recipe, and
    // counts how many of the values he sent back are among them.
    let his: HashSet<Vec<u8>> = chitra
        .lock_again(&s, &bhuvan.locked(&s))
        .iter()
        .map(|v| s.hour_bytes(v))
        .collect();
    let count = back
        .iter()
        .filter(|v| his.contains(&s.hour_bytes(v)))
        .count();
    println!("  Chitra counts {count} shared contacts");
    let in_order = bhuvan.lock_again(&s, &sent);
    let mut want: Vec<Vec<u8>> =
        in_order.iter().map(|v| s.hour_bytes(v)).collect();
    let mut got: Vec<Vec<u8>> = back.iter().map(|v| s.hour_bytes(v)).collect();
    let same_order = got == want;
    want.sort();
    got.sort();
    if got != want {
        println!("  not yet: the reply is not her values, each locked again");
    } else if count != both.len() {
        println!("  not yet: she should count {}", both.len());
    } else if same_order {
        println!("  not yet: in her order, she can still tell which ones");
    } else {
        println!("  right: she counts {count}, and the order says nothing");
    }
}
