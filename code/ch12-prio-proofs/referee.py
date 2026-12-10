"""Chapter 12's referee: the draft's own reference code checks huddle's
proofs on pieces.

It reads lines that `huddle prio --values N` printed, one report each:

    RULE PARAM KIND | numbers | proof | numbers' piece for A |
        proof's piece for A | random numbers | A's opened pieces |
        C's opened pieces | accept or reject

(on one line), where RULE is count or sum, KIND is valid (a valid value
with the recipe's proof), invalid (a value the rule refuses, with the
recipe's proof) or forged (a count whose proof Lalit forged), and the proof
is huddle's: the seeds, then the product curve's numbers (6 + 7z + 2z^2 is
6 7 2). Chitra's pieces are the whole minus Ananya's.

For each line it builds the same proof with the CFRG's reference code for
draft-irtf-cfrg-vdaf-22 (its FlpBBCGGI19 with its Count or Sum circuit,
the lab downloads it at a pinned commit), and checks:

  - prove: for valid and invalid lines, the reference's proof from the
    same numbers and seeds is huddle's proof (the reference writes the
    product curve as its heights at its own spots, so huddle's curve is
    worked out at those spots first);
  - query: on each server's pieces, the reference's opened pieces are
    huddle's, number for number;
  - decide: the reference's verdict on the opened numbers is huddle's.

Run it with the lab's Python, from the code folder:

    cargo run -q --release -- prio --values 1000 --seed 20261212 \\
        | lab/vdaf-venv/bin/python ch12-prio-proofs/referee.py

It prints how many answers agree, and exits with 1 if any does not.
The reference's code is used, never copied: it is not ours (IETF Trust,
code components under the Simplified BSD licence).
"""
import sys

try:
    from vdaf_poc.field import Field64, poly_eval
    from vdaf_poc.flp_bbcggi19 import Count, FlpBBCGGI19, Sum
except ImportError:
    sys.exit("referee.py: no vdaf_poc here: run it with lab/vdaf-venv/bin/python "
             "after `sh lab/setup.sh vdaf`")

F = Field64
FLPS = {}
counts = {"prove": 0, "query": 0, "decide": 0}
kinds = {}
bad = []


def flp_for(rule, param):
    key = (rule, param)
    if key not in FLPS:
        if rule == "count":
            FLPS[key] = FlpBBCGGI19(Count(F))
        elif rule == "sum":
            FLPS[key] = FlpBBCGGI19(Sum(F, 2 ** param - 1))
        else:
            raise ValueError(f"no reference circuit for {rule}")
    return FLPS[key]


def as_reference(flp, proof):
    """huddle's proof (seeds, then the curve's numbers) as the reference
    writes it: the seeds, then the curve's heights at the reference's
    spots, as many as the curve has numbers."""
    arity = flp.valid.GADGETS[0].ARITY
    seeds, curve = proof[:arity], proof[arity:]
    n = 1
    while n < len(curve):
        n *= 2
    spots = F.nth_root_powers(n)
    heights = [poly_eval(F, [F(c) for c in curve], spots[k])
               for k in range(len(curve))]
    return [F(s) for s in seeds] + heights


def nums(part):
    return [int(w) for w in part.split()]


def check(line):
    if line.startswith("#") or not line.strip():
        return
    head, *parts = [p.strip() for p in line.split("|")]
    rule, param, kind = head.split()
    param = int(param)
    meas, proof, ma, pa, rand, va, vc = (nums(p) for p in parts[:7])
    verdict = parts[7]
    flp = flp_for(rule, param)
    kinds[f"{rule} {param} {kind}"] = kinds.get(f"{rule} {param} {kind}", 0) + 1
    if len(meas) != flp.MEAS_LEN or len(proof) != flp.PROOF_LEN:
        bad.append(f"{head}: {len(meas)} numbers and {len(proof)} in the proof; "
                   f"the reference wants {flp.MEAS_LEN} and {flp.PROOF_LEN}")
        return
    arity = flp.valid.GADGETS[0].ARITY
    ref_proof = as_reference(flp, proof)
    if kind != "forged":
        counts["prove"] += 1
        want = flp.prove([F(x) for x in meas], [F(s) for s in proof[:arity]], [])
        if want != ref_proof:
            bad.append(f"{head}: prove differs")
    mc = [(x - a) % F.MODULUS for x, a in zip(meas, ma)]
    pc = [(x - a) % F.MODULUS for x, a in zip(proof, pa)]
    q = [F(x) for x in rand]
    opened = []
    for who, m, p, said in (("A", ma, pa, va), ("C", mc, pc, vc)):
        counts["query"] += 1
        got = flp.query([F(x) for x in m], as_reference(flp, p), q, [], 2)
        if got != [F(x) for x in said]:
            bad.append(f"{head}: {who}'s opened pieces differ")
        opened.append(got)
    counts["decide"] += 1
    whole = [a + c for a, c in zip(*opened)]
    ref = "accept" if flp.decide(whole) else "reject"
    if ref != verdict:
        bad.append(f"{head}: huddle says {verdict}, the reference {ref}")
    if kind != "valid" and ref == "accept":
        bad.append(f"{head}: a {kind} report was accepted")


for line in sys.stdin:
    check(line.rstrip("\n"))

print("the CFRG reference code: FlpBBCGGI19 on Field64, "
      "draft-irtf-cfrg-vdaf-22")
for k in sorted(kinds):
    print(f"  {k:<22} {kinds[k]} reports")
print(f"  prove   {counts['prove']} checked")
print(f"  query   {counts['query']} checked (each server's pieces)")
print(f"  decide  {counts['decide']} checked")
if bad:
    for b in bad[:10]:
        print("DISAGREE", b)
    print(f"{len(bad)} answers disagree")
    sys.exit(1)
total = counts["prove"] + counts["query"] + counts["decide"]
print(f"all {total} answers agree")
