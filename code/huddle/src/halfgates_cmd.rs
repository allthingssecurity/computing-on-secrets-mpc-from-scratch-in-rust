//! The chapter 9 commands. `huddle halfgates gate X Y` works the book's
//! one-byte XOR and AND gates with one offset, in one process. `huddle
//! halfgates who-earns-most A B` and `huddle halfgates aes FILE` run
//! chapter 8's two processes with the smaller boxes: Ananya on
//! 127.0.0.1:7500 garbles with free XOR and half-gates, Bhuvan gets the
//! keys for his bits by chapter 6's oblivious transfer and opens the
//! gates. `huddle halfgates-speed DIR` times garbling and opening AES-128
//! in one process, for chapter 8's boxes and this chapter's.

use crate::bristol::{self, Circuit, Op, bits_of, bytes_of, hex};
use crate::dh::Setting;
use crate::garble::{self, Key};
use crate::garble_cmd::{
    Opts, answer, circuit, coins, counts, input, keys_at, launch_both, moved,
    num, parse, secs, short,
};
use crate::gmw_cmd::{AES_CIPHER, AES_KEY, AES_PLAIN};
use crate::halfgates::{self, HalfGates, Hash, Hasher, tiny};
use crate::net::Link;
use crate::ot;
use crate::random::Random;
use std::path::Path;
use std::time::{Duration, Instant};

/// Ananya's port; Bhuvan connects to it.
pub const PORT: u16 = 7500;

/// Message tags on the link (chapter 6's OT uses 0x61 to 0x63).
const TAG_BOXES: u8 = 0x91;
const TAG_HER_KEYS: u8 = 0x92;
const TAG_ANSWER: u8 = 0x93;

/// `huddle halfgates ...`: the book's gates, or both friends, or (with
/// --me) one of them.
pub fn halfgates_command(args: &[String]) -> Result<(), String> {
    let o =
        parse(args).map_err(|e| e.replace("garble gate", "halfgates gate"))?;
    if o.what == "gate" {
        return gate(&o);
    }
    match o.me {
        None => {
            for s in launch_both("halfgates", &o)? {
                print!("\n{s}");
            }
            Ok(())
        }
        Some('A') => ananya(&o),
        Some(_) => bhuvan(&o),
    }
}

/// Ananya's process: garble, send, run the OTs as sender, hear the answer.
fn ananya(o: &Opts) -> Result<(), String> {
    let fail = |e: String| format!("Ananya (A): {e}");
    let (c, _) = circuit(o).map_err(fail)?;
    let (mine, said) = input(o, 0).map_err(fail)?;
    let mut coins = coins(o, 0);
    let h = Hasher::new(Hash::Aes);
    let mut link = Link::accept(PORT).map_err(fail)?;
    let t = Instant::now();
    let (g, nb) = halfgates::garble(&c, &h, &mut coins).map_err(fail)?;
    let garbling = t.elapsed();
    let start = Instant::now();
    // Round 1: two boxes per AND gate and the decoding dots; then her
    // own input keys.
    let boxes = halfgates::to_bytes(&g);
    link.send(TAG_BOXES, "the garbled circuit", &boxes)
        .map_err(fail)?;
    let circuit_bytes = link.sent;
    let n0 = c.inputs[0];
    let her: Vec<u8> = (0..n0).flat_map(|w| nb.key(w, mine[w])).collect();
    link.send(TAG_HER_KEYS, "her input keys", &her)
        .map_err(fail)?;
    let her_bytes = link.sent - circuit_bytes;
    // Rounds 1 to 3: one OT per bit of Bhuvan's input, the two messages
    // being that wire's 0-key and 1-key (chapter 6's send_many).
    let pairs: Vec<[Vec<u8>; 2]> = (n0..n0 + c.inputs[1])
        .map(|w| nb.pair(w).map(|k| k.to_vec()))
        .collect();
    let t = Instant::now();
    let s = Setting::ffdhe2048();
    ot::send_many(&mut link, &s, &pairs, &mut coins).map_err(fail)?;
    let ots = t.elapsed();
    let a_bytes = 5 + s.hour_bytes(&s.g).len() as u64;
    let locked_bytes = link.sent - circuit_bytes - her_bytes - a_bytes;
    let b_bytes = link.received;
    // Round 4: the keys Bhuvan ended with on the answer wires.
    let got = link.receive(TAG_ANSWER, "the answer keys").map_err(fail)?;
    let total = start.elapsed();
    let outs: Vec<usize> =
        c.read_outputs(&(0..c.wires).collect::<Vec<_>>()).concat();
    if got.len() != 16 * outs.len() {
        return Err(fail(format!("{} bytes of answer keys", got.len())));
    }
    let mut bits = Vec::new();
    for (k, &w) in got.chunks(16).zip(&outs) {
        // He can only send a key he opened: one of her two, or nothing.
        match nb.pair(w).iter().position(|p| p[..] == *k) {
            Some(v) => bits.push(v == 1),
            None => return Err(fail("an answer key not hers".into())),
        }
    }
    let ands = c.count(Op::And);
    let m = pairs.len();
    println!("Ananya (A) on 127.0.0.1:{PORT}, locks the boxes");
    println!("  own input   {said}");
    println!("  offset      {}, kept", short(&nb.offset));
    println!("  garbled     {} wires, a 0-key each, kept", c.wires);
    println!("              {ands} AND gates, 2 boxes each");
    let (xors, nots) = (c.count(Op::Xor), c.count(Op::Inv));
    if nots > 0 {
        println!("              {xors} XOR and {nots} NOT gates, no boxes");
    } else {
        println!("              {xors} XOR gates, no boxes");
    }
    moved("round 1", "sent the garbled circuit", circuit_bytes);
    moved("", &format!("sent her {n0} input keys"), her_bytes);
    moved("", "sent A, for the OTs", a_bytes);
    moved("round 2", &format!("received {m} B's"), b_bytes);
    moved(
        "round 3",
        &format!("sent {m} locked pairs of keys"),
        locked_bytes,
    );
    let what = if outs.len() == 1 { "key" } else { "keys" };
    moved(
        "round 4",
        &format!("received the answer {what}"),
        link.received - b_bytes,
    );
    println!("  answer      {}", answer(o, &bits)?);
    println!(
        "  counted     4 rounds, 4 messages sent, {} bytes",
        link.sent
    );
    println!("  time        garbling {} (before round 1)", secs(garbling));
    println!("              OTs {} (rounds 1 to 3)", secs(ots));
    println!("              round 1 to the answer {}", secs(total));
    if o.what == "aes" && hex(&bytes_of(&bits)) != AES_CIPHER {
        return Err("AES gave the wrong answer".into());
    }
    Ok(())
}

