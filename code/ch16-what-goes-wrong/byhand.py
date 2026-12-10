#!/usr/bin/env python3
"""Chapter 16 by hand: every number the chapter works with a pencil (and
the arithmetic it does on measured times and counted bytes), recomputed
with the standard library. One line per step, labelled with its section,
in the order the chapter shows them. The exercises' answers (§16.12)
print only with --answers."""

import sys
from fractions import Fraction

ANSWERS = "--answers" in sys.argv[1:]
F64 = 2**64 - 2**32 + 1  # Field64's p
P = 11                   # the 11-hour clock


def say(sec, text):
    if sec == "16.12" and not ANSWERS:
        return
    print(f"§{sec} {text}")


def one_in(k):
    """(2/3)^k as '1 in N', N rounded down."""
    f = Fraction(2, 3) ** k
    return f, f.denominator // f.numerator


# 16.1: Feynman's count, retold.
say("16.1", f"Feynman's dial: 100 numbers, one in five worth trying: "
            f"{100 // 5} per number")
say("16.1", f"Feynman's dial: 20 × 20 × 20 = {20 * 20 * 20:,} combinations, "
            f"not 100 × 100 × 100 = {100 * 100 * 100:,}")
say("16.1", "the last two numbers known: 20 tries for the first")

# 16.2: the stopwatch. Measured medians (results/raw/ch16-timing.txt).
# The measured medians: from results/raw/ch16-timing.txt when it is there
# (run.sh writes it first, and a rerun differs a little), else the book's.
light, heavy = 1.679, 3.339
try:
    import os
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "..", "..", "results", "raw",
                           "ch16-timing.txt")) as f:
        rows = [l.split() for l in f if " ones " in l]
    light, heavy = float(rows[0][4]), float(rows[1][4])
except (OSError, IndexError, ValueError):
    pass
# 16.2: why more 1 bits take longer, by hand: 3 to the power of 4 and of 7,
# reading the key's bits from the left (square; multiply by 3 on a 1 bit).
def walk(key):
    acc, steps, sq, mul = 1, [], 0, 0
    for bit in bin(key)[2:]:
        s = f"bit {bit}: square {acc} = {acc * acc}"
        acc, sq = acc * acc, sq + 1
        if bit == "1":
            s += f", then × 3 = {acc * 3:,}"
            acc, mul = acc * 3, mul + 1
        steps.append(s)
    return acc, steps, sq, mul


for key in (4, 7):
    acc, steps, sq, mul = walk(key)
    say("16.2", f"key {key} = {bin(key)[2:]}: " + "; ".join(steps)
        + f"; 3^{key} = {acc:,} ({3 ** key:,}): {sq} squarings, "
        + f"{mul} multiplication{'s' if mul > 1 else ''}")
say("16.2", "light key: 256 squarings + 2 multiplications = 258 steps; "
            "heavy key: 256 + 256 = 512 steps")
say("16.2", f"measured {heavy} - {light} = {heavy - light:.3f} ms for "
            f"256 - 2 = 254 more multiplications: "
            f"{(heavy - light) / 254 * 1000:.1f} µs each")
say("16.2", f"{heavy} / {light} = {heavy / light:.2f} times as long")
say("16.2", f"a random key has about 256 / 2 = 128 ones; one more 1 bit is "
            f"about {(heavy - light) / 254 * 1000:.1f} µs")

# 16.4: a guessable seed.
say("16.4", f"process IDs 1 to 32,768: 2^15 = {2**15:,} seeds to try")
say("16.4", f"Field64's pieces: 2^64 = {2**64:,} possible hours each")
say("16.4", "chapter 3's pad used twice: 677 - 663 = 14 = 92 - 78 "
            f"({677 - 663} = {92 - 78})")

# 16.6: Lalit's 99 reports (chapter 15's wall), answered.
say("16.6", f"Lalit's 99 × 100 = {99 * 100:,}; 10,112 - 9,900 = "
            f"{10112 - 9900}")
say("16.6", "with only the hospitals' Clients: 1 report, fewer than 100: "
            "refused")

# 16.7: the answer itself, generalised.
say("16.7", f"three friends' average 86: 3 × 86 = {3 * 86}; Chitra leaves, "
            f"two friends' average 85: 2 × 85 = {2 * 85}; "
            f"{3 * 86} - {2 * 85} = {3 * 86 - 2 * 85}, Chitra's salary")
