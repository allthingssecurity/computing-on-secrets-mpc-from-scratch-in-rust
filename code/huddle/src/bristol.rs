//! Circuits (chapter 7): recipes of tiny yes-no steps, read from files in
//! Bristol Fashion, Nigel Smart's plain-text format, and run on plain bits.
//!
//! A file is a header and then one line per gate, in an order where every
//! gate's inputs are already known when its line comes:
//!
//! ```text
//! 6 10        6 gates, 10 wires
//! 2 2 2       2 inputs, of 2 bits and 2 bits
//! 1 1         1 output, of 1 bit
//! 2 1 0 2 4 XOR    2 wires in, 1 out: wire 4 = wire 0 XOR wire 2
//! ```
//!
//! The bit order (research/facts.md 2.4): wire 0 of an input is its least
//! significant bit, the input read as one big-endian number. Outputs are the
//! last wires of the circuit, read the same way.
//!
//! The downloaded circuits (AES-128, SHA-256, adders, a comparator) carry no
//! licence, so huddle never contains them: the lab script downloads them
//! and `check_file` compares each file's SHA-256 with the pinned one.

/// What a gate does to its input bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// 1 when the two inputs differ.
    Xor,
    /// 1 when both inputs are 1.
    And,
    /// NOT: flips one bit (Bristol calls it INV).
    Inv,
    /// Copies one wire to another (EQW).
    Eqw,
    /// Puts a fixed bit on a wire (EQ).
    Eq(bool),
}

/// One line of the file: `op` applied to wires `a` (and `b`), result on
/// wire `out`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub op: Op,
    pub a: usize,
    pub b: usize,
    pub out: usize,
}

/// A whole circuit: how many wires, the size in bits of each input and
/// each output, and the gates in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Circuit {
    pub wires: usize,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub gates: Vec<Gate>,
}

/// Which of the two formats a file was in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Bristol Fashion: inputs and outputs of any number and size.
    Fashion,
    /// The older "Bristol Format": two inputs and one output, one line.
    Old,
}

fn num(word: &str, line: usize) -> Result<usize, String> {
    word.parse()
        .map_err(|_| format!("line {line}: not a number: {word}"))
}

impl Circuit {
    /// Reads a circuit file in either format. Says what is wrong, and on
    /// which line, instead of stopping the program.
    pub fn parse(text: &str) -> Result<(Circuit, Format), String> {
        let rows: Vec<(usize, Vec<&str>)> = text
            .lines()
            .enumerate()
            .map(|(k, l)| (k + 1, l.split_whitespace().collect::<Vec<_>>()))
            .filter(|(_, w)| !w.is_empty())
            .collect();
        let head = |k: usize| rows.get(k).ok_or("the file ends too soon");
        let (l1, first) = head(0)?;
        let [g, w] = first[..] else {
            return Err(format!("line {l1}: want gates and wires"));
        };
        let (ngates, wires) = (num(g, *l1)?, num(w, *l1)?);
        let sizes = |(l, words): &(usize, Vec<&str>)| {
            words
                .iter()
                .map(|x| num(x, *l))
                .collect::<Result<Vec<_>, _>>()
        };
        let (format, inputs, outputs, body) = if rows.len() == ngates + 3 {
            // Bristol Fashion: "niv size..." then "nov size...".
            let i = sizes(head(1)?)?;
            let o = sizes(head(2)?)?;
            if i.is_empty() || i[0] + 1 != i.len() || o.is_empty() {
                return Err("lines 2 and 3: bad input or output sizes".into());
            }
            if o[0] + 1 != o.len() {
                return Err("line 3: bad output sizes".into());
            }
            (Format::Fashion, i[1..].to_vec(), o[1..].to_vec(), 3)
        } else if rows.len() == ngates + 2 {
            // The old format: one line "input1 input2 output" in bits.
            let s = sizes(head(1)?)?;
            let [a, b, out] = s[..] else {
                return Err("line 2: want three sizes".into());
            };
            (Format::Old, vec![a, b], vec![out], 2)
        } else {
            return Err(format!(
                "{} gates promised, {} lines found",
                ngates,
                rows.len()
            ));
        };
        let mut gates = Vec::with_capacity(ngates);
        for (line, words) in &rows[body..] {
            gates.push(gate(words, *line, wires)?);
        }
        let c = Circuit {
            wires,
            inputs,
            outputs,
            gates,
        };
        c.check_order()?;
        Ok((c, format))
    }

