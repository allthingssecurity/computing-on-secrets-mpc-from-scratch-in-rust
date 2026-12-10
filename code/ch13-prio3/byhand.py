#!/usr/bin/env python3
"""Chapter 13 by hand: every number the chapter works with a pencil (byte
orders, the sponge's sizes, the labels' bytes, the sizes of every share, one
Prio3Count report's arithmetic, the bytes and times of the club's runs),
recomputed with the standard library. One line per step, labelled with its
section, in the order the chapter shows them. The exercises' answers
(§13.yourturn) print only with --answers.

Nothing here reads the CFRG's vector files: the few bytes the chapter quotes
from Prio3Count_0.json and Prio3Sum_0.json are typed in below."""

import sys

ANSWERS = "--answers" in sys.argv[1:]
F64 = 2**64 - 2**32 + 1  # Field64's p
F128 = 2**66 * 4611686018427387897 + 1  # Field128's p


def say(sec, text):
    if sec == "13.yourturn" and not ANSWERS:
        return
    print(f"§{sec} {text}")


def spaced(b):
    return " ".join(f"{x:02x}" for x in b)


def le(n, size):
    return n.to_bytes(size, "little")


def be(n, size):
    return n.to_bytes(size, "big")


def from_le(b):
    return int.from_bytes(b, "little")


def from_be(b):
    return int.from_bytes(b, "big")


# 13.2: same length, different meaning.
say("13.2", f"258 = 1 × 256 + 2; little-endian in 8 bytes: {spaced(le(258, 8))}")
say("13.2", f"258 big-endian in 8 bytes: {spaced(be(258, 8))}")
one_ch12 = be(1, 8)
say("13.2", f"chapter 12 sent the vote 1 as {spaced(one_ch12)}")
for box in range(8):
    say("13.2", f"box {box + 1}: chapter 12 wrote {one_ch12[box]:02x}, a little-endian "
        f"reader counts it in {256 ** box:,}s")
say("13.2", f"read little-endian: 1 × 256^7 = 2^56 = {from_le(one_ch12)}")
say("13.2", f"256 = 2^8, so seven 256s are 7 × 8 = {7 * 8} twos; 2^56 is about "
    f"{from_le(one_ch12) / 10**15:.0f} thousand million million")
say("13.2", f"2^56 < p = {F64}: {from_le(one_ch12) < F64}, so it is accepted "
    "as a number")
say("13.2", f"chapter 12's pieces per server: 6 numbers × 8 = {6 * 8} bytes; "
    "Prio3Count's Leader share: 48 bytes")
say("13.2", f"Field128 p has {len(str(F128))} digits")

# 13.3: the sponge.
for name, rate in (("TurboSHAKE128", 168), ("TurboSHAKE256", 136)):
    say("13.3", f"{name}: state 25 × 8 = {25 * 8} bytes = {25 * 64} bits; "
        f"rate {rate}, capacity 200 - {rate} = {200 - rate} bytes")
say("13.3", "rounds: TurboSHAKE 12, SHA-3 and SHAKE 24 (the last 12 of the 24)")
m = bytes([0xFF, 0xFF, 0xFF])
block = bytearray(168)
block[:3] = m
block[3] ^= 0x01
block[167] ^= 0x80
say("13.3", f"M = ff ff ff, D = 01, one 168-byte block: {spaced(block[:5])} "
    f"... {spaced(block[-2:])}, {block.count(0)} zero bytes")
say("13.3", "RFC 9861: TurboSHAKE128(ff ff ff, D = 01, 32 bytes) starts "
    "bf 32 3f 94")
for n in (0, 3, 60, 167, 168, 335, 1000):
    say("13.3", f"a message of {n} bytes: ({n} + 1) / 168 rounded up = "
        f"{-(-(n + 1) // 168)} block(s)")

# 13.5: the seed instead of the pieces. Numbers per share, from the draft's
# sizes (section 7.4): wire_len is the next power of 2 above calls + 1, the
# product curve has 2 × (wire_len - 1) + 1 heights.


def next_pow2(n):
    p = 1
    while p < n:
        p *= 2
    return p


def sizes(name, size, meas, arity, calls, blind):
    wire = next_pow2(calls + 1)
    heights = 2 * (wire - 1) + 1
    proof = arity + heights
    leader = (meas + proof) * size + (32 if blind else 0)
    helper = 32 + (32 if blind else 0)
    full = leader
    return name, meas, arity, heights, proof, leader, helper, full - helper


