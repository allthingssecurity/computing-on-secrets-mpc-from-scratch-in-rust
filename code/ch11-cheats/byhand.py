#!/usr/bin/env python3
"""Chapter 11's by-hand numbers, worked again with Python's own arithmetic
(standard library only): a second calculator, independent of huddle.

    python3 code/ch11-cheats/byhand.py

One line per worked step, labelled with its section, in the order the
chapter shows them.
"""
import sys
from fractions import Fraction

P = 11                      # the 11-hour clock
F64 = 2**64 - 2**32 + 1     # Field64's hours


def h(v, p=P):
    return v % p


def laps(v, p=P):
    """'23 = 2 × 11 + 1, so 1' for a number past the top of the clock."""
    if 0 <= v < p:
        return f"{v}"
    if v < 0:
        k = (-v + p - 1) // p
        return f"{v} + {k * p} = {v + k * p}"
    return f"{v} = {v // p} × {p} + {v % p}, so {v % p}"


# The Your turn answers (§11.12) print only with --answers, so that running
# this script while reading the chapter does not give them away.
ANSWERS = "--answers" in sys.argv[1:]


def say(sec, text):
    if sec == "11.12" and not ANSWERS:
        return
    print(f"§{sec} {text}")


# ---------------------------------------------------------------- 11.2
# Chapter 3's pieces, no stamps: Ananya's 3 and Lalit's 5, three holders.
names = ["Ananya", "Bhuvan", "Lalit"]
x = [7, 5, 2]   # pieces of 3
y = [2, 1, 2]   # pieces of 5
assert h(sum(x)) == 3 and h(sum(y)) == 5
for k in range(3):
    say("11.2", f"{names[k]} holds {x[k]} of 3 and {y[k]} of 5: "
        f"{x[k]} + {y[k]} = {laps(x[k] + y[k])}")
tot = [h(x[k] + y[k]) for k in range(3)]
say("11.2", f"read out {tot[0]} + {tot[1]} + {tot[2]} = {laps(sum(tot))}: the sum 3 + 5")
bent = [tot[0], tot[1], tot[2] + 2]
say("11.2", f"Lalit reads out {tot[2]} + 2 = {bent[2]}: {bent[0]} + {bent[1]} + {bent[2]} "
    f"= {laps(sum(bent))}")
# Chapter 5's 3 × 4 with Lalit in Chitra's seat: his d piece 5 becomes 6.
a, b, c, X, Y = 5, 2, 10, 3, 4
d, e = h(X - a), h(Y - b)
say("11.2", f"chapter 5: d pieces 1 + 3 + 5 = {laps(1 + 3 + 5)}; Lalit's 5 + 1 = 6: "
    f"1 + 3 + 6 = {laps(1 + 3 + 6)}")
for dd in (d, h(d + 1)):
    t = [c, dd * b, e * a, dd * e]
    say("11.2", f"d = {dd}: c + d × b + e × a + d × e = {t[0]} + {t[1]} + {t[2]} + {t[3]} "
        f"= {laps(sum(t))}")
say("11.2", f"the shift is y = {Y}: 1 + {Y} = {h(1 + Y)}")

# ---------------------------------------------------------------- 11.3
alpha_p = [7, 9, 10]
alpha = h(sum(alpha_p))
say("11.3", f"α pieces 7 + 9 + 10 = {laps(sum(alpha_p))}: α = {alpha}")
for v in (3, 5):
    say("11.3", f"stamp of {v}: {alpha} × {v} = {laps(alpha * v)}")
xs = [3, 1, 8]  # stamp pieces of 3 (stamp 1)
ys = [5, 3, 1]  # stamp pieces of 5 (stamp 9)
assert h(sum(xs)) == h(alpha * 3) and h(sum(ys)) == h(alpha * 5)
say("11.3", f"stamp pieces of 3: 3 + 1 + 8 = {laps(sum(xs))}; of 5: 5 + 3 + 1 = {laps(sum(ys))}")
sv = [h(x[k] + y[k]) for k in range(3)]
ss = [h(xs[k] + ys[k]) for k in range(3)]
for k in range(3):
    say("11.3", f"{names[k]}: piece {x[k]} + {y[k]} = {laps(x[k] + y[k])}, "
        f"stamp piece {xs[k]} + {ys[k]} = {laps(xs[k] + ys[k])}")
