#!/usr/bin/env python3
"""Chapter 4 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. "on 11" means "on the 11-hour clock".

    python3 ch04-shamir/byhand.py              (from the code folder)
    python3 ch04-shamir/byhand.py --answers    (adds the §4.10 Your turn answers)
    python3 ch04-shamir/byhand.py | grep -F '§4.4'
"""
import sys
from fractions import Fraction
from itertools import combinations, product
from math import comb

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def laps(x, n):
    """'27 = 2 × 11 + 5': x written as whole laps of n plus what is left."""
    return f"{x} = {x // n} × {n} + {x % n}"


def height(curve, x, n):
    return sum(c * x ** i for i, c in enumerate(curve)) % n


def weights(xs, n=None):
    """Lagrange's weights at the wall, x = 0, for points at xs: as exact
    fractions, or as hours on the n-hour clock."""
    w = []
    for j in xs:
        f = Fraction(1)
        for k in xs:
            if k != j:
                f *= Fraction(k, k - j)
        w.append(f)
    if n is None:
        return w
    return [f.numerator * pow(f.denominator, -1, n) % n for f in w]


def recover(points, n):
    w = weights([x for x, _ in points], n)
    return sum(wj * h for wj, (_, h) in zip(w, points)) % n


def frac(f):
    return str(f.numerator) if f.denominator == 1 else f"{f.numerator}/{f.denominator}"


# --- The opening: chapter 3's evening on the 997-hour clock --------------
P = 997
totals3 = {"Ananya": 965, "Bhuvan": 268, "Chitra": 22}
check(sum(totals3.values()) % P == 258, "chapter 3's totals")
say("4.0", "chapter 3's totals on 997: 965, 268, 22; Chitra's kept piece 853")
s = 965 + 268
say("4.0", f"without Chitra: 965 + 268 = {s}, past 997, so {s} - 997 = {s - P}")
say("4.0", f"Bhuvan's shortcut average: {s - P} / 3 = {(s - P) / 3:.2f}; the true one 86")
say("4.0", "drand quicknet, 2023: any 12 of 22 nodes (League of Entropy)")

# --- 4.1 Bhuvan's backup copies ------------------------------------------
check((873 + 290 + 853) % P == 22, "Chitra's total rebuilt")
say("4.1", "Chitra's total rebuilt from 873 (Ananya's), 290 (Bhuvan's) and the copy "
           "853: 873 + 290 = 1163, past 997, so 166; 166 + 853 = 1019, past 997, so 22")
say("4.1", "Ananya then holds 506 and 853 of Chitra's 88, Bhuvan 723")
say("4.1", f"3 friends, any 2: {comb(3, 1)} pieces of each salary, "
           f"{comb(2, 1)} in each friend's hands")
say("4.1", f"5 friends, any 3: {comb(5, 2)} pieces of each salary, "
           f"{comb(4, 2)} in each friend's hands")
say("4.1", f"10 friends, any 4: {comb(10, 3)} pieces of each salary, "
           f"{comb(9, 3)} in each friend's hands")

# --- 4.2 Two points make a line --------------------------------------------
school = [7 + 3 * x for x in range(4)]
say("4.2", f"school line 7 + 3x at x = 0, 1, 2, 3: {', '.join(map(str, school))}")
for s_ in range(11):
    check(s_ + (10 - s_) * 1 == 10, "fan")
say("4.2", "fan through (1, 10): wall height s needs slope 10 - s: "
           + ", ".join(f"{s_}:{10 - s_}" for s_ in range(11)))
N = 11
line = [7, 3]
for x in (1, 2, 3):
    v = 7 + 3 * x
    if v < N:
        say("4.2", f"on 11: 7 + 3 × {x} = {v}")
    else:
        say("4.2", f"on 11: 7 + 3 × {x} = {v}, and {laps(v, N)}, so {v % N}")
