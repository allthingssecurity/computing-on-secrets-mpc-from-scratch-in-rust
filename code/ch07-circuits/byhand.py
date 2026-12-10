#!/usr/bin/env python3
"""Chapter 7 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. Bits are 0 and 1; "^" is XOR (adding on the 2-hour clock),
"&" is AND.

    python3 ch07-circuits/byhand.py              (from the code folder)
    python3 ch07-circuits/byhand.py --answers    (adds the §7.11 Your turn answers)
    python3 ch07-circuits/byhand.py | grep -F '§7.6'
"""

import sys

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def binary(x, n):
    return format(x, f"0{n}b")


# §7.1 The friends' new salaries, in thousands of rupees a month.
A, B, C = 97, 89, 88
say("7.1", f"salaries (thousands a month): Ananya {A}, Bhuvan {B}, "
    f"Chitra {C}; the answer: Ananya earns most")
check(max(A, B, C) == A, "who earns most")
say("7.1", f"the raises: Ananya 92 -> {A}, {A} - 92 = {A - 92}; Bhuvan 78 -> "
    f"{B}, {B} - 78 = {B - 78}; Chitra keeps {C}")
check((A - 92, B - 78) == (5, 11), "raises")

# §7.2 Numbers as bits: one note each of 64, 32, 16, 8, 4, 2 and 1
say("7.2", f"paying 97: 97 - 64 = {A - 64}, {A - 64} - 32 = {A - 64 - 32}, "
    "16, 8, 4 and 2 too big, then the 1")
check((A - 64, A - 96) == (33, 1), "the purse")
say("7.2", "97 = 64 + 32 + 1 = 1100001 in binary (bits 6 to 0)")
check(64 + 32 + 1 == A and binary(A, 7) == "1100001", "97")
say("7.2", "89 = 64 + 16 + 8 + 1 = 1011001 in binary")
check(64 + 16 + 8 + 1 == B and binary(B, 7) == "1011001", "89")
say("7.2", "from the top: bit 6 is 1 in both; bit 5 is 1 in 97 and 0 in "
    "89, so 97 is bigger")
for name, f in (("XOR", lambda x, y: x ^ y), ("AND", lambda x, y: x & y)):
    rows = ", ".join(f"{x} {name} {y} = {f(x, y)}"
                     for x in (0, 1) for y in (0, 1))
    say("7.2", f"{name}: {rows}")
say("7.2", "NOT: NOT 0 = 1, NOT 1 = 0")
say("7.2", "the 2-bit numbers: 0 = 00, 1 = 01, 2 = 10, 3 = 11")


# §7.3 "Is a > b?" for 2-bit numbers: the verdict walk, one AND per bit.
def gt2(a, b):
    """Wires 4 to 9 of the 2-bit comparator (section 7.4's file)."""
    a0, a1, b0, b1 = a & 1, a >> 1, b & 1, b >> 1
    w4 = a0 ^ b0          # bit 0 differs?
    w5 = w4 & a0          # the verdict after bit 0
    w6 = a1 ^ b1          # bit 1 differs?
    w7 = a1 ^ w5          # how a's bit differs from the verdict
    w8 = w6 & w7          # flip the verdict only where the bits differ
    w9 = w5 ^ w8          # the verdict after bit 1: a > b
    return [w4, w5, w6, w7, w8, w9]


say("7.3", "school way, a = 2 (10), b = 1 (01): top bits 1 and 0 differ, "
    "a's is 1, so a > b")
w = gt2(2, 1)
say("7.3", "verdict walk, a = 2, b = 1: bit 0: a0 = 0, b0 = 1, differ = "
    f"0 ^ 1 = {w[0]}; verdict = differ & a0 = 1 & 0 = {w[1]}")
say("7.3", f"bit 1: a1 = 1, b1 = 0, differ = 1 ^ 0 = {w[2]}; change = "
    f"a1 ^ verdict = 1 ^ 0 = {w[3]}; flip = differ & change = 1 & 1 = "
    f"{w[4]}; verdict = 0 ^ 1 = {w[5]}")
