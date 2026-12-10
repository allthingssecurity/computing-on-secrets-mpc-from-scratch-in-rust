#!/usr/bin/env python3
"""Chapter 5 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. "on 11" means "on the 11-hour clock".

It also redoes the seeded Field64 run of section 5.8 from the numbers that
run printed, with nothing from huddle: every sum and product again.

    python3 ch05-triples/byhand.py              (from the code folder)
    python3 ch05-triples/byhand.py --answers    (adds the §5.11 Your turn answers)
    python3 ch05-triples/byhand.py | grep -F '§5.4'
"""
import sys
from itertools import product

out = []
N = 11


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def laps(x, n=N):
    """'56 = 5 × 11 + 1': x written as whole laps of n plus what is left."""
    return f"{x} = {x // n} × {n} + {x % n}"


def on11(x):
    """'56 = 5 × 11 + 1, so 1', or '9' when no lap is taken."""
    return f"{laps(x)}, so {x % N}" if x >= N else str(x)


def sub11(a, b):
    """'9 - 8 = 1', or '1 - 9 = -8, and -8 + 11 = 3'."""
    v = a - b
    return f"{a} - {b} = {v}" if v >= 0 else f"{a} - {b} = {v}, and {v} + 11 = {v % N}"


# --- 5.1 The wall: multiplying pieces, each friend her own -------------------
xs1, ys1 = [4, 9, 10], [7, 2, 3]  # 1 and 1 in pieces, A, B, C
check(sum(xs1) % N == 1 and sum(ys1) % N == 1, "pieces of 1")
say("5.1", f"Ananya's yes, 1, in pieces: 4 + 9 + 10 = 23, and {on11(23)}")
say("5.1", f"Bhuvan's yes, 1, in pieces: 7 + 2 + 3 = 12, and {on11(12)}")
own = []
for who, a, b in zip(("Ananya, her", "Bhuvan, his", "Chitra, her"), xs1, ys1):
    own.append(a * b)
    say("5.1", f"{who} two pieces: {a} × {b} = {a * b}, and {on11(a * b)}")
s = sum(v % N for v in own)
say("5.1", f"the three products added: 6 + 7 + 8 = {s}, and {on11(s)}; not 1")
check(s % N == 10, "wrong product")
diag = sum(own)
offd = sum(xs1[i] * ys1[j] for i in range(3) for j in range(3) if i != j)
say("5.1", f"the nine tiles of (4 + 9 + 10) × (7 + 2 + 3): diagonal 28 + 18 + 30 = {diag}")
say("5.1", "the six others: 4 × 2 = 8, 4 × 3 = 12, 9 × 7 = 63, 9 × 3 = 27, 10 × 7 = 70, 10 × 2 = 20")
say("5.1", f"the six added: {offd}; all nine: {diag} + {offd} = {diag + offd} = 23 × 12, and {on11(diag + offd)}")
check(23 * 12 == diag + offd and (diag + offd) % N == 1, "nine tiles")

# --- 5.2 The school rectangle ----------------------------------------------
tiles = [10 * 10, 10 * 4, 3 * 10, 3 * 4]
say("5.2", f"13 × 14 as (10 + 3) × (10 + 4): 10 × 10 = 100, 10 × 4 = 40, 3 × 10 = 30, 3 × 4 = 12")
say("5.2", f"100 + 40 + 30 + 12 = {sum(tiles)}; and 13 × 14 = {13 * 14}")
check(sum(tiles) == 13 * 14 == 182, "school rectangle")
tiles2 = [10 * 9, 10 * 5, 3 * 9, 3 * 5]
say("5.2", f"cut 14 as 9 + 5: 10 × 9 = 90, 10 × 5 = 50, 3 × 9 = 27, 3 × 5 = 15; 90 + 50 + 27 + 15 = {sum(tiles2)}")
check(sum(tiles2) == 182, "another cut")