say("16.7", f"n friends: n × average - (n - 1) × new average; 1,272 and "
            f"1,271 patients alike")


# 16.9: MPC in the head, by hand on the 11-hour clock.
def result(mine, r_mine, nxt, r_nxt):
    raw = mine * mine + 2 * mine * nxt + r_mine - r_nxt
    return raw, raw % P


say("16.9", f"9 × 9 = 81 = 7 × 11 + 4, so {9 * 9 % P}; 2 × 2 = {2 * 2 % P}: "
            "two hours square to 4")
roots = [x for x in range(P) if x * x % P == 4]
say("16.9", f"the hours whose square is 4: {roots}")
pieces, rand = [3, 5, 1], [7, 2, 6]
say("16.9", f"pieces 3 + 5 + 1 = {sum(pieces)}, so 9")
say("16.9", "the square (a + b + c) × (a + b + c): 3 × 3 = 9 tiles, "
            "3 per friend")
tiles = []
for i in range(3):
    j = (i + 1) % 3
    a, b = pieces[i], pieces[j]
    tiles.append(a * a + a * b + b * a)
    say("16.9", f"tiles: {a} × {a}, {a} × {b} and {b} × {a}: "
                f"{a * a} + {a * b} + {b * a} = {tiles[-1]}")
say("16.9", f"tiles {tiles[0]} + {tiles[1]} + {tiles[2]} = {sum(tiles)} "
            f"= 9 × 9 = {9 * 9}")
say("16.9", f"disguises +7 - 2 + 2 - 6 + 6 - 7 = {7 - 2 + 2 - 6 + 6 - 7}")
for i in range(3):
    j = (i + 1) % 3
    t = tiles[i] + rand[i] - rand[j]
    say("16.9", f"card: {tiles[i]} + {rand[i]} - {rand[j]} = {t}, "
                f"so {t % P}")
names = ["Ananya", "Bhuvan", "Chitra"]
z = []
for i in range(3):
    j = (i + 1) % 3
    a, b, ra, rb = pieces[i], pieces[j], rand[i], rand[j]
    raw, h = result(a, ra, b, rb)
    z.append(h)
    say("16.9", f"{names[i]}: {a} × {a} + 2 × {a} × {b} + {ra} - {rb} = "
                f"{a * a} + {2 * a * b} + {ra} - {rb} = {raw} = "
                f"{raw // P} × 11 + {h}, so {h}")
say("16.9", f"results {z[0]} + {z[1]} + {z[2]} = {sum(z)} = 11 + "
            f"{sum(z) - 11}, so {sum(z) % P}")
say("16.9", f"Vikram opens Bhuvan and Chitra: 5 × 5 + 5 × 1 + 1 × 5 + 2 - 6 = "
            f"{25 + 5 + 5 + 2 - 6} = 2 × 11 + 9, so 9, as sealed")
say("16.9", f"Ananya's result 4 - 9 - 6 = -11, so {(4 - 9 - 6) % P}; "
            f"Ananya's piece: 9 - 5 - 1 = {(9 - 6) % P} if x = 9, "
            f"2 - 5 - 1 = -4, so {(2 - 6) % P}, if x = 2")
# the cheat
cp = [3, 5, 2]
cz = []
for i in range(3):
    j = (i + 1) % 3
    raw, h = result(cp[i], rand[i], cp[j], rand[j])
    cz.append(h)
    say("16.9", f"cheat, {names[i]}: {cp[i]} × {cp[i]} + 2 × {cp[i]} × "
                f"{cp[j]} + {rand[i]} - {rand[j]} = {raw}, so {h}")
say("16.9", f"cheat: 3 + 5 + 2 = 10; 10 × 10 = 100 = 9 × 11 + 1, so "
            f"{100 % P}; results {cz} add to {sum(cz)} = 11 + 1, so "
            f"{sum(cz) % P}")
fix = (4 - sum(cz)) % P
say("16.9", f"cheat: she needs 4, so adds 4 - 1 = {fix} to Chitra's "
            f"{cz[2]}: {cz[2] + fix}")
shown = [cz[0], cz[1], cz[2] + fix]
say("16.9", f"cheat: shown results {shown[0]} + {shown[1]} + {shown[2]} = "
            f"{sum(shown)}, so {sum(shown) % P}")