pts = [(x, height(line, x, N)) for x in (1, 2, 3)]
check(pts == [(1, 10), (2, 2), (3, 5)], "the three points")
say("4.2", "Ananya (1, 10), Bhuvan (2, 2), Chitra (3, 5)")
dots = [height(line, x, N) for x in range(N)]
say("4.2", f"7 + 3x on 11 at x = 0..10: {', '.join(map(str, dots))}")
# The table: one point fits every secret.
for s_ in range(N):
    m = (10 - s_) % N
    h2, h3 = (s_ + 2 * m) % N, (s_ + 3 * m) % N
    fits = [mm for mm in range(N) if (s_ + mm) % N == 10]
    check(fits == [m], "one slope per secret")
    say("4.2", f"table: secret {s_}, slope {m}, line {s_} + {m}x, "
               f"at x = 2: {h2}, at x = 3: {h3}")
for s_ in range(N):
    for x in range(1, N):
        check(sorted(height([s_, m], x, N) for m in range(N)) == list(range(N)),
              "every height once")
say("4.2", "for every secret and every x from 1 to 10, the 11 slopes give "
           "every height once")
say("4.2", "slope 1 (Bhuvan's shortcut): Ananya's point (1, 8) gives 8 - 1 = 7")
# One row by hand: the wall at 4 needs a climb of 6 to reach 10 one step out.
check((4 + 6) % N == 10 and 4 + 6 + 6 == 16 and 16 + 6 == 22, "row 4")
say("4.2", f"row 4: climb 10 - 4 = 6; 4 + 6 + 6 = 16, and {laps(16, N)}, so 5; "
           f"16 + 6 = 22, and {laps(22, N)}, so 0")

# --- 4.3 Any three of five: a bend -------------------------------------------
bend = [7, 3, 5]
for x in range(1, 6):
    v = 7 + 3 * x + 5 * x * x
    say("4.3", f"on 11: 7 + 3 × {x} + 5 × {x * x} = {v}, and {laps(v, N)}, so {v % N}")
    k = v // N
    say("4.3", f"table: x = {x}: 3 × {x} = {3 * x}, 5 × {x * x} = {5 * x * x}, "
               f"7 + {3 * x} + {5 * x * x} = {v}; {v} - {k * N} = {v % N} ({k} lap{'s' if k != 1 else ''} of 11)")
bpts = [(x, height(bend, x, N)) for x in range(1, 6)]
check(bpts == [(1, 4), (2, 0), (3, 6), (4, 0), (5, 4)], "bend points")
say("4.3", "Ananya (1, 4), Bhuvan (2, 0), Chitra (3, 6), Dev (4, 0), Esha (5, 4)")
bdots = [height(bend, x, N) for x in range(N)]
say("4.3", f"7 + 3x + 5x^2 on 11 at x = 0..10: {', '.join(map(str, bdots))}")
for s_ in range(N):
    for xa, xb in combinations(range(1, 6), 2):
        seen = {}
        for a, b in product(range(N), repeat=2):
            key = (height([s_, a, b], xa, N), height([s_, a, b], xb, N))
            seen[key] = seen.get(key, 0) + 1
        check(len(seen) == 121 and set(seen.values()) == {1}, "two points of a bend")
say("4.3", "two points of a bend: the 11 × 11 = 121 bends give every pair of "
           "heights once, for every secret")
# Over ordinary numbers, bends through (1, 4) and (2, 0) to every wall height s:
# s + a x + b x^2 with b = (s - 8)/2 and a = (16 - 3s)/2.
for s_ in (0, 4, 7, 10):
    b = Fraction(s_ - 8, 2)
    a = Fraction(16 - 3 * s_, 2)
    check(s_ + a + b == 4 and s_ + 2 * a + 4 * b == 0, "school bend")
    say("4.3", f"school bend through (1, 4), (2, 0) meeting the wall at {s_}: "
               f"{s_} + ({frac(a)})x + ({frac(b)})x^2")
say("4.3", f"degree: a line {len(line) - 1}, the bend {len(bend) - 1}; any t of n: degree t - 1")

