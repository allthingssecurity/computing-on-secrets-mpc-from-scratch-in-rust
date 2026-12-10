#!/usr/bin/env python3
"""Chapter 3 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. "on 7" means "on the 7-hour clock".

    python3 ch03-clock/byhand.py              (from the code folder)
    python3 ch03-clock/byhand.py --answers    (adds the §3.12 Your turn answers)
    python3 ch03-clock/byhand.py | grep -F '§3.5'
"""
import sys
from fractions import Fraction
from itertools import product

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def laps(x, n):
    """'27 = 1 × 23 + 4': x written as whole laps of n plus what is left."""
    return f"{x} = {x // n} × {n} + {x % n}"


def is_prime(n):
    """Miller and Rabin's test with the first twelve primes as witnesses,
    which settles every number below 3.3 × 10^24 (Sorenson and Webster,
    2015); Field64's prime is far below that."""
    if n < 2:
        return False
    small = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37]
    for q in small:
        if n % q == 0:
            return n == q
    d, s = n - 1, 0
    while d % 2 == 0:
        d, s = d // 2, s + 1
    for a in small:
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def g(x):
    """International digit grouping: 18,446,744,069,414,584,321."""
    return f"{x:,}"


# --- The opening: chapter 1's slips from -10 to 10 (huddle's seeded run) --
salaries = {"Ananya": 92, "Bhuvan": 78, "Chitra": 88}
totals_spread10 = {"Ananya": 99, "Bhuvan": 67, "Chitra": 92}
for who, t in totals_spread10.items():
    s = salaries[who]
    check(abs(t - s) <= 40, who)
    say("3.0", f"{who} reads out {t}; {who}'s salary {s} is {abs(t - s)} away")
say("3.0", "a total moves its salary by at most 4 slips × 10 = 40")
say("3.0", f"Ananya's 99: her salary is from 99 - 40 = 59 to 99 + 40 = 139")
say("3.0", f"Bhuvan's 67: his salary is from 67 - 40 = {67 - 40} to 67 + 40 = {67 + 40}")
say("3.0", f"chapter 1: Bhuvan 86 - 78 = {86 - 78} below the average")
check(sum(totals_spread10.values()) == 258, "spread 10 sum")
say("3.0", f"Boston's limit 2^32 - 1 = {g(2**32 - 1)}")
say("3.0", f"Boston's bigger range 2^40 = {g(2**40)}")

# --- 3.1 Arithmetic on a clock ---------------------------------------------
check((9 + 5) % 12 == 2, "9 + 5")
say("3.1", f"12-hour clock: 9 + 5 = 14, and {laps(14, 12)}, so 2")
say("3.1", f"on 7: 5 + 4 = 9, and {laps(9, 7)}, so 2")
check((2 - 5) % 7 == 4, "2 - 5")
say("3.1", "on 7: 2 - 5: 2 + 7 = 9, and 9 - 5 = 4; check 4 + 5 = 9, which is 2")
say("3.1", f"on 7: 3 × 4 = 12, and {laps(12, 7)}, so 5")
check(is_prime(997) and all(997 % q for q in range(2, 32)), "997")
say("3.1", "997 is prime: none of 2, 3, 5, ..., 31 divides it (32 × 32 = 1024)")
say("3.1", "salaries under 300: three add up to under 3 × 300 = 900, below 997")

# --- 3.2 Slips on a clock: the friends on the 997-hour clock ------------
N = 997


def split_by_hand(sec, who, x, first, second, names):
    a = x - first
    step1 = f"{x} - {first} = {a}"
    if a < 0:
        step1 += f", below 0, so {a} + {N} = {a + N}"
        a += N
    b = a - second
    step2 = f"{a} - {second} = {b}"
    if b < 0:
        step2 += f", below 0, so {b} + {N} = {b + N}"
        b += N
    say(sec, f"{who} {x}: {first} to {names[0]}, {second} to {names[1]}; "
             f"{step1}; {step2}: keeps {b}")
    s1 = first + second
    t1 = f"{first} + {second} = {s1}"
    if s1 >= N:
        t1 += f", past {N}: {s1} - {N} = {s1 - N}"
        s1 -= N
    s2 = s1 + b
    t2 = f"{s1} + {b} = {s2}"
    if s2 >= N:
        t2 += f", past {N}: {s2} - {N} = {s2 - N}"
        s2 -= N
    check(s2 == x, f"{who} pieces")
    say(sec, f"  check: {t1}; {t2}")
    return b