check(w == [1, 0, 1, 1, 1, 1], "2 > 1 by hand")
table = []
for a in range(4):
    row = [gt2(a, b)[5] for b in range(4)]
    check(row == [int(a > b) for b in range(4)], "gt2 table")
    table.append(" ".join(map(str, row)))
say("7.3", "a > b for a = 0..3 (rows), b = 0..3 (columns): "
    + " | ".join(table))
say("7.3", "2-bit comparator: 2 AND, 4 XOR; 64 bits: 64 AND and "
    f"1 + 63 × 3 = {1 + 63 * 3} XOR")
check(1 + 63 * 3 == 190, "xor count")

# §7.4 The bit order
say("7.4", "97 = 0110 0001: wire 0 = 1, wire 1 = 0, wire 2 = 0, wire 3 = 0, "
    "wire 4 = 0, wire 5 = 1, wire 6 = 1, wire 7 = 0")
check([(A >> i) & 1 for i in range(8)] == [1, 0, 0, 0, 0, 1, 1, 0], "wires")
rev = int(binary(A, 8)[::-1], 2)
say("7.4", f"read the wrong way round, 0110 0001 becomes 1000 0110 = "
    f"128 + 4 + 2 = {rev}")
check(rev == 134 == 128 + 4 + 2, "134")
say("7.4", "AES-128 key 000102...0f: wire 0 is the lowest bit of the last "
    "byte, 0f = 0000 1111, so wire 0 = 1; the wrong way, it is the top bit "
    "of 00, a 0")

# §7.5 One AND on shared bits: both yes (two friends)
x, y = 1, 1
xa, xb = 0, 1          # Ananya's yes as pieces: kept 0, Bhuvan 1
ya, yb = 1, 0          # Bhuvan's yes: Ananya 1, kept 0
ta = dict(a=1, b=1, c=1)   # Malini's triple a = 1, b = 0, c = 0, in pieces
tb = dict(a=0, b=1, c=1)
check(xa ^ xb == x and ya ^ yb == y, "pieces of x, y")
a, b, c = ta["a"] ^ tb["a"], ta["b"] ^ tb["b"], ta["c"] ^ tb["c"]
check((a, b, c) == (1, 0, 0) and c == a & b, "the triple")
say("7.5", "pieces: x = 1 as 0 (A) and 1 (B), 0 ^ 1 = 1; y = 1 as 1 (A) and "
    "0 (B), 1 ^ 0 = 1")
say("7.5", "Malini: a = 1 as 1 (A), 0 (B); b = 0 as 1, 1; c = a & b = 1 & 0 = 0 "
    "as 1, 1")
da, db = xa ^ ta["a"], xb ^ tb["a"]
ea, eb = ya ^ ta["b"], yb ^ tb["b"]
d, e = da ^ db, ea ^ eb
say("7.5", f"d pieces: A 0 ^ 1 = {da}, B 1 ^ 0 = {db}; d = 1 ^ 1 = {d} "
    f"(x ^ a = 1 ^ 1 = {x ^ a})")
say("7.5", f"e pieces: A 1 ^ 1 = {ea}, B 0 ^ 1 = {eb}; e = 0 ^ 1 = {e} "
    f"(y ^ b = 1 ^ 0 = {y ^ b})")
check((da, db, ea, eb, d, e) == (1, 1, 0, 1, 0, 1), "d, e")
za = ta["c"] ^ (d & ta["b"]) ^ (e & ta["a"]) ^ (d & e)
zb = tb["c"] ^ (d & tb["b"]) ^ (e & tb["a"])
say("7.5", f"Ananya: c 1 ^ d&b 0&1 = 0 ^ e&a 1&1 = 1 ^ d&e 0&1 = 0: "
    f"1 ^ 0 ^ 1 ^ 0 = {za}")
