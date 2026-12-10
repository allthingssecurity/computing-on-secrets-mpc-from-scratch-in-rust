# The referee

Tests that check huddle against **divviup's `prio` crate** (libprio-rs, the
Rust implementation of Prio3 that Divvi Up and Firefox's DAP aggregation run
on), one test file per chapter that needs it (`tests/chNN_*.rs`). huddle and
prio exchange only bytes and numbers (a report's shares, an aggregate, a
verdict on a bad report), never shared Rust types.

This is a separate cargo workspace on purpose: prio is a dev-dependency here
and nowhere else, so building huddle never fetches it and no huddle build
ever contains it (`sh code/tools/huddle-check.sh` checks that huddle depends
on nothing but veil).

The crate is pinned exactly, as research/facts.md (§2.3) recommends, and
`Cargo.lock` holds its crates.io checksum:

    prio = { version = "=0.18.1", features = ["test-util"] }

The lab's smoke test (`tests/lab_smoke.rs`, run by `sh code/lab/setup.sh
referee`): Prio3Count with two aggregators over yes, no, yes gives 2, and
prio's own copy of the 35 vector files is byte-identical to the lab's
(`VDAF_VECTORS`, commit 888e4b1).

From chapter 3 on, huddle is a path dev-dependency here. Chapter 3's test
(`tests/ch03_field.rs`) checks huddle's Field64 arithmetic against the CFRG
Python reference code (`code/lab/vdaf-venv`, made by `sh code/lab/setup.sh
vdaf`), through `code/ch03-clock/referee.py`; it does not use prio. Chapter
13 (Prio3, byte for byte) adds the first tests against prio.

Chapter 13's tests (`tests/ch13_prio.rs`) run Prio3Count, Prio3Sum (max 255)
and Prio3Histogram (4 boxes in chunks of 2) both ways, with only bytes
crossing: huddle's reports checked and added up by prio's two servers (same
verifier shares and output shares, byte for byte, and the same answer from
prio's unshard), prio's reports by huddle's, one huddle server and one prio
server swapping verifier shares for the same report, and a report with one
changed byte refused by both. `examples/ch13_prio_client.rs` prints reports
that prio made, one line each, for `huddle prio3 --prio-reports FILE`:

    CARGO_TARGET_DIR=../target/referee cargo run -q --example ch13_prio_client -- count 1 0

`PRIO_VERSION` in `code/lab/env.sh` names the same version. prio 0.18.1
implements draft-irtf-cfrg-vdaf-18; its vendored test vectors are
byte-identical to the CFRG vectors the book pins (commit 888e4b1). Licence:
MPL-2.0 (the crate's field lists MPL-2.0 AND Apache-2.0 AND MIT). It is used
as a referee only; its code is never copied into huddle.

The main referee is not here: it is the CFRG VDAF test vectors themselves
(JSON files, downloaded into `code/lab/vdaf/`), which huddle's own tests
read. This crate is the second opinion.

Build and run it into the project's ignored target folder:

    cd code/referee
    CARGO_TARGET_DIR=../target/referee nice -n 19 cargo test -j 2

or `sh code/tools/huddle-check.sh --referee`.