# --- 5.3 Beaver's rectangle, whole numbers ----------------------------------
x, y, a, b = 3, 4, 5, 2
c = a * b % N
d, e = (x - a) % N, (y - b) % N
say("5.3", f"Malini's masks a = {a}, b = {b}; c = a × b = {a * b}")
say("5.3", f"d = x - a = {sub11(x, a)}; e = y - b = {sub11(y, b)}")
say("5.3", f"x = d + a: 9 + 5 = 14, and {on11(14)}; y = e + b: 2 + 2 = 4")
T = [d * e, d * b, e * a, c]
say("5.3", f"tiles: d × e = 9 × 2 = {d * e}; d × b = 9 × 2 = {d * b}; e × a = 2 × 5 = {e * a}; a × b = c = {c}")
say("5.3", f"18 + 18 + 10 + 10 = {sum(T)}, and {on11(sum(T))}")
say("5.3", f"check: 3 × 4 = 12, and {on11(12)}; and 14 × 4 = {14 * 4} on ordinary paper")
check(sum(T) % N == x * y % N == 1, "Beaver whole")
# d times a public number, piece by piece (b's pieces from section 5.4)
bp = [9, 1, 3]
prods = [d * v for v in bp]
say("5.3", f"d × b's pieces 9, 1, 3: 9 × 9 = {prods[0]}, 9 × 1 = {prods[1]}, 9 × 3 = {prods[2]}; "
    f"{prods[0]} + {prods[1]} + {prods[2]} = {sum(prods)}, and {on11(sum(prods))}")
say("5.3", f"d × b whole: 9 × 2 = {d * b}, and {on11(d * b)}: the same")
check(sum(prods) % N == d * b % N == 7, "public times pieces")

# Chitra's question: every d equally likely, whatever x is
row = [(3 - a_) % N for a_ in range(N)]
say("5.3", f"x = 3, the eleven masks a = 0..10 give d = {', '.join(map(str, row))}")
say("5.3", f"mask 4: d = {sub11(3, 4)}")
check(sorted(row) == list(range(N)), "d covers every hour")
check((0 - 2) % N == 9, "d = 9 fits x = 0")
say("5.3", "d = 9 fits x = 3 with a = 5, and x = 0 with a = 2: 0 - 2 = -2, and -2 + 11 = 9")
for x_ in range(N):
    seen = sorted(((x_ - a_) % N) for a_ in range(N))
    check(seen == list(range(N)), "every x")
pairs = {}
for x_, y_ in product(range(N), repeat=2):
    cnt = {}
    for a_, b_ in product(range(N), repeat=2):
        k = ((x_ - a_) % N, (y_ - b_) % N)
        cnt[k] = cnt.get(k, 0) + 1
    check(len(cnt) == 121 and set(cnt.values()) == {1}, "pairs")
say("5.3", "for every x and y on 11: the 121 mask pairs open each (d, e) exactly once")

# --- 5.4 By hand, in pieces (the run with --clock 11 --seed 350) -------------
X = {"A": 9, "B": 10, "C": 6}
Y = {"A": 1, "B": 7, "C": 7}
A = {"A": 8, "B": 7, "C": 1}
B = {"A": 9, "B": 1, "C": 3}
C = {"A": 8, "B": 9, "C": 4}
for name, P_, whole in (("x", X, 3), ("y", Y, 4), ("a", A, 5), ("b", B, 2), ("c", C, 10)):
    v = sum(P_.values())
    say("5.4", f"{name} in pieces: {P_['A']} + {P_['B']} + {P_['C']} = {v}, and {on11(v)}")
    check(v % N == whole, name)
Dp, Ep = {}, {}
for k in "ABC":
    Dp[k] = (X[k] - A[k]) % N
    Ep[k] = (Y[k] - B[k]) % N
    say("5.4", f"{k}: d piece {sub11(X[k], A[k])}; e piece {sub11(Y[k], B[k])}")
