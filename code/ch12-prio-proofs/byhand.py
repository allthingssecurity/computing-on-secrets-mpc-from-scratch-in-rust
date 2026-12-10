#!/usr/bin/env python3
"""Chapter 12 by hand: every number the chapter works with a pencil (and
the arithmetic it does on measured sizes and times), recomputed with the
standard library. One line per step, labelled with its section, in the
order the chapter shows them. The exercises' answers (§12.13) print only
with --answers."""

import math
import sys

ANSWERS = "--answers" in sys.argv[1:]
P = 11  # the 11-hour clock
HALF = 6  # 2 × 6 = 12 = 1 on the 11-hour clock
F64 = 2**64 - 2**32 + 1  # Field64's p


def say(sec, text):
    if sec == "12.13" and not ANSWERS:
        return
    print(f"§{sec} {text}")


def mod_step(v, p=P):
    """'v = k × p + r, so r', or just v when it is already on the clock."""
    if 0 <= v < p:
        return f"{v}"
    if v < 0:
        return f"{v} + {(-v + p - 1) // p * p} = {v % p}"
    return f"{v} = {v // p} × {p} + {v % p}, so {v % p}"


def line(at1, at_m1):
    """The line through (1, at1) and (-1, at_m1): its wall (height at 0) is
    the average of the two heights, its slope half their difference."""
    return [(at1 + at_m1) * HALF % P, (at1 - at_m1) * HALF % P]


def times(a, b):
    out = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            out[i + j] = (out[i + j] + x * y) % P
    return out


def at(c, z, p=P):
    return sum(ci * pow(z, i, p) for i, ci in enumerate(c)) % p


def show(c):
    """6 + 7z + 2z^2."""
    terms = []
    for i, ci in enumerate(c):
        c = "" if ci == 1 else f"{ci}"
        terms.append(f"{ci}" if i == 0 else f"{c}z" if i == 1 else f"{c}z^{i}")
    return " + ".join(terms)


# 12.1: the plain count, with Lalit's million.
votes = {"Ananya": 1, "Bhuvan": 1, "Chitra": 0, "Dev": 1, "Esha": 1}
plain = sum(votes.values())
say("12.1", f"1 + 1 + 0 + 1 + 1 = {plain} yes from five; with Lalit's "
    f"1,000,000: {plain + 1_000_000:,}")
say("12.1", f"{plain + 1_000_000:,} is far below Field64's p = {F64:,}: "
    "the clock does not even wrap")

# 12.2: a number times itself; only 0 and 1 stay the same.
for n in (0, 1, 2, 3, 1_000_000):
    say("12.2", f"{n:,} × {n:,} = {n * n:,}: {'the same' if n * n == n else 'changed'}")

# 12.2: the rule's table on the 11-hour clock.
say("12.2", "x × (x - 1) on the 11-hour clock")
for x in range(P):
    v = x * ((x - 1) % P)
    say("12.2", f"  x = {x:>2}: {x} × {(x - 1) % P} = {mod_step(v)}")
say("12.2", f"zeros only at x = {[x for x in range(P) if x * (x - 1) % P == 0]}")
say("12.2", f"Lalit's 1,000,000 on Field64: 1,000,000 × 999,999 = "
    f"{1_000_000 * 999_999:,}, not 0")

# 12.3: the first try, with Malini's triples.
say("12.3", "one triple per vote: 6 votes, 6 triples, 2 rounds of opening")

# 12.5: Ananya's 1 with seeds 3 and 5, on the 11-hour clock.
x, s0, s1 = 1, 3, 5
u, w = line(s0, x), line(s1, x)
say("12.5", f"u through (1, {s0}) and (-1, {x}): wall ({s0} + {x}) / 2 = "
    f"{u[0]}, slope ({s0} - {x}) / 2 = {u[1]}: u = {show(u)}")
say("12.5", f"w through (1, {s1}) and (-1, {x}): wall ({s1} + {x}) / 2 = "
    f"{w[0]}, slope ({s1} - {x}) / 2 = {w[1]}: w = {show(w)}")
raw = [u[0] * w[0], u[0] * w[1] + u[1] * w[0], u[1] * w[1]]
g = times(u, w)
say("12.5", f"g = ({show(u)})({show(w)}) = {raw[0]} + {raw[1]}z + "
    f"{raw[2]}z^2 = {show(g)}")
