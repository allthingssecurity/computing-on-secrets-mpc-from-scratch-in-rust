#!/usr/bin/env python3
"""Chapter 6 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. "on 23" means "on the 23-hour clock", "on 11" the 11-hour one.

SHA-256 is the one step nobody does with a pencil: here it is Python's
hashlib, a different SHA-256 from huddle's (veil's).

    python3 ch06-oblivious/byhand.py              (from the code folder)
    python3 ch06-oblivious/byhand.py --answers    (adds the §6.12 Your turn answers)
    python3 ch06-oblivious/byhand.py | grep -F '§6.4'
"""
import sys
import hashlib
import re

out = []
P, Q, G = 23, 11, 2           # the 23-hour clock, g = 2, its walk: 11 hours
F64 = 2**64 - 2**32 + 1       # Field64


def say(sec, text):
    # "48 = 48 = 2 × 23 + 2" reads as "48 = 2 × 23 + 2"
    text = re.sub(r"\b(\d+) = \1 = ", r"\1 = ", text)
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def laps(x, n):
    """'48 = 2 × 23 + 2': x as whole laps of n plus what is left."""
    return f"{x} = {x // n} × {n} + {x % n}"


def bits8(b):
    return f"{b:08b}"[:4] + " " + f"{b:08b}"[4:]


def power_steps(base, e, n=P):
    """base^e on the n-hour clock, one multiplication at a time, written
    out: '8 × 8 = 64 = 2 × 23 + 18, so 18; ...'."""
    steps, at = [], base
    for _ in range(e - 1):
        prod = at * base
        steps.append(f"{at} × {base} = {prod}" +
                     (f" = {prod // n} × {n} + {prod % n}, so {prod % n}"
                      if prod >= n else ""))
        at = prod % n
    check(at == pow(base, e, n), "power")
    return "; ".join(steps), at


# §6.3 The clock trick
check(pow(G, 0, P) == 1, "no steps")
say("6.3", "2^0 = 1: no steps, still at 1")
walk = [pow(G, k, P) for k in range(1, 12)]
say("6.3", "the walk of 2 on 23: " + ", ".join(map(str, walk)))
check(walk[-1] == 1 and len(set(walk)) == 11, "2's walk has 11 hours")
a, b = 3, 4
A, B = pow(G, a, P), pow(G, b, P)
say("6.3", f"Ananya's a = {a}: A = 2^3 = 2 × 2 × 2 = {A}")
say("6.3", f"Bhuvan's b = {b}: B = 2^4 = 2 × 2 × 2 × 2 = {B}")
s, k_a = power_steps(B, a)
say("6.3", f"Ananya: B^a = 16^3: {s}")
s, k_b = power_steps(A, b)
say("6.3", f"Bhuvan: A^b = 8^4: {s}")
check(k_a == k_b == pow(G, a * b, P) == 2, "shared hour")
say("6.3", f"both reach 2^(3 × 4) = 2^12 = 2^11 × 2 = 1 × 2 = {k_a}")
days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
        "Sunday"]
check(days[10 % 7] == days[3] == "Thursday", "weekday")
say("6.3", f"steps like weekdays: 10 days after Monday is {days[10 % 7]}, "
    f"as is 3 days after (10 = 1 × 7 + 3)")
say("6.3", f"a 2,048-bit number has {len(str(2**2047))} to "
    f"{len(str(2**2048 - 1))} digits")
say("6.3", "Chitra walks back on 23: 8 is step 3, 16 is step 4 "
    f"(2^3 = {pow(2, 3, P)}, 2^4 = {pow(2, 4, P)})")

# §6.4 Two padlocks: one OT by hand, choice 0 and choice 1
M0, M1 = 5, 9


def pad(Abig, Bbig, key):
    """The first byte of SHA-256 of the three bytes A, B, key."""
    return hashlib.sha256(bytes([Abig, Bbig, key])).digest()[0]