/// Bhuvan's process: receive, choose his keys by OT, open the gates, read
/// the answer, send his answer keys back.
fn bhuvan(o: &Opts) -> Result<(), String> {
    let fail = |e: String| format!("Bhuvan (B): {e}");
    let (c, _) = circuit(o).map_err(fail)?;
    let (mine, said) = input(o, 1).map_err(fail)?;
    let mut coins = coins(o, 1);
    let h = Hasher::new(Hash::Aes);
    let mut link = Link::connect(PORT).map_err(fail)?;
    let ands = c.count(Op::And);
    let outputs: usize = c.outputs.iter().sum();
    let b = link
        .receive(TAG_BOXES, "the garbled circuit")
        .map_err(fail)?;
    let start = Instant::now();
    let circuit_bytes = link.received;
    let g: HalfGates =
        halfgates::from_bytes(&b, ands, outputs).map_err(fail)?;
    let n0 = c.inputs[0];
    let her = link.receive(TAG_HER_KEYS, "her input keys").map_err(fail)?;
    if her.len() != 16 * n0 {
        return Err(fail(format!("{} bytes of her keys", her.len())));
    }
    let her_bytes = link.received - circuit_bytes;
    let s = Setting::ffdhe2048();
    let t = Instant::now();
    let his =
        ot::choose_many(&mut link, &s, &mine, 16, &mut coins).map_err(fail)?;
    let ots = t.elapsed();
    let a_bytes = 5 + s.hour_bytes(&s.g).len() as u64;
    let locked_bytes = link.received - circuit_bytes - her_bytes - a_bytes;
    let b_bytes = link.sent;
    let mut inputs: Vec<Key> = (0..n0).map(|k| keys_at(&her, k)).collect();
    for k in &his {
        inputs.push(k[..].try_into().map_err(|_| fail("a short key".into()))?);
    }
    let t = Instant::now();
    let outs = halfgates::evaluate(&c, &g, &h, &inputs).map_err(fail)?;
    let opening = t.elapsed();
    let bits = halfgates::decode(&g.decode, &outs);
    let back: Vec<u8> = outs.iter().flatten().copied().collect();
    link.send(TAG_ANSWER, "the answer keys", &back)
        .map_err(fail)?;
    let total = start.elapsed();
    let m = mine.len();
    println!("Bhuvan (B), opens the boxes");
    println!("  own input   {said}");
    moved("round 1", "received the garbled circuit", circuit_bytes);
    let dots = if g.decode.len() == 1 { "dot" } else { "dots" };
    println!(
        "              {} boxes and {} decoding {dots}",
        2 * ands,
        g.decode.len()
    );
    moved("", &format!("received her {n0} input keys"), her_bytes);
    moved("", "received A", a_bytes);
    moved("round 2", &format!("sent {m} B's, one per bit"), b_bytes);
    moved(
        "round 3",
        &format!("received {m} locked pairs"),
        locked_bytes,
    );
    println!("              opened one key of each, by his own bits");
    println!(
        "  opened      {ands} AND gates, two halves each; {} XOR",
        c.count(Op::Xor)
    );
    println!("              gates by XORing two keys");
    if o.log {
        log_gates(&c, &g, &h, &inputs);
    }
    if outs.len() == 1 {
        let (d, e) = (garble::dot(&outs[0]) as u8, g.decode[0] as u8);
        println!(
            "  answer key  {}, dot {d}; decoding dot {e}",
            short(&outs[0])
        );
        println!("              {d} XOR {e} = {}", bits[0] as u8);
        moved("round 4", "sent the answer key back", link.sent - b_bytes);
    } else {
        println!("  answer keys {}, each read by its dot", outs.len());
        moved("round 4", "sent the answer keys back", link.sent - b_bytes);
    }
    println!("  answer      {}", answer(o, &bits)?);
    println!(
        "  counted     4 rounds, 2 messages sent, {} bytes",
        link.sent
    );
    println!("  time        OTs {} (rounds 1 to 3)", secs(ots));
    println!("              opening the boxes {}", secs(opening));
    println!("              round 1 to the answer {}", secs(total));
    Ok(())
}