say("12.5", f"the proof: seeds {s0}, {s1}; bend {g[0]}, {g[1]}, {g[2]}")
gm = at(g, P - 1)
say("12.5", f"g(-1) = {g[0]} - {g[1]} + {g[2]} = {mod_step(g[0] - g[1] + g[2])}"
    f"; check g(-1) - x = {gm} - {x} = {(gm - x) % P}")
t = 3
ut, wt, gt = at(u, t), at(w, t), at(g, t)
say("12.5", f"at the spot {t}: u({t}) = {u[0]} + {t} = {ut}, w({t}) = {w[0]} + "
    f"{w[1] * t} = {wt}, u × w = {ut} × {wt} = {mod_step(ut * wt)}")
say("12.5", f"g({t}) = {g[0]} + {g[1] * t} + {g[2] * t * t} = "
    f"{mod_step(g[0] + g[1] * t + g[2] * t * t)}: equal, valid")
say("12.5", f"opened: check 0, u({t}) {ut}, w({t}) {wt}, g({t}) {gt}")

# 12.5: Lalit's 5 with the recipe's proof, seeds 3 and 9.
x, s0, s1 = 5, 3, 9
lu, lw = line(s0, x), line(s1, x)
lg = times(lu, lw)
say("12.5", f"Lalit's 5: u = {show(lu)}, w = {show(lw)}")
raw = [lu[0] * lw[0], lu[0] * lw[1] + lu[1] * lw[0], lu[1] * lw[1]]
say("12.5", f"the four tiles: {lu[0] * lw[0]}, {lu[0] * lw[1]}z, {lu[1] * lw[0]}z, "
    f"{lu[1] * lw[1]}z^2; {lu[0] * lw[1]} + {lu[1] * lw[0]} = {raw[1]}")
say("12.5", f"g = ({show(lu)})({show(lw)}) = {raw[0]} + {raw[1]}z + "
    f"{raw[2]}z^2 = {show(lg)}")
lgm = at(lg, P - 1)
say("12.5", f"g(-1) = {lg[0]} - {lg[1]} + {lg[2]} = {mod_step(lg[0] - lg[1] + lg[2])}"
    f" (5 × 5 = 25 = 2 × 11 + 3, so 3)")
say("12.5", f"check g(-1) - x = {lgm} - 5 = {(lgm - 5) % P}, not 0: "
    f"5 × 4 = 20 = 9 on the clock")

# 12.6: Lalit's forged bend, lucky at 4 and 6.
a, b = 4, 6
d = times([(-a) % P, 1], [(-b) % P, 1])
say("12.6", f"(z - {a})(z - {b}) = z^2 - {a + b}z + {a * b} = {show(d)} on the clock")
dm = at(d, P - 1)
need = (x - lgm) % P
k = need * pow(dm, -1, P) % P
say("12.6", f"at -1 it is {d[0]} - {d[1]} + {d[2]} = {dm}; Lalit needs g(-1) to move "
    f"from {lgm} to 5, by {need}: k = {need} / {dm} = {k}")
fg = [(lg[i] + k * d[i]) % P for i in range(3)]
say("12.6", f"forged bend = {show(lg)} + {k} × ({show(d)}) = {show(fg)}; "
    f"at -1: {fg[0]} - {fg[1]} + {fg[2]} = {mod_step(fg[0] - fg[1] + fg[2])}, "
    f"check {at(fg, P - 1)} - 5 = 0")
allowed = [z for z in range(P) if z not in (1, P - 1)]
say("12.6", "spot | u(t) w(t) | u × w | forged g(t) | passes?")
passes = []
for z in allowed:
    uz, wz = at(lu, z), at(lw, z)
    ok = uz * wz % P == at(fg, z)
    passes.append(ok)
    say("12.6", f"  {z:>2} | {uz:>2} {wz:>2} | {uz * wz % P:>2} | {at(fg, z):>2} | "
        f"{'yes' if ok else 'no'}")
for z in (1, P - 1):
    say("12.6", f"  (the client's spot {z}: u × w = {at(lu, z) * at(lw, z) % P}, "
        f"forged g = {at(fg, z)}: drawn in figure 12.4, never picked)")
for z in (3, 4):
    uz, wz = at(lu, z), at(lw, z)
    say("12.6", f"by hand at {z}: u = {lu[0]} + {lu[1]} × {z} = "
        f"{mod_step(lu[0] + lu[1] * z)}; w = {lw[0]} + {lw[1]} × {z} = "
        f"{mod_step(lw[0] + lw[1] * z)}; true bend {uz} × {wz} = "
        f"{mod_step(uz * wz)}; Lalit's {fg[0]} + {fg[1]} × {z} + {fg[2]} × "
        f"{z * z} = {mod_step(fg[0] + fg[1] * z + fg[2] * z * z)}")
