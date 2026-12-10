//! One friend's process: split her number into slips, swap slips with the
//! others, read out her total, and work out the average from the totals.

use crate::field::Clock;
use crate::net::{self, Kind, Message};
use crate::random::Random;
use crate::shamir;
use crate::share;
use crate::slips::{add_up, split, written};
use std::io::Write;
use std::net::TcpListener;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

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

    /// The evening with pieces on a line (chapter 4): any `t` of the
    /// friends can finish. Friend k's x is k + 1. Each friend sends every
    /// other the height of her own line at that friend's x, adds the
    /// heights she holds, and reads her total out; the totals are points
    /// on the line of the sum, and any t of them find it at the wall.
    /// With `dies`, her laptop dies right after her pieces are sent: she
    /// prints what she has done and waits to be stopped.
    pub fn run_shamir(
        &self,
        clock: &Clock,
        t: usize,
        dies: bool,
        coins: &mut Random,
    ) -> Result<ClockEvening, String> {
        let fail = |e: String| format!("{}: {e}", self.name(self.me));
        let n = self.friends;
        let x = u64::try_from(self.secret)
            .map_err(|_| fail(format!("{} is below 0", self.secret)))?;
        shamir::check_plan(clock, t, n).map_err(|e| fail(e.to_string()))?;
        let curve = shamir::random_curve(clock, x, t, coins)
            .map_err(|e| fail(e.to_string()))?;
        let at = |k: usize| shamir::height(clock, &curve, k as u64 + 1);
        let listener = TcpListener::bind(("127.0.0.1", self.port(self.me)))
            .map_err(|e| fail(format!("port {}: {e}", self.port(self.me))))?;
        let mut story = vec![format!(
            "{} on 127.0.0.1:{}, x = {}",
            self.name(self.me),
            self.port(self.me),
            self.me + 1
        )];
        story.push(format!("  own number  {x}"));
        let shape = if t == 2 { "line " } else { "curve" };
        story.push(format!("  {shape}       {}", shamir::written(&curve)));

        // Step 1: the height at each friend's x goes to that friend; the
        // height at her own x she keeps. Each message goes out on its own
        // thread, so that a friend who has gone delays nobody.
        let mut posts = Vec::new();
        let mut head = "  pieces     ";
        for k in self.others() {
            let h = at(k);
            story.push(format!("{head} {h} to {} (x = {})", NAMES[k], k + 1));
            head = "             ";
            posts.push(self.post(k, Kind::Slip, h, &mut story));
        }
        let kept = at(self.me);
        story.push(format!("{head} {kept} kept (x = {})", self.me + 1));
        if dies {
            // Her pieces are out (every send finished) before it dies.
            for p in posts {
                let _ = p.join();
            }
            story.push("  her laptop dies here".to_string());
            let mut out = std::io::stdout().lock();
            for line in &story {
                let _ = writeln!(out, "{line}");
            }
            let _ = out.flush();
            drop(out);
            // The launcher stops this process now. Run alone, it gives
            // up after a minute.
            thread::sleep(Duration::from_secs(60));
            return Err(fail("her laptop was meant to die".into()));
        }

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

        // Step 2: read the total out. A friend who does not answer is not
        // waited for long: any t totals are enough.
        for k in self.others() {
            posts.push(self.post(k, Kind::Total, total, &mut story));
        }
        let mut totals = vec![None; n];
        totals[self.me] = Some(total);
        let start = Instant::now();
        while totals.iter().any(|h| h.is_none())
            || mailbox.iter().any(|m| m.kind == Kind::Total)
        {
            let left = SHORT.saturating_sub(start.elapsed());
            if let Some(i) = mailbox.iter().position(|m| m.kind == Kind::Total)
            {
                let m = mailbox.remove(i);
                self.log_in_hour(&m, &mut story);
                totals[m.from as usize] = Some(m.value as u64);
                continue;
            }
            if left.is_zero() {
                break;
            }
            match net::receive_within(&listener, left) {
                Ok(m)
                    if (m.from as usize) < n && m.from as usize != self.me =>
                {
                    mailbox.push(m)
                }
                Ok(m) => return Err(fail(format!("a stray message: {m:?}"))),
                Err(_) => break,
            }
        }
        // Every send has finished or given up (within SHORT) by now.
        for p in posts {
            let _ = p.join();
        }
        let mut head = "  read out   ";
        for (k, h) in totals.iter().enumerate() {
            let what = match h {
                Some(h) => format!("{h} (x = {})", k + 1),
                None => "nothing: no total came".to_string(),
            };
            story.push(format!("{head} {} {what}", letter(k)));
            head = "             ";
        }
        let points: Vec<(u64, u64)> = (totals.iter().enumerate())
            .filter_map(|(k, h)| h.map(|h| (k as u64 + 1, h)))
            .collect();
        if points.len() < t {
            return Err(fail(format!(
                "{} totals, and any {t} are needed",
                points.len()
            )));
        }
        // The first t points find the sum at the wall.
        let first = &points[..t];
        let xs: Vec<u64> = first.iter().map(|&(x, _)| x).collect();
        let w = shamir::weights(clock, &xs).map_err(|e| fail(e.to_string()))?;
        let mut head = "  weights    ";
        for (&(x, _), wj) in first.iter().zip(&w) {
            let who = letter(x as usize - 1);
            story.push(format!("{head} {wj} for {who}"));
            head = "             ";
        }
        let sum =
            shamir::recover(clock, first).map_err(|e| fail(e.to_string()))?;
        story.push(format!("  sum         {sum} on the clock"));
        // Ananya's check: every other point lies on the same line (or
        // curve). Swap it in for the last of the t: the wall must not move.
        for &extra in &points[t..] {
            let mut pts = points[..t - 1].to_vec();
            pts.push(extra);
            let again = shamir::recover(clock, &pts)
                .map_err(|e| fail(e.to_string()))?;
            let who = letter(extra.0 as usize - 1);
            let verdict = if again == sum { "lies" } else { "does NOT lie" };
            story.push(format!("  check       {who}'s point {verdict} on it"));
            if again != sum {
                return Err(fail(format!("{who}'s total is off the line")));
            }
        }
        if let Ok(s) = i64::try_from(sum) {
            story.push(format!("  average     {}", average(s, n)));
        }
        let list = |v: &[u64]| {
            let s: Vec<String> = v.iter().map(|h| h.to_string()).collect();
            s.join(", ")
        };
        let got: Vec<u64> = pieces_in.iter().map(|m| m.value as u64).collect();
        story.push(format!("  has seen    own {x}"));
        story.push(format!("              pieces {}", list(&got)));
        let heard: Vec<u64> = points.iter().map(|&(_, h)| h).collect();
        for (i, chunk) in heard.chunks(2).enumerate() {
            let head = if i == 0 { "totals" } else { "      " };
            let more = (i + 1) * 2 < heard.len();
            let comma = if more { "," } else { "" };
            story.push(format!("              {head} {}{comma}", list(chunk)));
        }
        Ok(ClockEvening { story, sum })
    }

    /// Sends an hour to friend k on a thread of its own, giving up after
    /// SHORT if nobody answers.
    fn post(
        &self,
        k: usize,
        kind: Kind,
        hour: u64,
        story: &mut Vec<String>,
    ) -> JoinHandle<Result<(), String>> {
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
        let port = self.port(k);
        thread::spawn(move || net::send_within(port, &msg, SHORT))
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

/// How long a friend waits for a total that may never come (chapter 4).
pub const SHORT: Duration = Duration::from_secs(2);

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
