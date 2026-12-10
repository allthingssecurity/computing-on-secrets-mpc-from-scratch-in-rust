#!/usr/bin/env python3
"""Chapter 8 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. Keys are one byte (0 to 255) in the by-hand examples; "^" is
XOR, bit by bit. SHA-256 is the one step a pencil cannot do: hashlib does
it here, a different SHA-256 from huddle's.

    python3 ch08-garbled/byhand.py              (from the code folder)
    python3 ch08-garbled/byhand.py --answers    (adds the §8.11 Your turn answers)
    python3 ch08-garbled/byhand.py | grep -F '§8.4'
"""
import sys
import hashlib

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def bits(x):
    b = format(x, "08b")
    return b[:4] + " " + b[4:]


def pad(left, right, gate, n):
    """The first n bytes of SHA-256 of three bytes: left key, right key,
    the gate's number."""
    return list(hashlib.sha256(bytes([left, right, gate])).digest()[:n])


def dot(k):
    return k & 1


# §8.1 The wall: GMW's rounds (chapter 7), and Bhuvan's shortcut.
A, B, C = 97, 89, 88
say("8.1", f"salaries (thousands a month): Ananya {A}, Bhuvan {B}, Chitra {C}")
say("8.1", "GMW rounds, comparator: 1 + 64 + 1 = 66; SHA-256: 1 + 1607 + 1 = 1609")
check(1 + 64 + 1 == 66 and 1 + 1607 + 1 == 1609, "rounds")
say("8.1", f"at 50 ms a round: 66 * 50 = {66 * 50} ms; 1609 * 50 = {1609 * 50} ms")
rows = [int(2 > b) for b in range(4)]
say("8.1", f"Bhuvan's shortcut, a = 2: the answer a > b for b = 0, 1, 2, 3: {rows}")
check(rows == [1, 1, 0, 0], "table")
say("8.1", "the column turns from 1 to 0 at b = 2, so a = 2")
say("8.1", f"rows for 64-bit salaries: 2^64 = {2**64:,}")

# §8.2 One AND gate, a tray of four locked boxes, Yao's first way.
K = [[37, 200], [114, 91], [58, 163]]   # x (Ananya's), y (Bhuvan's), out
for name, k in zip(("x", "y", "out"), K):
    say("8.2", f"wire {name}: 0-key {k[0]}, 1-key {k[1]}")
order = [(0, 1), (1, 1), (0, 0), (1, 0)]
tray2 = []
for n, (a, b) in enumerate(order):
    l, r = K[0][a], K[1][b]
    p = pad(l, r, 0, 2)
    o = K[2][a & b]
    box = [o ^ p[0], p[1]]
    tray2.append(box)
    say("8.2", f"box {n}: x = {a}, y = {b}: keys {l} and {r}; "
        f"pad = first 2 bytes of SHA-256({l}, {r}, 0) = {p[0]}, {p[1]}; "
        f"holds ({o}, 0) ^ ({p[0]}, {p[1]}) = ({box[0]}, {box[1]})")
check(tray2 == [[54, 203], [115, 194], [52, 238], [189, 81]], "tray")
say("8.2", "163 ^ 208: 1010 0011 ^ 1101 0000 = 0111 0011 = 115")
check(bits(163) == "1010 0011" and bits(208) == "1101 0000"
      and 163 ^ 208 == 115 and bits(115) == "0111 0011", "163^208")
mine = pad(200, 91, 0, 2)
say("8.2", f"Bhuvan holds 200 and 91; his pad: {mine[0]}, {mine[1]}")
for n, box in enumerate(tray2):
    got = [box[0] ^ mine[0], box[1] ^ mine[1]]
    say("8.2", f"try box {n}: ({box[0]}, {box[1]}) ^ ({mine[0]}, {mine[1]}) "
        f"= ({got[0]}, {got[1]}){'  <- the 0: his box' if got[1] == 0 else ''}")
check([b[1] ^ mine[1] for b in tray2] == [9, 0, 44, 147], "tries")
say("8.2", "box 1 in bits: 0111 0011 ^ 1101 0000 = 1010 0011 = 163; "
    "1100 0010 ^ 1100 0010 = 0000 0000 = 0")
check(115 ^ 208 == 163 and 194 ^ 194 == 0, "open")
say("8.2", "a wrong box shows a 0 by chance 1 time in 256; "
    "with 16-byte keys, 1 in 2^128")
say("8.2", f"2^128 = {2**128:,}")

