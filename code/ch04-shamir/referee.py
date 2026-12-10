"""Chapter 4's referee: the draft's own reference code checks huddle's
pieces on a line.

It reads lines that `huddle shamir --values N` printed:

    split T N | S C1 ... | Y1 ... YN     a curve S + C1 x + ... and its
                                         heights at x = 1 to N
    recover X1 ... | Y1 ... | S          points, and the secret huddle read
                                         back from them at the wall

and works each one out again with the CFRG's reference code for
draft-irtf-cfrg-vdaf-22, which the lab downloads at a pinned commit: its
poly_eval for the heights, its poly_interp for the read-backs, and, as a
second opinion, shamir_unshard from the draft authors' own Shamir example
(poc/example_flp_shamir.py), which gives friend j the x = j + 1, as huddle
does. Run it with the lab's Python, from the code folder:

    cargo run -q --release -- shamir --values 1000 --seed 20261210 \\
        | lab/vdaf-venv/bin/python ch04-shamir/referee.py

It prints how many answers agree, and exits with 1 if any does not.
The reference's code is used, never copied: it is not ours (IETF Trust,
code components under the Simplified BSD licence).
"""
import sys

try:
    from vdaf_poc.field import Field64, poly_eval, poly_interp
    from example_flp_shamir import shamir_unshard
except ImportError:
    sys.exit("referee.py: no vdaf_poc here: run it with lab/vdaf-venv/bin/python "
             "after `sh lab/setup.sh vdaf`")

F = Field64
counts = {"heights": 0, "poly_interp": 0, "shamir_unshard": 0}
bad = []
last = {"secret": None}


def nums(part):
    return [int(w) for w in part.split()]


def check(line):
    if line.startswith("#"):
        return
    head, *parts = [p.strip() for p in line.split("|")]
    words = head.split()
    if words[0] == "split":
        t, n = int(words[1]), int(words[2])
        curve, ys = nums(parts[0]), nums(parts[1])
        if len(curve) != t or len(ys) != n:
            bad.append(f"{line[:60]}...: {t} numbers and {n} heights wanted")
            return
        last["secret"] = curve[0]
        for x, y in enumerate(ys, start=1):
            counts["heights"] += 1
            want = poly_eval(F, [F(c) for c in curve], F(x))
            if want != F(y):
                bad.append(f"height at x = {x}: huddle {y}, reference {want}")
    elif words[0] == "recover":
        xs, ys = nums(" ".join(words[1:])), nums(parts[0])
        said = int(parts[1])
        counts["poly_interp"] += 1
        coeffs = poly_interp(F, [F(x) for x in xs], [F(y) for y in ys])
        if coeffs[0] != F(said):
            bad.append(f"recover at x = {xs}: huddle {said}, poly_interp {coeffs[0]}")
        counts["shamir_unshard"] += 1
        got = shamir_unshard(F, [x - 1 for x in xs], [[F(y)] for y in ys])
        if got != [F(said)]:
            bad.append(f"recover at x = {xs}: huddle {said}, shamir_unshard {got[0]}")
        if last["secret"] is not None and said != last["secret"]:
            bad.append(f"recover at x = {xs} gave {said}, the split's secret was "
                       f"{last['secret']}")
    else:
        bad.append(f"a line the referee does not know: {line[:60]}")


for line in sys.stdin:
    if line.strip():
        check(line.strip())

print(f"the CFRG reference code: Field64, {F.MODULUS} hours")
for what, n in counts.items():
    print(f"  {what:<15}{n:>6} checked")
total = sum(counts.values())
if bad:
    for line in bad[:10]:
        print(f"  DISAGREE  {line}")
    print(f"{len(bad)} of {total} answers disagree")
    sys.exit(1)
if total == 0:
    sys.exit("referee.py: no answers to check on standard input")
print(f"all {total} answers agree")
