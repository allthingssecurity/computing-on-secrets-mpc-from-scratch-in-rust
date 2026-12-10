"""TurboSHAKE test vectors from RFC 9861 (October 2025), section 5.

    python3 -I code/lab/rfc9861.py extract rfc9861.txt > rfc9861-turboshake.txt
    code/lab/vdaf-venv/bin/python -I code/lab/rfc9861.py check rfc9861-turboshake.txt

`extract` reads the RFC's text and prints one line per TurboSHAKE vector
(standard library only). The lab commits that extract as
code/lab/rfc9861-turboshake.txt, and `setup.sh rfc9861` checks it is exactly
what the pinned RFC text gives.

`check` recomputes every vector with pycryptodomex's TurboSHAKE (the one
dependency of the VDAF reference, so run it with the lab's venv python) and
exits non-zero on any difference. That proves the extract was read right; it
is not huddle's referee (huddle's TurboSHAKE is checked against the extract).

Columns of the extract:
  function  TurboSHAKE128 or TurboSHAKE256
  message   "empty", ptn(17**k) (the RFC's pattern 00 01 .. FA repeated and
            cut to 17**k bytes), or the bytes in hex
  D         the domain byte, hex
  length    output length in bytes
  shown     "all", or "last32": the RFC prints only the last 32 bytes
  output    hex
"""

import re
import sys

VECTOR = re.compile(
    r"(TurboSHAKE(?:128|256))\(M=(.*?), D=`([0-9A-F]{2})`, (\d+)\)"
    r"(, last 32 bytes)?:\s*`([0-9A-F\s]+)`",
    re.S,
)


def section5(text):
    start = text.index("\n5.  Test Vectors")
    end = text.index("\n6.  IANA Considerations")
    lines = []
    for line in text[start:end].splitlines():
        # Drop the page footers and headers an RFC's text carries.
        if line.startswith("\f") or line.startswith("RFC 9861") or "[Page " in line:
            continue
        lines.append(line)
    return "\n".join(lines)


def message_spec(m):
    m = " ".join(m.split())
    if m == "`00`^0":
        return "empty"
    k = re.fullmatch(r"ptn\(17\*\*(\d) bytes\)", m)
    if k:
        return f"ptn(17**{k.group(1)})"
    h = re.fullmatch(r"`([0-9A-F ]+)`", m)
    if h:
        return h.group(1).replace(" ", "").lower()
    raise ValueError(f"message {m!r}")


def extract(path):
    with open(path, encoding="utf-8") as f:
        body = section5(f.read())
    rows = []
    for fn, m, d, n, last, out in VECTOR.findall(body):
        rows.append((fn, message_spec(m), d.lower(), n, "last32" if last else "all",
                     "".join(out.split()).lower()))
    if len(rows) != 31:
        sys.exit(f"rfc9861.py: found {len(rows)} TurboSHAKE vectors, expected 31")
    print("# TurboSHAKE test vectors, RFC 9861 section 5 (October 2025), from the RFC's")
    print("# text pinned in code/lab/env.sh (RFC9861_SHA256); made by code/lab/rfc9861.py")
    print("# function      message         D   length  shown   output")
    for r in rows:
        print(f"{r[0]:<14}  {r[1]:<14}  {r[2]}  {r[3]:<6}  {r[4]:<6}  {r[5]}")


def ptn(n):
    pattern = bytes(range(0xFB))
    return (pattern * (n // len(pattern) + 1))[:n]


def message(spec):
    if spec == "empty":
        return b""
    k = re.fullmatch(r"ptn\(17\*\*(\d)\)", spec)
    if k:
        return ptn(17 ** int(k.group(1)))
    return bytes.fromhex(spec)


def check(path):
    from Cryptodome.Hash import TurboSHAKE128, TurboSHAKE256

    fns = {"TurboSHAKE128": TurboSHAKE128, "TurboSHAKE256": TurboSHAKE256}
    total = bad = 0
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            fn, spec, d, n, shown, want = line.split()
            h = fns[fn].new(data=message(spec), domain=int(d, 16))
            got = h.read(int(n))
            if shown == "last32":
                got = got[-32:]
            total += 1
            if got.hex() != want:
                bad += 1
                print(f"WRONG {fn}(M={spec}, D={d}, {n}): {got.hex()} != {want}")
    print(f"rfc9861.py: {total - bad} of {total} TurboSHAKE vectors agree with pycryptodomex")
    if bad or total == 0:
        sys.exit(1)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("extract", "check"):
        sys.exit(__doc__)
    {"extract": extract, "check": check}[sys.argv[1]](sys.argv[2])