# §8.3 Bhuvan's key by chapter 6's OT, on the 23-hour clock (a = 3,
# b = 4, choice 1: A = 8, B = 13, keys 12 and 2).
p = 23
A8 = pow(2, 3, p)
B13 = (A8 * pow(2, 4, p)) % p
k0, k1 = pow(B13, 3, p), pow((B13 * pow(A8, -1, p)) % p, 3, p)
key = pow(A8, 4, p)
check((A8, B13, k0, k1, key) == (8, 13, 12, 2, 2), "OT")
p0 = hashlib.sha256(bytes([8, 13, 12])).digest()[0]
p1 = hashlib.sha256(bytes([8, 13, 2])).digest()[0]
say("8.3", f"OT, choice 1: A = {A8}, B = {B13}, Ananya's keys {k0} and {k1}, "
    f"Bhuvan's key {key}; pads {p0:02x} and {p1:02x} (hex)")
check((p0, p1) == (0x73, 0x66), "pads")
l0, l1 = 114 ^ p0, 91 ^ p1
say("8.3", f"locked 0: 114 ^ 0x73 = {bits(114)} ^ {bits(p0)} = {bits(l0)} = {l0}")
say("8.3", f"locked 1: 91 ^ 0x66 = {bits(91)} ^ {bits(p1)} = {bits(l1)} = {l1}")
check((l0, l1) == (1, 61), "locked")
say("8.3", f"Bhuvan opens locked 1: {bits(61)} ^ {bits(p1)} = {bits(61 ^ p1)} = {61 ^ p1}")
say("8.3", f"his pad on locked 0: {bits(1)} ^ {bits(p1)} = {bits(1 ^ p1)} = {1 ^ p1} (noise)")
check(61 ^ p1 == 91 and 1 ^ p1 == 103, "unlock")

# §8.4 The colour dots: odd or even, opposite on each wire.
for name, k in zip(("x", "y", "out"), K):
    say("8.4", f"wire {name}: {k[0]} is {'odd' if k[0] & 1 else 'even'} "
        f"(dot {dot(k[0])}), {k[1]} is {'odd' if k[1] & 1 else 'even'} "
        f"(dot {dot(k[1])})")
tray = [None] * 4
for a in (0, 1):
    for b in (0, 1):
        l, r = K[0][a], K[1][b]
        at = 2 * dot(l) + dot(r)
        p1b = pad(l, r, 0, 1)[0]
        o = K[2][a & b]
        tray[at] = o ^ p1b
        say("8.4", f"x = {a}, y = {b}: keys {l}, {r}; dots {dot(l)} {dot(r)}: "
            f"box 2 * {dot(l)} + {dot(r)} = {at}; holds {o} ^ {p1b} = {o ^ p1b}")
check(tray == [189, 115, 52, 54], "dot tray")
say("8.4", f"the tray by dots: {tray}")
at = 2 * dot(200) + dot(91)
say("8.4", f"Bhuvan: 200 is even (dot 0), 91 is odd (dot 1): box 2 * 0 + 1 = {at}; "
    f"{tray[at]} ^ 208 = {tray[at] ^ 208}")
check(at == 1 and tray[at] ^ 208 == 163, "open with dots")
say("8.4", "boxes per tray: 4 before, 1 to open now; 4 * 16 = 64 bytes a tray "
    "at real size")


# §8.5 A whole circuit: the 1-bit comparator, then chapter 7's 2-bit one.
def gates_of(n):
    """huddle's comparator (chapter 7): gates as (op, a, b, out)."""
    if n == 1:
        return [("XOR", 0, 1, 2), ("AND", 2, 0, 3)]
    return [("XOR", 0, 2, 4), ("AND", 4, 0, 5), ("XOR", 1, 3, 6),
            ("XOR", 1, 5, 7), ("AND", 6, 7, 8), ("XOR", 5, 8, 9)]