sd, se = sum(Dp.values()), sum(Ep.values())
say("5.4", f"d opened: {Dp['A']} + {Dp['B']} + {Dp['C']} = {sd}" + ("" if sd < N else f", and {on11(sd)}"))
say("5.4", f"e opened: {Ep['A']} + {Ep['B']} + {Ep['C']} = {se}, and {on11(se)}")
check(sd % N == 9 and se % N == 2, "opened")
Z = {}
zA = C["A"] + d * B["A"] + e * A["A"] + d * e
say("5.4", f"A: c + d × b + e × a + d × e = 8 + 9 × 9 + 2 × 8 + 9 × 2 = 8 + 81 + 16 + 18 = {zA}, and {on11(zA)}")
zB = C["B"] + d * B["B"] + e * A["B"]
say("5.4", f"B: c + d × b + e × a = 9 + 9 × 1 + 2 × 7 = 9 + 9 + 14 = {zB}, and {on11(zB)}")
zC = C["C"] + d * B["C"] + e * A["C"]
say("5.4", f"C: c + d × b + e × a = 4 + 9 × 3 + 2 × 1 = 4 + 27 + 2 = {zC}, and {on11(zC)}")
Z = [zA % N, zB % N, zC % N]
check(Z == [2, 10, 0], "product pieces")
say("5.4", f"read out 2, 10 and 0: 2 + 10 + 0 = 12, and {on11(12)}: 3 × 4")
check(sum(Z) % N == 1, "product")

# --- 5.5 One triple, one use -----------------------------------------------
d1, d2 = (3 - 5) % N, (7 - 5) % N
say("5.5", f"mask a = 5 for 3: d = {sub11(3, 5)}; for 7: d = {sub11(7, 5)}")
say("5.5", f"Chitra: {d1} - {d2} = {d1 - d2}; and 3 - 7 = -4, and -4 + 11 = 7")
check((d1 - d2) % N == (3 - 7) % N == 7, "reuse")
say("5.5", "knowing 3, she gets the other: 3 - 7 = -4, and -4 + 11 = 7")
for ans1, ans2 in product((0, 1), repeat=2):
    for a_ in range(N):
        check(((ans1 - a_) - (ans2 - a_)) % N == (ans1 - ans2) % N, "yes/no reuse")
say("5.5", "yes and no with one mask: the same d means the same answer (difference 0)")

# --- 5.6 / 5.8 Counting messages and bytes ----------------------------------
malini = 3 * 3
inputs = 2 * 2
de = 3 * 2 * 2
prod = 3 * 2
night = inputs + de + prod
say("5.6", "Malini told d and e: x = d + a = 9 + 5 = 14, and 14 = 1 × 11 + 3, so 3; y = e + b = 2 + 2 = 4")
say("5.6", f"Malini: 3 pieces to each of 3 friends = {malini} messages, the day before")
say("5.8", f"the night: inputs 2 × 2 = {inputs}, d and e 3 × 2 × 2 = {de}, product pieces 3 × 2 = {prod}")
say("5.8", f"the night: {inputs} + {de} + {prod} = {night} messages in 3 rounds; with Malini's, {night + malini}")
say("5.8", f"bytes: {night + malini} × 14 = {(night + malini) * 14}; Malini's {malini} × 14 = {malini * 14}, the night's {night} × 14 = {night * 14}")

# --- 5.8 The Field64 run, again (from what `huddle triples yes yes --seed
# 20261210` printed; nothing taken from huddle's code) ------------------------
p = 2**64 - 2**32 + 1
fa, fb = 12676541181996909684, 7850112793793514625
fc = 2521986494709732735
pa = [6678593452372236451, 13098210300646189333, 11346481498393068221]
pb = [11090508447861068517, 8562284107956021049, 6644064307391009380]
pc = [9471834649813954057, 15270750856225062438, 14672889127499884882]
px = [13019734774948203199, 16548333439187698874, 7325419924693266570]
py = [12218867425214556325, 9172891983162740907, 15501728730451871411]
pd = [6341141322575966748, 3450123138541509541, 14425682495714782670]
pe = [1128358977353487808, 610607875206719858, 8857664423060862031]
fd, fe = 5770202887417674638, 10596631275621069697
pz = [15935581584165182885, 13253758387388684330, 7704148167275301428]
check(fa * fb % p == fc, "c = a · b")
for name, ps, whole in (("a", pa, fa), ("b", pb, fb), ("c", pc, fc), ("x", px, 1), ("y", py, 1)):
    check(sum(ps) % p == whole, f"Field64 {name}")