    /// Every gate reads only wires that are already set: an input, or the
    /// output of an earlier gate.
    fn check_order(&self) -> Result<(), String> {
        let n_in: usize = self.inputs.iter().sum();
        if n_in + self.outputs.iter().sum::<usize>() > self.wires {
            return Err("more input and output bits than wires".into());
        }
        let mut set = vec![false; self.wires];
        set[..n_in].iter_mut().for_each(|s| *s = true);
        for (k, g) in self.gates.iter().enumerate() {
            let reads = match g.op {
                Op::Xor | Op::And => vec![g.a, g.b],
                Op::Inv | Op::Eqw => vec![g.a],
                Op::Eq(_) => vec![],
            };
            if reads.iter().any(|&w| !set[w]) {
                return Err(format!("gate {k} reads a wire not yet set"));
            }
            set[g.out] = true;
        }
        Ok(())
    }

    /// The circuit as a Bristol Fashion file.
    pub fn to_text(&self) -> String {
        let list = |v: &[usize]| {
            let s: Vec<String> = v.iter().map(|x| x.to_string()).collect();
            format!("{} {}", v.len(), s.join(" "))
        };
        let mut t = format!("{} {}\n", self.gates.len(), self.wires);
        t += &format!("{}\n{}\n\n", list(&self.inputs), list(&self.outputs));
        for g in &self.gates {
            t += &match g.op {
                Op::Xor => format!("2 1 {} {} {} XOR\n", g.a, g.b, g.out),
                Op::And => format!("2 1 {} {} {} AND\n", g.a, g.b, g.out),
                Op::Inv => format!("1 1 {} {} INV\n", g.a, g.out),
                Op::Eqw => format!("1 1 {} {} EQW\n", g.a, g.out),
                Op::Eq(v) => format!("1 1 {} {} EQ\n", v as u8, g.out),
            };
        }
        t
    }

    /// How many gates do `op` (for EQ, either fixed bit).
    pub fn count(&self, op: Op) -> usize {
        let same = |g: &&Gate| match (g.op, op) {
            (Op::Eq(_), Op::Eq(_)) => true,
            (a, b) => a == b,
        };
        self.gates.iter().filter(same).count()
    }

    /// For each wire, how many AND gates lie on the longest path from an
    /// input to it: an AND adds one, every other gate adds nothing.
    pub fn depths(&self) -> Vec<usize> {
        let mut d = vec![0; self.wires];
        for g in &self.gates {
            d[g.out] = match g.op {
                Op::And => 1 + d[g.a].max(d[g.b]),
                Op::Xor => d[g.a].max(d[g.b]),
                Op::Inv | Op::Eqw => d[g.a],
                Op::Eq(_) => 0,
            };
        }
        d
    }

    /// The AND depth: the most AND gates one after another on any path.
    pub fn and_depth(&self) -> usize {
        self.depths().into_iter().max().unwrap_or(0)
    }

    /// Runs the circuit on plain bits, one list per input, wire 0 first.
    /// Returns one list of bits per output, in the same order.
    pub fn eval(&self, inputs: &[Vec<bool>]) -> Result<Vec<Vec<bool>>, String> {
        let mut w = self.load(inputs)?;
        for g in &self.gates {
            w[g.out] = match g.op {
                Op::Xor => w[g.a] ^ w[g.b],
                Op::And => w[g.a] & w[g.b],
                Op::Inv => !w[g.a],
                Op::Eqw => w[g.a],
                Op::Eq(v) => v,
            };
        }
        Ok(self.read_outputs(&w))
    }