inv8 = pow(8, -1, P)
say("6.4", f"one over 8 on 23: 8 × 3 = 24 = 1 × 23 + 1, so {inv8}")
check(inv8 == 3, "1/8")
for choice in (0, 1):
    gb = pow(G, b, P)
    if choice == 0:
        Bc = gb
        say("6.4", f"choice 0: B = 2^4 = {Bc}")
    else:
        Bc = A * gb % P
        say("6.4", f"choice 1: B = A × 2^4 = 8 × 16 = 128 = "
            f"{laps(128, P)}, so {Bc}")
    key = pow(A, b, P)
    s, _ = power_steps(A, b)
    say("6.4", f"choice {choice}: Bhuvan's key A^b = 8^4 = {key}")
    s0, k0 = power_steps(Bc, a)
    say("6.4", f"choice {choice}: Ananya's key 0 = B^3 = {Bc}^3: {s0}")
    over = Bc * inv8 % P
    say("6.4", f"choice {choice}: B / A = {Bc} × 3 = {Bc * 3} " +
        (f"= {laps(Bc * 3, P)}, so {over}" if Bc * 3 >= P else f"= {over}"))
    s1, k1 = power_steps(over, a)
    say("6.4", f"choice {choice}: Ananya's key 1 = (B / A)^3 = "
        f"{over}^3: {s1}")
    check([k0, k1][choice] == key and [k0, k1][1 - choice] != key, "keys")
    p0, p1 = pad(A, Bc, k0), pad(A, Bc, k1)
    say("6.4", f"choice {choice}: pad 0 = SHA-256({A}, {Bc}, {k0}) "
        f"first byte = 0x{p0:02x} = {bits8(p0)}")
    say("6.4", f"choice {choice}: pad 1 = SHA-256({A}, {Bc}, {k1}) "
        f"first byte = 0x{p1:02x} = {bits8(p1)}")
    l0, l1 = M0 ^ p0, M1 ^ p1
    say("6.4", f"choice {choice}: locked 0 = {bits8(M0)} XOR {bits8(p0)} = "
        f"{bits8(l0)} = 0x{l0:02x}")
    say("6.4", f"choice {choice}: locked 1 = {bits8(M1)} XOR {bits8(p1)} = "
        f"{bits8(l1)} = 0x{l1:02x}")
    mine = pad(A, Bc, key)
    got = [l0, l1][choice] ^ mine
    junk = [l0, l1][1 - choice] ^ mine
    check(got == [M0, M1][choice], "opened")
    say("6.4", f"choice {choice}: Bhuvan's pad 0x{mine:02x}; opens "
        f"{bits8([l0, l1][choice])} XOR {bits8(mine)} = {bits8(got)} = {got}")
    say("6.4", f"choice {choice}: his pad on the other: "
        f"{bits8([l0, l1][1 - choice])} XOR {bits8(mine)} = {bits8(junk)}"
        f" = {junk}")

say("6.4", "XOR on two bits: 0^0 = 0, 0^1 = 1, 1^0 = 1, 1^1 = 0 "
    "(adding on the 2-hour clock: 1 + 1 = 2, which is 0)")
check(5 == 4 + 1 and bits8(5) == "0000 0101", "5 in bits")
say("6.4", f"a byte: 5 = 4 + 1, so {bits8(5)}; hex 0a = {0x0a}")
check(0b01100000 == 96 == 64 + 32, "96")
say("6.4", f"noise 0110 0000 = 64 + 32 = {0b01100000}")

# §6.5 What Ananya sees: every b, both choices
row0 = [pow(G, bb, P) for bb in range(11)]
row1 = [A * pow(G, bb, P) % P for bb in range(11)]
say("6.5", "b:          " + " ".join(f"{bb:>2}" for bb in range(11)))
say("6.5", "B, choice 0: " + " ".join(f"{v:>2}" for v in row0))
say("6.5", "B, choice 1: " + " ".join(f"{v:>2}" for v in row1))
check(sorted(row0) == sorted(row1) == sorted(walk), "same hours")
say("6.5", "both rows: " + ", ".join(map(str, sorted(row0))) +
    ", each once")
say("6.5", f"B = 16 fits choice 0 with b = 4 and choice 1 with b = "
    f"{row1.index(16)} (8 × 2^1 = 16)")
check(row1.index(16) == 1, "b for choice 1")
check(all(row1[bb] == row0[(bb + 3) % 11] for bb in range(11)), "slide")
say("6.5", "the choice 1 row is the choice 0 row slid along by 3 places "
    "(8 = 2^3)")
