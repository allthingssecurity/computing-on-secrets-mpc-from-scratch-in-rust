#!/usr/bin/env python3
"""Chapter 9 by hand: every number the chapter works with a pencil, worked
again by a second, independent calculator (Python, standard library only).
One line per step, labelled with its section, in the order the chapter
shows them. Keys are one byte (0 to 255) in the by-hand examples; "^" is
XOR, bit by bit. The one-byte hash H(k, t) is the first byte of SHA-256 of
the two bytes k and t: hashlib does it here, a different SHA-256 from
huddle's.

    python3 ch09-half-gates/byhand.py              (from the code folder)
    python3 ch09-half-gates/byhand.py --answers    (adds the §9.12 Your turn answers)
    python3 ch09-half-gates/byhand.py | grep -F '§9.4'

The timings in §9.9 are measured, not worked: they are copied from
results/raw/ch09-speed.txt and lab-swanky-mac.txt, and only the arithmetic
on them is done here.
"""
import sys
import hashlib

out = []


def say(sec, text):
    out.append(f"§{sec} {text}")


def check(cond, what):
    if not cond:
        raise SystemExit(f"byhand.py: wrong: {what}")


def bits(x):
    b = format(x, "08b")
    return b[:4] + " " + b[4:]


def H(k, t):
    """The one-byte hash: the first byte of SHA-256 of (k, t)."""
    return hashlib.sha256(bytes([k, t])).digest()[0]


def dot(k):
    return k & 1


AND, XOR, INV = 6400, 28176, 2087        # the Bristol AES-128 (chapter 7)

# §9.1 The wall: where chapter 8's 2.2 MB goes.
A, B, C = 97, 89, 88
say("9.1", f"salaries (thousands a month): Ananya {A}, Bhuvan {B}, Chitra {C}")
ch8 = (AND + XOR) * 64
say("9.1", f"chapter 8: ({AND} + {XOR}) * 64 = {ch8:,} bytes of trays")
check(ch8 == 2212864, "ch8")
xb, ab = XOR * 64, AND * 64
say("9.1", f"XOR trays {XOR} * 64 = {xb:,} bytes ({xb / ch8 * 100:.1f}%); "
    f"AND trays {AND} * 64 = {ab:,} bytes ({ab / ch8 * 100:.1f}%)")
say("9.1", f"XOR gates: {XOR} of {AND + XOR} = {XOR / (AND + XOR) * 100:.1f}% "
    "of the trays")
mbit = 10_000_000
say("9.1", f"at 10 Mbit/s (arithmetic, not measured): {ch8:,} * 8 / 10,000,000 "
    f"= {ch8 * 8 / mbit:.2f} s")
sc = 141 ^ 219
say("9.1", f"Bhuvan's shortcut on chapter 8's keys: 141 ^ 219 = {bits(141)} ^ {bits(219)} = "
    f"{bits(sc)} = {sc}; the output's keys are 105 and 22")
check(sc == 86 and sc not in (105, 22), "shortcut")
sha8 = (22573 + 110644) * 64
say("9.1", f"SHA-256 in chapter 8's trays: {sha8:,} bytes; at 10 Mbit/s "
    f"{sha8 * 8 / mbit:.2f} s")

# §9.2 One offset for every wire.
x0, x1, y0 = 37, 200, 114
d = x0 ^ x1
say("9.2", f"offset = 37 ^ 200 = {bits(37)} ^ {bits(200)} = {bits(d)} = {d}")
check(d == 237, "offset")
y1 = y0 ^ d
say("9.2", f"y's 1-key = 114 ^ 237 = {bits(114)} ^ {bits(237)} = {bits(y1)} = {y1}")
check(y1 == 159, "y1")
say("9.2", f"check: 37 ^ 237 = {37 ^ 237}; 200 ^ 237 = {200 ^ 237}")
say("9.2", f"dots: 37 odd (1), 200 even (0); 114 even (0), 159 odd (1); "
    f"237 odd, so the two keys of a wire always differ in the dot")
