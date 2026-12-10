#!/usr/bin/env python3
"""Chapter 2 by hand: every count and every row of cards the chapter works
with a pencil, worked again by a second, independent calculator (Python,
standard library only). One line per step, labelled with its section, in
the order the chapter shows them. H is a heart, S a spade; a row is read
left to right, and in a circle the last card sits next to the first.

    python3 ch02-cards/byhand.py              (from the code folder)
    python3 ch02-cards/byhand.py --answers    (adds the §2.10 Your turn answers)
    python3 ch02-cards/byhand.py | grep -F '§2.4'
"""
import sys
from fractions import Fraction
from itertools import combinations

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def show(row):
    return " ".join("♥" if c == "H" else "♠" for c in row)


def cut(row, k):
    k %= 5
    return row[k:] + row[:k]


def together(row):
    return any(row[i] == "H" and row[(i + 1) % 5] == "H" for i in range(5))


def gaps(row):
    """Spades between the hearts, going round the circle both ways."""
    i, j = [k for k, c in enumerate(row) if c == "H"]
    return sorted([j - i - 1, 5 - (j - i) - 1])


# den Boer (1989): heart on the outside (away from the middle) means yes.
def ananya(yes):
    return "HS" if yes else "SH"


def bhuvan(yes):
    return "SH" if yes else "HS"


def lay_out(a, b):
    return ananya(a) + "S" + bhuvan(b)


YN = {True: "yes", False: "no"}
PAIRS = [(True, True), (True, False), (False, True), (False, False)]

# §2.1 both yes: the four cases, and what chapter 1's slips would say
for a, b in PAIRS:
    both = int(a and b)
    say("2.1", f"Ananya {YN[a]}, Bhuvan {YN[b]}: both yes? "
        f"{'yes' if both else 'no'} ({int(a)} and {int(b)} give {both}); "
        f"slips give {int(a)} + {int(b)} = {int(a) + int(b)}")
say("2.1", f"chapter 1's run with 1 and 0: -675 + 676 = {-675 + 676}")
check(-675 + 676 == 1, "slips run")

# §2.2 the four rows
for a, b in PAIRS:
    r = lay_out(a, b)
    hs = [k + 1 for k, c in enumerate(r) if c == "H"]
    say("2.2", f"{YN[a]:>3}, {YN[b]:<3}: {show(ananya(a))} | ♠ | "
        f"{show(bhuvan(b))} -> {show(r)}, hearts at {hs[0]} and {hs[1]}")
check(lay_out(True, True) == "HSSSH", "yes yes row")

# §2.3 cutting by hand: Ananya cuts 2, Bhuvan cuts 4
say("2.3", f"a cut of 2: {show('HSSSH')} -> {show(cut('HSSSH', 2))}")
say("2.3", f"cut 2 then 4: 2 + 4 = 6, and 6 - 5 = 1: one card in all")
for a, b in PAIRS:
    r = lay_out(a, b)
    r2 = cut(r, 2)
    r24 = cut(r2, 4)
    check(r24 == cut(r, 1), "2 then 4 is 1")
    say("2.3", f"{YN[a]:>3}, {YN[b]:<3}: {show(r)} -> cut 2 -> {show(r2)} "
        f"-> cut 4 -> {show(r24)}: hearts "
        f"{'together' if together(r24) else 'apart'}")
    check(together(r24) == (a and b), "the answer")

# §2.4 why the cuts hide: the necklace
for a, b in PAIRS:
    g = gaps(lay_out(a, b))
    say("2.4", f"{YN[a]:>3}, {YN[b]:<3}: spades between the hearts, "
        f"going round: {g[0]} one way, {g[1]} the other "
        f"({g[0]} + {g[1]} = {g[0] + g[1]})")
say("2.4", "three spades split into two gaps: 0 + 3 or 1 + 2, nothing else")
places = list(combinations(range(5), 2))
say("2.4", f"two hearts among five places: 5 × 4 / 2 = {5 * 4 // 2} rows "
    f"(counted: {len(places)})")
rows = ["".join("H" if k in p else "S" for k in range(5)) for p in places]
tog = [r for r in rows if together(r)]
say("2.4", f"hearts together in {len(tog)} of them, apart in "
    f"{len(rows) - len(tog)}")
for name, start in (("together", "HSSSH"), ("apart", "SHSHS")):
    turns = [show(cut(start, k)) for k in range(5)]
    say("2.4", f"the five turns of {show(start)} ({name}): "
        + "; ".join(turns))
# every pair of cuts: 25 games, each turn of the necklace 5 times
count = {}
for ka in range(5):
    for kb in range(5):
        t = (ka + kb) % 5
        count.setdefault(t, []).append((ka, kb))
for t in range(5):
    ways = ", ".join(f"{ka}+{kb}" for ka, kb in count[t])
    say("2.4", f"turned by {t} in all: {len(count[t])} of 25 pairs of cuts "
        f"({ways})")
    check(len(count[t]) == 5, "five ways")