say("7.5", f"Bhuvan: c 1 ^ d&b 0&1 = 0 ^ e&a 1&0 = 0: 1 ^ 0 ^ 0 = {zb}")
say("7.5", f"answer: {za} ^ {zb} = {za ^ zb} = 1 AND 1")
check((za, zb) == (0, 1) and za ^ zb == x & y, "the AND")
# Chitra's question: for each x, y, every (d, e) equally often over masks.
for xx in (0, 1):
    for yy in (0, 1):
        seen = sorted((xx ^ aa, yy ^ bb) for aa in (0, 1) for bb in (0, 1))
        check(seen == [(0, 0), (0, 1), (1, 0), (1, 1)], "d, e uniform")
say("7.5", "for every x and y, the 4 masks (a, b) open the 4 pairs (d, e) "
    "once each")

# §7.6 The 2-bit comparator on shared bits, a = 2 (Ananya), b = 1 (Bhuvan)
P = {0: (1, 1), 1: (0, 1), 2: (1, 0), 3: (1, 1)}   # wire: (A's, B's piece)
check((P[0][0] ^ P[0][1], P[1][0] ^ P[1][1]) == (0, 1), "a = 2 = 10")
check((P[2][0] ^ P[2][1], P[3][0] ^ P[3][1]) == (1, 0), "b = 1 = 01")
T = [((0, 1, 1), (1, 0, 0)), ((1, 0, 1), (1, 1, 1))]  # triples: A's, B's
for k, (tA, tB) in enumerate(T):
    aa, bb, cc = (tA[i] ^ tB[i] for i in range(3))
    check(cc == aa & bb, "triple")
    say("7.6", f"triple {k + 1}: a = {aa}, b = {bb}, c = {cc}; pieces A "
        f"{tA[0]} {tA[1]} {tA[2]}, B {tB[0]} {tB[1]} {tB[2]}")
for wv in range(4):
    say("7.6", f"wire {wv}: A {P[wv][0]}, B {P[wv][1]}, bit "
        f"{P[wv][0] ^ P[wv][1]}")


def xor_gate(o, i, j):
    P[o] = (P[i][0] ^ P[j][0], P[i][1] ^ P[j][1])
    say("7.6", f"wire {o} = wire {i} XOR wire {j}: A {P[i][0]} ^ {P[j][0]} "
        f"= {P[o][0]}, B {P[i][1]} ^ {P[j][1]} = {P[o][1]} (no message)")


def and_gate(o, i, j, t):
    tA, tB = t
    dA, dB = P[i][0] ^ tA[0], P[i][1] ^ tB[0]
    eA, eB = P[j][0] ^ tA[1], P[j][1] ^ tB[1]
    dd, ee = dA ^ dB, eA ^ eB
    zA = tA[2] ^ (dd & tA[1]) ^ (ee & tA[0]) ^ (dd & ee)
    zB = tB[2] ^ (dd & tB[1]) ^ (ee & tB[0])
    P[o] = (zA, zB)
    say("7.6", f"wire {o} = wire {i} AND wire {j}: d pieces {dA}, {dB}, "
        f"d = {dd}; e pieces {eA}, {eB}, e = {ee}; A {zA}, B {zB}")


xor_gate(4, 0, 2)
and_gate(5, 4, 0, T[0])
xor_gate(6, 1, 3)
xor_gate(7, 1, 5)
and_gate(8, 6, 7, T[1])
xor_gate(9, 5, 8)
bits = [P[k][0] ^ P[k][1] for k in range(4, 10)]
check(bits == gt2(2, 1), "shared comparator matches the clear one")
say("7.6", f"answer: read out {P[9][0]} and {P[9][1]}: "
    f"{P[9][0]} ^ {P[9][1]} = {P[9][0] ^ P[9][1]}, so 2 > 1")
say("7.6", "rounds: 1 (inputs) + 2 (AND layers) + 1 (answer) = 4")

# §7.7 Counting the processes' runs
say("7.7", "two friends, 64 bits: 1 + 64 + 1 = 66 rounds, 1 message each "
    "per round: 66 messages each")
inp, layer, ans = 64 // 8 + 5, 1 + 5, 1 + 5
say("7.7", f"bytes each: inputs 8 + 5 = {inp}; 64 layers × (1 + 5) = "
    f"{64 * layer}; answer 1 + 5 = {ans}; {inp} + {64 * layer} + {ans} = "
    f"{inp + 64 * layer + ans}")