check(dot(d) == 1 and dot(x0) != dot(x1) and dot(y0) != dot(y1), "dots")
z0 = x0 ^ y0
say("9.2", f"XOR gate's 0-key = 37 ^ 114 = {bits(37)} ^ {bits(114)} = "
    f"{bits(z0)} = {z0}")
z1 = z0 ^ d
say("9.2", f"its 1-key = 87 ^ 237 = {bits(87)} ^ {bits(237)} = {bits(z1)} = {z1}")
check((z0, z1) == (87, 186), "xor out")
for x in (0, 1):
    for y in (0, 1):
        kx, ky = (x0, x1)[x], (y0, y1)[y]
        got = kx ^ ky
        want = (z0, z1)[x ^ y]
        check(got == want, "xor row")
        say("9.2", f"x = {x}, y = {y}: Bhuvan holds {kx} and {ky}; "
            f"{kx} ^ {ky} = {got}, the {x ^ y}-key")
say("9.2", f"in bits: 200 ^ 159 = {bits(200)} ^ {bits(159)} = {bits(200 ^ 159)} = "
    f"{200 ^ 159}")
say("9.2", "the offset twice: 200 ^ 159 = (37 ^ 237) ^ (114 ^ 237) = 37 ^ 114 "
    "= 87, since 237 ^ 237 = 0")
say("9.2", f"one in, one out: 200 ^ 114 = {200 ^ 114} = 87 ^ 237")
check(200 ^ 114 == 186, "one offset")
say("9.2", f"NOT: out 0-key = in 1-key: for x, 0-key {x1}, 1-key {x0}")

# §9.3 The count with free XOR.
fx = AND * 64
say("9.3", f"free XOR: {AND} AND * 64 = {fx:,} bytes; XOR and NOT: 0")
check(fx == 409600, "free xor")
say("9.3", f"{ch8:,} / {fx:,} = {ch8 / fx:.2f} times smaller")
# §9.4 Row reduction, on chapter 8's dotted tray: box 0 opens with 200 and
# 114 (gate 0), pad = first byte of SHA-256(200, 114, 0).
pad0 = hashlib.sha256(bytes([200, 114, 0])).digest()[0]
check(pad0 == 135 and 58 ^ pad0 == 189, "chapter 8 box 0")
say("9.4", f"row reduction: chapter 8's box 0, keys 200 and 114, pad {pad0}; "
    f"it held 58 ^ {pad0} = {58 ^ pad0}; with the output 0-key {pad0}: "
    f"{pad0} ^ {pad0} = {pad0 ^ pad0}")
say("9.4", f"row reduction: {AND} * 3 * 16 = {AND * 48:,} bytes")

# §9.4 Half-gates: the split of y.
say("9.4", "y = r ^ s: Ananya's coin r is the dot of y's 0-key; Bhuvan's dot "
    "s on the y-key he holds is y ^ r")
for r in (0, 1):
    for y in (0, 1):
        s = y ^ r
        say("9.4", f"r = {r}, y = {y}: s = {y} ^ {r} = {s}")
rows = []
for a in (0, 1):
    for r in (0, 1):
        for s in (0, 1):
            lhs, rhs = a & (r ^ s), (a & r) ^ (a & s)
            check(lhs == rhs, "split")
            rows.append((a, r, s, a & r, a & s, lhs))
say("9.4", "x AND (r ^ s) = (x AND r) ^ (x AND s) for all 8 rows: "
    + "; ".join(f"x{a} r{r} s{s}: {ar} ^ {as_} = {v}" for a, r, s, ar, as_, v in rows))
r = dot(y0)
say("9.4", f"her coin r = dot of 114 = {r}")
hx0, hx1, hy0, hy1 = H(37, 0), H(200, 0), H(114, 1), H(159, 1)
say("9.4", f"hashes: H(37, 0) = {hx0}, H(200, 0) = {hx1}, H(114, 1) = {hy0}, "
    f"H(159, 1) = {hy1}")