rows = [
    sizes("Prio3Count", 8, 1, 2, 1, False),
    sizes("Prio3Sum, max 255", 8, 8, 1, 8, False),
    sizes("Prio3Histogram, 4/2", 16, 4, 4, 2, True),
    sizes("Prio3Histogram, 100/10", 16, 100, 20, 10, True),
]
for name, meas, arity, heights, proof, leader, helper, saved in rows:
    say("13.5", f"{name}: {meas} measurement numbers + proof {arity} seeds "
        f"+ {heights} heights = {proof}; Leader {leader} B, Helper {helper} B, "
        f"saved {saved} B")
say("13.5", f"Prio3Count Leader: (1 + 5) × 8 = {(1 + 5) * 8}")
say("13.5", f"Prio3Sum Leader: (8 + 32) × 8 = {(8 + 32) * 8}")
say("13.5", f"Prio3Histogram 4/2 Leader: (4 + 11) × 16 + 32 = "
    f"{(4 + 11) * 16} + 32 = {(4 + 11) * 16 + 32}")
say("13.5", f"bits of max 255: {(255).bit_length()}; of 1337: "
    f"{(1337).bit_length()}")
say("13.5", f"Field128 p = 2^128 - 7 × 2^66 + 1: {F128 == 2**128 - 7 * 2**66 + 1}"
    f", {F128}")
say("13.5", f"Field128 p in hex: {F128:#x}")

# 13.6: the labels.
CTX = b"some application"


def dst(algo, usage, ctx=b""):
    return bytes([18, 0]) + be(algo, 4) + be(usage, 2) + ctx


d = dst(1, 1, CTX)
say("13.6", f"dst for Prio3Count, usage 1: {spaced(d[:8])} + "
    f"\"some application\" ({len(CTX)} bytes) = {len(d)} bytes")
say("13.6", f"version 0x12 = {0x12}; length 24 = 0x{24:02x}, little-endian "
    f"in 2 bytes: {spaced(le(24, 2))}")
stretch = le(len(d), 2) + d + bytes([32]) + bytes(range(32)) + bytes([1])
say("13.6", f"the stretch's input: 2 + {len(d)} + 1 + 32 + 1 = {len(stretch)} "
    "bytes, one block")
for algo, name in ((1, "Count"), (2, "Sum"), (3, "SumVec"), (4, "Histogram"),
                   (5, "MultihotCountVec")):
    say("13.6", f"algorithm id {name}: {spaced(be(algo, 4))}")
usages = ["measurement share", "proof share", "joint randomness",
          "prove randomness", "query randomness", "joint rand seed",
          "joint rand part"]
for i, u in enumerate(usages, 1):
    say("13.6", f"usage {i} ({u}): {spaced(be(i, 2))}")

# 13.8: one report of Prio3Count_0.json, by hand.
h = from_le(bytes.fromhex("cda1e92557cd8bb3"))
say("13.8", f"the Helper's first 8 bytes cd a1 e9 25 57 cd 8b b3, read "
    f"backwards: {h:#018x} = {h}")
lead = (1 - h) % F64
say("13.8", f"1 - {h} + p = {lead}")
say("13.8", f"as 8 bytes, little-endian: {spaced(le(lead, 8))}")
say("13.8", f"{lead} + {h} = {lead + h} = p + {lead + h - F64}")
s0, s1 = 11057084272591416128, 166766514099121386
say("13.8", f"proof[2], the product at spot 1: {s0} × {s1} on Field64 = "
    f"{s0 * s1 % F64}")
say("13.8", "proof[4], the product at spot -1: 1 × 1 = 1")
u, w, g = 11867192393719177872, 11923404387360188133, 17808929571276167474
say("13.8", f"u(t) × w(t) on Field64 = {u * w % F64}; g(t) = {g}: "
    f"{u * w % F64 == g}")
say("13.8", f"Leader 48 = 8 vote + 5 × 8 proof = {8 + 5 * 8}; Helper 32")