# --- 4.4 Reading the line back to the wall -----------------------------------
say("4.4", "A and B: climb from x = 1 to 2: 2 - 10 = -8, and -8 + 11 = 3")
say("4.4", "A and B: one step back from 10: 10 - 3 = 7")
check((2 - 10) % N == 3 and (10 - 3) == 7, "A and B walk")
say("4.4", "A and C: climb over two steps: 5 - 10 = -5, and -5 + 11 = 6")
check(2 * 6 % N == 1, "one half")
say("4.4", "one half on 11 is 6: 2 × 6 = 12 = 1 × 11 + 1")
say("4.4", f"A and C: one step is 6 × 6 = 36, and {laps(36, N)}, so 3")
say("4.4", "A and C: one step back from 10: 10 - 3 = 7")
check((5 - 10) % N * 6 % N == 3, "A and C walk")
say("4.4", "B and C: climb from x = 2 to 3: 5 - 2 = 3; two steps back from 2: "
           "2 - 3 - 3 = -4, and -4 + 11 = 7")
check((2 - 2 * (5 - 2)) % N == 7, "B and C walk")
say("4.4", "A and B folded: A - (B - A) = 2 × A - 1 × B")
say("4.4", "A and B as a mix: secret = 2 × 10 - 2 = 18, and 18 = 1 × 11 + 7, so 7")
say("4.4", "A and C folded: A - 1/2 × (C - A) = A + 1/2 × A - 1/2 × C "
           "= 3/2 × A - 1/2 × C")
check(3 * 6 % N == 7 and (N - 6) == 5, "3/2 and -1/2 on 11")
say("4.4", f"on 11: 3/2 = 3 × 6 = 18, and {laps(18, N)}, so 7; "
           f"-1/2 = 0 - 6, and 11 - 6 = 5")
say("4.4", f"A and C as a mix: 3/2 × 10 - 1/2 × 5 = 15 - 5/2 = 25/2; "
           f"on 11: 7 × 10 + 5 × 5 = 70 + 25 = 95, and {laps(95, N)}, so 7")
say("4.4", f"B and C as a mix: 3 × 2 - 2 × 5 = 6 - 10 = -4, so 7; "
           f"on 11: 3 × 2 + 9 × 5 = 6 + 45 = 51, and {laps(51, N)}, so 7")
for xs in [(1, 2), (1, 3), (2, 3), (1, 2, 3)]:
    w = weights(xs)
    wc = weights(xs, N)
    check(sum(w) == 1, "weights add to 1")
    who = " and ".join("ABC"[x - 1] for x in xs)
    say("4.4", f"weights for {who} (x = {', '.join(map(str, xs))}): "
               f"{', '.join(frac(f) for f in w)}; add up to 1; on 11: "
               f"{', '.join(map(str, wc))}")
say("4.4", "weight recipe for A with C: 3 / (3 - 1) = 3/2; for C with A: 1 / (1 - 3) = -1/2")
say("4.4", "weight for A with B and C: 2/(2 - 1) × 3/(3 - 1) = 2 × 3/2 = 3")
say("4.4", "weight for B with A and C: 1/(1 - 2) × 3/(3 - 2) = -1 × 3 = -3")
say("4.4", "weight for C with A and B: 1/(1 - 3) × 2/(2 - 3) = -1/2 × -2 = 1")
check(recover([(1, 4), (2, 0), (3, 6)], N) == 7, "bend read back")
say("4.4", "the bend from A, B, C: 3 × 4 - 3 × 0 + 1 × 6 = 12 - 0 + 6 = 18, and 18 = 1 × 11 + 7, so 7")
check(recover([(1, 4), (2, 0)], N) == 8, "bend read as a line")
say("4.4", "the bend's (1, 4), (2, 0) read as a line: 2 × 4 - 0 = 8, not 7")

# --- 4.5 Adding still works (the friends' 997-hour clock) --------------------
lines = {"Ananya": (92, 412), "Bhuvan": (78, 655), "Chitra": (88, 506)}
H = {}
for who, (s_, m) in lines.items():
    for x in (1, 2, 3):
        v = s_ + m * x
        H[(who, x)] = v % P
        if v < P:
            say("4.5", f"{who}'s line {s_} + {m}x at x = {x}: {s_} + {m * x} = {v}")
        else:
            say("4.5", f"{who}'s line {s_} + {m}x at x = {x}: {s_} + {m * x} = {v}, "
                       f"and {laps(v, P)}, so {v % P}")
