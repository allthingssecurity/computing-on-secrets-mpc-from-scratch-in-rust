#!/usr/bin/env python3
"""Chapter 1 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. Salaries are in thousands of rupees a month.

    python3 ch01-slips/byhand.py              (from the code folder)
    python3 ch01-slips/byhand.py --answers    (adds the §1.10 Your turn answers)
    python3 ch01-slips/byhand.py | grep -F '§1.2'
"""
import sys
from fractions import Fraction

A, B, C = 92, 78, 88          # Ananya, Bhuvan, Chitra
out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


# §1.1 Malini's notebook, and what a lakh is
say("1.1", f"salaries {A}, {B}, {C} (thousands of rupees a month)")
say("1.1", f"{A} + {B} = {A + B}, {A + B} + {C} = {A + B + C}")
say("1.1", f"{A + B + C} / 3 = {Fraction(A + B + C, 3)}")
say("1.1", f"a lakh is 1,00,000 = {100_000:,}; Ananya's {A},000 a month "
    f"is 12 × {A},000 = {12 * A * 1000:,} a year = 11,04,000, "
    f"{12 * A * 1000 / 100_000} lakh")
check(12 * A * 1000 == 1_104_000, "11,04,000")

# §1.2 the slips: each friend picks two slips for the others, keeps the rest
picks = {"Ananya": (A, 40, 35), "Bhuvan": (B, 22, 25), "Chitra": (C, 51, 18)}
kept = {}
for who, (x, s1, s2) in picks.items():
    k = x - s1 - s2
    kept[who] = k
    say("1.2", f"{who} {x}: {x} - {s1} = {x - s1}, {x - s1} - {s2} = {k}, "
        f"keeps {k}")
check(kept == {"Ananya": 17, "Bhuvan": 31, "Chitra": 19}, "kept slips")
say("1.2", f"check: 17 + 40 = {17 + 40}, {17 + 40} + 35 = {17 + 40 + 35}")
say("1.2", f"check: 22 + 31 = {22 + 31}, {22 + 31} + 25 = {22 + 31 + 25}")
say("1.2", f"check: 51 + 18 = {51 + 18}, {51 + 18} + 19 = {51 + 18 + 19}")
# who holds which slip: rows = whose salary, columns = who holds it (A, B, C)
table = {"Ananya": (17, 40, 35), "Bhuvan": (22, 31, 25), "Chitra": (51, 18, 19)}
holds = [[table[w][j] for w in table] for j in range(3)]
totals = []
for name, h in zip(table, holds):
    t = sum(h)
    totals.append(t)
    say("1.2", f"{name} holds {h[0]}, {h[1]}, {h[2]}: {h[0]} + {h[1]} = "
        f"{h[0] + h[1]}, {h[0] + h[1]} + {h[2]} = {t}")
check(totals == [90, 89, 79], "totals")
s = sum(totals)
say("1.2", f"totals read out: 90 + 89 = {90 + 89}, {90 + 89} + 79 = {s}")
say("1.2", f"average {s} / 3 = {Fraction(s, 3)}")
check(s == A + B + C, "totals add to the salaries")
say("1.2", f"slips handed over: 3 friends × 2 slips = {3 * 2}")
say("1.2", f"Bhuvan's total 89 holds Ananya's 40: 89 - 40 = {89 - 40}")
say("1.2", f"Bhuvan: 86 - {B} = {86 - B} below the average; "
    f"Ananya: {A} - 86 = {A - 86} above it")

# §1.3 what a slip gives away
say("1.3", f"Chitra's slip to Ananya, 51: with positive slips, 51 + 18 + 19 = 88,"
    f" so Chitra earns more than 51")
say("1.3", "what if Chitra had split 88 as 80 + 5 + 3: "
    f"80 + 5 = {80 + 5}, {80 + 5} + 3 = {80 + 5 + 3}; Bhuvan earns {B}, "
    f"and 80 > {B}")
say("1.3", f"negative slips allowed: 80 + 18 + (-10) = {80 + 18 - 10}")
say("1.3", f"a negative slip: 92 = 140 + (-83) + 35: 140 - 83 = {140 - 83}, "
    f"{140 - 83} + 35 = {140 - 83 + 35}")
check(140 - 83 + 35 == A, "negative slip")
say("1.3", f"the kept slip is the salary minus two random slips from -1000 to "
    f"1000, so it stays within 1,000 + 1,000 = {1000 + 1000:,} of the salary")

# §1.4 what the answer gives away
say("1.4", f"two friends: {A} + {B} = {A + B}, {A + B} / 2 = {(A + B) // 2}")
say("1.4", f"Bhuvan: 2 × 85 = {2 * 85}, {2 * 85} - {B} = {2 * 85 - B}")
say("1.4", f"Ananya: 2 × 85 = {2 * 85}, {2 * 85} - {A} = {2 * 85 - A}")
say("1.4", f"three friends: 3 × 86 = {3 * 86}")
say("1.4", f"Ananya alone: {3 * 86} - {A} = {3 * 86 - A}, "
    f"{3 * 86 - A} / 2 = {Fraction(3 * 86 - A, 2)} (the others' average)")
