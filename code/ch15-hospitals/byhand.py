#!/usr/bin/env python3
"""Chapter 15 by hand: every number the chapter works with a pencil (and
the arithmetic it does on counted sizes and times), recomputed with the
standard library. One line per step, labelled with its section, in the
order the chapter shows them. It also rebuilds the three hospitals'
synthetic November from the seed, independently of huddle's Rust, and
adds it up in the clear. The exercises' answers (§15.10) print only with
--answers."""

import sys

ANSWERS = "--answers" in sys.argv[1:]
F64 = 2**64 - 2**32 + 1  # Field64's p
SEED = 20261215
HOSPITALS = [("Pune", 418, 18), ("Chennai", 563, 22), ("Hyderabad", 291, 15)]
MIN_BATCH = 100


def say(sec, text):
    if sec == "15.10" and not ANSWERS:
        return
    print(f"§{sec} {text}")


class SplitMix64:
    """huddle's Random::Seeded, written again from its description."""

    def __init__(self, seed):
        self.state = seed % 2**64

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) % 2**64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % 2**64
        return z ^ (z >> 31)

    def below(self, n):
        zone = 2**64 // n * n
        while True:
            v = self.next()
            if v < zone:
                return v % n

    def between(self, lo, hi):
        return lo + self.below(hi - lo + 1)


def patients(k):
    _, n, rate = HOSPITALS[k]
    r = SplitMix64(SEED + 1000 * (k + 1))
    out = []
    for _ in range(n):
        day = r.between(1, 30)
        age = r.between(18, 90)
        diabetic = r.below(100) < rate
        sugar = r.between(130, 280) if diabetic else r.between(70, 125)
        out.append((day, age, diabetic, sugar))
    return out


def mod_step(a, b, p):
    v = a * b
    return f"{a} × {b} = {v} = {v // p} × {p} + {v % p}, so {v % p}", v % p


def power_steps(g, e, p):
    """g^e on the p-hour clock, one multiplication per line."""
    steps, x = [], g
    for _ in range(e - 1):
        line, x = mod_step(x, g, p)
        steps.append(line)
    return steps, x


# 15.1: three hospitals, one month.
sizes = [n for _, n, _ in HOSPITALS]
say("15.1", f"418 + 563 + 291 = {sum(sizes):,} patients in November")

# Bhuvan's shortcut: each hospital's own totals, day by day.
pune30 = [p for p in patients(0) if p[0] == 30]
say("15.1", f"Pune, 30 November: {len(pune30)} patients, "
            f"{sum(1 for p in pune30 if p[2])} with diabetes")

# 15.3: the batch. The month's patients, rebuilt from the seed.
everyone = [p for k in range(3) for p in patients(k)]
N = len(everyone)
ill = sum(1 for p in everyone if p[2])
sugar = sum(p[3] for p in everyone)
day30 = [p for p in everyone if p[0] == 30]
say("15.3", f"reports on 30 November: {len(day30)} < {MIN_BATCH}, refused")
ill_29 = sum(1 for p in everyone if p[2] and p[0] <= 29)
ill_30 = sum(1 for p in day30 if p[2])
say("15.3", f"with diabetes, 1 to 29 November: {ill_29}; 1 to 30: {ill}; "
            f"so 30 November: {ill} - {ill_29} = {ill - ill_29}")

# 15.4: sealing a piece on chapter 6's 23-hour clock, g = 2.
P23 = 23
say("15.4", "the walk of 2 on 23: " +
    ", ".join(str(pow(2, i, P23)) for i in range(1, 12)))
c_pub = pow(2, 5, P23)
say("15.4", f"Chitra's secret 5: public 2^5 = 32 = 1 × 23 + 9, so {c_pub}")
e_pub = pow(2, 7, P23)
say("15.4", f"the hospital's fresh secret 7: enc = 2^7 = 128 = 5 × 23 + 13, "
            f"so {e_pub}")
steps, k1 = power_steps(c_pub, 7, P23)
say("15.4", f"the hospital: 9^7: " + "; ".join(steps))
steps, k2 = power_steps(e_pub, 5, P23)
say("15.4", f"Chitra: 13^5: " + "; ".join(steps))
assert k1 == k2 == pow(2, 35, P23) == 4
say("15.4", f"both reach 2^(5 × 7) = 2^35 = 2^(3 × 11 + 2) = 2^2 = {k1}")
piece = 15
sealed = (piece + k1) % P23
say("15.4", f"sealed: 15 + 4 = {sealed}; Chitra opens: {sealed} - 4 = "
            f"{(sealed - k1) % P23}")
walk = [pow(2, i, P23) for i in range(1, 12)]
say("15.4", f"the Leader walks for 13: step {walk.index(13) + 1} "
            f"(of 11 hours on the walk)")

# 15.5: one report's bytes.
meta = 16 + 8 + 2
say("15.5", f"metadata: id 16 + time 8 + extensions 2 = {meta}")
lead_count = 1 + 2 + 32 + 4 + (2 + 4 + 48) + 16
help_seal = 1 + 2 + 32 + 4 + (2 + 4 + 32) + 16
say("15.5", f"the Leader's sealed share: 1 + 2 + 32 + 4 + (2 + 4 + 48) + 16"
            f" = {lead_count}")
say("15.5", f"the Helper's sealed share: 1 + 2 + 32 + 4 + (2 + 4 + 32) + 16"
            f" = {help_seal}")