say("11.3", f"sum pieces {sv[0]} + {sv[1]} + {sv[2]} = {laps(sum(sv))}; stamp pieces "
    f"{ss[0]} + {ss[1]} + {ss[2]} = {laps(sum(ss))}")
say("11.3", f"α × 8 = 4 × 8 = {laps(alpha * 8)}: the stamp of the sum")
say("11.3", f"Lalit's fix for +2: α × 2 = {laps(alpha * 2)}")

# ---------------------------------------------------------------- 11.4
def checks(opened):
    return [ss[k] - alpha_p[k] * opened for k in range(3)]


for opened, label in ((8, "right"), (10, "Lalit's +2")):
    cs = checks(opened)
    for k in range(3):
        say("11.4", f"{label}, {names[k]}: {ss[k]} - {alpha_p[k]} × {opened} = "
            f"{ss[k]} - {alpha_p[k] * opened} = {laps(cs[k])}")
    hs = [h(v) for v in cs]
    say("11.4", f"{label}: {hs[0]} + {hs[1]} + {hs[2]} = {laps(sum(hs))}")
say("11.4", f"α × (8 - 10) = 4 × -2 = -8, and -8 + 11 = {h(-8)}")
say("11.4", f"Lalit peeks: 4 + 2 = 6, so he says 5: 6 + 5 = {laps(11)}")
row = [h(2 * al) for al in range(P)]
say("11.4", "fix Lalit needs for +2, α = 0..10: " + " ".join(map(str, row)))
for guess in range(P):
    n = sum(1 for al in range(P) if h(guess - al * 2) == 0)
    assert n == 1
say("11.4", "every guess of the fix, 0 to 10, passes for exactly 1 key of 11")
for delta in range(1, P):
    assert all(sum(1 for al in range(P) if h(g - al * delta) == 0) == 1 for g in range(P))
say("11.4", "the same for every change 1 to 10: 1 key in 11 each")
say("11.4", f"Field64: 1 in {F64:,} (2^64 = {2**64:,})")

# ---------------------------------------------------------------- 11.5
r, pad = 8, h(3 - 8)
rp = [1, 5, 2]
rs = [5, 2, 3]
assert h(sum(rp)) == r and h(sum(rs)) == h(alpha * r)
say("11.5", f"Malini's mask r = {r}: pieces 1 + 5 + 2 = {laps(sum(rp))}; stamp {alpha} × {r} = "
    f"{laps(alpha * r)}, pieces 5 + 2 + 3 = {laps(sum(rs))}")
say("11.5", f"Ananya reads out the pad 3 - {r} = -5, and -5 + 11 = {pad}")
for k in range(3):
    v = h(rp[k] + pad) if k == 0 else rp[k]
    s = rs[k] + alpha_p[k] * pad
    extra = f"{rp[k]} + {pad} = {laps(rp[k] + pad)}" if k == 0 else f"{rp[k]}"
    say("11.5", f"{names[k]}: piece {extra}; stamp piece {rs[k]} + {alpha_p[k]} × {pad} = "
        f"{rs[k]} + {alpha_p[k] * pad} = {laps(s)}")
    assert v == x[k] and h(s) == xs[k]

# ---------------------------------------------------------------- 11.6
st = {n: h(alpha * v) for n, v in (("x", 3), ("y", 4), ("a", 5), ("b", 2), ("c", 10))}
say("11.6", "stamps with α = 4: " + ", ".join(
    f"{n} {v} -> {laps(alpha * v)}" for n, v in (("x", 3), ("y", 4), ("a", 5), ("b", 2), ("c", 10))))
