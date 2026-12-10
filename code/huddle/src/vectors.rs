//! The CFRG's test vectors as a referee (chapter 13). Each JSON file of
//! draft-irtf-cfrg-vdaf-22's `test_vec/` (commit 888e4b1) holds the
//! settings, the verify key, and per report the measurement, nonce and
//! random bytes, then every byte a client and the servers must produce:
//! the public share, the input shares, the verifier shares and message,
//! the output shares; then the aggregate shares and the answer. Its
//! `operations` list says which steps to run and whether each must
//! succeed: in the "bad" files, a step must fail.
//!
//! The files are read from the lab's download and never copied into the
//! book's repository.

use crate::json::{self, Json, hex};
use crate::prio3::{InputShare, Kind, Prio3, VerifierShare, VerifyState};
use std::collections::BTreeMap;
use std::path::Path;

/// What one vector file came to.
pub struct Checked {
    pub file: String,
    pub prio3: Prio3,
    pub reports: usize,
    /// Byte strings compared, and how many matched.
    pub compared: usize,
    pub matched: usize,
    /// Steps the file says must fail, and how many did.
    pub must_fail: usize,
    pub failed: usize,
    /// One line per step, for the book.
    pub lines: Vec<String>,
    /// The answer, if the file has one.
    pub answer: Option<String>,
}

impl Checked {
    pub fn ok(&self) -> bool {
        self.compared == self.matched && self.must_fail == self.failed
    }
}

/// Which Prio3 a vector file is for, from its name and settings.
pub fn prio3_of(name: &str, j: &Json) -> Result<Prio3, String> {
    let shares = j.need("shares")?.num()? as usize;
    let kind = if name.starts_with("Prio3Count") {
        Kind::Count
    } else if name.starts_with("Prio3Sum_") {
        Kind::Sum {
            max: j.need("max_measurement")?.num()? as u64,
        }
    } else if name.starts_with("Prio3Histogram") {
        Kind::Histogram {
            length: j.need("length")?.num()? as usize,
            chunk: j.need("chunk_length")?.num()? as usize,
        }
    } else {
        return Err(format!("{name}: not a Prio3 huddle builds"));
    };
    Prio3::new(kind, shares)
}

/// The files huddle checks: Prio3Count, Prio3Sum and Prio3Histogram,
/// good and bad, in name order.
pub fn files(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let d = dir.join("vdaf");
    let mut v: Vec<_> = std::fs::read_dir(&d)
        .map_err(|e| format!("{}: {e}", d.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy();
            n.starts_with("Prio3Count")
                || n.starts_with("Prio3Sum_")
                || n.starts_with("Prio3Histogram")
        })
        .collect();
    v.sort();
    Ok(v)
}

struct Ctx<'a> {
    v: Prio3,
    key: Vec<u8>,
    ctx: Vec<u8>,
    c: &'a mut Checked,
}

impl Ctx<'_> {
    fn same(&mut self, what: &str, ours: &[u8], theirs: &[u8]) {
        self.c.compared += 1;
        if ours == theirs {
            self.c.matched += 1;
        } else {
            self.c.lines.push(format!(
                "  DIFFERS {what}: ours {:.32}..., the vector's {:.32}...",
                hex(ours),
                hex(theirs)
            ));
        }
    }
}