count_report = meta + 4 + lead_count + help_seal
say("15.5", f"a diabetes report: {meta} + 4 + {lead_count} + {help_seal} = "
            f"{count_report}")
sum_share = (9 + 32) * 8
lead_sum = 1 + 2 + 32 + 4 + (2 + 4 + sum_share) + 16
sum_report = meta + 4 + lead_sum + help_seal
say("15.5", f"a sugar report: Leader's share (9 + 32) × 8 = {sum_share}; "
            f"sealed {lead_sum}; {meta} + 4 + {lead_sum} + {help_seal} = "
            f"{sum_report}")
seal_cost = 1 + 2 + 32 + 4 + 16 + 2 + 4
say("15.5", f"each seal adds 1 + 2 + 32 + 4 + 16 + 2 + 4 = {seal_cost} "
            f"bytes; two seals {2 * seal_cost}")
ch13 = (16 + 48) + (16 + 32)
say("15.5", f"chapter 13's vote: (16 + 48) + (16 + 32) = {ch13} bytes; "
            f"now {count_report}")

# 15.6: the month as processes.
per_patient = count_report + sum_report
say("15.6", f"a patient: {count_report} + {sum_report} = {per_patient} bytes")
up = []
for name, n, _ in HOSPITALS:
    b = n * per_patient + 2 * (32 + 5)
    up.append(b)
    say("15.6", f"{name}: {n} × {per_patient} = {n * per_patient:,}, "
                f"+ 2 × (32 + 5) = {b:,} bytes")
lalit = count_report + 32 + 5
say("15.6", f"Lalit: {count_report} + 32 + 5 = {lalit}")
say("15.6", f"uploads: {up[0]:,} + {up[1]:,} + {up[2]:,} + {lalit} = "
            f"{sum(up) + lalit:,} bytes, {2 * N + 1:,} reports")
job_count = meta + 4 + help_seal + 4 + 32
job_sum = meta + 4 + help_seal + 4 + 24
say("15.6", f"to the Helper per report: {meta} + 4 + {help_seal} + 4 + 32 = "
            f"{job_count} (diabetes); {meta} + 4 + {help_seal} + 4 + 24 = "
            f"{job_sum} (sugar)")
jobs = (N + 1) * job_count + 38 + N * job_sum + 38 + 37
say("15.6", f"{N + 1:,} × {job_count} + 38 + {N:,} × {job_sum} + 38 + 37 "
            f"= {jobs:,} bytes")
lead_share, help_share = 15552936609616248885, 2893807459798485150
total = lead_share + help_share
say("15.6", f"the sugar shares: {lead_share:,} + {help_share:,} = "
            f"{total:,} = p + {total - F64:,}")
assert (lead_share + help_share) % F64 == sugar
say("15.6", f"in the clear: {N:,} patients, {ill} with diabetes, "
            f"sugar {sugar:,} mg/dL")
say("15.6", f"average: {sugar:,} / {N:,} = {sugar / N:.2f}, "
            f"so {sugar / N:.1f} mg/dL")
say("15.6", f"in your head: {N:,} × 100 = {N * 100:,} and {N:,} × 120 = "
            f"{N * 120:,}, so the average is a little under 120")
say("15.6", f"diabetes: {ill} of {N:,} = {100 * ill / N:.1f}%")
say("15.6", f"the Leader, a million diabetes reports: 1,000,000 × 57.4 µs = "
            f"{1e6 * 57.4e-6:.1f} s")
say("15.6", f"a Client's diabetes report against chapter 13's split: "
            f"179.1 / 8.5 = {179.1 / 8.5:.1f}")
say("15.6", f"the Leader's step against chapter 13's: 57.4 - 9.5 = "
            f"{57.4 - 9.5:.1f} µs for opening its share")

# 15.7: the run with keys and coins from the OS: other shares, same sum.
ol, oh = 12992685545722901832, 5454058523691832203
say("15.7", f"from the OS: {ol:,} + {oh:,} = {ol + oh:,}, the same as "
            f"the seeded run's: p + {(ol + oh) % F64:,}")

# 15.10: the exercises (with --answers).
dl, dh = 3587489620358752541, 14859254449055832021
say("15.10", f"1. diabetes: {dl} + {dh} = {dl + dh} = p + {dl + dh - F64}")
say("15.10", f"1. {lead_share} + {help_share} = {total} = p + "
             f"{total - F64}; {total - F64} / {N} = {sugar / N:.2f}, "
             f"117.7 mg/dL")
say("15.10", f"2. average 150 of two, Lalit's own 110: 2 × 150 - 110 = "
             f"{2 * 150 - 110}")


def band(age):
    return 0 if age <= 39 else 1 if age <= 59 else 2 if age <= 74 else 3


bands = [0, 0, 0, 0]
for p in everyone:
    bands[band(p[1])] += 1
say("15.10", f"3. age bands 18-39, 40-59, 60-74, 75+: {bands}, "
             f"{' + '.join(map(str, bands))} = {sum(bands):,}")

# 15.11: the wall. Lalit's idea, which breaks no rule.
fake, fake_value = 99, 100
real = 212
say("15.11", f"Lalit's padding: {fake} fake reports of {fake_value} + 1 real"
             f" = {fake + 1} reports, enough")
s = fake * fake_value + real
say("15.11", f"the sum {s:,} - {fake} × {fake_value} = {s:,} - "
             f"{fake * fake_value:,} = {s - fake * fake_value}")