sd, se = h(st["x"] - st["a"]), h(st["y"] - st["b"])
say("11.6", f"stamp of d = 1 - 9 = -8, and -8 + 11 = {sd}; α × 9 = {laps(36)}")
say("11.6", f"stamp of e = 5 - 8 = -3, and -3 + 11 = {se}; α × 2 = {laps(8)}")
say("11.6", f"check d = 9: 3 - 4 × 9 = 3 - 36 = {laps(3 - 36)}")
say("11.6", f"check e = 2: 8 - 4 × 2 = 8 - 8 = {laps(0)}")
say("11.6", f"Lalit's d = 10: 3 - 4 × 10 = 3 - 40 = {laps(3 - 40)}")
zst = st["c"] + d * st["b"] + e * st["a"] + alpha * d * e
say("11.6", f"product stamp: 7 + 9 × 8 + 2 × 9 + 4 × 9 × 2 = 7 + 72 + 18 + 72 = {laps(zst)} "
    f"= α × 1")

# ---------------------------------------------------------------- 11.8
# The run with seed 20261211 (results/raw/ch11-average.txt): Malini's α and
# masks, and the pads, pieces and check pieces each friend printed.
A = 1280001909197735837
R = [14493449849612664981, 15719558488483090648, 3432638223253501706,
     10917200461663985049]
SAL = [97, 89, 88, 94]
PADS = [3953294219801919437, 2727185580931493762, 15014105846161082703,
        7529543607750599366]
for k in range(4):
    assert (SAL[k] - R[k]) % F64 == PADS[k]
say("11.8", f"pads: 97 - r = {PADS[0]}, 89 - r = {PADS[1]}, 88 - r = {PADS[2]}, "
    f"94 - r = {PADS[3]}")
say("11.8", f"pads + masks: {[(PADS[k] + R[k]) % F64 for k in range(4)]}")
SUMP = [3004922199790004181, 15887456580085104748, 9395636715831363758,
        8605472643122696323]
say("11.8", f"pieces of the sum add up to {sum(SUMP) % F64}; 97 + 89 + 88 + 94 = {sum(SAL)}; "
    f"{sum(SAL)} / 4 = {Fraction(sum(SAL), 4)}")
CH = [6925959346265429969, 5784869571856776406, 12148496700563701584,
      12034162520143260683]
say("11.8", f"right: check pieces add up to {sum(CH) % F64} "
    f"({sum(CH):,} = {sum(CH) // F64} × p)")
say("11.8", f"Lalit learns 368 - 94 = {368 - 94} for the other three, {Fraction(274, 3)} = "
    f"{274 / 3:.2f} each")
say("11.8", f"Lalit's +5: {SUMP[3]} + 5 = {SUMP[3] + 5}; opened {(sum(SUMP) + 5) % F64}")
CHB = [8708130153401426993, 16713314104470432740, 11224033740550106584,
       12294744663833107461]
say("11.8", f"bent: check pieces add up to {sum(CHB) % F64}")
say("11.8", f"-5 × α on Field64 = p - {5 * A} = {(-5 * A) % F64}")
assert sum(CHB) % F64 == (-5 * A) % F64

# ---------------------------------------------------------------- 11.9
say("11.9", "chapter 3, four friends: 4 × (3 pieces + 3 totals) = 24 messages, "
    f"24 × 14 = {24 * 14} bytes, 2 rounds")
per = 3 * (13 + 13 + 37 + 29)
say("11.9", f"stamped, per friend: 3 × (13 + 13 + 37 + 29) = 3 × {13 + 13 + 37 + 29} = {per}; "
    f"four friends: 4 × {per} = {4 * per} bytes, 4 × 12 = 48 messages, 4 rounds")
say("11.9", f"Malini: 8 + 4 × 16 + 8 = {8 + 64 + 8} bytes each, + 5 = 85, + 6 of hello = 91; "
    f"4 × 91 = {4 * 91}")
say("11.9", f"the same plain sum on mac's connections: 4 × 3 × (13 + 13) = {4 * 3 * 26}")
say("11.9", f"{4 * per} / 336 = {4 * per / 336:.2f}; {4 * per} / 312 = {4 * per / 312:.2f}; "
    f"with Malini {4 * per} + 364 = {4 * per + 364} bytes")