check(inp + 64 * layer + ans == 403, "403")
say("7.7", "Malini: 64 triples × 3 bits = 192 bits = 24 bytes per friend")
say("7.7", "three friends: 64 + 64 + 64 + 1 = 193 AND, depth 64 + 1 + 64 + "
    "1 = 130, rounds 1 + 130 + 1 = 132")
check(64 * 3 + 1 == 193 and 64 + 1 + 64 + 1 == 130, "max3")
per = 13 + 129 * 6 + (128 // 8 + 5) + 6
say("7.7", f"bytes to each other friend: 13 + 129 × 6 + (16 + 5) + 6 = "
    f"{per}; to two friends {2 * per}; messages 132 × 2 = {132 * 2}")
check(2 * per == 1628, "1628")

# §7.8 AES-128 and SHA-256 on shared bits (two friends)
aes = 21 + 60 * 5 + 6400 * 2 // 8 + 21
say("7.8", f"AES-128: rounds 1 + 60 + 1 = 62; bytes 21 + 60 × 5 + 6,400 × 2 "
    f"/ 8 + 21 = 21 + 300 + 1,600 + 21 = {aes}")
check(aes == 1942, "aes bytes")
say("7.8", f"Malini for AES: 6,400 × 3 = {6400 * 3:,} bits = "
    f"{6400 * 3 // 8:,} bytes per friend")
say("7.8", "SHA-256: rounds 1 + 1,607 + 1 = 1,609")

# §7.9 The round wall: rounds × the time of one round
for name, r in (("who earns most, two friends", 66), ("AES-128", 62),
                ("three friends", 132), ("SHA-256", 1609)):
    cells = []
    for ms in (1, 10, 50, 100):
        cells.append(f"{ms} ms: {r * ms / 1000:,.3f} s")
    say("7.9", f"{name}, {r} rounds: " + "; ".join(cells))
say("7.9", f"SHA-256 at 50 ms: 1,609 × 50 = {1609 * 50:,} ms = "
    f"{1609 * 50 / 1000} s, {1609 * 50 / 60000:.1f} minutes; at 100 ms "
    f"{1609 * 100 / 60000:.1f} minutes")

# §7.11 Your turn
w = gt2(1, 2)
say("7.11", "exercise 1: a = 1 (01), b = 2 (10): wires 4 to 9 = "
    + " ".join(map(str, w)) + f"; 1 > 2 is {w[5]}")
check(w == [1, 1, 1, 1, 1, 0], "ex1")
xa, xb, ya, yb = 1, 0, 1, 1           # x = 1, y = 0
tA, tB = (1, 0, 1), (1, 1, 1)         # a = 0, b = 1, c = 0
dA, dB, eA, eB = xa ^ tA[0], xb ^ tB[0], ya ^ tA[1], yb ^ tB[1]
dd, ee = dA ^ dB, eA ^ eB
zA = tA[2] ^ (dd & tA[1]) ^ (ee & tA[0]) ^ (dd & ee)
zB = tB[2] ^ (dd & tB[1]) ^ (ee & tB[0])
say("7.11", f"exercise 2: x = 1 (1, 0), y = 0 (1, 1), a = 0 (1, 1), b = 1 "
    f"(0, 1), c = 0 (1, 1): d pieces {dA}, {dB}, d = {dd}; e pieces {eA}, "
    f"{eB}, e = {ee}; Ananya {zA}, Bhuvan {zB}; {zA} ^ {zB} = {zA ^ zB}")
check((dd, ee, zA, zB) == (1, 1, 1, 1) and zA ^ zB == 1 & 0, "ex2")
say("7.11", "exercise 3: 97, 89, 88: Ananya > Bhuvan is 1, then Ananya > "
    "Chitra is 1: Ananya")

# The Your turn answers (§7.11) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§7.11 ")))
    print("§7.11 Your turn: its answers print with --answers")
