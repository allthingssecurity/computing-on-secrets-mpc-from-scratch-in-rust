#!/usr/bin/env python3
"""Chapter 14 by hand: every number the chapter works with a pencil (and
the arithmetic it does on counted sizes and times), recomputed with the
standard library. One line per step, labelled with its section, in the
order the chapter shows them. It also rebuilds the 1,229 synthetic bids
from the seed, independently of huddle's Rust, and finds their clearing
level in the clear. The exercises' answers (§14.11) print only with
--answers."""

import sys

ANSWERS = "--answers" in sys.argv[1:]
P11 = 11
F64 = 2**64 - 2**32 + 1  # Field64's p
L, KAPPA = 32, 30


def say(sec, text):
    if sec == "14.11" and not ANSWERS:
        return
    print(f"§{sec} {text}")


def mod_step(v, p=P11):
    if 0 <= v < p:
        return f"{v}"
    if v < 0:
        return f"{v} + {(-v + p - 1) // p * p} = {v % p}"
    return f"{v} = {v // p} × {p} + {v % p}, so {v % p}"


def search(levels, ask):
    """Highest level (from 1) with a yes; the yeses come first."""
    yes, no, asked = 0, levels + 1, []
    while no - yes > 1:
        mid = (yes + no) // 2
        a = ask(mid)
        asked.append((mid, a))
        if a:
            yes = mid
        else:
            no = mid
    return yes, asked


def show_search(asked):
    return ", ".join(f"level {j} {'yes' if a else 'no'}" for j, a in asked)


# 14.2: five farms, five levels.
farms = {
    "farm 1": ([4, 4, 2, 2, 0], [0, 0, 0, 0, 0]),
    "farm 2": ([3, 3, 3, 1, 1], [0, 0, 0, 0, 0]),
    "farm 3": ([0, 0, 0, 0, 0], [0, 1, 2, 3, 4]),
    "farm 4": ([0, 0, 0, 0, 0], [1, 1, 2, 2, 3]),
    "farm 5": ([2, 2, 0, 0, 0], [0, 0, 1, 2, 2]),
}
say("14.1", f"4,000 × 1,000,000 = {4000 * 10**6:,} < 2^32 = {2**32:,}")
D = [sum(b[0][j] for b in farms.values()) for j in range(5)]
S = [sum(b[1][j] for b in farms.values()) for j in range(5)]
for j in range(5):
    buys = " + ".join(str(b[0][j]) for b in farms.values())
    sells = " + ".join(str(b[1][j]) for b in farms.values())
    say("14.2", f"level {j + 1}: demand {buys} = {D[j]}; supply {sells} = "
        f"{S[j]}; demand - supply = {D[j] - S[j]}")
clear, asked = search(5, lambda j: D[j - 1] >= S[j - 1])
say("14.2", f"highest level with demand >= supply: {clear} "
    f"({D[clear - 1]} >= {S[clear - 1]}); at level {clear + 1}: "
    f"{D[clear]} < {S[clear]}")
for n, (b, s) in farms.items():
    say("14.2", f"at level {clear}: {n} buys {b[clear - 1]}, sells "
        f"{s[clear - 1]}")
own = [farms["farm 1"][0][j] - farms["farm 1"][1][j] for j in range(5)]
for j in (clear - 1, clear):
    rest = D[j] - S[j] - own[j]
    say("14.2", f"farm 1 at level {j + 1}: its own gap {own[j]}, total "
        f"{D[j] - S[j]}, so the other four together {rest}")

# 14.3: two amounts as lines on the 11-hour clock, and their sum.
a1, m1, a2, m2 = 2, 4, 3, 5
for x in (1, 2, 3):
    p1, p2 = a1 + m1 * x, a2 + m2 * x
    say("14.3", f"x = {x}: farm 1's {a1} + {m1} × {x} = {mod_step(p1)}; "
        f"farm 2's {a2} + {m2} × {x} = {mod_step(p2)}; added "
        f"{p1 % P11} + {p2 % P11} = {mod_step(p1 % P11 + p2 % P11)}")
sa = (a1 + m1 + a2 + m2) % P11
sb = (a1 + 2 * m1 + a2 + 2 * m2) % P11
say("14.3", f"the sum's line: {a1 + a2} + {(m1 + m2) % P11}x; read back "
    f"from A and B: 2 × {sa} - {sb} = {mod_step(2 * sa - sb)}")
say("14.3", f"rows: 1,229 × 4,000 × 2 = {1229 * 4000 * 2:,} amounts, "
    f"8 bytes a point: {1229 * 4000 * 2 * 8:,} bytes to each server")

# 14.4: binary search on 5 and on 4,000 levels.
yes, no = 0, 6
say("14.4", f"5 levels: yes at {yes} (below the table), no at {no}")
for j, a in asked:
    say("14.4", f"ask the middle of {yes} and {no}: ({yes} + {no}) / 2 = "
        f"{(yes + no) / 2:g}, level {j}: {'yes' if a else 'no'}")
    yes, no = (j, no) if a else (yes, j)