say("11.9", "at 50 ms a round: 2 × 50 = 100 ms; 4 × 50 = 200 ms")

# ---------------------------------------------------------------- 11.10
pts = {x_: h(7 + 3 * x_) for x_ in (1, 2, 3, 4)}
say("11.10", "7 + 3x at x = 1, 2, 3, 4: " + ", ".join(f"({k}, {v})" for k, v in pts.items()))
say("11.10", "Lalit (x = 4) says 9 instead of 8")
say("11.10", f"through (1, 10) and (2, 2): slope 2 - 10 = -8, -8 + 11 = 3; at x = 3: "
    f"7 + 9 = {laps(16)}; at x = 4: 7 + 12 = {laps(19)}")
say("11.10", f"through (3, 5) and Lalit's (4, 9): slope 9 - 5 = 4; wall 5 - 3 × 4 = -7, "
    f"-7 + 11 = {h(-7)}; at x = 1: 4 + 4 = 8, not 10")

# ---------------------------------------------------------------- 11.11
for k in range(2, 11):
    say("11.11", f"{k} copies, keep 1, open {k - 1}: a bent copy survives 1 in {k}, "
        f"caught {k - 1} in {k}")
say("11.11", "two bent of four: one kept, three opened: caught every time")
say("11.11", f"shelat and Shen: about 3.12 × 40 = {3.12 * 40:.1f} copies for 1 in 2^40 "
    f"= 1 in {2**40:,}; 0.6 × 125 = {0.6 * 125:.0f} checked")
say("11.11", "the run: 4 copies, 245 of 1000 survived (expected 250); "
    "10 copies, 85 of 1000 (expected 100)")
sd4 = (1000 * Fraction(1, 4) * Fraction(3, 4)) ** 0.5
sd10 = (1000 * Fraction(1, 10) * Fraction(9, 10)) ** 0.5
say("11.11", f"spread of a count of 1000 at 1/4: about {float(sd4):.1f}; at 1/10: {float(sd10):.1f}")

# ---------------------------------------------------------------- 11.12
k7, v6, s9 = [2, 1, 4], [1, 2, 3], [3, 5, 1]
say("11.12", f"ex 1: α 2 + 1 + 4 = {sum(k7)}; sum 1 + 2 + 3 = {sum(v6)}; 7 × 6 = "
    f"{laps(42)}; stamp 3 + 5 + 1 = {sum(s9)}")
op = 1 + 2 + 6
cs = [s9[k] - k7[k] * op for k in range(3)]
say("11.12", f"ex 1: Lalit says 3 + 3 = 6; opened 1 + 2 + 6 = {op}; checks "
    + ", ".join(laps(c_) for c_ in cs))
say("11.12", f"ex 1: 7 + 7 + 9 = {laps(23)}; 7 × (6 - 9) = -21, -21 + 22 = {h(-21)}; "
    f"fix 7 × 3 = {laps(21)}")
say("11.12", f"ex 2: 1 bent of 4, keep 1: survives {Fraction(1, 4)}, caught {Fraction(3, 4)}")
kept_both = sum(1 for keep in range(4) if {0, 1} <= {keep})
say("11.12", f"ex 2: 2 bent of 4 (copies 0 and 1): of the 4 choices of the kept copy, "
    f"{kept_both} keeps both bent ones: survives 0")
if not ANSWERS:
    print("§11.12 Your turn: its answers print with --answers")

# ---------------------------------------------------------------- 11.13
say("11.13", f"a crore is a hundred lakh: 100 × 1,00,000 = 1,00,00,000 "
    f"({100 * 100000:,}); in thousands, {100 * 100000 // 1000:,}")
lie = 97 + 89 + 88 + 10000
say("11.13", f"97 + 89 + 88 + 10,000 = {lie:,}; / 4 = {Fraction(lie, 4)} = {lie / 4}")
say("11.13", f"three yes votes and Lalit's 1,000,000: 1 + 1 + 1 + 1,000,000 = {3 + 1000000:,}")