kept_a = split_by_hand("3.2", "Ananya", 92, 412, 873, ("Bhuvan", "Chitra"))
kept_b = split_by_hand("3.2", "Bhuvan", 78, 655, 290, ("Ananya", "Chitra"))
kept_c = split_by_hand("3.2", "Chitra", 88, 506, 723, ("Ananya", "Bhuvan"))
check((kept_a, kept_b, kept_c) == (801, 130, 853), "kept pieces")
say("3.2", f"pieces cross the table: 3 × 2 = 6")


def add_by_hand(sec, who, xs):
    s, steps = xs[0], []
    for x in xs[1:]:
        t = s + x
        if t >= N:
            steps.append(f"{s} + {x} = {t}, past {N}: {t} - {N} = {t - N}")
            t -= N
        else:
            steps.append(f"{s} + {x} = {t}")
        s = t
    say(sec, f"{who}: " + "; ".join(steps))
    return s


tot_a = add_by_hand("3.2", "Ananya holds 801, 655, 506", [801, 655, 506])
tot_b = add_by_hand("3.2", "Bhuvan holds 412, 130, 723", [412, 130, 723])
tot_c = add_by_hand("3.2", "Chitra holds 873, 290, 853", [873, 290, 853])
check((tot_a, tot_b, tot_c) == (965, 268, 22), "totals")
total = add_by_hand("3.2", "the totals 965, 268, 22", [965, 268, 22])
check(total == 258 == 92 + 78 + 88, "sum")
say("3.2", "258 / 3 = 86")

# --- 3.3 What a piece gives away: the 7-hour table ----------------------
say("3.3", "on 7, salary s, piece r handed away, kept piece s - r:")
say("3.3", "  s\\r  " + " ".join(str(r) for r in range(7)))
for s in range(7):
    row = [(s - r) % 7 for r in range(7)]
    check(sorted(row) == list(range(7)), f"row {s}")
    say("3.3", f"  {s}    " + " ".join(str(k) for k in row))
for r in range(7):
    check(sorted((s - r) % 7 for s in range(7)) == list(range(7)), "column")
say("3.3", "every row and every column holds each hour once: 7 × 7 = 49 cells")
say("3.3", "salary 5, piece 3 handed away: 5 - 3 = 2 kept")
check((5 - 4) % 7 == 1 and (5 - 6) % 7 == 6, "other spins")
say("3.3", f"salary 5, piece 4: {(5 - 4) % 7} kept; piece 6: 5 - 6 = -1, -1 + 7 = {(5 - 6) % 7} kept")
for s in range(7):
    r = [r for r in range(7) if (s - r) % 7 == 2]
    check(len(r) == 1, "one 2 per row")
    say("3.3", f"  kept 2 from salary {s}: spinner at {r[0]} (and nowhere else)")
say("3.3", f"each kept hour, whatever the salary: chance {Fraction(1, 7)}")
say("3.3", "chapter 1's kept slip: salary minus two slips from -1000 to 1000, "
           "at most 1,000 + 1,000 = 2,000 away")
say("3.3", "Bhuvan holds 412: for each salary s from 0 to 996 one pair of "
           "other pieces fits, 997 salaries, 997 fits")

# --- 3.4 Shannon's one-time pad ---------------------------------------------
pad = 412
cipher = (92 - pad) % N
check(cipher == 677 and (pad + cipher) % N == 92, "pad")
say("3.4", f"Ananya with one friend: pad 412, 92 - 412 = -320, "
           f"-320 + 997 = {cipher}")
say("3.4", f"  check: 412 + 677 = 1089, 1089 - 997 = {(412 + 677) - 997}")
again = (78 - pad) % N
check(again == 663 and (cipher - again) % N == 14 == 92 - 78, "pad twice")
say("3.4", f"the same pad on 78: 78 - 412 = -334, -334 + 997 = {again}")
say("3.4", f"  677 - 663 = {cipher - again} = 92 - 78: the pad cancels")