say("12.6", f"passes at {sum(passes)} of {len(allowed)} spots: "
    f"{[z for z, o in zip(allowed, passes) if o]}")
for p, name in ((11, "11"), (13, "13"), (101, "101"), (F64, "Field64")):
    say("12.6", f"clock {name}: Lalit's best {2} spots of {p - 2}: chance "
        f"{2 / (p - 2):.3g}")
say("12.6", f"Field64: 2 / (p - 2) = 1 in {(F64 - 2) // 2:,}")
for p, name in ((11, "11"), (13, "13"), (101, "101")):
    say("12.6", f"clock {name}: 2 in {p - 2} is 1 in {(p - 2) / 2:g}")
YEAR = 365.25 * 24 * 3600
tries = 10**9 * YEAR
say("12.6", f"a forged vote every second for a billion years: {tries:.3g} tries, "
    f"expected lucky ones {tries * 2 / (F64 - 2):.4f}, chance of any "
    f"{-math.expm1(-tries * 2 / (F64 - 2)):.4f}: almost certainly none")

# 12.7: the same check on pieces.
pieces = {"x": (4, 8), "s0": (6, 8), "s1": (2, 3),
          "g0": (9, 8), "g1": (1, 6), "g2": (10, 3)}
for k_, (pa, pc) in pieces.items():
    say("12.7", f"{k_}: {pa} + {pc} = {mod_step(pa + pc)}")
wl, wr = (t + 1) * HALF % P, (t - 1) * (P - HALF) % P
say("12.7", f"u at 3: twice the height at 1, minus the height at -1: 2 × 3 - 1 = 5; "
    f"2 × 3 + 10 × 1 = 16 = 1 × 11 + 5, so 5")
say("12.7", f"weights at {t}: for the spot 1, ({t} + 1) / 2 = {wl}; for -1, "
    f"({t} - 1) / -2 = {wr}")
opened = [0, 0, 0, 0]
for who, i in (("A", 0), ("C", 1)):
    xs, ss0, ss1 = pieces["x"][i], pieces["s0"][i], pieces["s1"][i]
    gg = [pieces["g0"][i], pieces["g1"][i], pieces["g2"][i]]
    v = (at(gg, P - 1) - xs) % P
    us = (wl * ss0 + wr * xs) % P
    ws = (wl * ss1 + wr * xs) % P
    gs = at(gg, t)
    say("12.7", f"{who}: check {gg[0]} - {gg[1]} + {gg[2]} - {xs} = "
        f"{mod_step(gg[0] - gg[1] + gg[2] - xs)}")
    say("12.7", f"{who}: u {wl} × {ss0} + {wr} × {xs} = {mod_step(wl * ss0 + wr * xs)}; "
        f"w {wl} × {ss1} + {wr} × {xs} = {mod_step(wl * ss1 + wr * xs)}")
    say("12.7", f"{who}: g({t}) {gg[0]} + {gg[1]} × {t} + {gg[2]} × {t * t} = "
        f"{mod_step(gg[0] + gg[1] * t + gg[2] * t * t)}")
    say("12.7", f"{who} sends {v}, {us}, {ws}, {gs}")
    opened = [(o + n) % P for o, n in zip(opened, (v, us, ws, gs))]
say("12.7", f"added: {opened}; {opened[1]} × {opened[2]} = "
    f"{mod_step(opened[1] * opened[2])} = g(t)")

# 12.8: why sums need random weights.
c2, c5 = 2 * 1 % P, 5 * 4 % P
say("12.8", f"bits 2 and 5: 2 × 1 = {c2}, 5 × 4 = 20 = {c5}; {c2} + {c5} = "
    f"{mod_step(c2 + c5)}: a plain sum of the checks passes")
say("12.8", f"weights 1 and 2: {c2} + 2 × {c5} = {mod_step(c2 + 2 * c5)}, not 0")
say("12.8", "13 as bits, lowest first: 13 = 1 + 0 × 2 + 1 × 4 + 1 × 8: 1, 0, 1, 1")
say("12.8", "99 in four 'bits': 1 + 1 × 2 + 0 × 4 + 12 × 8 = "
    f"{1 + 2 + 0 + 12 * 8}; the top one: 12 × 11 = {12 * 11}, not 0")
