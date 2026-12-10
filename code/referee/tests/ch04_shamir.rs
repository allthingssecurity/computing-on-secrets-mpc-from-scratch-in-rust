//! Chapter 4: huddle's pieces on a line (Shamir) against the CFRG
//! reference code of draft-irtf-cfrg-vdaf-22: its poly_eval and
//! poly_interp, and shamir_unshard from the draft authors' own Shamir
//! example (poc/example_flp_shamir.py). huddle writes its splits and
//! read-backs as lines of text; code/ch04-shamir/referee.py works each one
//! out again. Only numbers cross over.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use huddle::field::FIELD64;
use huddle::random::Random;
use huddle::shamir::{height, random_curve, recover};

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
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../ch04-shamir/referee.py");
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

fn list(v: &[u64]) -> String {
    let s: Vec<String> = v.iter().map(|h| h.to_string()).collect();
    s.join(" ")
}

#[test]
fn shamir_agrees_with_the_reference() {
    let f = FIELD64;
    let mut coins = Random::Seeded(20261210);
    let mut lines = String::new();
    let mut answers = 0;
    for (t, n) in [(1, 1), (2, 3), (3, 5), (4, 7), (5, 10), (10, 10)] {
        for _ in 0..50 {
            let secret = coins.below(f.hours());
            let curve = random_curve(&f, secret, t, &mut coins).unwrap();
            let ys: Vec<u64> =
                (1..=n as u64).map(|x| height(&f, &curve, x)).collect();
            lines +=
                &format!("split {t} {n} | {} | {}\n", list(&curve), list(&ys));
            answers += n;
            // Every window of t friends in a row.
            for start in 0..=n - t {
                let pts: Vec<(u64, u64)> =
                    (start..start + t).map(|k| (k as u64 + 1, ys[k])).collect();
                let s = recover(&f, &pts).unwrap();
                let xs: Vec<u64> = pts.iter().map(|p| p.0).collect();
                let hs: Vec<u64> = pts.iter().map(|p| p.1).collect();
                lines +=
                    &format!("recover {} | {} | {s}\n", list(&xs), list(&hs));
                answers += 2;
            }
        }
    }
    let (ok, said) = referee(&lines);
    print!("{said}");
    assert!(ok, "the reference disagrees:\n{said}");
    assert!(said.contains(&format!("all {answers} answers agree")));
}

#[test]
fn the_referee_catches_a_wrong_answer() {
    // 7 + 3x at x = 1 is 10, at x = 2 is 13; (1, 10) and (2, 13) meet the
    // wall at 7, not 8. Two points at the same x are not a line: the
    // reference's poly_interp quietly answers 10 there (its inverse of 0 is
    // 0), and the referee reports the disagreement.
    for wrong in [
        "split 2 2 | 7 3 | 10 14\n",
        "recover 1 2 | 10 13 | 8\n",
        "split 2 2 | 7 3 | 10 13\nrecover 1 2 | 10 13 | 7\nrecover 1 1 | 10 10 | 7\n",
    ] {
        let (ok, said) = referee(wrong);
        assert!(!ok && said.contains("DISAGREE"), "{wrong}: {said}");
    }
}