/// With --log: the first few gates as Bhuvan meets them.
fn log_gates(c: &Circuit, g: &HalfGates, h: &Hasher, inputs: &[Key]) {
    let mut w = vec![[0u8; 16]; c.wires];
    w[..inputs.len()].copy_from_slice(inputs);
    let mut shown = 0;
    let mut boxes = g.boxes.iter();
    for (n, gate) in c.gates.iter().enumerate() {
        let (l, r) = (w[gate.a], w[gate.b]);
        w[gate.out] = match gate.op {
            Op::Xor => garble::xor(&l, &r),
            Op::And => match boxes.next() {
                Some(two) => halfgates::open_and(h, two, n, &l, &r),
                None => return,
            },
            _ => l,
        };
        if shown < 4 && matches!(gate.op, Op::Xor | Op::And) {
            let op = if gate.op == Op::And { "AND" } else { "XOR" };
            let how = if gate.op == Op::Xor {
                "no box".to_string()
            } else {
                format!(
                    "dots {} {}",
                    garble::dot(&l) as u8,
                    garble::dot(&r) as u8
                )
            };
            println!(
                "    gate {n}    {op}, wires {} and {}: {how}",
                gate.a, gate.b
            );
            println!(
                "              key for wire {}: {}",
                gate.out,
                short(&w[gate.out])
            );
            shown += 1;
        }
    }
}

/// The book's one-byte keys: x keeps chapter 8's 37 and 200, so the
/// offset is 37 XOR 200 = 237; y's 0-key stays 114.
pub const TINY_X: [u8; 2] = [37, 200];
pub const TINY_Y0: u8 = 114;