check((hx0, hx1, hy0, hy1) == (187, 240, 65, 208), "hashes")
# Her half, x AND r, opened by x's key: the box for dot 0 is zeros.
say("9.4", "her half: x AND 0 = 0 for both keys; the key with dot 0 is 200, "
    f"so her half's 0-key is H(200, 0) = {hx1}")
her_box = hx0 ^ hx1 ^ (d if r else 0)
say("9.4", f"her box (opened with 37, dot 1): 240 ^ H(37, 0) = 240 ^ 187 = "
    f"{bits(240)} ^ {bits(187)} = {bits(her_box)} = {her_box}")
check(her_box == 75, "her box")
her0 = hx1
say("9.4", f"his half: the key with dot 0 is 114 (y = 0), so his half's 0-key "
    f"is H(114, 1) = {hy0}")
his0 = hy0
his_box = his0 ^ x0 ^ hy1
say("9.4", f"his box (opened with 159, dot 1): his 0-key ^ x's 0-key ^ H(159, 1) "
    f"= 65 ^ 37 ^ 208")
say("9.4", f"  65 ^ 37 = {bits(65)} ^ {bits(37)} = {bits(65 ^ 37)} = {65 ^ 37}; "
    f"100 ^ 208 = {bits(100)} ^ {bits(208)} = {bits(his_box)} = {his_box}")
check(his_box == 180, "his box")
out0 = her0 ^ his0
say("9.4", f"output 0-key = 240 ^ 65 = {bits(240)} ^ {bits(65)} = {bits(out0)} "
    f"= {out0}; 1-key = 177 ^ 237 = {bits(177)} ^ {bits(237)} = "
    f"{bits(out0 ^ d)} = {out0 ^ d}")
check((out0, out0 ^ d) == (177, 92), "out")
say("9.4", "Ananya sends two boxes: 75 and 180")
# Bhuvan, x = 1, y = 1: keys 200 and 159.
say("9.4", "Bhuvan holds 200 (dot 0) and 159 (dot 1)")
f1 = H(200, 0)
say("9.4", f"her half: dot 0, no box: H(200, 0) = {f1}")
step = hy1 ^ his_box
say("9.4", f"his half: dot 1, his box: H(159, 1) ^ 180 = 208 ^ 180 = "
    f"{bits(208)} ^ {bits(180)} = {bits(step)} = {step}")
s2 = step ^ 200
say("9.4", f"  then ^ his x-key 200: 100 ^ 200 = {bits(100)} ^ {bits(200)} = "
    f"{bits(s2)} = {s2}")
check(s2 == 172 and s2 == his0 ^ d, "his half")
say("9.4", f"  172 = 65 ^ 237, his half's 1-key: x AND s = 1 AND 1 = 1")
got = f1 ^ s2
say("9.4", f"answer key: 240 ^ 172 = {bits(240)} ^ {bits(172)} = {bits(got)} = "
    f"{got}, the 1-key: 1 AND 1 = 1")
check(got == 92, "and 11")
for x in (0, 1):
    for y in (0, 1):
        kx, ky = (x0, x1)[x], (y0, y1)[y]
        a = H(kx, 0) ^ (her_box if dot(kx) else 0)
        b = H(ky, 1) ^ ((his_box ^ kx) if dot(ky) else 0)
        check(a ^ b == (out0, out0 ^ d)[x & y], "and row")
        say("9.4", f"x = {x}, y = {y}: keys {kx}, {ky}; dots {dot(kx)} {dot(ky)}; "
            f"halves {a} and {b}; {a} ^ {b} = {a ^ b}, the {x & y}-key")
say("9.4", "hashes per AND: Ananya 4, Bhuvan 2")