/// Runs one vector file through huddle.
pub fn check_file(path: &Path) -> Result<Checked, String> {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let j = json::parse(&text).map_err(|e| format!("{name}: {e}"))?;
    let v = prio3_of(&name, &j)?;
    let mut c = Checked {
        file: name,
        prio3: v,
        reports: 0,
        compared: 0,
        matched: 0,
        must_fail: 0,
        failed: 0,
        lines: Vec::new(),
        answer: None,
    };
    let reports = j.need("reports")?.arr()?;
    c.reports = reports.len();
    let mut x = Ctx {
        v,
        key: j.need("verify_key")?.bytes()?,
        ctx: j.need("ctx")?.bytes()?,
        c: &mut c,
    };
    // What each step left behind, by report: the decoded shares, each
    // server's state and verifier share, and the message.
    type Inits = BTreeMap<usize, (VerifyState, VerifierShare)>;
    let mut inits: BTreeMap<usize, Inits> = BTreeMap::new();
    let mut messages: BTreeMap<usize, Option<Vec<u8>>> = BTreeMap::new();
    let mut outs: BTreeMap<(usize, usize), Vec<u128>> = BTreeMap::new();
    let mut aggs: BTreeMap<usize, Vec<u128>> = BTreeMap::new();
    for op in j.need("operations")?.arr()? {
        let what = op.need("operation")?.str()?;
        let must = op.need("success")?.bool()?;
        let r = op.get("report_index").map(Json::num).transpose()?;
        let id = op.get("aggregator_id").map(Json::num).transpose()?;
        let rep = r.map(|r| &reports[r as usize]);
        let result: Result<(), String> = match what {
            "shard" => shard(&mut x, rep.ok_or("shard: which report?")?),
            "verify_init" => {
                let (r, id) = (r.unwrap() as usize, id.unwrap() as usize);
                verify_init(&mut x, &reports[r], id).map(|got| {
                    inits.entry(r).or_default().insert(id, got);
                })
            }
            "verifier_shares_to_message" => {
                let r = r.unwrap() as usize;
                to_message(&mut x, &reports[r], &inits[&r]).map(|m| {
                    messages.insert(r, m);
                })
            }
            "verify_next" => {
                let (r, id) = (r.unwrap() as usize, id.unwrap() as usize);
                let state = &inits[&r][&id].0;
                // The message is ours, or (for a bad message) the file's.
                let msg = match messages.get(&r) {
                    Some(m) => m.clone(),
                    None => x.v.decode_verifier_message(
                        &reports[r].need("verifier_messages")?.arr()?[0]
                            .bytes()?,
                    )?,
                };
                match x.v.verify_next(state, &msg) {
                    Ok(out) => {
                        let want = reports[r].need("out_shares")?.arr()?[id]
                            .bytes()?;
                        let ours = x.v.field().encode_vec(&out);
                        x.same("an output share", &ours, &want);
                        outs.insert((r, id), out);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            "aggregate" => {
                let id = id.unwrap() as usize;
                let mine: Vec<Vec<u128>> = outs
                    .iter()
                    .filter(|((_, a), _)| *a == id)
                    .map(|(_, o)| o.clone())
                    .collect();
                let agg = x.v.aggregate(&mine);
                let want = j.need("agg_shares")?.arr()?[id].bytes()?;
                let ours = x.v.field().encode_vec(&agg);
                x.same("an aggregate share", &ours, &want);
                aggs.insert(id, agg);
                Ok(())
            }
            "unshard" => {
                let all: Vec<Vec<u128>> = aggs.values().cloned().collect();
                let got = x.v.unshard(&all);
                let want = j.need("agg_result")?;
                let ours = match want {
                    Json::Arr(_) => {
                        let s: Vec<String> =
                            got.iter().map(|g| g.to_string()).collect();
                        format!("[{}]", s.join(", "))
                    }
                    _ => got[0].to_string(),
                };
                let theirs = match want {
                    Json::Arr(a) => {
                        let s: Vec<String> = a
                            .iter()
                            .map(|n| n.num().map(|n| n.to_string()))
                            .collect::<Result<_, _>>()?;
                        format!("[{}]", s.join(", "))
                    }
                    n => n.num()?.to_string(),
                };
                x.same("the answer", ours.as_bytes(), theirs.as_bytes());
                x.c.answer = Some(ours);
                Ok(())
            }
            other => Err(format!("unknown operation {other}")),
        };
        match (must, result) {
            (true, Ok(())) => {}
            (true, Err(e)) => {
                return Err(format!("{}: {what} failed: {e}", x.c.file));
            }
            (false, Ok(())) => {
                x.c.must_fail += 1;
                x.c.lines.push(format!("  ACCEPTED {what}: it must fail"));
            }
            (false, Err(e)) => {
                x.c.must_fail += 1;
                x.c.failed += 1;
                x.c.lines.push(format!("  rejected at {what}: {e}"));
            }
        }
    }
    Ok(c)
}

fn shard(x: &mut Ctx, rep: &Json) -> Result<(), String> {
    let m = rep.need("measurement")?.num()?;
    let nonce = rep.need("nonce")?.bytes()?;
    let rand = rep.need("rand")?.bytes()?;
    let (public, shares) = x.v.shard(&x.ctx, m, &nonce, &rand)?;
    let want = rep.need("public_share")?.bytes()?;
    let ours = x.v.encode_public_share(&public);
    x.same("the public share", &ours, &want);
    let want = rep.need("input_shares")?.arr()?;
    for (s, w) in shares.iter().zip(want) {
        let ours = x.v.encode_input_share(s);
        x.same("an input share", &ours, &w.bytes()?);
    }
    Ok(())
}

fn verify_init(
    x: &mut Ctx,
    rep: &Json,
    id: usize,
) -> Result<(VerifyState, VerifierShare), String> {
    // Every server starts from the file's bytes, as a server starts from
    // what arrived: a bad file's bytes are the bad report.
    let nonce = rep.need("nonce")?.bytes()?;
    let public =
        x.v.decode_public_share(&rep.need("public_share")?.bytes()?)?;
    let share: InputShare = x.v.decode_input_share(
        id,
        &rep.need("input_shares")?.arr()?[id].bytes()?,
    )?;
    let (st, vs) =
        x.v.verify_init(&x.key, &x.ctx, id, &nonce, &public, &share)?;
    let want = rep.need("verifier_shares")?.arr()?[0].arr()?[id].bytes()?;
    let ours = x.v.encode_verifier_share(&vs);
    x.same("a verifier share", &ours, &want);
    Ok((st, vs))
}

fn to_message(
    x: &mut Ctx,
    rep: &Json,
    inits: &BTreeMap<usize, (VerifyState, VerifierShare)>,
) -> Result<Option<Vec<u8>>, String> {
    let shares: Vec<VerifierShare> =
        inits.values().map(|(_, s)| s.clone()).collect();
    let m = x.v.verifier_shares_to_message(&x.ctx, &shares)?;
    let want = &rep.need("verifier_messages")?.arr()?[0].bytes()?;
    x.same("the verifier message", m.as_deref().unwrap_or(&[]), want);
    Ok(m)
}

/// The XOF's own vector (XofTurboShake128.json): seed, dst and binder in;
/// a derived seed and 40 numbers on Field128 out.
pub fn check_xof(dir: &Path) -> Result<(usize, usize), String> {
    use crate::field128::F128;
    use crate::prio3::Xof;
    let path = dir.join("XofTurboShake128.json");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let j = json::parse(&text)?;
    let seed = j.need("seed")?.bytes()?;
    let dst = j.need("dst")?.bytes()?;
    let binder = j.need("binder")?.bytes()?;
    let n = j.need("length")?.num()? as usize;
    let a = Xof::derive_seed(&seed, &dst, &binder);
    let v = Xof::expand(&F128, &seed, &dst, &binder, n);
    let ok_a = a == j.need("derived_seed")?.bytes()?;
    let ok_b =
        F128.encode_vec(&v) == j.need("expanded_vec_field128")?.bytes()?;
    Ok((2, ok_a as usize + ok_b as usize))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// The lab's download, if it is there (sh code/lab/setup.sh vdaf).
    fn lab() -> Option<PathBuf> {
        let p = std::env::var_os("VDAF_VECTORS")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../lab/vdaf/test_vec")
            });
        p.is_dir().then_some(p)
    }

    #[test]
    fn every_count_sum_and_histogram_vector() {
        let Some(dir) = lab() else {
            eprintln!("skipped: no test vectors; sh code/lab/setup.sh vdaf");
            return;
        };
        let files = files(&dir).unwrap();
        assert_eq!(files.len(), 17);
        for f in files {
            let c = check_file(&f).unwrap();
            assert!(c.ok(), "{}: {:?}", c.file, c.lines);
        }
        assert_eq!(check_xof(&dir).unwrap(), (2, 2));
    }
}