T = {}
for x, who in ((1, "Ananya"), (2, "Bhuvan"), (3, "Chitra")):
    a, b, c = H[("Ananya", x)], H[("Bhuvan", x)], H[("Chitra", x)]
    s1 = a + b
    t1 = s1 % P
    s2 = t1 + c
    T[x] = s2 % P
    first = f"{a} + {b} = {s1}" + (f", past 997, so {s1} - 997 = {t1}" if s1 >= P else "")
    second = f"{t1} + {c} = {s2}" + (f", past 997, so {s2} - 997 = {s2 % P}" if s2 >= P else "")
    say("4.5", f"{who} (x = {x}) holds {a}, {b}, {c}: {first}; then {second}")
check([T[1], T[2], T[3]] == [834, 413, 989], "totals")
slope = (412 + 655 + 506) % P
say("4.5", f"the sum's slope: 412 + 655 = 1067, so 70; 70 + 506 = {slope}")
for x in (1, 2, 3):
    v = 258 + slope * x
    say("4.5", f"258 + {slope} × {x} = {v}" + (f", and {laps(v, P)}, so {v % P}" if v >= P else ""))
    check(v % P == T[x], "sum line")
say("4.5", f"A and B: 2 × 834 = 1668, and 1668 - 413 = 1255, past 997, so 1255 - 997 = 258")
check((2 * 834 - 413) % P == 258, "A and B")
say("4.5", "average 258 / 3 = 86")
say("4.5", "A and C, walking: 989 - 834 = 155 over two steps; half of 155: "
           "(155 + 997) / 2 = 1152 / 2 = 576; 834 - 576 = 258")
