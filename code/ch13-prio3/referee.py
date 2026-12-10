"""Chapter 13's third referee: the draft's own Python reference code
(draft-irtf-cfrg-vdaf-22, poc/vdaf_poc), on reports the test vectors do not
hold. huddle prints, per line, a random report and every byte it made
(`huddle prio3 --values N`); this script makes the same report with the
reference, from the same measurement, nonce and random bytes, runs both
servers' steps with the same verify key, and compares every byte string.

    cargo run -q --release -- prio3 --values 200 | \\
        lab/vdaf-venv/bin/python ch13-prio3/referee.py

Exit status 1 if any byte string differs. The reference is run from the
lab's venv (sh lab/setup.sh vdaf); nothing of it is copied into huddle."""

import sys

from vdaf_poc.vdaf_prio3 import Prio3Count, Prio3Histogram, Prio3Sum

CTX = b"sudoku club"


def unhex(s):
    return b"" if s == "-" else bytes.fromhex(s)


def main():
    counts = {}
    compared = differ = 0
    for line in sys.stdin:
        if line.startswith("#") or not line.strip():
            continue
        w = line.split()
        kind, param = w[0], w[1]
        if kind == "count":
            vdaf = Prio3Count(2)
        elif kind == "sum":
            vdaf = Prio3Sum(2, int(param))
        else:
            length, chunk = (int(x) for x in param.split(","))
            vdaf = Prio3Histogram(2, length, chunk)
        m = int(w[2])
        nonce, rand, key = unhex(w[3]), unhex(w[4]), unhex(w[5])
        said = [unhex(x) for x in w[6:]]
        public, shares = vdaf.shard(CTX, m, nonce, rand)
        ours = [vdaf.encode_public_share(public),
                vdaf.encode_input_share(shares[0]),
                vdaf.encode_input_share(shares[1])]
        states, vss = [], []
        for agg_id in range(2):
            st, vs = vdaf.verify_init(key, CTX, agg_id, None, nonce, public,
                                      shares[agg_id])
            states.append(st)
            vss.append(vs)
            ours.append(vdaf.encode_verifier_share(vs))
        msg = vdaf.verifier_shares_to_message(CTX, None, vss)
        ours.append(vdaf.encode_verifier_message(msg))
        for st in states:
            ours.append(vdaf.encode_out_share(vdaf.verify_next(CTX, st, msg)))
        name = f"{vdaf.test_vec_name} {param}"
        counts[name] = counts.get(name, 0) + 1
        for a, b in zip(ours, said):
            compared += 1
            if a != b:
                differ += 1
                print(f"DIFFERS {name}: {a.hex()[:32]} vs {b.hex()[:32]}")
    print("the draft's Python reference, draft-irtf-cfrg-vdaf-22")
    for name, n in sorted(counts.items()):
        print(f"  {name:<24} {n} reports")
    if differ:
        print(f"{differ} of {compared} byte strings differ")
        sys.exit(1)
    print(f"all {compared} byte strings agree")


main()