say("1.4", f"Ananya and Bhuvan together: {3 * 86} - {A} = {3 * 86 - A}, "
    f"{3 * 86 - A} - {B} = {3 * 86 - A - B}")
check(3 * 86 - A - B == C, "Chitra exposed")

# §1.7 the program's run (results/raw/ch01-slips.txt): its sums, again
run = {"Ananya": ([-104, 230, -34], [-34, -780, -242]),
       "Bhuvan": ([-780, -629, 1487], [1487, -104, -317]),
       "Chitra": ([-242, -317, 647], [647, 230, -629])}
for who, (slips, held) in run.items():
    say("1.7", f"{who}: slips add to {sum(slips)}, holds add to {sum(held)}")
say("1.7", f"totals: -1056 + 1066 = {-1056 + 1066}, "
    f"{-1056 + 1066} + 248 = {-1056 + 1066 + 248}, / 3 = "
    f"{Fraction(-1056 + 1066 + 248, 3)}")
say("1.7", f"messages: 3 × 2 = {3 * 2} slips, 3 × 2 = {3 * 2} totals, "
    f"{6 + 6} in all")
say("1.7", f"bytes: 4 + 1 + 1 + 8 = {4 + 1 + 1 + 8} a message, "
    f"12 × 14 = {12 * 14}")
say("1.7", f"hexadecimal counts in sixteens: 0a = {0x0a}, ff = {0xff}")
say("1.7", f"-104 as 8 bytes: {(-104).to_bytes(8, 'big', signed=True).hex(' ')}")
say("1.7", f"box: -1 is all ff; -104 is 103 steps below: 255 - 103 = "
    f"{255 - 103} = 0x{255 - 103:02x}; 9 × 16 = {9 * 16}, {9 * 16} + 8 = "
    f"{9 * 16 + 8}")
check((-104).to_bytes(8, "big", signed=True)[-1] == 255 - 103, "last byte")
# For the curious: what Bhuvan can squeeze out of Ananya's total
step = -1056 - (-780) - 104
say("1.7", f"box: -1056 - (-780) = {-1056 + 780}; her kept slip "
    f"92 - (-104) - 230 = {92 + 104 - 230} holds +104; "
    f"{-1056 + 780} - 104 = {step}")
say("1.7", f"box: 92 + (-242) - 230 = {92 - 242 - 230}")
check(step == 92 + (-242) - 230, "Bhuvan's sum")
say("1.7", f"box: {step} - 2000 = {step - 2000}, {step} + 2000 = {step + 2000}"
    f", a window {(step + 2000) - (step - 2000):,} wide")
say("1.7", f"box: the answer gives 258 - 78 = {258 - 78} for Ananya and Chitra")
say("1.7", "box: slips from -10 to 10: the two differ by -20 to 20, "
    f"a window 20 + 20 = {20 + 20} wide")

# §1.8 two friends, and the end of an i64
say("1.8", f"run: -584 + 754 = {-584 + 754}, / 2 = {(-584 + 754) // 2}")
say("1.8", f"Bhuvan: 2 × 85 = 170, 170 - 78 = {170 - 78}")
say("1.8", f"largest i64: 2^63 - 1 = {2**63 - 1:,}")
say("1.8", f"two slips of 9,000,000,000,000,000,000: "
    f"{2 * 9 * 10**18:,} > {2**63 - 1:,}")

# §1.9 For architects: n friends each send a slip to every other
for n in (3, 10, 103):
    say("1.9", f"{n} × ({n} - 1) = {n} × {n - 1} = {n * (n - 1):,}")

# §1.10 your turn
four = [[20, 31, 26, 15], [12, 19, 24, 23], [30, 11, 17, 30], [9, 22, 14, 25]]
for row, x in zip(four, [92, 78, 88, 70]):
    check(sum(row) == x, "four slips")
    say("1.10", f"{' + '.join(map(str, row))} = {sum(row)}")
cols = [sum(r[j] for r in four) for j in range(4)]
say("1.10", f"totals {cols[0]}, {cols[1]}, {cols[2]}, {cols[3]}: "
    f"{' + '.join(map(str, cols))} = {sum(cols)}, / 4 = {sum(cols) // 4}")
check(sum(cols) == 92 + 78 + 88 + 70, "four totals")
say("1.10", f"spot the leak: -239 + 387 = {-239 + 387}, "
    f"{-239 + 387} - 81 = {-239 + 387 - 81}")
ages = [29, 31, 27, 34, 26]
say("1.10", f"ages: {' + '.join(map(str, ages))} = {sum(ages)}, "
    f"{sum(ages)} / 5 = {sum(ages) / 5}")

# The Your turn answers (§1.10) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§1.10 ")))
    print("§1.10 Your turn: its answers print with --answers")