def walk(sec, keys, gates, inputs, show_trays):
    held = {w: keys[w][v] for w, v in enumerate(inputs)}
    val = dict(enumerate(inputs))
    boxes = []
    for n, (op, a, b, o) in enumerate(gates):
        f = (lambda x, y: x & y) if op == "AND" else (lambda x, y: x ^ y)
        tr = [None] * 4
        for x in (0, 1):
            for y in (0, 1):
                l, r = keys[a][x], keys[b][y]
                at = 2 * dot(l) + dot(r)
                tr[at] = keys[o][f(x, y)] ^ pad(l, r, n, 1)[0]
                if show_trays:
                    say(sec, f"gate {n} {op}: {a}={x}, {b}={y}: keys {l} {r}, "
                        f"dots {dot(l)} {dot(r)}, box {at}: "
                        f"{keys[o][f(x, y)]} ^ {pad(l, r, n, 1)[0]} = {tr[at]}")
        l, r = held[a], held[b]
        at = 2 * dot(l) + dot(r)
        p = pad(l, r, n, 1)[0]
        got = tr[at] ^ p
        val[o] = f(val[a], val[b])
        check(got == keys[o][val[o]], f"gate {n}")
        held[o] = got
        boxes.append(at)
        say(sec, f"gate {n} {op} (wires {a}, {b} -> {o}): Bhuvan holds {l} and {r}, "
            f"dots {dot(l)} {dot(r)}, box {at}: {tr[at]} ^ {p} = {got}  "
            f"(means {val[o]}, which he cannot tell)")
    return held, val, boxes


K1 = [[76, 141], [219, 48], [105, 22], [180, 59]]
say("8.5", "1-bit comparator, a0 = 1 (Ananya), b0 = 0 (Bhuvan); keys "
    + "; ".join(f"wire {w}: {k[0]}, {k[1]}" for w, k in enumerate(K1)))
held, val, boxes = walk("8.5", K1, gates_of(1), [1, 0], True)
check([held[w] for w in range(4)] == [141, 219, 22, 59] and boxes == [3, 1], "1-bit")
say("8.5", "1-bit: 2 trays, 8 boxes; Bhuvan opens 2; answer wire key 59")

K2 = [[17, 230], [99, 4], [128, 201], [45, 172], [66, 251],
      [9, 120], [190, 33], [212, 87], [155, 70], [36, 117]]
say("8.5", "2-bit comparator, a = 2 (a1 a0 = 1 0), b = 1 (b1 b0 = 0 1); keys "
    + "; ".join(f"wire {w}: {k[0]}, {k[1]}" for w, k in enumerate(K2)))
held, val, boxes = walk("8.5", K2, gates_of(2), [0, 1, 1, 0], False)
check([held[w] for w in range(10)] == [17, 4, 201, 45, 251, 9, 33, 87, 70, 117],
      "2-bit held")
check(boxes == [3, 3, 1, 1, 3, 2], "2-bit boxes")
say("8.5", "2-bit: 6 trays, 24 boxes; Bhuvan opens 6")

# §8.6 Reading the answer: the decoding dot.
say("8.6", "1-bit: answer wire's 0-key 180 is even: decoding dot 0; Bhuvan's 59 "
    "is odd: dot 1; 1 ^ 0 = 1: a0 > b0")
check(dot(180) == 0 and dot(59) == 1, "decode 1-bit")
say("8.6", "2-bit: answer wire's 0-key 36 is even: decoding dot 0; Bhuvan's 117 "
    "is odd: dot 1; 1 ^ 0 = 1: 2 > 1")
check(dot(36) == 0 and dot(117) == 1 and val[9] == 1, "decode 2-bit")

# §8.8 The comparator as two processes: count first.
gates = 64 + 190
say("8.8", f"trays: 64 AND + 190 XOR = {gates}; boxes 4 * {gates} = {4 * gates}; "
    f"bytes {gates} * 64 = {gates * 64}")
wires = 64 + 64 + gates
say("8.8", f"wires: 64 + 64 + {gates} = {wires}")
say("8.8", f"a tray: 4 boxes * 16 bytes = {4 * 16}")
say("8.8", f"counted, before the 5 bytes of length and tag: circuit {gates} * 64 + 1 = "
    f"{gates * 64 + 1}; her keys 64 * 16 = {64 * 16}; A 256; B's 64 * 256 = "
    f"{64 * 256}; locked pairs 64 * 2 * 16 = {64 * 2 * 16}; answer key 16")
circ = gates * 64 + 1 + 5
her = 64 * 16 + 5
a_msg = 256 + 5
bs = 64 * 256 + 5
locked = 64 * 2 * 16 + 5
ans = 16 + 5
say("8.8", f"round 1: garbled circuit {gates * 64} + 1 + 5 = {circ}; her keys "
    f"64 * 16 + 5 = {her}; A 256 + 5 = {a_msg}")
say("8.8", f"round 2: B's 64 * 256 + 5 = {bs}; round 3: locked pairs "
    f"64 * 2 * 16 + 5 = {locked}; round 4: answer key 16 + 5 = {ans}")
sent_a = circ + her + a_msg + locked
sent_b = bs + ans
say("8.8", f"Ananya sends {circ} + {her} + {a_msg} + {locked} = {sent_a}; "
    f"Bhuvan sends {bs} + {ans} = {sent_b}; both {sent_a + sent_b}")