say("6.5", f"Bhuvan's shortcut b = 0: choice 0 sends 2^0 = 1, choice 1 "
    f"sends A × 1 = {A}")
# what Bhuvan would need for the other key
say("6.5", f"choice 0, the other key: (B / A)^a = 2^3 = {pow(2, 3, P)}; "
    f"making it needs a, the steps from 1 to A = 8: 2^3 = {pow(2, 3, P)}")

# §6.7 Triples without Malini
N = 11
r = 3
say("6.7", f"one bit: Ananya's 5, r = {r}: offers ({r}, {r} + 5) = "
    f"({r}, {(r + 5) % N})")
say("6.7", f"-3 is {(-3) % N} on 11: 8 + 3 = 11, a full lap")
say("6.7", f"bit 1: Bhuvan takes 8, Ananya keeps -3, which is 8 on 11; "
    f"8 + 8 = 16 = {laps(16, N)}, so {16 % N} = 5 × 1")
say("6.7", f"bit 0: Bhuvan takes 3, Ananya keeps 8; 3 + 8 = 11 = "
    f"{laps(11, N)}, so 0 = 5 × 0")
say("6.7", "yes and no: Ananya's x as a 0 or 1; offers (r, r + x) on 11; "
    "Bhuvan's y picks")
for x in (0, 1):
    for y in (0, 1):
        took = (r + x * y) % N
        mine = (-r) % N
        check((took + mine) % N == x * y, "and")
        say("6.7", f"x = {x}, y = {y}: offers ({r}, {(r + x) % N}), "
            f"Bhuvan takes {took}, Ananya keeps {mine}: "
            f"{took} + {mine} = {took + mine}, so {(took + mine) % N}")
# 5 × 6
y = 6
ybits = [(y >> i) & 1 for i in range(4)]
say("6.7", f"6 in bits, lowest first: {ybits} (6 = 0 × 1 + 1 × 2 + 1 × 4 "
    f"+ 0 × 8)")
rs = [3, 7, 2, 8]
took = []
for i in range(4):
    add = 5 * 2**i
    pair = (rs[i], (rs[i] + add) % N)
    t = pair[ybits[i]]
    took.append(t)
    say("6.7", f"bit {i} (worth {2**i}): 5 × {2**i} = {add}" +
        (f" = {laps(add, N)}, so {add % N}" if add >= N else "") +
        f"; offers ({rs[i]}, {rs[i]} + {add % N}) = {pair}; bit is "
        f"{ybits[i]}, Bhuvan takes {t}")
his = sum(took) % N
hers = (-sum(rs)) % N
say("6.7", f"Bhuvan adds: {' + '.join(map(str, took))} = {sum(took)} = "
    f"{laps(sum(took), N)}, so {his}")
say("6.7", f"Ananya keeps -({' + '.join(map(str, rs))}) = -{sum(rs)}, "
    f"and -20 + 22 = {hers}")
say("6.7", f"together {his} + {hers} = {his + hers}; 5 × 6 = 30 = "
    f"{laps(30, N)}, so {30 % N}")
check((his + hers) % N == 30 % N == 8, "5 × 6")
# a whole triple
aA, bA, aB, bB = 5, 7, 3, 6
say("6.7", f"a triple: Ananya draws a_A = {aA}, b_A = {bA}; Bhuvan a_B = "
    f"{aB}, b_B = {bB}")
say("6.7", f"mixed tile 1: a_A × b_B = 5 × 6, pieces Ananya {hers}, "
    f"Bhuvan {his}")
rs2 = [4, 1, 9, 6]
b7 = [(bA >> i) & 1 for i in range(4)]
took2 = []
for i in range(4):
    add = aB * 2**i % N
    pair = (rs2[i], (rs2[i] + add) % N)
    took2.append(pair[b7[i]])
    say("6.7", f"mixed tile 2, bit {i}: 3 × {2**i} = {aB * 2**i}"
        + (f", so {add}" if aB * 2**i >= N else "") + "; offers "
        f"{pair}; Ananya's bit of 7 is {b7[i]}, she takes {pair[b7[i]]}")
