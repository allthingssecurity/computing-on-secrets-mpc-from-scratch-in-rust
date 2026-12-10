//! The lab's smoke test for the prio pin (code/lab/setup.sh referee): the
//! crate runs Prio3 end to end, and the test vectors it ships are the very
//! files the book pins (CFRG commit 888e4b1). Chapter 13's tests come later,
//! in their own file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

use prio::vdaf::prio3::Prio3;
use prio::vdaf::test_utils::run_vdaf;

/// The pin in ../Cargo.toml (PRIO_VERSION in code/lab/env.sh).
const PRIO: &str = "0.18.1";

/// Three friends answer yes, no, yes; two aggregators each hold one share of
/// every answer, and only the count comes out.
#[test]
fn prio3_count_two_aggregators_three_answers() {
    let count = Prio3::new_count(2).unwrap();
    let total =
        run_vdaf(b"mpc-book lab", &count, &(), [true, false, true]).unwrap();
    println!(
        "prio {PRIO}: Prio3Count, 2 aggregators, [yes, no, yes] -> {total}"
    );
    assert_eq!(total, 2);
}

/// prio ships the CFRG vectors in its source (src/vdaf/test_vec/18/), but
/// not through its API, so this reads its copy in cargo's registry and
/// compares every file with the lab's clone, byte for byte.
#[test]
fn prio_vectors_are_the_pinned_cfrg_vectors() {
    let lab = env::var_os("VDAF_VECTORS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../lab/vdaf/test_vec")
        });
    assert!(
        lab.is_dir(),
        "no {}: run `sh code/lab/setup.sh vdaf` first",
        lab.display()
    );
    let ours = json_files(&lab);
    let theirs = json_files(&prio_vectors());
    assert_eq!(ours.len(), 35, "the lab's test_vec/ should hold 35 files");
    assert_eq!(
        ours.keys().collect::<Vec<_>>(),
        theirs.keys().collect::<Vec<_>>(),
        "different file names"
    );
    for (name, bytes) in &ours {
        assert!(bytes == &theirs[name], "{name} differs");
    }
    println!(
        "prio {PRIO}: its {} vector files are byte-identical to the lab's test_vec/",
        theirs.len()
    );
}

/// prio's source in cargo's registry: $CARGO_HOME (or ~/.cargo)/registry/
/// src/<index>/prio-0.18.1/src/vdaf/test_vec/18.
fn prio_vectors() -> PathBuf {
    let home =
        env::var_os("CARGO_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").expect("HOME is not set"))
                    .join(".cargo")
            });
    let src = home.join("registry/src");
    let entries = fs::read_dir(&src)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", src.display()));
    for index in entries {
        let dir = index
            .unwrap()
            .path()
            .join(format!("prio-{PRIO}/src/vdaf/test_vec/18"));
        if dir.is_dir() {
            return dir;
        }
    }
    panic!("prio-{PRIO} is not in {}", src.display());
}

/// Every *.json under `dir` (any depth), by file name.
fn json_files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(json_files(&path));
        } else if path.extension().is_some_and(|e| e == "json") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let bytes = fs::read(&path).unwrap();
            assert!(
                out.insert(name, bytes).is_none(),
                "two files with one name"
            );
        }
    }
    out
}