# 13.9: every published answer.
files = {"Prio3Count_0": 11, "Prio3Count_1": 15, "Prio3Count_2": 43,
         "Prio3Histogram_0": 11, "Prio3Histogram_1": 15,
         "Prio3Histogram_2": 83, "Prio3Sum_0": 11, "Prio3Sum_1": 15,
         "Prio3Sum_2": 67}
say("13.9", f"{len(files)} files that must match, "
    f"{' + '.join(str(v) for v in files.values())} = "
    f"{sum(files.values())} byte strings")
say("13.9", f"bad-report files: 4 + 4 = {4 + 4}; all files {len(files) + 8}")
say("13.9", f"Prio3Sum_2: max 1337, 8 reports, answer 1521")
say("13.9", f"max 1337 in 11 bits: top bit worth 1337 - (2^10 - 1) = "
    f"{1337 - (2**10 - 1)}, and 1023 + 314 = {1023 + 314}")

# 13.10: the referee's answers.
say("13.10", f"sum: 97 + 89 + 88 + 94 + 0 + 255 = {97 + 89 + 88 + 94 + 0 + 255}")
say("13.10", f"count: 1 + 0 + 1 + 1 + 0 + 1 = {1 + 0 + 1 + 1 + 0 + 1}")
say("13.10", "histogram 0 3 1 1 2 1: boxes "
    f"{[[0, 3, 1, 1, 2, 1].count(b) for b in range(4)]}")
say("13.9", f"Python reference: 5 kinds × 200 reports × 8 byte strings = "
    f"{5 * 200 * 8}")

# 13.11: the club's runs.
say("13.11", f"phone to Leader: 16 nonce + 48 = {16 + 48} bytes; to Helper: "
    f"16 + 32 = {16 + 32}; a report {16 + 48 + 16 + 32} bytes")
say("13.11", f"envelope: 4 length + 1 tag + 1 who + 2 public length = "
    f"{4 + 1 + 1 + 2}; Leader receives 6 × (64 + 8) = {6 * 72}, Helper "
    f"6 × (48 + 8) = {6 * 56}")
key = 5 + 32
ver = 5 + 6 * (1 + 32)
agg = 5 + 8
say("13.11", f"Leader sends: key {key} + verifier shares {ver} + aggregate "
    f"{agg} = {key + ver + agg}")
say("13.11", f"Helper sends: hello {5 + 1} + {ver} + {agg} = {6 + ver + agg}")
say("13.11", f"chapter 12, a vote: 48 + 48 = {48 + 48} bytes of pieces; "
    f"Prio3Count: 48 + 32 = {48 + 32} (and 2 × 16 of nonce)")
say("13.11", f"chapter 12, an 8-bit sum: 640 B; Prio3Sum max 255: "
    f"320 + 32 = {320 + 32} B")
say("13.11", f"salaries 97 + 89 + 88 + 94 = {97 + 89 + 88 + 94}")
say("13.11", "histogram 0 2 2 1 3 and Lalit's 2 left out: boxes 1 1 2 1")
# The medians of results/raw/ch13-speed.txt (Apple M4 Pro, --release).
lead_us = 9.5
say("13.11", f"a million votes at {lead_us} µs each: {lead_us * 1e6 / 1e6:.1f} s "
    "for one server's first step")

# Your turn.
b = bytes.fromhex("6dcfc878dd3eacab")
x = from_le(b)
say("13.yourturn", f"1. {spaced(b)} read backwards: {x:#018x} = {x}, "
    f"below p: {x < F64}")
say("13.yourturn", f"1. read the wrong way: {from_be(b):#018x} = {from_be(b)}")
c, s = dst(1, 1), dst(2, 1)
# Bytes counted from 1, as the chapter's dst table counts them.
diff = [i + 1 for i in range(8) if c[i] != s[i]]
say("13.yourturn", f"2. Count {spaced(c)}, Sum {spaced(s)}: byte(s) {diff} "
    "differ, counting from 1")
say("13.yourturn", f"3. 4 × 16 = {4 * 16}, 11 × 16 = {11 * 16}, blind 32: "
    f"{4 * 16 + 11 * 16 + 32}")
hh = 12345678901234567
m1, m2 = 1, 0
say("13.yourturn", f"4. one helper piece h = {hh}: Leader pieces "
    f"{(m1 - hh) % F64} and {(m2 - hh) % F64}, difference "
    f"{((m1 - hh) - (m2 - hh)) % F64}")