hers2 = sum(took2) % N
his2 = (-sum(rs2)) % N
say("6.7", f"mixed tile 2: Ananya {' + '.join(map(str, took2))} = "
    f"{sum(took2)}, so {hers2}; Bhuvan -({' + '.join(map(str, rs2))}) = "
    f"-{sum(rs2)}, so {his2}; {hers2} + {his2} = {hers2 + his2}, so "
    f"{(hers2 + his2) % N}; 3 × 7 = 21, so {21 % N}")
check((hers2 + his2) % N == 21 % N, "3 × 7")
cA = (aA * bA + hers + hers2) % N
cB = (aB * bB + his + his2) % N
say("6.7", f"Ananya's c: 5 × 7 + {hers} + {hers2} = {aA * bA} + "
    f"{hers + hers2} = {aA * bA + hers + hers2} = "
    f"{laps(aA * bA + hers + hers2, N)}, so {cA}")
say("6.7", f"Bhuvan's c: 3 × 6 + {his} + {his2} = {aB * bB} + "
    f"{his + his2} = {aB * bB + his + his2} = "
    f"{laps(aB * bB + his + his2, N)}, so {cB}")
at, bt, ct = (aA + aB) % N, (bA + bB) % N, (cA + cB) % N
say("6.7", f"check: a = 5 + 3 = {at}, b = 7 + 6 = 13, so {bt}; "
    f"a × b = {at * bt} = {laps(at * bt, N)}, so {at * bt % N}; "
    f"c = {cA} + {cB} = {ct}")
check(at * bt % N == ct == 5, "triple")
say("6.7", "three friends: mixed tiles A×B, B×A, A×C, C×A, B×C, C×B: 6, "
    "each one Gilboa product; with n friends n × (n - 1)")
for n in (2, 3, 4, 10):
    say("6.7", f"{n} friends: {n * (n - 1)} mixed tiles, "
        f"{n * (n - 1) * 64} OTs per triple on Field64")

# §6.8 The speed wall
say("6.8", "Field64 numbers need 64 bits: 2^63 < 18446744069414584321 < "
    "2^64")
check(2**63 < F64 < 2**64, "64 bits")
say("6.8", "OTs per triple, two friends: 2 mixed tiles × 64 = 128")
say("6.8", "1,000 triples: 1,000 × 128 = 128,000 OTs")
SLOW = 12.7     # results/raw/ch06-speed.txt: slow OTs per second
FAST = 620417   # results/raw/ch06-speed.txt: fast OTs per second
say("6.8", f"at {SLOW} slow OTs a second: 128,000 / {SLOW} = "
    f"{128000 / SLOW:,.0f} s = {128000 / SLOW / 3600:.1f} hours")
say("6.8", f"fast against slow: {FAST:,} / {SLOW} = "
    f"{FAST / SLOW:,.0f} times as many a second")
say("6.8", f"the run's slow part: 128 + 128 slow OTs at {SLOW} a second "
    f"= {256 / SLOW:.1f} s")
say("6.8", f"a million triples: 128,000,000 / {SLOW} = "
    f"{128_000_000 / SLOW / 86400:,.0f} days")

# §6.9 OT extension by hand: a 4-by-4 grid
T = ["1011", "0110", "1100", "0010"]     # rows t_0 .. t_3, columns 0 .. 3
R = [1, 0, 0, 1]                         # Bhuvan's choices, one per row
S = "0110"                               # Ananya's secret bits, per column


def x(u, v):
    return "".join("1" if p != q else "0" for p, q in zip(u, v))


cols = ["".join(T[j][i] for j in range(4)) for i in range(4)]
rcol = "".join(map(str, R))
for i in range(4):
    say("6.9", f"column {i} of T read down: {cols[i]}; XOR r = {rcol}: "
        f"{x(cols[i], rcol)}; Ananya's bit s_{i} = {S[i]}, she takes "
        f"{cols[i] if S[i] == '0' else x(cols[i], rcol)}")
