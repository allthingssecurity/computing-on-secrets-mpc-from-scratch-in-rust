//! One friend's process: split her number into slips, swap slips with the
//! others, read out her total, and work out the average from the totals.

use crate::field::Clock;
use crate::net::{self, Kind, Message};
use crate::random::Random;
use crate::share;
use crate::slips::{add_up, split, written};
use std::net::TcpListener;

/// The friends' names, in party order: A, B, C, ... (ports 7500 to 7509).
pub const NAMES: [&str; 10] = [
    "Ananya", "Bhuvan", "Chitra", "Dev", "Esha", "Farah", "Gautam", "Hema",
    "Imran", "Jaya",
];

/// The party letter for friend `k`: 0 is A, 1 is B, ...
pub fn letter(k: usize) -> char {
    (b'A' + k as u8) as char
}

/// One friend at the table.
pub struct Friend {
    /// Who she is: 0 for Ananya (A), 1 for Bhuvan (B), ...
    pub me: usize,
    /// How many friends take part, herself included.
    pub friends: usize,
    /// Her own number (a salary, an age); it never leaves this process.
    pub secret: i64,
    /// The random slips are whole numbers from -spread to spread.
    pub spread: i64,
    /// A listens on first_port, B on first_port + 1, ...
    pub first_port: u16,
    /// Print every message's bytes as it is sent and received.
    pub log: bool,
}

/// What one friend's evening comes to: what she printed, and what she
/// has seen (her line of the ledger).
pub struct Evening {
    pub story: Vec<String>,
    pub seen: String,
    pub sum: i64,
}

/// One friend's evening on a clock: what she printed (her line of the
/// ledger included), and the sum of the totals.
pub struct ClockEvening {
    pub story: Vec<String>,
    pub sum: u64,
}

impl Friend {
    pub fn name(&self, k: usize) -> String {
        format!("{} ({})", NAMES[k], letter(k))
    }

    fn port(&self, k: usize) -> u16 {
        self.first_port + k as u16
    }

    /// Everyone but her, in party order.
    fn others(&self) -> Vec<usize> {
        (0..self.friends).filter(|&k| k != self.me).collect()
    }