# --- 3.5 The imaginary Malini: views on the 7-hour clock -----------------------
a, to_b, to_c, answer = 3, 2, 6, 6
k1 = a - to_b
k2 = (k1 - to_c) % 7
check(k2 == 2, "kept_a")
say("3.5", f"Ananya 3 on 7: 2 to Bhuvan, 6 to Chitra: 3 - 2 = 1, 1 - 6 below 0, "
           f"1 + 7 - 6 = {k2}: keeps 2")
say("3.5", f"  check: 2 + 6 = 8, 8 + 2 = 10, {laps(10, 7)}, so 3")
say("3.5", "the answer on 7 is 6; Bhuvan b, Chitra 6 - 3 - b:")
for b in range(7):
    c = (answer - a - b) % 7
    say("3.5", f"  b = {b}: Chitra {c}")
say("3.5", f"ways for Bhuvan's and Chitra's pieces: 7 × 7 × 7 × 7 = {7**4}")
say("3.5", f"what Ananya can see (2 pieces, Bhuvan's total): 7 × 7 × 7 = {7**3}")
say("3.5", f"one page: 1 in 7, three times over: 1 in 7 × 7 × 7 = 1 in {7**3}")
say("3.5", f"each view: {7**4} / {7**3} = {7**4 // 7**3} times")
view = (4, 1, (k2 + 4 + 1) % 7, 5)
say("3.5", f"the view: 4 from Bhuvan, 1 from Chitra; her total 2 + 4 + 1 = 7, "
           f"which is {view[2]}; Bhuvan reads out 5; Chitra 6 - 0 - 5 = "
           f"{(answer - view[2] - 5) % 7}")
for b in range(7):
    c = (answer - a - b) % 7
    seen, hits = {}, 0
    for b2a, b2c, c2a, c2b in product(range(7), repeat=4):
        kb = (b - b2a - b2c) % 7
        kc = (c - c2a - c2b) % 7
        ta = (k2 + b2a + c2a) % 7
        tb = (to_b + kb + c2b) % 7
        tc = (to_c + b2c + kc) % 7
        check((ta + tb + tc) % 7 == answer, "views sum")
        v = (b2a, c2a, ta, tb, tc)
        seen[v] = seen.get(v, 0) + 1
    check(len(seen) == 343 and set(seen.values()) == {7}, f"views b={b}")
    say("3.5", f"  b = {b}: {len(seen)} views, each {seen[(4, 1, 0, 5, 1)]} "
               f"times; the view above {seen[(4, 1, 0, 5, 1)]} times")
say("3.5", f"real evening: chance of the view {Fraction(7, 7**4)}; "
           f"Malini's three random hours: {Fraction(1, 7**3)}")
# Two friends who put their notes together (collusion), on the 997 clock.
k = (22 - 873) % N
k2c = (k - 290) % N
check(k == 146 and k2c == 853, "collusion")
say("3.5", f"Ananya and Bhuvan together: Chitra's total 22 minus 873 and 290: "
           f"22 - 873 = -851, -851 + 997 = 146; 146 - 290 = -144, "
           f"-144 + 997 = 853")
say("3.5", f"  506 + 723 = 1229, 1229 - 997 = 232; 232 + 853 = 1085, "
           f"1085 - 997 = {1085 - 997}: Chitra's 88")
check(22 + 997 - 873 == 146 and 146 + 997 - 290 == 853, "collusion laps")
check(506 + 723 + 853 == 2082 and 2082 - 997 - 997 == 88, "collusion sum")
say("3.5", "  (as the text writes it) 22 + 997 - 873 = 146, then 146 + 997 - 290 = 853; "
           f"506 + 723 + 853 = {g(506 + 723 + 853)}, and 2,082 - 997 - 997 = {2082 - 997 - 997}")
say("3.5", f"  from the answer alone: 258 - 92 = 166, 166 - 78 = {166 - 78}")

# --- 3.6 How big a clock -----------------------------------------------------
check((92 + 78 + 88) % 101 == 56 and is_prime(101), "101")
say("3.6", f"101-hour clock: 92 + 78 = 170, 170 - 101 = 69; 69 + 88 = 157, "
           f"157 - 101 = 56")