say("14.4", f"stop: yes at {yes}, no at {no}; clears at level {yes}")
# The guessing game: Chitra thinks of 37, from 1 to 100.
lo, hi, secret, game = 1, 100, 37, []
while lo < hi:
    mid = (lo + hi) // 2
    more = secret > mid
    game.append(f"more than {mid}? {'yes' if more else 'no'}, "
                f"{(mid + 1, hi) if more else (lo, mid)}")
    lo, hi = (mid + 1, hi) if more else (lo, mid)
say("14.4", f"guess 1 to 100, Chitra's {secret}: " + "; ".join(game)
    + f": {len(game)} questions, it is {lo}")
say("14.4", f"1 to 100: 100 possible answers; 2^6 = {2**6}, 2^7 = {2**7}: "
    f"7 questions")
left, k = 4001, 0
steps = []
while left > 1:
    left = (left + 1) // 2
    k += 1
    steps.append(left)
say("14.4", f"4,000 levels: 4,001 possible answers (0 to 4,000), halved: "
    f"{', '.join(map(str, steps))}: {k} questions; 2^11 = {2**11:,}, "
    f"2^12 = {2**12:,}")

# 14.5: one comparison, whole numbers, l = 4 and a mask 3 bits longer.
l, k3 = 4, 3
r_low, r_top = 23, 5
r = r_low + 2**(l + 1) * r_top
for z in (-16, -4, -1, 0, 5, 15):
    say("14.5", f"lift by 16: z = {z}, u = {z} + 16 = {z + 16} = "
        f"{z + 16:05b}, bit 4 (the ₹16 note) = {(z + 16) >> 4}")
say("14.5", f"mask r = {r_low} + 32 × {r_top} = {r}; {r} in binary "
    f"{r:08b}")
for level, z in ((3, D[2] - S[2]), (4, D[3] - S[3])):
    u = z + 2**l
    c = u + r
    cl, rl = c % 2**l, r % 2**l
    borrow = int(cl < rl)
    ans = ((c >> l) & 1) ^ ((r >> l) & 1) ^ borrow
    say("14.5", f"level {level}: z = {D[level - 1]} - {S[level - 1]} = {z}; "
        f"u = {z} + 16 = {u} = {u:05b}; c = {u} + {r} = {c} = {c:08b}")
    say("14.5", f"  c's last four bits {cl:04b} = {cl}, r's {rl:04b} = {rl}: "
        f"borrow {borrow}; bit 4: c {(c >> l) & 1}, r {(r >> l) & 1}; "
        f"{(c >> l) & 1} - {(r >> l) & 1} - {borrow} on the 2-hour clock = "
        f"{ans}; check c - r = {c - r}, bit 4 = {((c - r) >> l) & 1}")
    note = 0
    walk = []
    for i in range(l):
        ci, ri = (cl >> i) & 1, (rl >> i) & 1
        if ci == 0:
            new = note | ri
            walk.append(f"bit {i}: c {ci}, r {ri}: {note} OR {ri} = {new}")
        else:
            new = note & ri
            walk.append(f"bit {i}: c {ci}, r {ri}: {note} AND {ri} = {new}")
        note = new
    say("14.5", "  the judge: " + "; ".join(walk))
say("14.5", f"the mask's top part: {2**k3} values by hand, 1 in {2**k3}; "
    f"on Field64 2^{KAPPA} = {2**KAPPA:,}")
say("14.5", f"room on Field64: u < 2^{L + 1} = {2**(L + 1):,}, r < 2^"
    f"{L + 1 + KAPPA}; together below {2**(L + 1) + 2**(L + 1 + KAPPA):,} < "
    f"p = {F64:,}")
say("14.5", f"products a comparison: {L - 1} for the borrow + 1 for the XOR "
    f"= {L}; rounds: 1 + {L} + 1 = {L + 2}")


