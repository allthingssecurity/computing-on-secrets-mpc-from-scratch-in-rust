"""Chapter 3's referee: someone else's careful code, written for a standard,
checks huddle's clock.

It reads lines that huddle printed, one sum, difference, product or inverse
on Field64 per line:

    add A B = C      sub A B = C      mul A B = C      inv A = C (or none)

and works each one out again with the CFRG's reference code for
draft-irtf-cfrg-vdaf-22 (its Python module vdaf_poc.field, class Field64),
which the lab downloads at a pinned commit. Run it with the lab's Python,
from the code folder:

    cargo run -q --release -- clock --values 1000 --seed 20261210 \\
        | lab/vdaf-venv/bin/python ch03-clock/referee.py

It prints how many answers agree, and exits with 1 if any does not.
The reference's code is used, never copied: it is not ours (IETF Trust,
code components under the Simplified BSD licence).
"""
import sys

try:
    from vdaf_poc.field import Field64
except ImportError:
    sys.exit("referee.py: no vdaf_poc here: run it with lab/vdaf-venv/bin/python "
             "after `sh lab/setup.sh vdaf`")

F = Field64
ops = {"add": 0, "sub": 0, "mul": 0, "inv": 0}
bad = []


def check(line):
    words = line.split()
    if words[0] == "#":
        if words[1] == "clock" and int(words[2]) != F.MODULUS:
            bad.append(f"huddle's clock has {words[2]} hours, the reference's {F.MODULUS}")
        return
    op = words[0]
    if op == "inv":
        a, said = int(words[1]), words[3]
        if a == 0:
            # Nothing times 0 gives 1, on any clock: no inverse. (The
            # reference's inv() returns 0 for 0 rather than an error.)
            right = said == "none" and F(0) * F(0).inv() != F(1)
        else:
            right = said != "none" and F(a).inv() == F(int(said)) \
                and F(a) * F(int(said)) == F(1)
    else:
        a, b, c = int(words[1]), int(words[2]), int(words[4])
        want = {"add": F(a) + F(b), "sub": F(a) - F(b), "mul": F(a) * F(b)}[op]
        right = want == F(c)
    ops[op] += 1
    if not right:
        bad.append(line)


for line in sys.stdin:
    if line.strip():
        check(line.strip())

print(f"the CFRG reference code: Field64, {F.MODULUS} hours")
for op, n in ops.items():
    print(f"  {op}  {n:>6} checked")
total = sum(ops.values())
if bad:
    for line in bad[:10]:
        print(f"  DISAGREE  {line}")
    print(f"{len(bad)} of {total} answers disagree")
    sys.exit(1)
if total == 0:
    sys.exit("referee.py: no answers to check on standard input")
print(f"all {total} answers agree")