check((155 + 997) // 2 == 576 and 2 * 576 % P == 155, "half of 155")
say("4.5", "B and C: 3 × 413 = 1239, 2 × 989 = 1978; 1239 - 1978 = -739, and -739 + 997 = 258")
check((3 * 413 - 2 * 989) % P == 258, "B and C")
say("4.5", "Ananya and Bhuvan together hold Chitra's (1, 594) and (2, 103): "
           "2 × 594 = 1188, 1188 - 103 = 1085, and 1085 - 997 = 88")
check((2 * 594 - 103) % P == 88, "collusion")
say("4.5", "what the answer gives away: 3 × 86 - 92 = 166 for the other two")

# --- 4.6 / 4.7 The runs on Field64 (seed 20261210) ---------------------------
F = 2**64 - 2**32 + 1
ta, tb, tc = 3321100071377955870, 6642200142755911482, 9963300214133867094
a_kept, a_from_b, a_from_c = 16548333439187698966, 12218867425214556403, 11447387345804869143
check((a_kept + a_from_b + a_from_c) % F == ta, "Ananya's total")
say("4.7", f"Ananya's total: 16548333439187698966 + 12218867425214556403 + "
           f"11447387345804869143 on Field64 = {ta}")
check((2 * ta - tb) % F == 258, "A and B on Field64")
say("4.7", f"2 × {ta} = {2 * ta:,}; minus {tb:,} = {2 * ta - tb}")
say("4.7", f"the weight for B, -1 on Field64: {F} - 1 = {F - 1}")
check(recover([(1, ta), (3, tc)], F) == 258 and recover([(2, tb), (3, tc)], F) == 258,
      "Chitra's point on the line")
say("4.7", "A and C, and B and C, also give 258: Chitra's point lies on the line")
say("4.7", "messages: 3 × 2 = 6 pieces, 3 × 2 = 6 totals: 12 messages of 14 bytes, "
           f"12 × 14 = {12 * 14} bytes")
say("4.7", "laptop dies: Chitra's 2 pieces arrive, totals 2 (A to B, B to A)")

# --- 4.8 The referee ---------------------------------------------------------
say("4.8", "1,000 splits and 3 edge cases = 1,003 splits; 3 read-backs each = "
           f"{3 * 1003:,}, checked twice: {2 * 3 * 1003:,}")
say("4.8", f"6,426 heights + 3,009 + 3,009 = {6426 + 3009 + 3009:,} answers")

# --- 4.10 Your turn: worked answers ------------------------------------------
say("4.10", "exercise 1: 5 + 4x on 11: (1, 9); 5 + 8 = 13 = 1 × 11 + 2, (2, 2); "
            "5 + 12 = 17 = 1 × 11 + 6, (3, 6)")
check([height([5, 4], x, N) for x in (1, 2, 3)] == [9, 2, 6], "exercise 1")
say("4.10", "exercise 1: 2 × 9 = 18, 18 - 2 = 16, and 16 = 1 × 11 + 5, so 5")
check(recover([(1, 9), (2, 2)], N) == 5, "exercise 1 back")
row = []
for s_ in range(N):
    m = (2 - s_) * 6 % N
    check((s_ + 2 * m) % N == 2, "exercise 2")
    row.append(f"{s_}:{m}")
say("4.10", "exercise 2, Bhuvan's (2, 2): secret:slope " + ", ".join(row))
say("4.10", f"exercise 3: any 3 of 5: {comb(5, 3)} groups of three, {comb(5, 2)} pairs")

# --- 4.11 Where the lines stop: multiplying --------------------------------
y_line = [4, 2]
xp = [height(line, x, N) for x in (1, 2, 3)]
yp = [height(y_line, x, N) for x in (1, 2, 3)]
check(xp == [10, 2, 5] and yp == [6, 8, 10], "two lines")
say("4.11", "4 + 2x on 11: 4 + 2 = 6, 4 + 4 = 8, 4 + 6 = 10")
prods = []
for x, a, b in zip((1, 2, 3), xp, yp):
    v = a * b
    prods.append(v % N)
    say("4.11", f"x = {x}: {a} × {b} = {v}" + (f", and {laps(v, N)}, so {v % N}" if v >= N else ""))
check(prods == [5, 5, 6], "products")
say("4.11", f"7 × 4 = 28, and {laps(28, N)}, so 6")
say("4.11", "A and B: 2 × 5 - 5 = 5, not 6")
say("4.11", f"A and C: 7 × 5 + 5 × 6 = 35 + 30 = 65, and {laps(65, N)}, so 10, not 6")
say("4.11", f"B and C: 3 × 5 + 9 × 6 = 15 + 54 = 69, and {laps(69, N)}, so 3, not 6")
climbs = [prods[1] - prods[0], prods[2] - prods[1]]
check(climbs == [0, 1], "climbs")
say("4.11", f"the products as heights 5, 5, 6 climb {climbs[0]}, then {climbs[1]}: not a line")
say("4.11", f"A, B and C: 3 × 5 + 8 × 5 + 1 × 6 = 15 + 40 + 6 = 61, and {laps(61, N)}, so 6")
check(recover(list(zip((1, 2), prods[:2])), N) == 5, "AB")
check(recover([(1, 5), (3, 6)], N) == 10 and recover([(2, 5), (3, 6)], N) == 3, "AC BC")
check(recover(list(zip((1, 2, 3), prods)), N) == 6, "ABC")
say("4.11", "(7 + 3x)(4 + 2x) = 28 + 14x + 12x + 6x^2 = 28 + 26x + 6x^2; "
            "on 11: 6 + 4x + 6x^2")
for x in (1, 2, 3):
    v = 6 + 4 * x + 6 * x * x
    check(v % N == prods[x - 1], "the bend")
    say("4.11", f"6 + 4 × {x} + 6 × {x * x} = {v}, and {laps(v, N)}, so {v % N}")
say("4.11", "its x^2 part: 3 × 2 = 6, the two hidden slopes multiplied")
say("4.11", "degrees: line × line = 2 (3 points); × a third line = 3 (4 points)")

# The Your turn answers (§4.10) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§4.10 ")))
    print("§4.10 Your turn: its answers print with --answers")
