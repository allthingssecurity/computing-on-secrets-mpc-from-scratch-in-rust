//! Chapter 3: huddle's clock, Field64, against the CFRG reference code
//! (vdaf_poc.field.Field64 in the Python reference of
//! draft-irtf-cfrg-vdaf-22, which the lab installs in code/lab/vdaf-venv/).
//! huddle writes its answers as lines of text; code/ch03-clock/referee.py
//! works each one out again with the reference. Only numbers cross over.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use huddle::field::FIELD64;
use huddle::random::Random;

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
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../ch03-clock/referee.py");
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
fn field64_agrees_with_the_reference() {
    let f = FIELD64;
    let p = f.hours();
    let mut coins = Random::Seeded(20261210);
    let mut pairs = vec![(0, 0), (1, p - 1), (p - 1, p - 1), (1 << 63, 2)];
    for _ in 0..10_000 {
        pairs.push((coins.below(p), coins.below(p)));
    }
    let mut lines = format!("# clock {p}\n");
    for &(a, b) in &pairs {
        lines += &format!("add {a} {b} = {}\n", f.add(a, b));
        lines += &format!("sub {a} {b} = {}\n", f.sub(a, b));
        lines += &format!("mul {a} {b} = {}\n", f.mul(a, b));
        match f.inv(a) {
            Some(i) => lines += &format!("inv {a} = {i}\n"),
            None => lines += &format!("inv {a} = none\n"),
        }
    }
    let (ok, said) = referee(&lines);
    print!("{said}");
    assert!(ok, "the reference disagrees:\n{said}");
    let all = format!("all {} answers agree", 4 * pairs.len());
    assert!(said.contains(&all));
}

#[test]
fn the_referee_catches_a_wrong_answer() {
    // 3 × 5 = 15 on Field64, not 16; and 2 has an inverse.
    for wrong in ["mul 3 5 = 16\n", "inv 2 = none\n", "add 1 1 = 3\n"] {
        let (ok, said) = referee(wrong);
        assert!(!ok && said.contains("DISAGREE"), "{wrong}: {said}");
    }
}