say("3.6", f"  {laps(258, 101)}: the clock lost two laps")
say("3.6", f"  56 / 3 = {56 / 3:.2f}, not 86")
say("3.6", f"Chitra's 105 on 101: {laps(105, 101)}, so it would sit at 4")
say("3.6", f"  92 + 78 + 105 = 275, {laps(275, 101)}; "
           f"92 + 78 + 4 = 174, {laps(174, 101)}: the clock cannot tell")
check((92 + 78 + 105) % 101 == 73 and (92 + 78 + 4) % 101 == 73, "105")
say("3.6", f"Boston: 2^32 - 1 = {g(2**32 - 1)}; at least 2^32 = {g(2**32)}")
say("3.6", f"Field64 holds totals up to {g(2**64 - 2**32)}")

# --- 3.7 Why the clock should be a prime ------------------------------------
d7 = [(2 * h) % 7 for h in range(7)]
d12 = [(2 * h) % 12 for h in range(12)]
check(sorted(d7) == list(range(7)), "doubles 7")
say("3.7", "doubling on 7: " + ", ".join(f"2 × {h} = {d}" for h, d in
                                       zip(range(7), d7)))
say("3.7", "doubling on 12: " + ", ".join(str(d) for d in d12))
say("3.7", f"on 7: 2 × 4 = 8, {laps(8, 7)}: half of 1 is 4")
say("3.7", f"  check: 4 + 4 = 8, which is 1")
say("3.7", f"on 7: 2 × 5 = 10, {laps(10, 7)}: half of 3 is 5")
say("3.7", "on 12: half of 4 is 2 (2 × 2 = 4) and 8 (2 × 8 = 16 = 12 + 4)")
check([h for h in range(12) if 2 * h % 12 == 4] == [2, 8], "half of 4")
check([h for h in range(12) if 2 * h % 12 == 1] == [], "half of 1")
say("3.7", "on 12: half of 1: none, doubling lands only on 0, 2, 4, 6, 8, 10")
say("3.7", "12 = 2 × 6; 7 has no such split")
small_primes = [n for n in range(2, 14) if all(n % d for d in range(2, n))]
check(small_primes == [2, 3, 5, 7, 11, 13], "small primes")
check(all(997 % d for d in range(2, 997)) and all(101 % d for d in range(2, 101)), "101, 997 prime")
say("3.7", "primes: " + ", ".join(map(str, small_primes)) + ", ..., 101, 997")
say("3.7", "1,000 = 2 × 500: not prime, halving breaks as on 12")
say("3.7", f"one half on 7 by Fermat: 2^(7 - 2) = 2^5 = 32, {laps(32, 7)}: 4")
say("3.7", f"  7 - 2 = 5 copies: 2 × 2 × 2 × 2 × 2 = {2*2*2*2*2}")
check(pow(2, 5, 7) == 4, "fermat 7")
say("3.7", f"one third on 997: 998 = 3 × 332 + 2, no; 1995 = 3 × 665: 665")
say("3.7", f"  1 more than whole laps: 998, 1995, {3 * 997 + 1}, ...")
check(998 % 3 == 2 and 1995 == 3 * 665 and pow(3, -1, 997) == 665, "665")
say("3.7", f"  check: 3 × 665 = 1995, {laps(1995, 997)}")
say("3.7", f"258 × 665 = {258 * 665}, {laps(258 * 665, 997)}: 258 / 3 = 86")
check(258 * 665 % 997 == 86, "258/3")
say("3.7", f"258 = 3 × 86: the sum divides exactly")
check(257 * 665 % 997 == 418 and 3 * 418 % 997 == 257, "257/3")
say("3.7", f"257 × 665 = {g(257 * 665)}, {laps(257 * 665, 997)}: 418, "
           f"and 3 × 418 = {laps(3 * 418, 997)}: not 85.67")