say("16.9", f"Vikram opens Chitra and Ananya: 2 × 2 + 2 × 3 + 3 × 2 + 6 - 7 = "
            f"{4 + 6 + 6 + 6 - 7} = 11 + 4, so {(4 + 6 + 6 + 6 - 7) % P}, "
            f"not {cz[2] + fix}: caught")

# 16.10: the run's round 1 (results/raw/ch16-head.txt), and the counts.
say("16.10", f"run's round 1: pieces 8 + 8 + 4 = {8 + 8 + 4} = 11 + 9, so "
             f"{(8 + 8 + 4) % P}")
say("16.10", f"run's round 1: Ananya again 8 × 8 + 2 × 8 × 8 + 10 - 8 = "
             f"{64 + 128 + 10 - 8} = 17 × 11 + {(64 + 128 + 10 - 8) % P}")
say("16.10", f"run's results 7 + 9 + 10 = {7 + 9 + 10} = 2 × 11 + "
             f"{(7 + 9 + 10) % P}")
say("16.10", f"one round's bytes: 3 × 32 + 3 × 8 + 1 + 2 × (24 + 16) = "
             f"{3 * 32 + 3 * 8 + 1 + 2 * (24 + 16)}")
say("16.10", f"the table: 3 × 32 = {3 * 32}, 3 × 8 = {3 * 8}, 1, "
             f"2 × (24 + 16) = {2 * (24 + 16)}; "
             f"{3 * 32} + {3 * 8} + 1 + {2 * (24 + 16)} = "
             f"{3 * 32 + 3 * 8 + 1 + 2 * (24 + 16)}")
say("16.10", f"20 rounds: 20 × 201 = {20 * 201:,} bytes")
f5, _ = one_in(5)
say("16.10", f"(2/3)^5 = {f5.numerator}/{f5.denominator} = "
             f"{float(f5):.4f}; 100,000 × {f5.numerator}/{f5.denominator} = "
             f"{100000 * float(f5):,.1f}")
sd = (100000 * float(f5) * (1 - float(f5))) ** 0.5
say("16.10", f"13,304 - 13,168.7 = {13304 - 100000 * float(f5):.1f}; chance's "
             f"spread: square root of 100,000 × 32/243 × 211/243 = {sd:.0f}")
say("16.10", f"cheat run: survived 6 rounds, chance (2/3)^6 = "
             f"{one_in(6)[0]} = {float(one_in(6)[0]):.3f}")

# 16.11: soundness by repetition.
for k in [1, 2, 3, 5, 10, 20, 40, 69, 110, 137]:
    f, n = one_in(k)
    show = f"{f}" if k <= 5 else f"1 in {n:,}"
    say("16.11", f"(2/3)^{k} = {show}; {k} × 201 = {k * 201:,} bytes")
say("16.11", f"(3/2)^137 = {float(Fraction(3, 2)**137):.3e}, about 1.33 · 10^24")
say("16.11", f"10^24 = {10**24:,}: a 1 and 24 zeros")
say("16.11", f"2^40 = {2**40:,}; 2^64 = {2**64:,}; 2^80 = {2**80:,}")
say("16.11", f"(3/2)^69 > 2^40: {Fraction(3, 2)**69 > 2**40}; "
             f"(3/2)^137 > 2^80: {Fraction(3, 2)**137 > 2**80}; "
             f"(3/2)^110 > 2^64: {Fraction(3, 2)**110 > 2**64}")

# 16.12: the exercises (with --answers).
say("16.12", f"1. Chitra again: 1 × 1 + 2 × 1 × 3 + 6 - 7 = "
             f"{1 + 6 + 6 - 7}; 0 + 9 + 6 = 15, so {15 % P}")
say("16.12", f"1. Bhuvan's piece: 9 - 3 - 1 = 5 or 2 - 3 - 1 = -2, so "
             f"{(2 - 4) % P}")
f4, _ = one_in(4)
say("16.12", f"2. (2/3)^4 = 16/81 = {float(f4):.3f}, about 1 in "
             f"{81 / 16:.1f}; 100,000 × 16/81 = {100000 * float(f4):,.1f}")
say("16.12", f"3. (81 + m) - (74 + m) = {81 - 74}; 7 + 74 = {7 + 74}")
say("16.12", "4. two friends: one view checks nothing, two show x = a + b")