    /// The wires with the inputs on them: input 0 on the first wires, then
    /// input 1, and so on.
    pub fn load(&self, inputs: &[Vec<bool>]) -> Result<Vec<bool>, String> {
        if inputs.len() != self.inputs.len() {
            return Err(format!(
                "the circuit takes {} inputs, not {}",
                self.inputs.len(),
                inputs.len()
            ));
        }
        let mut w = vec![false; self.wires];
        let mut at = 0;
        for (k, (bits, &size)) in inputs.iter().zip(&self.inputs).enumerate() {
            if bits.len() != size {
                return Err(format!(
                    "input {k}: {} bits, not {size}",
                    bits.len()
                ));
            }
            w[at..at + size].copy_from_slice(bits);
            at += size;
        }
        Ok(w)
    }

    /// The outputs: the last wires of the circuit, output 0 first.
    pub fn read_outputs<T: Copy>(&self, w: &[T]) -> Vec<Vec<T>> {
        let mut at = self.wires - self.outputs.iter().sum::<usize>();
        let mut out = Vec::new();
        for &size in &self.outputs {
            out.push(w[at..at + size].to_vec());
            at += size;
        }
        out
    }
}

fn gate(words: &[&str], line: usize, wires: usize) -> Result<Gate, String> {
    let wire = |k: usize| -> Result<usize, String> {
        let w = num(words.get(k).ok_or(format!("line {line}: short"))?, line)?;
        if w >= wires {
            return Err(format!("line {line}: wire {w}, only {wires} wires"));
        }
        Ok(w)
    };
    let op = *words.last().unwrap_or(&"");
    let shape = (words.first().copied(), words.get(1).copied());
    let g = match (shape, op) {
        ((Some("2"), Some("1")), "XOR" | "AND") => Gate {
            op: if op == "XOR" { Op::Xor } else { Op::And },
            a: wire(2)?,
            b: wire(3)?,
            out: wire(4)?,
        },
        ((Some("1"), Some("1")), "INV" | "NOT" | "EQW") => Gate {
            op: if op == "EQW" { Op::Eqw } else { Op::Inv },
            a: wire(2)?,
            b: 0,
            out: wire(3)?,
        },
        ((Some("1"), Some("1")), "EQ") => Gate {
            op: Op::Eq(num(words[2], line)? == 1),
            a: 0,
            b: 0,
            out: wire(3)?,
        },
        _ => return Err(format!("line {line}: a gate huddle does not know")),
    };
    Ok(g)
}

/// A number written as big-endian bytes, as wire bits: wire 0 is the
/// lowest bit of the LAST byte (Bristol Fashion's order).
pub fn bits_of(bytes: &[u8]) -> Vec<bool> {
    let n = bytes.len() * 8;
    (0..n)
        .map(|i| (bytes[bytes.len() - 1 - i / 8] >> (i % 8)) & 1 == 1)
        .collect()
}

/// The bit-order trap: the bytes fed the way they are written, the first
/// byte's top bit on wire 0. Wrong for Bristol Fashion, and AES-128 then
/// gives `aa7c2806...` instead of FIPS-197's `69c4e0d8...`.
pub fn bits_wrong_order(bytes: &[u8]) -> Vec<bool> {
    let n = bytes.len() * 8;
    (0..n)
        .map(|i| (bytes[i / 8] >> (7 - i % 8)) & 1 == 1)
        .collect()
}

/// Wire bits back to big-endian bytes (the inverse of `bits_of`).
pub fn bytes_of(bits: &[bool]) -> Vec<u8> {
    let n = bits.len().div_ceil(8);
    let mut b = vec![0u8; n];
    for (i, &bit) in bits.iter().enumerate() {
        b[n - 1 - i / 8] |= (bit as u8) << (i % 8);
    }
    b
}

/// Wire bits back to bytes, the trap's way round.
pub fn bytes_wrong_order(bits: &[bool]) -> Vec<u8> {
    let mut b = vec![0u8; bits.len().div_ceil(8)];
    for (i, &bit) in bits.iter().enumerate() {
        b[i / 8] |= (bit as u8) << (7 - i % 8);
    }
    b
}

/// The `n` lowest bits of `x`, wire 0 (the lowest bit) first.
pub fn bits_u64(x: u64, n: usize) -> Vec<bool> {
    (0..n).map(|i| i < 64 && (x >> i) & 1 == 1).collect()
}