# §9.5 The new count.
hg = AND * 32
say("9.5", f"half-gates: {AND} * 2 * 16 = {AND} * 32 = {hg:,} bytes")
check(hg == 204800, "hg")
for name, v in (("chapter 8", ch8), ("free XOR", fx), ("free XOR and row reduction", AND * 48),
                ("half-gates", hg)):
    say("9.5", f"{name}: {v:,} bytes = {v / 2**10:.1f} KiB; {ch8 / v:.1f} times "
        f"smaller than chapter 8; at 10 Mbit/s {v * 8 / mbit:.2f} s")
say("9.5", f"half-gates against free XOR: {fx:,} / {hg:,} = {fx / hg:.0f}")
say("9.5", f"comparator: chapter 8 254 * 64 = {254 * 64:,}; half-gates 64 * 32 = "
    f"{64 * 32:,}")
say("9.5", f"SHA-256: 22573 * 32 = {22573 * 32:,} bytes (chapter 8: {sha8:,})")

# §9.7 and §9.8: the bytes on the wire (5 bytes of length
# and tag per message, as in chapter 8).
circ = 64 * 32 + 1 + 5
her = 64 * 16 + 5
sent_a = circ + her + 261 + (64 * 32 + 5)
say("9.7", f"comparator: boxes 64 * 32 + 1 + 5 = {circ}; Ananya sends {circ} + "
    f"{her} + 261 + {64 * 32 + 5} = {sent_a} (chapter 8: 19605)")
check(sent_a == 5397, "comparator bytes")
say("9.7", f"Bhuvan sends 64 * 256 + 5 = {64 * 256 + 5} + 21 = {64 * 256 + 26}")
aes_c = hg + 16 + 5
a_all = aes_c + (128 * 16 + 5) + 261 + (128 * 32 + 5)
b_all = (128 * 256 + 5) + (128 * 16 + 5)
say("9.8", f"AES: boxes {hg} + 16 + 5 = {aes_c}; Ananya sends {aes_c} + "
    f"{128 * 16 + 5} + 261 + {128 * 32 + 5} = {a_all}; Bhuvan {128 * 256 + 5} + "
    f"{128 * 16 + 5} = {b_all}")
check((aes_c, a_all, b_all) == (204821, 211236, 34826), "aes bytes")
say("9.8", f"chapter 8's AES: 2219300 bytes from Ananya; {2219300 / a_all:.1f} "
    "times more")
say("9.8", f"the boxes are {aes_c / a_all * 100:.1f}% of what Ananya sends")
say("9.8", f"128 slow OTs at 12.7 a second: 128 / 12.7 = {128 / 12.7:.1f} s")

# §9.9 How fast: measured medians (copied from results/raw), then arithmetic.
G_AES, E_AES = 9.70, 4.97            # ms, half-gates with fixed-key AES
G_SHA, E_SHA = 7.61, 3.84            # ms, half-gates with SHA-256
G_FX, E_FX = 7.66, 2.08              # ms, free XOR (SHA-256 pads)
G_8, E_8 = 40.18, 10.12               # ms, chapter 8
BLOCK = 191.2                        # ns, one veil AES block
SW_G, SW_E = 128.48, 104.84          # µs, swanky (lab-swanky-mac.txt)
gb = 4 * AND * 2
eb = 2 * AND * 2
say("9.9", f"Ananya: 4 hashes * {AND} = {4 * AND:,} hashes, 2 AES blocks each: "
    f"{gb:,} blocks; * {BLOCK} ns = {gb * BLOCK / 1e6:.2f} ms (measured {G_AES:.2f} ms)")
say("9.9", f"Bhuvan: 2 hashes * {AND} = {2 * AND:,} hashes, {eb:,} blocks; "
    f"* {BLOCK} ns = {eb * BLOCK / 1e6:.2f} ms (measured {E_AES:.2f} ms)")
say("9.9", f"against swanky: garbling {G_AES:.2f} ms / {SW_G} µs = "
    f"{G_AES * 1000 / SW_G:.0f} times; opening {E_AES:.2f} ms / {SW_E} µs = "
    f"{E_AES * 1000 / SW_E:.0f} times")
