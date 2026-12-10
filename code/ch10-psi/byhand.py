#!/usr/bin/env python3
"""Chapter 10 by hand: every number the chapter works with a pencil (and
the arithmetic it does on measured times and sizes), recomputed with the
standard library. One line per step, labelled with its section, in the
order the chapter shows them. hashlib's SHA-256 is a second, independent
SHA-256 from huddle's (veil's)."""

import sys
import hashlib

P, Q = 23, 11  # the 23-hour clock; 2's walk visits 11 hours


def sha(b):
    return hashlib.sha256(b).digest()


# The Your turn answers (§10.12) print only with --answers, so that running
# this script while reading the chapter does not give them away.
ANSWERS = "--answers" in sys.argv[1:]


def say(sec, text):
    if sec == "10.12" and not ANSWERS:
        return
    print(f"§{sec} {text}")


def mod_step(v, p=P):
    """'v = k × p + r, so r', or just v when it is already on the clock."""
    if v < p:
        return f"{v}"
    return f"{v} = {v // p} × {p} + {v % p}, so {v % p}"


def power_steps(h, k, p=P):
    """h^k on the clock, by repeated multiplying, every step written out."""
    steps, acc = [], h % p
    for _ in range(k - 1):
        v = acc * h
        steps.append(f"{acc} × {h} = {mod_step(v, p)}")
        acc = v % p
    return acc, steps


# Chapter 9's count, which opens this chapter.
say("10", f"1,000 × 1,000 = {1000 * 1000:,} equality tests")
say("10", f"{1000 * 1000:,} × 63 = {1000 * 1000 * 63:,} AND gates")
say("10", f"{1000 * 1000 * 63:,} × 32 = {1000 * 1000 * 63 * 32:,} bytes")

# 10.1: the ledger an imaginary Malini would give.
say("10.1", "Malini announces: the shared contacts, and each list's size")

# 10.2: Bhuvan's shortcut, by hand on a tiny phone book.
say("10.2", "tiny phone book 980 to 989: first 4 hex digits of SHA-256")
for k in range(980, 990):
    say("10.2", f"  {k}  {sha(str(k).encode()).hex()[:4]}")
sent = [sha(str(k).encode()).hex()[:4] for k in (983, 987)]
say("10.2", f"Bhuvan sends {sent[0]} and {sent[1]}: 983 and 987")
say("10.2", f"ten-digit numbers: 10^10 = {10**10:,}")
say("10.2", f"starting 98: 10^8 = {10**8:,} numbers")
# The measured rate: results/raw/ch10-crack.txt (3.32 million a second).
say("10.2", f"10,000,000,000 / 3,320,000 = {10**10 / 3_320_000:,.0f} s, "
    f"{10**10 / 3_320_000 / 60:.1f} minutes")

# 10.4: by hand on the 23-hour clock.
walk = sorted({pow(2, k, P) for k in range(Q)})
say("10.4", f"2's walk: {', '.join(map(str, walk))}")
squares = sorted({(x * x) % P for x in range(1, P)})
say("10.4", f"squares of 1 to 22: {', '.join(map(str, squares))} (the walk)")
say("10.4", f"5 × 5 = {mod_step(25)}; 7 × 7 = {mod_step(49)}")
names_c = ["Deepa", "Isha", "Kabir", "Meera"]
names_b = ["Isha", "Meera", "Sanjay"]
hour = {}
for n in names_c + names_b[2:]:
    b = sha(n.encode())[0]
    r = b % 22 + 1
    hour[n] = r * r % P
    say("10.4", f"{n}: first byte {b}; {b} = {b // 22} × 22 + {b % 22}, "
        f"plus 1 is {r}; {r} × {r} = {mod_step(r * r)}")
say("10.4", "Chitra: " + ", ".join(f"{n} {hour[n]}" for n in names_c))
say("10.4", "Bhuvan: " + ", ".join(f"{n} {hour[n]}" for n in names_b))
c_key, b_key = 3, 5
once_c, once_b = {}, {}
for n in names_c:
    once_c[n], steps = power_steps(hour[n], c_key)
    say("10.4", f"Chitra locks {n}: {hour[n]}^3: " + "; ".join(steps))
for n in names_b:
    once_b[n], steps = power_steps(hour[n], b_key)
    say("10.4", f"Bhuvan locks {n}: {hour[n]}^5: " + "; ".join(steps))
twice_c, twice_b = {}, {}
for n in names_c:
    twice_c[n], steps = power_steps(once_c[n], b_key)
    say("10.4", f"Bhuvan locks Chitra's {n} again: {once_c[n]}^5: "
        + "; ".join(steps))
for n in names_b:
    twice_b[n], steps = power_steps(once_b[n], c_key)
    say("10.4", f"Chitra locks Bhuvan's {n} again: {once_b[n]}^3: "
        + "; ".join(steps))
say("10.4", "double-locked, Chitra's: "
    + ", ".join(f"{n} {twice_c[n]}" for n in names_c))
say("10.4", "double-locked, Bhuvan's: "
    + ", ".join(f"{n} {twice_b[n]}" for n in names_b))
shared = [n for n in names_c if twice_c[n] in twice_b.values()]
say("10.4", f"shared: {', '.join(shared)}")
say("10.4", f"3 × 5 = 15; 15 - 11 = 4, so raising to 15 is raising to 4: "
    + ", ".join(f"{hour[n]}^4 = {pow(hour[n], 4, P)}"
                for n in names_c + names_b[2:]))