say("2.4", f"5 × 5 = {5 * 5} pairs of cuts; each turn {Fraction(5, 25)}")
for kb in range(5):
    t = 4 + kb
    say("2.4", f"Ananya cuts 4, Bhuvan {kb}: 4 + {kb} = {t}"
        + (f", which wraps to {t - 5}" if t >= 5 else ""))
say("2.4", "Ananya cuts 4; Bhuvan's 0, 1, 2, 3, 4 turn it by "
    + ", ".join(str((4 + kb) % 5) for kb in range(5))
    + " in all: each of the five once")
for a, b in PAIRS[1:]:
    shown = sorted(show(cut(lay_out(a, b), k)) for k in range(5))
    check(shown == sorted(show(cut("SHSHS", k)) for k in range(5)),
          "same five circles")
say("2.4", "yes,no / no,yes / no,no: the same five circles, "
    "each 1 in 5")

# §2.5 what the answer tells
say("2.5", "Ananya yes, hears 'together': Bhuvan said yes")
say("2.5", "Ananya yes, hears 'apart': Bhuvan said no")
say("2.5", "Ananya no, hears 'apart' (always): Bhuvan yes or no, "
    "both fit")
say("2.5", "Chitra hears 'apart': yes,no or no,yes or no,no, all fit")

# §2.6 the run: yes yes, seed 20261210: Ananya cuts 4, Bhuvan 0
r = lay_out(True, True)
say("2.6", f"run: {show(r)} -> cut 4 -> {show(cut(r, 4))} -> cut 0 -> "
    f"{show(cut(cut(r, 4), 0))}")
check(show(cut(r, 4)) == "♥ ♥ ♠ ♠ ♠", "run cut 4")
say("2.6", f"a cut of 3 then a cut of 4: 3 + 4 = {3 + 4}, {3 + 4} - 5 = "
    f"{3 + 4 - 5}: a cut of 2")
check(cut(cut("SHSSH", 3), 4) == cut("SHSSH", 2), "3 then 4")

# §2.6 why a cut of 0 must be allowed: with "at least one card", Ananya (no)
# who cut 4 sees one of four circles per answer of Bhuvan's, and one of them
# only that answer can make
for kb in range(1, 5):
    say("2.6", f"rule 'at least one': Ananya 4 + Bhuvan {kb} = {4 + kb}"
        + (f", which wraps to {4 + kb - 5}" if 4 + kb >= 5 else "")
        + "; never 4 + 0 = 4")
seen = {b: {show(cut(cut(lay_out(False, b), 4), kb)) for kb in range(1, 5)}
        for b in (True, False)}
for b in (True, False):
    row = [show(cut(cut(lay_out(False, b), 4), kb)) for kb in range(1, 5)]
    say("2.6", f"rule 'at least one', Ananya no, Bhuvan {YN[b]}, his cuts "
        f"1 to 4: {'; '.join(row)}")
for b in (True, False):
    only = sorted(seen[b] - seen[not b])
    say("2.6", f"rule 'at least one', Ananya no, Bhuvan {YN[b]}: 4 circles, "
        f"{len(only)} only his {YN[b]} makes: {'; '.join(only)} (1 in 4)")
    check(len(only) == 1, "one giveaway circle")

# §2.7 many games
say("2.7", f"10,000 games / 5 circles = {10_000 // 5} each, on average")
say("2.7", f"every pair of cuts once: 5 × 5 = {5 * 5} games per pair "
    f"of answers, each circle {25 // 5} times")
say("2.7", f"four pairs of answers × 10,000 = {4 * 10_000:,} games")
say("2.7", f"ten circles: 5 × 4 = {5 * 4}, halved: 20 / 2 = {20 // 2}")

# §2.8 Bhuvan's shortcut: only Ananya cuts (no, yes; she cuts 4)
r = lay_out(False, True)
shown = cut(r, 4)
back = shown[-4:] + shown[:-4]
say("2.8", f"one cut: {show(r)} -> cut 4 -> {show(shown)}; "
    f"turned back by 4: {show(back)}; Bhuvan's pair {show(back[3:])}, "
    f"heart outside: yes")
check(back == r, "turn back")

# §2.10 your turn
for k in range(5):
    say("2.10", f"by hand, yes,no, turned by {k}: "
        f"{show(cut(lay_out(True, False), k))}")
say("2.10", f"first card a heart: 2 hearts of 5 cards, {Fraction(2, 5)}; "
    f"10,000 × 2 / 5 = {10_000 * 2 // 5}")
for a, b in PAIRS:
    r = ananya(a) + "S" + ananya(b)   # neither reverses: both use heart first
    say("2.10", f"puzzle, nobody reverses: {YN[a]:>3}, {YN[b]:<3}: "
        f"{show(r)}, hearts {'together' if together(r) else 'apart'}")
    check(together(r) == (a and not b), "no reversal computes a and not b")

# The Your turn answers (§2.10) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§2.10 ")))
    print("§2.10 Your turn: its answers print with --answers")