/// Wire bits, wire 0 first, as a number.
pub fn number(bits: &[bool]) -> u64 {
    bits.iter()
        .enumerate()
        .take(64)
        .fold(0, |n, (i, &b)| n | (b as u64) << i)
}

/// Writes circuits gate by gate (huddle's own, which the book prints in
/// full: no licence question).
pub struct Builder {
    wires: usize,
    inputs: Vec<usize>,
    gates: Vec<Gate>,
}

impl Builder {
    /// A circuit whose inputs have these sizes in bits.
    pub fn new(inputs: &[usize]) -> Builder {
        Builder {
            wires: inputs.iter().sum(),
            inputs: inputs.to_vec(),
            gates: Vec::new(),
        }
    }

    /// The wires of input `k`, wire 0 (its lowest bit) first.
    pub fn input(&self, k: usize) -> Vec<usize> {
        let at: usize = self.inputs[..k].iter().sum();
        (at..at + self.inputs[k]).collect()
    }

    fn push(&mut self, op: Op, a: usize, b: usize) -> usize {
        let out = self.wires;
        self.wires += 1;
        self.gates.push(Gate { op, a, b, out });
        out
    }

    pub fn xor(&mut self, a: usize, b: usize) -> usize {
        self.push(Op::Xor, a, b)
    }

    pub fn and(&mut self, a: usize, b: usize) -> usize {
        self.push(Op::And, a, b)
    }

    pub fn inv(&mut self, a: usize) -> usize {
        self.push(Op::Inv, a, 0)
    }

    /// Finishes the circuit. Bristol Fashion wants the outputs on the last
    /// wires, so the wires are renumbered to put them there (in order),
    /// keeping every other wire in the order it was made.
    pub fn finish(self, outputs: &[Vec<usize>]) -> Circuit {
        let outs: Vec<usize> = outputs.concat();
        let mut new = vec![usize::MAX; self.wires];
        let mut next = 0;
        for (w, n) in new.iter_mut().enumerate() {
            if !outs.contains(&w) {
                *n = next;
                next += 1;
            }
        }
        for &w in &outs {
            new[w] = next;
            next += 1;
        }
        let gates = self
            .gates
            .iter()
            .map(|g| Gate {
                op: g.op,
                a: if g.op == Op::Xor || g.op == Op::And || g.op == Op::Inv {
                    new[g.a]
                } else {
                    g.a
                },
                b: if g.op == Op::Xor || g.op == Op::And {
                    new[g.b]
                } else {
                    g.b
                },
                out: new[g.out],
            })
            .collect();
        Circuit {
            wires: self.wires,
            inputs: self.inputs,
            outputs: outputs.iter().map(|o| o.len()).collect(),
            gates,
        }
    }

    /// "Is a > b?" for two numbers on the wires `a` and `b` (lowest bit
    /// first), one AND per bit. Walk up from the lowest bit with a verdict,
    /// "a is bigger so far". Where the two bits are equal the verdict
    /// stays; where they differ it becomes a's bit. The highest difference
    /// writes last, so it decides, as the top digit does at school.
    pub fn greater_than(&mut self, a: &[usize], b: &[usize]) -> usize {
        // Bit 0: no verdict yet (0), so the new one is (a0 XOR b0) AND a0.
        let differ = self.xor(a[0], b[0]);
        let mut verdict = self.and(differ, a[0]);
        for i in 1..a.len() {
            let differ = self.xor(a[i], b[i]);
            let change = self.xor(a[i], verdict);
            let flip = self.and(differ, change);
            verdict = self.xor(verdict, flip);
        }
        verdict
    }

    /// `if pick { a } else { b }`, bit by bit: b XOR (pick AND (a XOR b)).
    pub fn select(
        &mut self,
        pick: usize,
        a: &[usize],
        b: &[usize],
    ) -> Vec<usize> {
        a.iter()
            .zip(b)
            .map(|(&x, &y)| {
                let d = self.xor(x, y);
                let t = self.and(pick, d);
                self.xor(y, t)
            })
            .collect()
    }
}