check((sent_a, sent_b) == (19605, 16410), "bytes")
say("8.8", f"64 slow OTs at 12.7 a second: 64 / 12.7 = {64 / 12.7:.2f} s")
say("8.8", f"GMW (chapter 7): 66 rounds, 403 bytes from each friend; "
    f"at 50 ms: 66 * 50 = {66 * 50} ms")
say("8.8", f"garbled: 4 rounds; at 50 ms: 4 * 50 = {4 * 50} ms")
say("8.8", f"GMW's 20.51 s slow start (chapter 6) / garbled 64 OTs: "
    f"256 / 12.7 = {256 / 12.7:.1f} s against {64 / 12.7:.1f} s")

# §8.9 AES-128 in locked boxes.
aes_g = 6400 + 28176
say("8.9", f"AES-128: 6400 AND + 28176 XOR = {aes_g} trays (2087 NOT: none)")
tables = aes_g * 64
say("8.9", f"{aes_g} * 64 = {tables:,} bytes = {tables / 2**20:.2f} MiB "
    f"= {tables / 1e6:.1f} MB")
check(tables == 2212864, "aes tables")
say("8.9", f"if every NOT had a tray too: 2087 * 64 = {2087 * 64:,} bytes more")
say("8.9", f"with 128 decoding dots (16 bytes) and 5 of length and tag: "
    f"{tables:,} + 16 + 5 = {tables + 21:,}, the garbled circuit printed")
check(tables + 21 == 2212885, "garbled AES message")
a_sent = (tables + 16 + 5) + (128 * 16 + 5) + 261 + (128 * 32 + 5)
b_sent = (128 * 256 + 5) + (128 * 16 + 5)
say("8.9", f"Ananya sends {tables + 21} + {128 * 16 + 5} + 261 + {128 * 32 + 5} "
    f"= {a_sent}; Bhuvan {128 * 256 + 5} + {128 * 16 + 5} = {b_sent}")
check((a_sent, b_sent) == (2219300, 34826), "aes bytes")
say("8.9", f"the boxes are {tables / a_sent * 100:.1f}% of what Ananya sends")
say("8.9", f"128 slow OTs: 128 / 12.7 = {128 / 12.7:.1f} s")
say("8.9", f"GMW's AES: 62 rounds, 1942 bytes from each friend; at 50 ms "
    f"62 * 50 = {62 * 50} ms")
sha = 22573 + 110644
say("8.9", f"SHA-256 garbled: ({22573} + {110644}) * 64 = {sha * 64:,} bytes; "
    f"still 4 rounds; GMW 1609")

# §8.11 Your turn.
E = [[13, 90], [8, 251], [146, 61]]
say("8.11", "exercise 1 keys: x 13 (0), 90 (1); y 8 (0), 251 (1); out 146 (0), 61 (1)")
etray = [None] * 4
for a in (0, 1):
    for b in (0, 1):
        l, r = E[0][a], E[1][b]
        at = 2 * dot(l) + dot(r)
        p1b = pad(l, r, 0, 1)[0]
        etray[at] = E[2][a & b] ^ p1b
        say("8.11", f"pad for keys {l}, {r}: first byte of SHA-256({l}, {r}, 0) = {p1b}")
for a in (0, 1):
    for b in (0, 1):
        l, r = E[0][a], E[1][b]
        at = 2 * dot(l) + dot(r)
        say("8.11", f"x = {a}, y = {b}: dots {dot(l)} {dot(r)}: box {at} holds "
            f"{E[2][a & b]} ^ {pad(l, r, 0, 1)[0]} = {etray[at]}")
say("8.11", f"exercise 1 tray: {etray}")
at = 2 * dot(13) + dot(251)
got = etray[at] ^ pad(13, 251, 0, 1)[0]
say("8.11", f"x = 0, y = 1: Bhuvan holds 13 and 251, dots 1 1, box {at}: "
    f"{etray[at]} ^ {pad(13, 251, 0, 1)[0]} = {got}, the 0-key: 0 AND 1 = 0")
check(at == 3 and got == 146, "exercise 1")
say("8.11", "exercise 3: above 90? 89: 0, 90: 0, 91: 1, 97: 1")
say("8.11", "exercise 4: unshuffled, box 2 * x + y: opening box 3 means x = 1 and y = 1")

# The Your turn answers (§8.11) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§8.11 ")))
    print("§8.11 Your turn: its answers print with --answers")