/// `huddle halfgates gate X Y`: the book's XOR and AND gates with one
/// offset (sections 9.2 to 9.4), Ananya's bit X and Bhuvan's bit Y, in
/// one process. (Bhuvan's key would come by oblivious transfer, as in
/// chapter 8.)
fn gate(o: &Opts) -> Result<(), String> {
    let bit = |v: &str| match v {
        "0" => Ok(false),
        "1" => Ok(true),
        v => Err(format!("{v}: a bit is 0 or 1")),
    };
    let [x, y] = &o.values[..] else {
        return Err("halfgates gate X Y: two bits".into());
    };
    let (x, y) = (bit(x)?, bit(y)?);
    let [a0, a1] = TINY_X;
    let d = a0 ^ a1;
    let (b0, b1) = (TINY_Y0, TINY_Y0 ^ d);
    let (kx, ky) = ([a0, a1][x as usize], [b0, b1][y as usize]);
    println!("One XOR and one AND with one-byte keys (sections 9.2 to 9.4)");
    println!("  offset        {a0} XOR {a1} = {d}");
    println!("  wire          0-key  1-key (0-key XOR {d})");
    println!("  x, Ananya's   {a0:<6} {a1}");
    println!("  y, Bhuvan's   {b0:<6} {b1}");
    println!(
        "  Bhuvan holds  {kx} (x = {}) and {ky} (y = {})",
        x as u8, y as u8
    );
    // The XOR gate: no box.
    let z = a0 ^ b0;
    let got = kx ^ ky;
    println!("XOR gate, no box");
    println!("  out           0-key {a0} XOR {b0} = {z}, 1-key {}", z ^ d);
    println!(
        "  Bhuvan        {kx} XOR {ky} = {got}, which means {}",
        (got != z) as u8
    );
    // The AND gate, number 0: two half-gates.
    let (boxes, halves) = tiny::and_boxes(a0, b0, d, 0);
    let z = halves[0] ^ halves[1];
    let hx = [tiny::hash(a0, 0), tiny::hash(a1, 0)];
    let hy = [tiny::hash(b0, 1), tiny::hash(b1, 1)];
    let r = tiny::dot(b0) as u8;
    println!("AND gate (number 0), two half-gates");
    println!("  her coin r    the dot of y's 0-key {b0}: {r}");
    println!(
        "  hashes        H({a0}, 0) = {}  H({a1}, 0) = {}",
        hx[0], hx[1]
    );
    println!(
        "                H({b0}, 1) = {}  H({b1}, 1) = {}",
        hy[0], hy[1]
    );
    let with = if r == 1 {
        format!(" XOR {d}")
    } else {
        String::new()
    };
    println!(
        "  her half      0-key {}; box {} XOR {}{with} = {}",
        halves[0], hx[0], hx[1], boxes[0]
    );
    println!(
        "  his half      0-key {}; box {} XOR {} XOR {a0} = {}",
        halves[1], hy[0], hy[1], boxes[1]
    );
    println!(
        "  out           0-key {} XOR {} = {z}, 1-key {}",
        halves[0],
        halves[1],
        z ^ d
    );
    println!(
        "  sent          the two boxes, {} and {}",
        boxes[0], boxes[1]
    );
    let (first, second, out) = tiny::open(boxes, kx, ky, 0);
    let hk = tiny::hash(kx, 0);
    let first_how = if tiny::dot(kx) {
        format!("dot 1: H({kx}, 0) XOR {} = {hk} XOR {}", boxes[0], boxes[0])
    } else {
        format!("dot 0: H({kx}, 0)")
    };
    println!("Bhuvan opens the AND");
    println!("  her half      {first_how} = {first}");
    let hk = tiny::hash(ky, 1);
    let second_how = if tiny::dot(ky) {
        format!(
            "dot 1: H({ky}, 1) XOR {} XOR {kx} = {hk} XOR {} XOR {kx}",
            boxes[1], boxes[1]
        )
    } else {
        format!("dot 0: H({ky}, 1)")
    };
    println!("  his half      {second_how} = {second}");
    println!("  out           {first} XOR {second} = {out}");
    let v = if out == z {
        0
    } else if out == z ^ d {
        1
    } else {
        return Err(format!("{out} is not an output key"));
    };
    println!("Ananya reads {out} as {v}: x AND y = {v}");
    Ok(())
}