/// huddle's comparator: inputs a and b of `n` bits; one output bit, 1 when
/// a > b.
pub fn greater_than(n: usize) -> Circuit {
    let mut c = Builder::new(&[n, n]);
    let (a, b) = (c.input(0), c.input(1));
    let out = c.greater_than(&a, &b);
    c.finish(&[vec![out]])
}

/// Who earns most among three: inputs a, b and c of `n` bits; one output
/// of 2 bits, the winner (0 Ananya, 1 Bhuvan, 2 Chitra). The comparator
/// twice: a > b picks the larger of the two, which is then compared with
/// c. Only the winner comes out, not the order of the other two. A tie
/// goes to the later friend.
pub fn who_earns_most(n: usize) -> Circuit {
    let mut c = Builder::new(&[n, n, n]);
    let (a, b, x) = (c.input(0), c.input(1), c.input(2));
    let a_wins = c.greater_than(&a, &b);
    let larger = c.select(a_wins, &a, &b);
    let beats_c = c.greater_than(&larger, &x);
    // winner = 0 if beats_c and a_wins, 1 if beats_c only, 2 otherwise:
    // bit 0 = beats_c AND NOT a_wins, bit 1 = NOT beats_c.
    let both = c.and(beats_c, a_wins);
    let bit0 = c.xor(beats_c, both);
    let bit1 = c.inv(beats_c);
    c.finish(&[vec![bit0, bit1]])
}

/// The pinned SHA-256 of each downloaded circuit (the same values as
/// code/lab/env.sh): the files are checked, never copied.
pub const PINNED: [(&str, &str); 7] = [
    (
        "aes_128.txt",
        "40423a0cdaf5d4d34aba872c12660f115dc25c12eea6e24a9304578e79df6d04",
    ),
    (
        "sha256.txt",
        "bd0a91bb7e97bb60c1468fe8caecc546af3f832bd4152d9c8c4e7527412dd11d",
    ),
    (
        "adder64.txt",
        "2af215910deb16674a9c0c9fc08b70dc27a210c3eb678dd9419d98e9154dd5e3",
    ),
    (
        "sub64.txt",
        "101ddefa1df1d6557684de24bf6599d4a578dc53eeba18554d0715f7d7c0f625",
    ),
    (
        "mult64.txt",
        "f8de307ac23757225d300a5a65db12e72d4eaef2ce0bd307b8c44f24ae007eda",
    ),
    (
        "zero_equal.txt",
        "e942f8054c30b3bc8396383a838404c1597d80f5d1ba2d2e28cb212eda4d239f",
    ),
    (
        "comparator_32bit_unsigned_lt.txt",
        "0d2e8e466adb52527891ac24032f520f6feb5d6115870f4cedf4b78aec03a43d",
    ),
];

/// Reads a downloaded circuit and checks its SHA-256 against the pin.
pub fn load_checked(
    path: &std::path::Path,
) -> Result<(Circuit, Format), String> {
    let bytes = std::fs::read(path).map_err(|e| {
        format!("{}: {e} (sh lab/setup.sh circuits)", path.display())
    })?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let hash = hex(&veil::sha256::sha256(&bytes));
    match PINNED.iter().find(|(n, _)| *n == name) {
        Some((_, pin)) if *pin == hash => {}
        Some(_) => {
            return Err(format!("{name}: SHA-256 {hash}, not the pinned one"));
        }
        None => return Err(format!("{name}: not one of the pinned circuits")),
    }
    let text =
        String::from_utf8(bytes).map_err(|_| format!("{name}: not text"))?;
    Circuit::parse(&text).map_err(|e| format!("{name}: {e}"))
}

