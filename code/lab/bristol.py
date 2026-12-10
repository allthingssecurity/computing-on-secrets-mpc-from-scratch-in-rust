"""Check the downloaded Bristol circuits by running them in plaintext.

    python3 -I code/lab/bristol.py code/lab/circuits

For every circuit file found in the folder it prints the gate counts and the
AND depth (the number of AND gates on the longest path, so the number of
rounds GMW needs), then runs the circuit on plain bits against a known answer:

  aes_128.txt   FIPS-197 Appendix C.1: key 000102..0f, plaintext 0011..ff
                gives 69c4e0d86a7b0430d8cdb78070b4c55a
  sha256.txt    the compression function on the padded block "abc" and the
                standard initial value gives SHA-256("abc") (FIPS 180-4)
  adder64.txt, sub64.txt, mult64.txt, zero_equal.txt: fixed inputs, mod 2^64
  comparator_32bit_unsigned_lt.txt (the older "Bristol Format"): a < b

Exits non-zero if any answer is wrong. Standard library only (Python 3.10+).
Never prints a circuit: the files carry no licence (WRITERS.md).

The bit order (research/facts.md 2.4): in Bristol Fashion, wire 0 of an input
is the least significant bit of the input read as one big-endian number, so
bit 0 of the last byte. Outputs come back the same way.
"""

import hashlib
import os
import sys
from collections import Counter

FASHION = "Bristol Fashion"
OLD = "old Bristol Format"


def load(path):
    """Parse either format. Returns (format, wires, input sizes, output sizes, gates)."""
    with open(path) as f:
        rows = [line.split() for line in f if line.strip()]
    ngates, nwires = int(rows[0][0]), int(rows[0][1])
    head = rows[1]
    gates = rows[-ngates:]
    if len(rows) == ngates + 3:
        # Bristol Fashion: "niv size..." then "nov size...".
        niv = int(head[0])
        ins = [int(x) for x in head[1:1 + niv]]
        nov = int(rows[2][0])
        outs = [int(x) for x in rows[2][1:1 + nov]]
        fmt = FASHION
    elif len(rows) == ngates + 2:
        # Old Bristol Format: one line "input1 input2 output" bit counts.
        ins = [int(head[0]), int(head[1])]
        outs = [int(head[2])]
        fmt = OLD
    else:
        raise ValueError(f"{path}: neither Bristol format")
    return fmt, nwires, ins, outs, gates


def gate_parts(g):
    nin, nout = int(g[0]), int(g[1])
    ins = [int(x) for x in g[2:2 + nin]]
    outs = [int(x) for x in g[2 + nin:2 + nin + nout]]
    return ins, outs, g[-1]


def evaluate(nwires, in_sizes, out_sizes, gates, inputs):
    """inputs: one list of bits per input, wire order. Returns output bit lists."""
    w = [0] * nwires
    pos = 0
    for size, bits in zip(in_sizes, inputs):
        assert len(bits) == size
        w[pos:pos + size] = bits
        pos += size
    for g in gates:
        ins, outs, op = gate_parts(g)
        if op == "XOR":
            w[outs[0]] = w[ins[0]] ^ w[ins[1]]
        elif op == "AND":
            w[outs[0]] = w[ins[0]] & w[ins[1]]
        elif op in ("INV", "NOT"):
            w[outs[0]] = 1 ^ w[ins[0]]
        elif op == "EQW":
            w[outs[0]] = w[ins[0]]
        elif op == "EQ":
            w[outs[0]] = ins[0]
        else:
            raise ValueError(f"gate {op} not supported")
    result, pos = [], nwires - sum(out_sizes)
    for size in out_sizes:
        result.append(w[pos:pos + size])
        pos += size
    return result


def and_depth(nwires, gates):
    d = [0] * nwires
    for g in gates:
        ins, outs, op = gate_parts(g)
        deepest = max((d[i] for i in ins), default=0) if op != "EQ" else 0
        d[outs[0]] = deepest + (1 if op == "AND" else 0)
    return max(d)