/// The median, min and max of some times, in seconds.
fn spread(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

fn ms(s: (f64, f64, f64)) -> String {
    format!(
        "median {:7.2} ms (min {:.2}, max {:.2})",
        s.0 * 1e3,
        s.1 * 1e3,
        s.2 * 1e3
    )
}

/// `huddle halfgates-speed DIR [--runs N]`: garbling and opening the
/// AES-128 circuit in one process, N times each, for chapter 8's trays,
/// free XOR, and half-gates with each hash; and one veil AES block.
pub fn speed_command(args: &[String]) -> Result<(), String> {
    let mut dir = "lab/circuits".to_string();
    let mut runs = 9;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--runs" => runs = num(it.next().ok_or("--runs N")?)?,
            d => dir = d.to_string(),
        }
    }
    if !(1..=21).contains(&runs) {
        return Err("--runs: 1 to 21".into());
    }
    let file = Path::new(&dir).join("aes_128.txt");
    let (c, _) = bristol::load_checked(&file)?;
    let key = bits_of(&bristol::unhex(AES_KEY)?);
    let plain = bits_of(&bristol::unhex(AES_PLAIN)?);
    let bits = [key, plain].concat();
    println!("Garbling AES-128 in one process (release build), {runs} runs");
    println!("  circuit: {}", counts(&c));
    println!("  key 000102..., plaintext 001122...; FIPS-197 C.1 checked");
    let right = |out: &[bool]| hex(&bytes_of(out)) == AES_CIPHER;
    // One closure per scheme: garble (timed), open (timed), bytes, ok.
    type Run<'a> = Box<dyn FnMut(u64) -> Result<Times, String> + 'a>;
    let mut schemes: Vec<(&str, Run)> = Vec::new();
    schemes.push((
        "chapter 8: 4 boxes per XOR and AND, SHA-256",
        Box::new(|seed| {
            let t = Instant::now();
            let (g, keys) = garble::garble(&c, &mut Random::Seeded(seed))?;
            let garbling = t.elapsed();
            let held: Vec<Key> = bits
                .iter()
                .enumerate()
                .map(|(w, &b)| keys[w][b as usize])
                .collect();
            let t = Instant::now();
            let outs = garble::evaluate(&c, &g, &held)?;
            let opening = t.elapsed();
            let ok = right(&garble::decode(&g, &outs));
            let bytes = garble::to_bytes(&g).len();
            Ok(Times {
                garbling,
                opening,
                bytes,
                ok,
            })
        }),
    ));
    schemes.push((
        "free XOR: 4 boxes per AND, SHA-256",
        Box::new(|seed| {
            let t = Instant::now();
            let (g, nb) =
                halfgates::garble_free_xor(&c, &mut Random::Seeded(seed))?;
            let garbling = t.elapsed();
            let held = held(&nb, &bits);
            let t = Instant::now();
            let outs = halfgates::evaluate_free_xor(&c, &g, &held)?;
            let opening = t.elapsed();
            let ok = right(&halfgates::decode(&g.decode, &outs));
            let bytes = halfgates::free_xor_bytes(&g).len();
            Ok(Times {
                garbling,
                opening,
                bytes,
                ok,
            })
        }),
    ));
    for (name, kind) in [
        ("half-gates: 2 boxes per AND, SHA-256", Hash::Sha256),
        ("half-gates: 2 boxes per AND, fixed-key AES", Hash::Aes),
    ] {
        let h = Hasher::new(kind);
        let (c, bits) = (&c, &bits);
        schemes.push((
            name,
            Box::new(move |seed| {
                let t = Instant::now();
                let (g, nb) =
                    halfgates::garble(c, &h, &mut Random::Seeded(seed))?;
                let garbling = t.elapsed();
                let held = held(&nb, bits);
                let t = Instant::now();
                let outs = halfgates::evaluate(c, &g, &h, &held)?;
                let opening = t.elapsed();
                let ok = right(&halfgates::decode(&g.decode, &outs));
                let bytes = halfgates::to_bytes(&g).len();
                Ok(Times {
                    garbling,
                    opening,
                    bytes,
                    ok,
                })
            }),
        ));
    }
    for (name, run) in schemes.iter_mut() {
        let mut g = Vec::new();
        let mut e = Vec::new();
        let mut bytes = 0;
        for k in 0..runs {
            let t = run(20261210 + k as u64)?;
            if !t.ok {
                return Err(format!("{name}: AES gave the wrong answer"));
            }
            g.push(t.garbling.as_secs_f64());
            e.push(t.opening.as_secs_f64());
            bytes = t.bytes;
        }
        println!();
        println!("  {name}");
        println!("    boxes and decoding dots  {bytes} bytes");
        println!("    garbling (Ananya)  {}", ms(spread(g)));
        println!("    opening (Bhuvan)   {}", ms(spread(e)));
        println!("    answer             69c4e0d8..., FIPS-197 C.1: right");
    }
    // One block of veil's AES-128, the scrambler inside the AES hash.
    let aes = veil::aes::Aes128::new(&halfgates::FIXED_KEY);
    let blocks = 200_000;
    let mut per = Vec::new();
    for _ in 0..runs {
        let mut b = [0u8; 16];
        let t = Instant::now();
        for _ in 0..blocks {
            b = aes.encrypt_block(&b);
        }
        per.push(t.elapsed().as_secs_f64() / blocks as f64);
        std::hint::black_box(b);
    }
    let (m, lo, hi) = spread(per);
    println!();
    println!("  veil's AES-128, one block ({blocks} blocks a run)");
    println!(
        "    median {:.1} ns (min {:.1}, max {:.1})",
        m * 1e9,
        lo * 1e9,
        hi * 1e9
    );
    Ok(())
}

/// One timed run of one scheme.
struct Times {
    garbling: Duration,
    opening: Duration,
    bytes: usize,
    ok: bool,
}

/// The input keys for the given bits, from Ananya's notebook (in one
/// process, both sides at once: the OTs are timed by `huddle halfgates
/// aes`).
fn held(nb: &halfgates::Notebook, bits: &[bool]) -> Vec<Key> {
    bits.iter()
        .enumerate()
        .map(|(w, &b)| nb.key(w, b))
        .collect()
}
