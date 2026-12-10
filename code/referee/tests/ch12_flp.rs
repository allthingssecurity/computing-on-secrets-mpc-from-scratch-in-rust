//! Chapter 12: huddle's proofs on pieces against the CFRG reference code
//! of draft-irtf-cfrg-vdaf-22: its FlpBBCGGI19 with its Count and Sum
//! circuits. huddle writes each report, its two servers' pieces and its
//! verdict as a line of text; code/ch12-prio-proofs/referee.py builds the
//! same proof with the reference, runs its query on each server's pieces
//! and its decide, and compares. Only numbers cross over.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use huddle::prio_cmd::referee_lines;

/// The lab's Python: next to the VDAF clone that huddle-check.sh exports
/// (a worktree finds the main checkout's), or in this checkout's lab.
fn python() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lab = match std::env::var_os("VDAF_VECTORS") {
        Some(v) => PathBuf::from(v).join("../.."), // <lab>/vdaf/test_vec
        None => here.join("../lab"),
    };
    let py = lab.join("vdaf-venv/bin/python");
    assert!(
        py.exists(),
        "no {}: run `sh code/lab/setup.sh vdaf` first",
        py.display()
    );
    py
}

/// Runs the referee on `lines`; returns its exit status and what it said.
fn referee(lines: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ch12-prio-proofs/referee.py");
    let mut child = Command::new(python())
        .arg(script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("starting the referee");
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(lines.as_bytes()).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into(),
    )
}

#[test]
fn proofs_agree_with_the_reference() {
    let lines = referee_lines(50, 20261212).unwrap();
    let (ok, said) = referee(&lines);
    assert!(ok, "{said}");
    assert!(said.contains("all 1350 answers agree"), "{said}");
}

#[test]
fn the_referee_says_disagree_when_huddle_is_wrong() {
    let lines = referee_lines(1, 7).unwrap();
    let first: Vec<&str> =
        lines.lines().filter(|l| !l.starts_with('#')).collect();
    // A valid report called invalid; an opened piece off by one; a forged
    // report called valid.
    let flipped = first[0].replace("| accept", "| reject");
    let parts: Vec<&str> = first[3].split(" | ").collect();
    let mut opened: Vec<u64> =
        parts[6].split(' ').map(|w| w.parse().unwrap()).collect();
    opened[0] += 1;
    let list: Vec<String> = opened.iter().map(|h| h.to_string()).collect();
    let mut nudged = parts.clone();
    let joined = list.join(" ");
    nudged[6] = &joined;
    let nudged = nudged.join(" | ");
    let forged = first[2].replace("| reject", "| accept");
    for bad in [flipped, nudged, forged] {
        let (ok, said) = referee(&format!("{bad}\n"));
        assert!(!ok && said.contains("DISAGREE"), "{bad}\n{said}");
    }
}
