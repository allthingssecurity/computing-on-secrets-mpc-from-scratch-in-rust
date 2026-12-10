# Chapter 15: Three hospitals

Three hospitals (Pune, Chennai and Hyderabad) report a month of patients
to Dr Seema, who wants two numbers: how many were diagnosed with diabetes,
and the average fasting blood sugar. The shape is DAP's
(draft-ietf-ppm-dap-21, 2026-12-03): each hospital's reporting system is
a Client that splits every measurement with chapter 13's Prio3 and seals
one share to each server with HPKE (RFC 9180); Ananya's server is the
Leader (port 7500), Chitra's the Helper (7502); Dr Seema is the
Collector and gets only the totals of a batch of at least 100 reports.
The patients are synthetic, made from a seed.

It is DAP-shaped, not DAP: the roles, the report's fields, the HPKE
suite and labels, the minimum batch size and the "collect once" rule
follow the draft, but there is no HTTP, the server-to-server messages are
huddle's own, and no other DAP program has checked a byte of it.

- `byhand.py`: every number the chapter works by hand, worked again in
  Python (standard library only), including the 1,272 synthetic patients
  rebuilt from the seed and added up in the clear:
  `python3 ch15-hospitals/byhand.py` from the `code` folder; the
  exercises' answers print with `--answers`.
- `run.sh`: builds huddle and redoes every run and test the chapter quotes
  into `results/raw/ch15-*.txt` (about a minute):
  `sh code/ch15-hospitals/run.sh` from the top of your copy.
- `answers/`: the exercises' answers, checked by
  `huddle/tests/ch15_answers.rs`.

The runs, from the `code` folder:

    cargo run -q --release -- dap --seed 20261215 --lalit
    cargo run -q --release -- dap --lalit
    cargo run -q --release -- dap-speed --runs 1001
    cargo test -q -p huddle --release --lib dap
    cargo run -q --release --example ch15_yourturn

The new modules in huddle: `x25519.rs`, `hkdf.rs` and `gcm.rs` (copied
from the TLS book's veil, each with a note saying from where), `hpke.rs`
(RFC 9180's base mode, checked against its Appendix A.1.1), `dap.rs` and
`dap_cmd.rs`. huddle is for learning: not constant-time, not audited,
never for real patient records.