check([(px[k] - pa[k]) % p for k in range(3)] == pd, "d pieces")
check([(py[k] - pb[k]) % p for k in range(3)] == pe, "e pieces")
check(sum(pd) % p == fd == (1 - fa) % p, "d")
check(sum(pe) % p == fe == (1 - fb) % p, "e")
zz = [(pc[k] + fd * pb[k] + fe * pa[k] + (fd * fe if k == 0 else 0)) % p for k in range(3)]
check(zz == pz, "product pieces")
check(sum(pz) % p == 1, "x · y")
say("5.8", "Field64 run: Malini's c = a · b checked; her pieces add up to a, b and c")
say("5.8", "Field64 run: x pieces add up to 1, y pieces to 1; every d and e piece checked")
say("5.8", f"Field64 run: d = 1 - a = {fd}; e = 1 - b = {fe}")
say("5.8", "Field64 run: the three x · y pieces checked; they add up to 1")
say("5.8", f"Ananya's piece and Bhuvan's: {pz[0]} + {pz[1]} = {pz[0] + pz[1]}")
say("5.8", f"then + {pz[2]} = {sum(pz)} = {sum(pz) // p} × p + {sum(pz) % p}")

# --- 5.9 For the curious: Shamir pieces (chapter 4's bend) ------------------------
check((3 * 5 + 8 * 5 + 1 * 6) % N == 6, "bend weights")
say("5.9", "chapter 4's products 5, 5, 6 with weights 3, 8, 1: 15 + 40 + 6 = 61, and 61 = 5 × 11 + 6, so 6")

# --- 5.10 Real use: nothing to compute (numbers quoted from the paper)

# --- 5.11 Your turn ----------------------------------------------------------
a3, b3, c3 = 8, 3, 8 * 3 % N
say("5.11", f"exercise 1: a = 8, b = 3: 8 × 3 = 24, and {on11(24)}; c = {c3}")
d3, e3 = (5 - a3) % N, (7 - b3) % N
say("5.11", f"exercise 1: d = {sub11(5, 8)}; e = {sub11(7, 3)}")
t3 = [d3 * e3, d3 * b3, e3 * a3, c3]
say("5.11", f"exercise 1: tiles 8 × 4 = {t3[0]}, 8 × 3 = {t3[1]}, 4 × 8 = {t3[2]}, c = {t3[3]}")
say("5.11", f"exercise 1: 32 + 24 + 32 + 2 = {sum(t3)}, and {on11(sum(t3))}; 5 × 7 = 35, and {on11(35)}")
check(sum(t3) % N == 35 % N == 2, "exercise 1")
m1, m2 = (4 - 6) % N, (9 - 6) % N
say("5.11", f"exercise 2: mask 6: Monday d = {sub11(4, 6)}; Tuesday d = {sub11(9, 6)}")
say("5.11", f"exercise 2: {m1} - {m2} = {m1 - m2}; and 4 - 9 = -5, and -5 + 11 = 6")
check((m1 - m2) % N == (4 - 9) % N == 6, "exercise 2")
bon = [92 * 10, 78 * 12, 88 * 8]
say("5.11", f"exercise 3: 92 × 10 = {bon[0]}, 78 × 12 = {bon[1]}, 88 × 8 = {bon[2]}; sum {sum(bon)}")
check(sum(bon) == 2560, "exercise 3")

# --- 5.12 Malini in the middle -------------------------------------------------
say("5.12", f"on 11, Malini adds her mask back: d + a = 9 + 5 = 14, and {on11(14)}")
say("5.12", f"Malini + d: a + d = {fa} + {fd} = {fa + fd} = p + 1, so 1, Ananya's x")
check((fa + fd) % p == 1 and fa + fd == p + 1, "Malini's leak")

# The Your turn answers (§5.11) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§5.11 ")))
    print("§5.11 Your turn: its answers print with --answers")
