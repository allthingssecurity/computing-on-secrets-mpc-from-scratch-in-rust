# War stories, chapter 6

## A check that cost as much as the OT

The first `huddle ot-triples` run took 25.16 s for its 256 slow OTs. Each
clock-trick OT should cost three powers on RFC 7919's clock (Bhuvan's g^b
and A^b, Ananya's B^a), plus Ananya's check that B is on g's walk (B^q = 1,
a fourth). The first version of `OtChooser::new` also checked Ananya's A
(A^q = 1) for every OT, although all 128 OTs of a batch share one A: a
fifth full power per OT, about a fifth of the time. `OtChooser::many` now
checks A once per batch. The same run then took 20.51 s
(results/raw/ch06-ot-triples.txt), and `huddle ot-speed` went from 10.5 to
12.7 slow OTs a second. Evidence: the two timings above, from the same
seed on the same Mac, before and after the change.

## Hex bytes read as "times"

The chapter first wrote bytes as 0x53. `check-chapter.py` flags "0x5" as a
times sign written with x. The chapter now writes "hex 53", which is also
what huddle prints.