    /// The whole evening, in two steps: slips go out, then totals.
    pub fn run(&self, coins: &mut Random) -> Result<Evening, String> {
        let fail = |e: String| format!("{}: {e}", self.name(self.me));
        let listener = TcpListener::bind(("127.0.0.1", self.port(self.me)))
            .map_err(|e| fail(format!("port {}: {e}", self.port(self.me))))?;
        let mut story = vec![format!(
            "{} on 127.0.0.1:{}",
            self.name(self.me),
            self.port(self.me)
        )];
        story.push(format!("  own number  {}", self.secret));

        // Step 1: write the number as slips, keep the last one (what is
        // left over), and hand one random slip to each friend.
        let slips = split(self.secret, self.friends, self.spread, coins)
            .map_err(|e| fail(e.to_string()))?;
        let kept = slips[self.friends - 1];
        story.push(format!(
            "  slips       {} = {}",
            written(&slips),
            self.secret
        ));
        let mut gave = Vec::new();
        for (&k, &slip) in self.others().iter().zip(&slips) {
            self.send(k, Kind::Slip, slip, &mut story).map_err(fail)?;
            gave.push(format!("{slip} to {}", NAMES[k]));
        }
        story.push(format!("  keeps       {kept}"));
        story.push(format!("  sends       {}", gave.join(", ")));

        let mut mailbox = Vec::new();
        let slips_in = self.collect(&listener, &mut mailbox, Kind::Slip)?;
        let mut held = vec![kept];
        let mut got = Vec::new();
        for m in &slips_in {
            held.push(m.value);
            got.push(format!("{} from {}", m.value, NAMES[m.from as usize]));
            self.log_in(m, &mut story);
        }
        story.push(format!("  receives    {}", got.join(", ")));
        let total = add_up(&held).map_err(|e| fail(e.to_string()))?;
        story.push(format!("  total       {} = {total}", written(&held)));

        // Step 2: read the total out to everyone, and hear theirs.
        for k in self.others() {
            self.send(k, Kind::Total, total, &mut story).map_err(fail)?;
        }
        let totals_in = self.collect(&listener, &mut mailbox, Kind::Total)?;
        let mut totals = vec![(self.me, total)];
        for m in &totals_in {
            totals.push((m.from as usize, m.value));
            self.log_in(m, &mut story);
        }
        totals.sort();
        let heard: Vec<String> = (totals.iter())
            .map(|&(k, t)| format!("{} {t}", letter(k)))
            .collect();
        story.push(format!("  read out    {}", heard.join(", ")));
        let values: Vec<i64> = totals.iter().map(|&(_, t)| t).collect();
        let sum = add_up(&values).map_err(|e| fail(e.to_string()))?;
        story.push(format!("  sum         {} = {sum}", written(&values)));
        story.push(format!("  average     {}", average(sum, self.friends)));

        let received: Vec<String> =
            (slips_in.iter()).map(|m| m.value.to_string()).collect();
        let seen = format!(
            "own {}; slips {}; totals {}",
            self.secret,
            received.join(", "),
            values
                .iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        Ok(Evening { story, seen, sum })
    }

    /// The same evening with pieces on a clock (chapter 3): every piece
    /// handed away is any hour, equally likely, and every sum wraps round.
    /// A piece travels in the same 14-byte message as a slip; its 8 bytes
    /// are the hour, biggest byte first (`as i64` and `as u64` keep the
    /// bytes and change only how Rust reads them).
    pub fn run_on_clock(
        &self,
        clock: &Clock,
        coins: &mut Random,
    ) -> Result<ClockEvening, String> {
        let fail = |e: String| format!("{}: {e}", self.name(self.me));
        let x = u64::try_from(self.secret)
            .map_err(|_| fail(format!("{} is below 0", self.secret)))?;
        // Before anything is sent: a number that is not an hour would
        // wrap round and spoil the sum.
        let pieces = share::split(clock, x, self.friends, coins)
            .map_err(|e| fail(e.to_string()))?;
        let listener = TcpListener::bind(("127.0.0.1", self.port(self.me)))
            .map_err(|e| fail(format!("port {}: {e}", self.port(self.me))))?;
        let mut story = vec![format!(
            "{} on 127.0.0.1:{}",
            self.name(self.me),
            self.port(self.me)
        )];
        story.push(format!("  own number  {x}"));

        // Step 1: keep the last piece, hand one random piece to each.
        let kept = pieces[self.friends - 1];
        let mut head = "  pieces     ";
        for (&k, &piece) in self.others().iter().zip(&pieces) {
            story.push(format!("{head} {piece} to {}", NAMES[k]));
            head = "             ";
            self.send_hour(k, Kind::Slip, piece, &mut story)
                .map_err(fail)?;
        }
        story.push(format!("{head} {kept} kept"));
        story.push(format!("{head} add up to {x} on the clock"));

        let mut mailbox = Vec::new();
        let pieces_in = self.collect(&listener, &mut mailbox, Kind::Slip)?;
        let mut held = vec![kept];
        let mut head = "  receives   ";
        for m in &pieces_in {
            held.push(m.value as u64);
            let who = NAMES[m.from as usize];
            story.push(format!("{head} {} from {who}", m.value as u64));
            head = "             ";
            self.log_in_hour(m, &mut story);
        }
        let total = share::add_up(clock, &held);
        story.push(format!("  total       {total}"));

        // Step 2: read the total out to everyone, and hear theirs.
        for k in self.others() {
            self.send_hour(k, Kind::Total, total, &mut story)
                .map_err(fail)?;
        }
        let totals_in = self.collect(&listener, &mut mailbox, Kind::Total)?;
        let mut totals = vec![(self.me, total)];
        for m in &totals_in {
            totals.push((m.from as usize, m.value as u64));
            self.log_in_hour(m, &mut story);
        }
        totals.sort();
        let mut head = "  read out   ";
        for &(k, t) in &totals {
            story.push(format!("{head} {} {t}", letter(k)));
            head = "             ";
        }
        let values: Vec<u64> = totals.iter().map(|&(_, t)| t).collect();
        let sum = share::add_up(clock, &values);
        story.push(format!("  sum         {sum} on the clock"));
        if let Ok(s) = i64::try_from(sum) {
            story.push(format!("  average     {}", average(s, self.friends)));
        }
        let list = |v: &[u64]| {
            let s: Vec<String> = v.iter().map(|h| h.to_string()).collect();
            s.join(", ")
        };
        let got: Vec<u64> = pieces_in.iter().map(|m| m.value as u64).collect();
        story.push(format!("  has seen    own {x}"));
        story.push(format!("              pieces {}", list(&got)));
        // Field64's totals have up to 20 digits: two to a line.
        let per_line = if list(&values).len() <= 50 {
            values.len()
        } else {
            2
        };
        for (i, chunk) in values.chunks(per_line).enumerate() {
            let head = if i == 0 { "totals" } else { "      " };
            let more = (i + 1) * per_line < values.len();
            let comma = if more { "," } else { "" };
            story.push(format!("              {head} {}{comma}", list(chunk)));
        }
        Ok(ClockEvening { story, sum })
    }

    /// Waits until a message of `kind` has come from every other friend,
    /// and takes those out of the mailbox, in party order. Slips and
    /// totals all come in on the one port, and a quick friend's total can
    /// arrive before a slow friend's slip: that one waits in the mailbox.
    fn collect(
        &self,
        listener: &TcpListener,
        mailbox: &mut Vec<Message>,
        kind: Kind,
    ) -> Result<Vec<Message>, String> {
        let want = self.friends - 1;
        while mailbox.iter().filter(|m| m.kind == kind).count() < want {
            let m = net::receive(listener)
                .map_err(|e| format!("{}: {e}", self.name(self.me)))?;
            if m.from as usize >= self.friends || m.from as usize == self.me {
                return Err(format!("a message from no friend: {m:?}"));
            }
            mailbox.push(m);
        }
        let (mut taken, rest): (Vec<Message>, Vec<Message>) =
            mailbox.drain(..).partition(|m| m.kind == kind);
        *mailbox = rest;
        taken.sort_by_key(|m| m.from);
        Ok(taken)
    }

    fn log_in(&self, m: &Message, story: &mut Vec<String>) {
        if self.log {
            story.push(format!(
                "  <- {:<6} {:<5} {:>6}  [{}]",
                NAMES[m.from as usize],
                m.kind.name(),
                m.value,
                net::hex(&m.to_bytes())
            ));
        }
    }

    /// `send` for an hour: the same message, the hour's 8 bytes.
    fn send_hour(
        &self,
        k: usize,
        kind: Kind,
        hour: u64,
        story: &mut Vec<String>,
    ) -> Result<(), String> {
        let msg = Message {
            kind,
            from: self.me as u8,
            value: hour as i64,
        };
        if self.log {
            let what = if kind == Kind::Slip { "piece" } else { "total" };
            story.push(format!("  -> {:<6} {what} {hour}", NAMES[k]));
            story.push(format!("     [{}]", net::hex(&msg.to_bytes())));
        }
        net::send(self.port(k), &msg)
    }

    fn log_in_hour(&self, m: &Message, story: &mut Vec<String>) {
        if self.log {
            let who = NAMES[m.from as usize];
            let hour = m.value as u64;
            let what = if m.kind == Kind::Slip {
                "piece"
            } else {
                "total"
            };
            story.push(format!("  <- {who:<6} {what} {hour}"));
            story.push(format!("     [{}]", net::hex(&m.to_bytes())));
        }
    }

    fn send(
        &self,
        k: usize,
        kind: Kind,
        value: i64,
        story: &mut Vec<String>,
    ) -> Result<(), String> {
        let msg = Message {
            kind,
            from: self.me as u8,
            value,
        };
        if self.log {
            story.push(format!(
                "  -> {:<6} {:<5} {:>6}  [{}]",
                NAMES[k],
                kind.name(),
                value,
                net::hex(&msg.to_bytes())
            ));
        }
        net::send(self.port(k), &msg)
    }
}

/// "258 / 3 = 86", or "147 / 5 = 29.4" when it does not come out whole.
pub fn average(sum: i64, n: usize) -> String {
    let n = n as i64;
    if sum % n == 0 {
        format!("{sum} / {n} = {}", sum / n)
    } else {
        let a = sum as f64 / n as f64;
        format!("{sum} / {n} = {}", format!("{a:.2}").trim_end_matches('0'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages() {
        assert_eq!(average(258, 3), "258 / 3 = 86");
        assert_eq!(average(170, 2), "170 / 2 = 85");
        assert_eq!(average(147, 5), "147 / 5 = 29.4");
        assert_eq!(average(-7, 2), "-7 / 2 = -3.5");
    }

    #[test]
    fn three_friends_over_tcp() {
        // Ports 7505 to 7507, so this test never meets a run on 7500.
        let salaries = [92, 78, 88];
        let handles: Vec<_> = (0..3)
            .map(|me| {
                std::thread::spawn(move || {
                    let f = Friend {
                        me,
                        friends: 3,
                        secret: salaries[me],
                        spread: 1000,
                        first_port: 7505,
                        log: false,
                    };
                    f.run(&mut Random::Seeded(20261210 + me as u64))
                })
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap().unwrap().sum, 258);
        }
    }

    #[test]
    fn two_friends_on_field64() {
        // Ports 7508 and 7509: clear of the test above and of a run on
        // 7500 to 7502. Two friends, to fit; the sum is 92 + 78 = 170.
        let salaries = [92, 78];
        let handles: Vec<_> = (0..2)
            .map(|me| {
                std::thread::spawn(move || {
                    let f = Friend {
                        me,
                        friends: 2,
                        secret: salaries[me],
                        spread: 0,
                        first_port: 7508,
                        log: false,
                    };
                    let mut coins = Random::Seeded(20261210 + me as u64);
                    f.run_on_clock(&crate::field::FIELD64, &mut coins)
                })
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap().unwrap().sum, 170);
        }
    }
}