def bits(x, n):
    """Wire order: wire 0 = least significant bit."""
    return [(x >> i) & 1 for i in range(n)]


def number(b):
    return sum(v << i for i, v in enumerate(b))


def run(c, *xs):
    fmt, nwires, ins, outs, gates = c
    out = evaluate(nwires, ins, outs, gates, [bits(x, n) for x, n in zip(xs, ins)])
    return [number(o) for o in out]


M64 = (1 << 64) - 1


def check_aes(c):
    key = int("000102030405060708090a0b0c0d0e0f", 16)
    pt = int("00112233445566778899aabbccddeeff", 16)
    got = "%032x" % run(c, key, pt)[0]
    yield ("FIPS-197 C.1: key 000102..0f, plaintext 00112233..ff ->", got,
           got == "69c4e0d86a7b0430d8cdb78070b4c55a")


def check_sha256(c):
    msg = b"abc"
    block = msg + b"\x80" + b"\x00" * (55 - len(msg)) + (8 * len(msg)).to_bytes(8, "big")
    iv = bytes.fromhex("6a09e667bb67ae853c6ef372a54ff53a510e527f9b05688c1f83d9ab5be0cd19")
    got = "%064x" % run(c, int.from_bytes(block, "big"), int.from_bytes(iv, "big"))[0]
    yield ('compression("abc" padded, IV) =', got, got == hashlib.sha256(msg).hexdigest())


PAIRS = [(0xDEADBEEF12345678, 0x0FEDCBA987654321), (52000, 61000), (M64, 1), (0, 1)]


def check_arith(op, f):
    def check(c):
        for a, b in PAIRS:
            got = run(c, a, b)[0]
            yield (f"{a:#x} {op} {b:#x} mod 2^64 =", f"{got:#x}", got == f(a, b) & M64)
    return check


def check_zero(c):
    for a in (0, 1, 1 << 63, M64):
        got = run(c, a)[0]
        yield (f"{a:#x} == 0 ->", str(got), got == (1 if a == 0 else 0))


def check_lt(c):
    pairs = [(52000, 61000), (61000, 52000), (75500, 75500), (0, 1), (2**32 - 1, 0)]
    x = 20261210
    for _ in range(200):
        x = (x * 6364136223846793005 + 1442695040888963407) & M64
        pairs.append((x >> 32, x & 0xFFFFFFFF))
    bad = [(a, b) for a, b in pairs if run(c, a, b)[0] != (1 if a < b else 0)]
    yield (f"a < b, unsigned 32-bit, on {len(pairs)} pairs (52000 < 61000 first):",
           f"{len(pairs) - len(bad)} right", not bad)


CHECKS = {
    "aes_128.txt": check_aes,
    "sha256.txt": check_sha256,
    "adder64.txt": check_arith("+", lambda a, b: a + b),
    "sub64.txt": check_arith("-", lambda a, b: a - b),
    "mult64.txt": check_arith("*", lambda a, b: a * b),
    "zero_equal.txt": check_zero,
    "comparator_32bit_unsigned_lt.txt": check_lt,
}


def main():
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    names = [n for n in CHECKS if os.path.exists(os.path.join(folder, n))]
    if not names:
        sys.exit(f"bristol.py: no known circuit files in {folder}")
    failed = 0
    for name in names:
        c = load(os.path.join(folder, name))
        fmt, nwires, ins, outs, gates = c
        n = Counter(g[-1] for g in gates)
        counts = " ".join(f"{op} {n[op]:,}" for op in ("AND", "XOR", "INV") if n[op])
        print(f"{name}: {fmt}, inputs {','.join(map(str, ins))} -> "
              f"{','.join(map(str, outs))}, {counts}, AND depth {and_depth(nwires, gates)}")
        for what, got, ok in CHECKS[name](c):
            print(f"  {what} {got}  {'OK' if ok else 'WRONG'}")
            failed += not ok
    if failed:
        sys.exit(f"bristol.py: {failed} wrong answers")
    print(f"bristol.py: {len(names)} circuits, every answer right")


if __name__ == "__main__":
    main()