assert all(pow(hour[n], 4, P) == twice_c[n] for n in names_c)
# The seeded run's shuffled orders (results/raw/ch10-tiny.txt).
order_c = ["Deepa", "Isha", "Meera", "Kabir"]
order_b = ["Meera", "Isha", "Sanjay"]
say("10.4", "Chitra sends, shuffled: "
    + " ".join(str(once_c[n]) for n in order_c))
say("10.4", "Bhuvan sends, shuffled: "
    + " ".join(str(once_b[n]) for n in order_b))
say("10.4", "Chitra sends back his, in his order: "
    + " ".join(str(twice_b[n]) for n in order_b))
say("10.4", "Bhuvan sends back hers, in her order: "
    + " ".join(str(twice_c[n]) for n in order_c))

# 10.5: why Bhuvan cannot test a guess, and the walk's size.
say("10.5", "a guess needs Chitra's key: 10 keys to try on this clock")

# 10.6: the real clock.
say("10.6", f"2,048 bits = {2048 // 8} bytes per hour")
say("10.6", f"8 SHA-256 blocks of 32 bytes = {8 * 32} bytes")
say("10.6", f"a 256-bit key: 2,048 / 256 = {2048 // 256} times fewer squarings")
say("10.6", "a key of at least 225 bits for ffdhe2048 (RFC 7919, A.1)")
say("10.6", f"1,000 contacts: 1,000 locks of hers + 1,000 of his = "
    f"{2000:,} locks per friend")
# Measured: results/raw/ch10-speed.txt (medians 19.97 ms and 2.50 ms).
say("10.6", f"19.97 / 2.50 = {19.97 / 2.50:.1f} times faster")
say("10.6", f"2,000 × 2.50 ms = {2000 * 2.50 / 1000:.2f} s")

# 10.8: bytes on the wire.
for n in (1000, 10000):
    body = n * 256
    say("10.8", f"{n:,} × 256 = {body:,} bytes, plus 5 = {body + 5:,}")
    say("10.8", f"two messages each way: 2 × {body + 5:,} = "
        f"{2 * (body + 5):,} bytes sent by each friend")
say("10.8", f"2,016,000,000 / 512,010 = {2016000000 / 512010:,.0f} times fewer")
# Measured: results/raw/ch10-psi-1000-runs.txt (Chitra's 5 runs) and
# results/raw/ch10-psi-10000.txt (Chitra's 3 runs).
runs = sorted([5.15, 5.14, 5.13, 5.22, 5.16])
say("10.8", f"5 runs of 1,000: median {runs[2]:.2f} s, min {runs[0]:.2f}, "
    f"max {runs[-1]:.2f}")
runs = sorted([51.44, 51.14, 51.61])
say("10.8", f"3 runs of 10,000: median {runs[1]:.2f} s, min {runs[0]:.2f}, "
    f"max {runs[-1]:.2f}")
say("10.8", f"four messages at 50 ms: 4 × 50 = {4 * 50} ms")
say("10.8", f"512,010 × 8 / 10,000,000 = {512010 * 8 / 10_000_000:.2f} s")

# 10.9: a million each.
say("10.9", f"2,000,000 × 2.50 ms = {2_000_000 * 2.5 / 1000:,.0f} s, "
    f"{2_000_000 * 2.5 / 1000 / 60:.0f} minutes")
say("10.9", f"2,000,000 × 256 = {2_000_000 * 256:,} bytes")
say("10.9", f"2^20 = {2**20:,}")
say("10.9", f"KKRT, 2^24: 58,567 / 13,529 = {58567 / 13529:.2f}")

# 10.10: the prefixes.
# 10.10: the owner undoes her own lock: key 3, then key 4, is 12 lots of
# steps, one lap of 11 and 1 more.
undo, steps = power_steps(13, 4)
assert (3 * 4) % Q == 1 and undo == 18, "undo the lock"
say("10.10", f"undo key 3 with key 4: 3 × 4 = 12 = 1 × 11 + 1; Isha's 13, "
    f"to the power 4: {'; '.join(steps)}: back to 18")
say("10.10", f"Google: 2 bytes = 16 bits, 2^16 = {2**16:,} prefixes")
say("10.10", f"Apple: 15 bits, 2^15 = {2**15:,} buckets")
say("10.10", f"Apple: 1,500,000,000 / 32,768 = {1_500_000_000 / 2**15:,.0f}"
    " passwords per bucket")

# 10.11: what the bytes say.
say("10.11", f"100 × 256 = {100 * 256:,} bytes per message")

# 10.12: the exercises (answers in answers/README.md).
v8 = sha(b"Varun")[0] % 22 + 1
say("10.12", f"Varun: hour {(v8 * v8) % P}; Nisha: hour "
    f"{((sha(b'Nisha')[0] % 22 + 1) ** 2) % P}")
for name, h in (("Varun", 8), ("Nisha", 4)):
    cb = pow(pow(h, 7, P), 2, P)
    bc = pow(pow(h, 2, P), 7, P)
    say("10.12", f"{name}: Chitra (7) then Bhuvan (2): {pow(h, 7, P)}, then "
        f"{cb}; Bhuvan then Chitra: {pow(h, 2, P)}, then {bc}")
say("10.12", "12 × 12 = 144 = 6 × 23 + 6, so 6")
say("10.12", "tiny phone book 970 to 979: first 4 hex digits of SHA-256")
for k in range(970, 980):
    say("10.12", f"  {k}  {sha(str(k).encode()).hex()[:4]}")
say("10.12", f"Bhuvan sends {sha(b'973').hex()[:4]} and "
    f"{sha(b'978').hex()[:4]}: 973 and 978")
if not ANSWERS:
    print("§10.12 Your turn: its answers print with --answers")
