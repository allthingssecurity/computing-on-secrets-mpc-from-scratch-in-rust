# Computing on Secrets: MPC from Scratch in Rust: the code

This is the code for the book **[Computing on Secrets: MPC from Scratch in Rust](https://leanpub.com/computingonsecretsmpcfromscratchinrust)**. The book starts on a Friday night
in Bengaluru, with three friends adding up their salaries on slips of paper without any of them saying their own,
and ends with three hospitals counting their patients' readings without any server seeing one. On the way it builds
`huddle`, a small secure multi-party computation library written from scratch: additive shares, clock (field)
arithmetic, Shamir sharing, Beaver triples, oblivious transfer and OT extension, GMW on Bristol Fashion circuits,
garbled circuits with free XOR and half-gates, private set intersection, SPDZ-style stamps (MACs) that catch a
cheating friend, Prio's proofs on shared data, Prio3 byte for byte with TurboSHAKE, a DAP-shaped deployment with
HPKE, and MPC in the head. Every chapter also shows real failures (a friend who bends the recipe, a Client that seeds its
random numbers with its process ID, a lock whose timing gives its key away) running against real referees.

huddle is in `code/huddle`, and `code/veil` holds the AES, SHA-256 and big-number code from the book TLS from
Scratch in Rust, copied in unchanged (`code/veil/NOTE.md` says from where). `code/referee` holds the tests that
check huddle against divviup's `prio` crate. Each chapter's code is a git tag `chNN` (`ch01` to `ch16`), and each
chapter has a folder `code/chNN-*` with a README, the chapter's answers, `byhand.py` (every number the chapter works
by hand, in plain Python) and a `run.sh` that rebuilds huddle, repeats every run in the chapter and checks the
results. Every chapter ran on a Mac and on Linux; `results/raw/` holds the outputs the book quotes.

## Getting started

You need a terminal, git, a C linker and Rust. The linker comes with the build tools: on macOS, the Xcode Command
Line Tools (`xcode-select --install`); on Ubuntu or Debian,
`sudo apt update && sudo apt install -y build-essential git curl python3`. Without them the first build stops with
"linker `cc` not found". Then install Rust through rustup (https://rustup.rs), open a new terminal (or run
`. "$HOME/.cargo/env"`), and:

```
git clone https://github.com/allthingssecurity/computing-on-secrets-mpc-from-scratch-in-rust
cd computing-on-secrets-mpc-from-scratch-in-rust
git checkout ch01
cd code
cargo run -q --release -- slips 92 78 88 --seed 20261210
```

`code/rust-toolchain.toml` pins the Rust version (1.100.1), and rustup installs it the first time cargo runs (it
prints a few `info:` and `warn:` lines saying so; the whole first run took about 16 seconds on an Apple M4 Pro).
Chapters 1 and 2 need nothing else. From chapter 3 on, the outside referees are installed into `code/lab/` only, at
pinned versions and checked against their hashes, by:

```
sh code/lab/setup.sh                  # all four parts
sh code/lab/setup.sh vdaf circuits    # or only some of them
```

- `vdaf`: the CFRG VDAF repository (draft-irtf-cfrg-vdaf) at its pinned commit: the test vectors (`test_vec/`) and
  the Python reference (`poc/`), with its own venv in `code/lab/vdaf-venv/`;
- `circuits`: the Bristol Fashion circuits (AES-128, SHA-256, 64-bit adder, subtractor and
  multiplier, and two more), each checked against its SHA-256 and run once
  against known answers;
- `rfc9861`: the text of RFC 9861 (TurboSHAKE), to check that `code/lab/rfc9861-turboshake.txt` is exactly its
  test vectors;
- `referee`: the `prio` crate 0.18.1 for `code/referee/`, and its smoke test.

It needs git, curl and Python 3.12 or newer with venv (on Ubuntu, `sudo apt install python3-venv`). Each chapter's
README lists what its commands need.

## A warning

huddle was written to teach how secure multi-party computation works. It is slow on purpose, it is not
constant-time, and it has not been reviewed for security; chapter 16 shows the kinds of leaks around the maths that
break real systems. Do not use it to protect anything real; use an audited library and a reviewed deployment.

## License

The code in this repository is under the MIT License (see `LICENSE`). veil's AES, SHA-256, X25519, HKDF and GCM code
comes from the author's book TLS from Scratch in Rust, and huddle's Keccak permutation and its big-number clock from
the author's book Zero-Knowledge Proofs from Scratch in Rust; both are under the MIT License and are copied in.
The referees are not part of this repository. The CFRG VDAF test vectors and Python reference (IETF Trust; code
components under the Simplified BSD License) are downloaded by `code/lab/setup.sh`. The Bristol Fashion circuits
state no licence, so they are downloaded and checked against their hashes, never included; the circuits in
`code/ch07-circuits/circuits/` are huddle's own, written in the same format. `code/lab/rfc9861-turboshake.txt`
lists RFC 9861's published test vectors (IETF Trust). The `prio` crate (MPL-2.0) is a dev-dependency of
`code/referee` only, fetched by cargo, and none of its code is copied here. The book's text is not part of this
repository and is not covered by this license.