say("12.8", "Lalit's boxes 0, 0, 1, 1: each e × (e - 1) is 0; 0 + 0 + 1 + 1 = 2, "
    "and 2 - 1 = 1, not 0")
say("12.8", "Lalit's boxes 2, 10, 0, 0 on the 11-hour clock: 2 + 10 = 12 = 1, "
    "but 2 × 1 = 2, not 0")

# 12.9: proof lengths: arity + 2(n - 1) + 1 numbers, n = next power of 2
# above the calls.
def proof_len(arity, calls):
    n = 1
    while n < calls + 1:
        n *= 2
    return arity + 2 * (n - 1) + 1, n


for name, arity, calls, meas in (("count", 2, 1, 1), ("sum, 4 bits", 1, 4, 4),
                                 ("sum, 8 bits", 1, 8, 8),
                                 ("histogram, 4", 1, 4, 4),
                                 ("histogram, 10", 1, 10, 10)):
    pl, n = proof_len(arity, calls)
    say("12.9", f"{name}: {calls} calls, {n} spots, proof {arity} + 2 × "
        f"{n - 1} + 1 = {pl} numbers = {pl * 8} B; with the {meas} number"
        f"{'s' if meas > 1 else ''}: {(pl + meas) * 8} B per server, "
        f"{2 * (pl + meas) * 8} B both")

# 12.10: what the runs cost.
say("12.10", f"a plain count: 8 B per server; with the proof 48 B: "
    f"{48 // 8} times as many")
say("12.10", "six phones × 54 B (48 B, 1 B for who, 5 B of length and tag) = "
    f"{6 * 54} B at each server")
say("12.10", f"round 1: 6 random numbers × 8 B = 48 B; round 2: 6 × 4 × 8 = "
    f"{6 * 4 * 8} B; round 3: 8 B; with 5 B per message: "
    f"{48 + 192 + 8 + 3 * 5} B (Chitra's server: + 6 B of hello = "
    f"{48 + 192 + 8 + 3 * 5 + 6} B)")
say("12.10", f"sum, 4 bits: 6 phones × (160 + 6) = {6 * 166} B at each server")

# 12.11: the referee's counts and the trials' expectations.
say("12.11", f"7 kinds × 1,000 reports: {7000} lines; prove for valid and "
    f"invalid: {6000}; query twice per line: {14000}; decide: {7000}; "
    f"all: {6000 + 14000 + 7000:,}")
say("12.11", f"valid votes: 2 × 121 seed pairs × 9 spots = {2 * 121 * 9:,}")
say("12.11", f"invalid votes 2 to 10: 9 × 121 × 9 = {9 * 121 * 9:,}")
say("12.11", f"forged: 900 × 2/9 = {900 * 2 / 9:.0f} per vote; 8,100 × 2/9 = "
    f"{8100 * 2 / 9:.0f} in all")
sd = (8100 * (2 / 9) * (7 / 9)) ** 0.5
say("12.11", f"spread for 8,100 tries: sqrt(8,100 × 2/9 × 7/9) = {sd:.0f}; "
    f"1,866 is {(1866 - 1800) / sd:.1f} of those above 1,800")
say("12.11", f"u(t) counts: 11 × 900 = {11 * 900:,} reports, about "
    f"{11 * 900 // 11} per hour")

# 12.13: the exercises' answers.
for xx in (0, 1, 2, 7):
    say("12.13", f"{xx} × ({xx} - 1) = {xx} × {(xx - 1) % P} = "
        f"{mod_step(xx * ((xx - 1) % P))}")
for xx in (1, 3):
    uu, ww = line(5, xx), line(7, xx)
    gg = times(uu, ww)
    say("12.13", f"x = {xx}, seeds 5 and 7: u = {show(uu)}, w = {show(ww)}, "
        f"g = {show(gg)}")
    say("12.13", f"  check g(-1) - x = {at(gg, P - 1)} - {xx} = "
        f"{(at(gg, P - 1) - xx) % P}; at 2: u {at(uu, 2)}, w {at(ww, 2)}, "
        f"u × w = {mod_step(at(uu, 2) * at(ww, 2))}, g(2) = {at(gg, 2)}")
say("12.13", f"happiness 12, 7, 15, 9, 3: total {12 + 7 + 15 + 9 + 3}")
if not ANSWERS:
    print("§12.13 Your turn: its answers print with --answers")