/// Bytes as lowercase hexadecimal.
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Hexadecimal to bytes; an error says what was wrong.
pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("not hexadecimal bytes: {s}"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Section 7.3's file, as the book prints it.
    pub const GT2: &str = "6 10\n2 2 2\n1 1\n\n2 1 0 2 4 XOR\n2 1 4 0 5 AND\n\
                           2 1 1 3 6 XOR\n2 1 1 5 7 XOR\n2 1 6 7 8 AND\n\
                           2 1 5 8 9 XOR\n";

    #[test]
    fn tiny_comparator() {
        // The 2-bit comparator written by the Builder is exactly the file
        // the book prints, and it is right for all 16 pairs.
        let c = greater_than(2);
        assert_eq!(c.to_text(), GT2);
        assert_eq!(Circuit::parse(GT2).unwrap(), (c.clone(), Format::Fashion));
        for a in 0..4 {
            for b in 0..4 {
                let out = c.eval(&[bits_u64(a, 2), bits_u64(b, 2)]).unwrap();
                assert_eq!(out, vec![vec![a > b]]);
            }
        }
        assert_eq!((c.count(Op::And), c.count(Op::Xor)), (2, 4));
        assert_eq!(c.and_depth(), 2);
        // Section 7.2 by hand: a = 2 (10), b = 1 (01); the wires 4 to 9.
        let mut w = c.load(&[bits_u64(2, 2), bits_u64(1, 2)]).unwrap();
        for g in &c.gates {
            w[g.out] = match g.op {
                Op::Xor => w[g.a] ^ w[g.b],
                _ => w[g.a] & w[g.b],
            };
        }
        let mid: Vec<u8> = w[4..].iter().map(|&b| b as u8).collect();
        assert_eq!(mid, [1, 0, 1, 1, 1, 1]);
    }

    #[test]
    fn comparators_at_64_bits() {
        let gt = greater_than(64);
        assert_eq!((gt.count(Op::And), gt.and_depth()), (64, 64));
        let mut r = crate::random::Random::Seeded(7);
        let mut pairs = vec![(97, 89), (89, 97), (97, 97), (u64::MAX, 0)];
        pairs.extend((0..300).map(|_| (r.next_u64(), r.next_u64())));
        pairs.extend((0..300).map(|_| {
            let x = r.next_u64();
            (x, x ^ (1 << (r.next_u64() % 64)))
        }));
        for (a, b) in pairs {
            let out = gt.eval(&[bits_u64(a, 64), bits_u64(b, 64)]).unwrap();
            assert_eq!(out[0][0], a > b, "{a} > {b}");
        }
        let most = who_earns_most(64);
        assert_eq!((most.count(Op::And), most.and_depth()), (193, 130));
        let cases = [
            ([97, 89, 88], 0),
            ([89, 97, 88], 1),
            ([88, 89, 97], 2),
            ([97, 97, 88], 1),
            ([97, 88, 97], 2),
            ([5, 5, 5], 2),
        ];
        for (s, want) in cases {
            let ins: Vec<Vec<bool>> =
                s.iter().map(|&x| bits_u64(x, 64)).collect();
            assert_eq!(number(&most.eval(&ins).unwrap()[0]), want, "{s:?}");
        }
    }

    #[test]
    fn bit_order() {
        // 97 = 0110 0001: wire 0 is its lowest bit. Read the trap's way
        // round, the same byte is 1000 0110 = 134.
        let right = bits_of(&[97]);
        assert_eq!(number(&right), 97);
        assert_eq!(bytes_of(&right), [97]);
        let wrong = bits_wrong_order(&[97]);
        assert_eq!(number(&wrong), 134);
        assert_eq!(bytes_wrong_order(&wrong), [97]);
        let two = [0x12, 0x34];
        assert_eq!(number(&bits_of(&two)), 0x1234);
        assert_eq!(unhex(&hex(&two)).unwrap(), two);
        assert!(unhex("1g").is_err());
    }

    #[test]
    fn bad_files_are_errors_not_crashes() {
        assert!(Circuit::parse("").is_err());
        assert!(Circuit::parse("1 3\n1 1\n1 1\n\n2 1 0 9 2 AND\n").is_err());
        assert!(Circuit::parse("1 3\n1 1\n1 1\n\n2 1 0 0 2 NAND\n").is_err());
        assert!(Circuit::parse("1 3\n1 1\n1 1\n\n2 1 0 2 1 AND\n").is_err());
        assert!(Circuit::parse("2 3\n1 1\n1 1\n\n2 1 0 0 2 AND\n").is_err());
    }
}