P = 2**64 - 2**32 + 1
check(is_prime(P), "Field64 prime")
say("3.7", f"2^64 = {g(2**64)}")
say("3.7", f"2^32 = {g(2**32)}")
say("3.7", f"Field64: 2^64 - 2^32 + 1 = {g(P)}, prime")
say("3.7", f"  about {P / 10**18:.1f} billion billion hours")
say("3.7", f"2^64 on Field64: {g(2**64 % P)} = 2^32 - 1")
check(2**64 % P == 2**32 - 1, "2^64 mod p")
inv3 = pow(3, -1, P)
say("3.7", f"one third on Field64: {g(inv3)}")
say("3.7", f"  check: 3 × {inv3} = {3 * inv3} = 2 × p + 1")
check(3 * inv3 == 2 * P + 1, "inv3")

# --- 3.9 The run on Field64 (the seeded run's numbers, rechecked) ----------
run = {
    "Ananya": (92, [16548333439187698874, 7325419924693266570,
                    13019734774948203290]),
    "Bhuvan": (78, [12218867425214556325, 15501728730451871411,
                    9172891983162740984]),
    "Chitra": (88, [11447387345804869055, 3464920077622310993,
                    3534436645987404361]),
}
for who, (x, ps) in run.items():
    check(sum(ps) % P == x, who)
    n = sum(ps) // P
    say("3.9", f"{who}'s three pieces add up to {sum(ps) % P} on Field64 "
               f"({n} lap{'s' if n != 1 else ''})")
ta = (13019734774948203290 + 12218867425214556325 + 11447387345804869055) % P
tb = (16548333439187698874 + 9172891983162740984 + 3464920077622310993) % P
tc = (7325419924693266570 + 15501728730451871411 + 3534436645987404361) % P
check((ta, tb, tc) == (18239245476553044349, 10739401430558166530,
                       7914841231717958021), "run totals")
say("3.9", f"totals {ta}, {tb}, {tc}")
say("3.9", f"  add up to {(ta + tb + tc) % P} ({(ta + tb + tc) // P} laps)")
check(13019734774948203290 > 2**63 - 1, "past i64")
say("3.9", f"a piece past the end of an i64 ({g(2**63 - 1)}): "
           f"{g(13019734774948203290)}")
say("3.9", "messages: 3 × 2 = 6 pieces, 3 × 2 = 6 totals, 12 × 14 = 168 bytes")
t101 = [22, 45, 90]
check(sum(t101) % 101 == 56, "101 run")
say("3.9", "on 101: 22 + 45 = 67; 67 + 90 = 157, 157 - 101 = 56")

# --- 3.10 The referee: what huddle clock --values 10000 prints --------------
edges = 9 * 9
say("3.10", f"pairs: 9 × 9 = {edges} edge pairs + 10,000 random = {edges + 10000}")
say("3.10", f"answers: 4 × {edges + 10000} = {g(4 * (edges + 10000))}")
say("3.10", f"edge hours: 0, 1, 2, 3, 2^32 - 1, 2^32, 2^63 = {g(2**63)}, p - 2, p - 1")

# --- 3.12 Your turn ----------------------------------------------------------
say("3.12", "1. salary 5 on 7, pieces 4 and 6 handed away: 5 - 4 = 1; 1 - 6 "
            "below 0, 1 + 7 - 6 = 2 kept")
say("3.12", f"   check: 4 + 6 = 10, which is 3; 3 + 2 = 5")
check((4 + 6 + 2) % 7 == 5, "ex1")
tries = ", ".join(f"3 × {k} = {3 * k}" + (f", which is {3 * k % 7}"
                                           if 3 * k >= 7 else "")
                  for k in range(1, 6))
say("3.12", f"2. {tries}: one third on 7 is {pow(3, -1, 7)}")
say("3.12", f"   Fermat: 3^5 = {3**5}, {laps(3**5, 7)}")
check(pow(3, -1, 7) == 5 == pow(3, 5, 7), "ex2")
thirds = [t * inv3 % P for t in (ta, tb, tc)]
check(sum(thirds) % P == 86, "thirds")
for who, t, th in zip(("Ananya", "Bhuvan", "Chitra"), (ta, tb, tc), thirds):
    say("3.12", f"3. {who}: {t} × one third = {th}")
say("3.12", f"   the thirds add up to {sum(thirds) % P}")

# The Your turn answers (§3.12) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§3.12 ")))
    print("§3.12 Your turn: its answers print with --answers")