say("9.9", f"with SHA-256: {G_SHA:.2f} ms / {SW_G} µs = {G_SHA * 1000 / SW_G:.0f} times; "
    f"{E_SHA:.2f} ms / {SW_E} µs = {E_SHA * 1000 / SW_E:.0f} times")
say("9.9", f"swanky's garbling, all of it counted as AES: {SW_G * 1000:.0f} ns / "
    f"{gb:,} blocks = {SW_G * 1000 / gb:.1f} ns a block (veil: {BLOCK} ns)")
say("9.9", f"{BLOCK} / {SW_G * 1000 / gb:.1f} = {BLOCK / (SW_G * 1000 / gb):.0f}")
say("9.9", f"against chapter 8: garbling {G_8:.2f} / {G_AES:.2f} = {G_8 / G_AES:.1f} times; "
    f"opening {E_8:.2f} / {E_AES:.2f} = {E_8 / E_AES:.1f} times")
say("9.9", f"free XOR opens with 1 hash per AND, half-gates with 2: {E_FX:.2f} ms "
    f"against {E_SHA:.2f} ms (both SHA-256)")
say("9.9", f"swanky: 1 s / {SW_G} µs = {1e6 / SW_G:,.0f} garbled AES a second; "
    f"huddle {1000 / G_AES:.0f}")

# §9.12 Your turn.
D = 105
say("9.12", f"exercise 1: offset 105; x 66 and 66 ^ 105 = {bits(66)} ^ {bits(105)} "
    f"= {bits(66 ^ D)} = {66 ^ D}")
say("9.12", f"  y 141 and 141 ^ 105 = {bits(141)} ^ {bits(105)} = {bits(141 ^ D)} "
    f"= {141 ^ D}")
o = 66 ^ 141
say("9.12", f"  out 0-key 66 ^ 141 = {bits(o)} = {o}; 1-key {o} ^ 105 = "
    f"{bits(o ^ D)} = {o ^ D}")
say("9.12", f"  Bhuvan 43 ^ 141 = {bits(43)} ^ {bits(141)} = {bits(43 ^ 141)} = "
    f"{43 ^ 141}, the 1-key")
check((66 ^ D, 141 ^ D, o, o ^ D, 43 ^ 141) == (43, 228, 207, 166, 166), "ex1")
e0, e1 = H(37, 2), H(200, 2)
box = e0 ^ e1 ^ 237
say("9.12", f"exercise 2: H(37, 2) = {e0}, H(200, 2) = {e1}; her box {e0} ^ {e1} ^ "
    f"237 = {e0 ^ e1} ^ 237 = {box}")
say("9.12", f"  with 37 (dot 1): {e0} ^ {box} = {e0 ^ box}; with 200 (dot 0): {e1}; "
    f"{e0 ^ box} ^ {e1} = {e0 ^ box ^ e1}, the offset")
check((e0, e1, box, e0 ^ box) == (186, 255, 168, 18), "ex2")
say("9.12", f"exercise 3: chapter 8 64 * (193 + 509) + 1 = {64 * 702 + 1:,}; "
    f"half-gates 32 * 193 + 1 = {32 * 193 + 1:,}; {(64 * 702 + 1) / (32 * 193 + 1):.1f} "
    "times")
say("9.12", "exercise 4: with the offset, k ^ offset is the other key of any wire")

# §9.13 Two contact lists.
n = 1000
pairs = n * n
ands = pairs * 63
say("9.13", f"{n:,} * {n:,} = {pairs:,} equality tests; 63 AND each: {pairs:,} * 63 = "
    f"{ands:,} AND gates; * 32 = {ands * 32:,} bytes = {ands * 32 / 1e9:.1f} GB")
check(ands * 32 == 2016000000, "contacts")

# The Your turn answers (§9.12) print only with --answers, so that running
# this script while reading the chapter does not give them away.
if "--answers" in sys.argv[1:]:
    print("\n".join(out))
else:
    print("\n".join(x for x in out if not x.startswith("§9.12 ")))
    print("§9.12 Your turn: its answers print with --answers")