# 14.7: the 1,229 synthetic bids, rebuilt from the seed: SplitMix64 and
# huddle's `below`, written again here.
class SplitMix:
    def __init__(self, seed):
        self.s = seed

    def next(self):
        self.s = (self.s + 0x9E3779B97F4A7C15) % 2**64
        z = self.s
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % 2**64
        return z ^ (z >> 31)

    def below(self, n):
        zone = (2**64 // n) * n
        while True:
            v = self.next()
            if v < zone:
                return v % n


def synthetic(bidders, levels, seed):
    c, lv, bids = SplitMix(seed), levels, []
    for _ in range(bidders):
        buy, sell = [0] * levels, [0] * levels
        kind = c.below(5)
        if kind < 2 or kind == 4:
            q = 1 + c.below(60)
            top = lv // 4 + c.below(max(1, 3 * lv // 4))
            low = c.below(top + 1)
            for j in range(min(top, levels - 1) + 1):
                buy[j] = q + (q // 2 if j <= low else 0)
        if kind >= 2:
            q = 1 + c.below(60)
            for j in range(c.below(max(1, 3 * lv // 4)), levels):
                sell[j] = q
        bids.append((buy, sell))
    return bids


bids = synthetic(1229, 4000, 20261214)
BD = [0] * 4000
BS = [0] * 4000
for b, s in bids:
    for j in range(4000):
        BD[j] += b[j]
        BS[j] += s[j]
big, big_asked = search(4000, lambda j: BD[j - 1] >= BS[j - 1])
say("14.7", f"1,229 synthetic bids (seed 20261214), in the clear: clears at "
    f"level {big}, demand {BD[big - 1]}, supply {BS[big - 1]}")
say("14.7", "its search: " + show_search(big_asked))
nb = sum(1 for b, s in bids if b[big - 1] > 0)
ns = sum(1 for b, s in bids if s[big - 1] > 0)
say("14.7", f"at level {big}: {nb} bidders buy, {ns} sell; at level "
    f"{big + 1}: demand {BD[big]}, supply {BS[big]}")
say("14.7", f"Malini: 33 bits + r + 32 × 3 = {33 + 1 + 96} numbers, "
    f"{(33 + 1 + 96) * 8:,} bytes a comparison; × 12 = "
    f"{(33 + 1 + 96) * 8 * 12:,}")
row = 5 + 2 * 4000 * 8
say("14.7", f"a bidder's row: 5 + 2 × 4,000 × 8 = {row:,} bytes; × 1,229 = "
    f"{row * 1229:,}")
per = 13 + 32 * (5 + 16) + 13
say("14.7", f"a comparison, to one server: 13 + 32 × 21 + 13 = {per} bytes; "
    f"× 12 × 2 = {per * 24:,}")
fin = 5 + 2 * 1229 * 8
say("14.7", f"the amounts at the clearing level: 5 + 2 × 1,229 × 8 = "
    f"{fin:,} bytes, × 2 = {2 * fin:,}; in all {per * 24 + 2 * fin:,}")
say("14.7", f"rounds 12 × 34 + 1 = {12 * 34 + 1}; messages × 2 = "
    f"{(12 * 34 + 1) * 2}")
paper_h = 0.53
say("14.7", f"the paper's bar, about {paper_h} hours = {paper_h * 60:.0f} "
    f"minutes = {paper_h * 3600:.0f} s; ours about a fifth of a second: "
    f"{paper_h * 3600:.0f} / 0.2 = {paper_h * 3600 / 0.2:,.0f}")
say("14.7", f"78,662,145 bytes × 8 at 100 megabits a second: "
    f"{78662145 * 8 / 100e6:.1f} s")
for ms in (1, 50):
    say("14.7", f"409 rounds at {ms} ms each: {409 * ms / 1000:g} s")
say("14.7", "the paper's tree: 3 rounds × log2(32) = 3 × 5 = 15 rounds a "
    "comparison; ours 34")

# 14.8: the run with Chitra's laptop dead after comparison 6.
before = 6 * 34 * 2
first = 2
after = 6 * 34 - 1
say("14.8", f"messages: 6 × 34 × 2 = {before} with both, {first} in round "
    f"one of comparison 7 (one into Chitra's socket), {after} more to "
    f"Bhuvan, 1 for the amounts: {before + first + after + 1}")
say("14.8", f"bytes: 6 × 698 × 2 = {6 * per * 2:,}, + 2 × 13 = 26, + 6 × "
    f"698 - 13 = {6 * per - 13:,}, + {fin:,} = "
    f"{6 * per * 2 + 26 + 6 * per - 13 + fin:,}")

# 14.9: two sellers club together.
f3 = ([0] * 5, [0, 0, 0, 1, 4])
f4 = ([0] * 5, [0, 0, 0, 0, 3])
club = dict(farms, **{"farm 3": f3, "farm 4": f4})
CS = [sum(b[1][j] for b in club.values()) for j in range(5)]
cl2, _ = search(5, lambda j: D[j - 1] >= CS[j - 1])
say("14.9", f"farms 3 and 4 offer nothing below level 4: supply "
    f"{', '.join(map(str, CS))}; demand {', '.join(map(str, D))}; "
    f"clears at level {cl2}")
say("14.9", f"they sell {f3[1][cl2 - 1] + f4[1][cl2 - 1]} ton(s) at level "
    f"{cl2}, instead of {2 + 2} at level {clear}")
say("14.9", f"two servers: two points of every line, {1229 * 4000 * 2:,} "
    "amounts read")

# 14.11: the exercises' answers.
ex = {"X": ([5, 4, 2, 1], [0] * 4), "Y": ([0] * 4, [1, 2, 4, 5]),
      "Z": ([2, 1, 0, 0], [0, 0, 1, 2])}
ED = [sum(b[0][j] for b in ex.values()) for j in range(4)]
ES = [sum(b[1][j] for b in ex.values()) for j in range(4)]
ecl, eask = search(4, lambda j: ED[j - 1] >= ES[j - 1])
say("14.11", f"1: demand {ED}, supply {ES}: clears at level {ecl}; "
    f"{show_search(eask)}; trades: X buys {ex['X'][0][ecl - 1]}, Z buys "
    f"{ex['Z'][0][ecl - 1]}, Y sells {ex['Y'][1][ecl - 1]}")
_, ask16 = search(16, lambda j: j <= 11)
say("14.11", f"2: 16 levels, clears at 11: {show_search(ask16)}")
if not ANSWERS:
    print("§14.11 Your turn: its answers print with --answers")