qcols = [cols[i] if S[i] == "0" else x(cols[i], rcol) for i in range(4)]
Qrows = ["".join(qcols[i][j] for i in range(4)) for j in range(4)]
for j in range(4):
    want = x(T[j], S) if R[j] else T[j]
    check(Qrows[j] == want, "row")
    k0, k1 = Qrows[j], x(Qrows[j], S)
    say("6.9", f"row {j}: q = {Qrows[j]}; t = {T[j]}, r = {R[j]}; "
        f"keys q = {k0} and q XOR s = {k1}; Bhuvan holds {T[j]}, key {R[j]}")
    check([k0, k1][R[j]] == T[j] and [k0, k1][1 - R[j]] != T[j], "key")
say("6.9", "with 4 columns Bhuvan could guess s in 2^4 = 16 tries; with "
    f"128, 2^128 = {2**128:,}")
say("6.9", f"2^128 has {len(str(2**128))} digits")
say("6.9", "a million OTs: each column 1,000,000 bits = 125,000 bytes; "
    "128 columns = 16,000,000 bytes; with seeds the slow OTs carry 16 bytes")
say("6.9", "AES blocks to stretch one seed into 125,000 bytes: "
    f"{-(-125000 // 16):,}")

# §6.10 The run: bytes, and the seeded answer
sent = (128 * 256 + 5) + (256 + 5) + (128 * 32 + 5) \
    + (128 * 8000 + 5) + (64000 * 16 + 5) + 3 * 5 + 8 + 16 + 8 \
    + (999 * 24 + 5)
say("6.10", "fast OTs per friend: 1,000 triples × 64 = 64,000 as sender "
    "and 64,000 as chooser")
say("6.10", "differences: 128 columns × 64,000 bits = 128 × 8,000 bytes = "
    "1,024,000 bytes; locked pairs: 64,000 × 2 × 8 = 1,024,000 bytes")
say("6.10", "slow OTs: 128 B's × 256 bytes = 32,768; one A, 256; "
    "128 locked pairs × 32 = 4,096")
say("6.10", f"each friend sends, with 5 bytes of length and tag per "
    f"message: {sent:,} bytes")
check(sent == 2109173, "bytes")
say("6.10", f"per triple per friend: {sent:,} / 1,000 = {sent / 1000:,.0f} "
    f"bytes = {sent / 1000 / 1024:.2f} KiB")
slow_bytes = (128 * 256 + 5) + (256 + 5) + (128 * 32 + 5)
say("6.10", f"the slow OTs, bytes each friend sends: {slow_bytes:,}")
za, zb = 9679048574946120077, 8767695494468464245
say("6.10", f"product pieces {za} + {zb} = {za + zb} = "
    f"{(za + zb) // F64} × Field64 + {(za + zb) % F64}")
check((za + zb) % F64 == 1, "answer")

# §6.12 Your turn: by hand, a = 5, b = 2
a5 = 5
A5 = pow(G, a5, P)
say("6.12", f"exercise 1: A = 2^5 = 32 = {laps(32, P)}, so {A5}")
for choice in (0, 1):
    Bc = pow(G, 2, P) if choice == 0 else A5 * 4 % P
    key = pow(A5, 2, P)
    k0 = pow(Bc, a5, P)
    k1 = pow(Bc * pow(A5, -1, P) % P, a5, P)
    say("6.12", f"exercise 1, choice {choice}: B = {Bc}, Bhuvan's key "
        f"9^2 = 81 = {laps(81, P)}, so {key}; Ananya's keys {k0} and {k1}")
    check([k0, k1][choice] == key, "ex1")
say("6.12", f"exercise 1: one over 9 on 23 is {pow(9, -1, P)} "
    f"(9 × 18 = 162 = 7 × 23 + 1)")
say("6.12", "exercise 2: B for b = 0..10, choice 0: " +
    " ".join(str(pow(G, bb, P)) for bb in range(11)))
say("6.12", "exercise 2: B for b = 0..10, choice 1: " +
    " ".join(str(A5 * pow(G, bb, P) % P) for bb in range(11)))
say("6.12", "exercise 3: 92 × 10 + 78 × 12 = 920 + 936 = 1856")
check(92 * 10 + 78 * 12 == 1856, "ex3")
say("6.12", "exercise 4: same b, same choice: the same B twice; "
    f"choices 0 then 1: second B = first B × A (16 then 16 × 8 = 128, "
    f"so {16 * 8 % P})")

# The Your turn answers (§6.12) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§6.12 ")))
    print("§6.12 Your turn: its answers print with --answers")
