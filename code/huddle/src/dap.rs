//! A DAP-shaped deployment of chapter 13's Prio3 (draft-ietf-ppm-dap-21,
//! 2026-12-03): Clients, a Leader, a Helper and a Collector.
//!
//! What follows the draft: the four roles; a task's settings, encoded as
//! its TaskConfiguration (4.2) and mixed into every seal; a report's
//! fields (4.4.2: an id, a time, the public share, two sealed input
//! shares); the VDAF context "dap-21" || task id; HPKE with the draft's
//! suite and its labels ("dap-21 input share" || 0x01 || role, "dap-21
//! aggregate share" || role || 0x00); the minimum batch size (4.6.1); each
//! report counted once and each batch collected once (2.3); a batch by
//! time interval (5.1).
//!
//! What does not: there is no HTTP. The messages travel in huddle's own
//! length-prefixed envelopes, and the aggregation and collection messages
//! carry only what this book needs (no report extensions, no checksum, no
//! verify-key id, one aggregation job per task). No other DAP program has
//! checked a byte of it. So it is DAP-shaped, not DAP.
//!
//! For learning: not constant-time, not audited, never for real records.

use crate::field128::Field;
use crate::hpke::{self, AEAD_ID, KDF_ID, KEM_ID, KeyPair};
use crate::prio3::{InputShare, Kind, Prio3, VerifyState};
use crate::prio3_cmd::random_bytes;
use crate::random::Random;
use std::collections::HashSet;

/// The draft these labels come from.
pub const DRAFT: &[u8] = b"dap-21";
/// Roles, as the draft numbers them (4.1).
pub const COLLECTOR: u8 = 0;
pub const CLIENT: u8 = 1;
pub const LEADER: u8 = 2;
pub const HELPER: u8 = 3;
/// The time-interval batch mode (5.1).
pub const TIME_INTERVAL: u8 = 1;
/// One day: reports' times are kept to the day.
pub const DAY: u64 = 86_400;

// ---- bytes in and out, in the draft's presentation language ----

/// Writes numbers big end first and byte strings after their length.
#[derive(Default)]
pub struct W(pub Vec<u8>);

impl W {
    pub fn u8(&mut self, x: u8) -> &mut W {
        self.0.push(x);
        self
    }
    pub fn u16(&mut self, x: u16) -> &mut W {
        self.0.extend(x.to_be_bytes());
        self
    }
    pub fn u32(&mut self, x: u32) -> &mut W {
        self.0.extend(x.to_be_bytes());
        self
    }
    pub fn u64(&mut self, x: u64) -> &mut W {
        self.0.extend(x.to_be_bytes());
        self
    }
    pub fn raw(&mut self, b: &[u8]) -> &mut W {
        self.0.extend_from_slice(b);
        self
    }
    /// A byte string after its length in `n` bytes (1, 2 or 4).
    pub fn opaque(&mut self, n: usize, b: &[u8]) -> &mut W {
        let len = (b.len() as u32).to_be_bytes();
        self.0.extend_from_slice(&len[4 - n..]);
        self.raw(b)
    }
}

/// Reads what `W` wrote; every read says what was missing.
pub struct R<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> R<'a> {
    pub fn new(b: &'a [u8]) -> R<'a> {
        R { b, at: 0 }
    }
    pub fn raw(&mut self, n: usize, what: &str) -> Result<&'a [u8], String> {
        if self.b.len() - self.at < n {
            return Err(format!(
                "{what}: {n} bytes wanted at byte {}",
                self.at
            ));
        }
        self.at += n;
        Ok(&self.b[self.at - n..self.at])
    }
    fn uint(&mut self, n: usize, what: &str) -> Result<u64, String> {
        let b = self.raw(n, what)?;
        Ok(b.iter().fold(0, |x, &y| (x << 8) | y as u64))
    }
    pub fn u8(&mut self, what: &str) -> Result<u8, String> {
        Ok(self.uint(1, what)? as u8)
    }
    pub fn u16(&mut self, what: &str) -> Result<u16, String> {
        Ok(self.uint(2, what)? as u16)
    }
    pub fn u64(&mut self, what: &str) -> Result<u64, String> {
        self.uint(8, what)
    }
    pub fn opaque(&mut self, n: usize, what: &str) -> Result<&'a [u8], String> {
        let len = self.uint(n, what)? as usize;
        self.raw(len, what)
    }
    pub fn done(&self, what: &str) -> Result<(), String> {
        if self.at != self.b.len() {
            return Err(format!(
                "{what}: {} bytes too many",
                self.b.len() - self.at
            ));
        }
        Ok(())
    }
}

// ---- the task ----

/// What everyone agrees before the first report: the question.
#[derive(Clone, Debug)]
pub struct Task {
    /// 32 bytes. Real tasks draw them at random; the book makes them from
    /// the task's name, so that every run has the same ids.
    pub id: [u8; 32],
    /// The task_info field: what the task counts, in words.
    pub info: String,
    pub kind: Kind,
    pub min_batch_size: u64,
    /// Seconds: report times are rounded down to whole days.
    pub time_precision: u64,
}

impl Task {
    pub fn new(info: &str, kind: Kind, min_batch_size: u64) -> Task {
        Task {
            id: veil::sha256::sha256(info.as_bytes()),
            info: info.to_string(),
            kind,
            min_batch_size,
            time_precision: DAY,
        }
    }

    pub fn prio3(&self) -> Prio3 {
        Prio3::new(self.kind, 2).expect("two aggregators")
    }

    /// The VDAF context: "dap-21" || task id (4.4.2.1).
    pub fn ctx(&self) -> Vec<u8> {
        [DRAFT, &self.id].concat()
    }

    /// The draft's TaskConfiguration (4.2), with appendix B's encoding
    /// of the VDAF's settings. Mixed into every seal, so a report made
    /// for other settings cannot be opened under these.
    pub fn config(&self) -> Vec<u8> {
        let vdaf = match self.kind {
            Kind::Count => vec![],
            Kind::Sum { max } => max.to_be_bytes().to_vec(),
            Kind::Histogram { length, chunk } => {
                let mut v = (length as u32).to_be_bytes().to_vec();
                v.extend((chunk as u32).to_be_bytes());
                v
            }
        };
        let mut w = W::default();
        w.opaque(1, self.info.as_bytes())
            .opaque(2, b"127.0.0.1:7500")
            .opaque(2, b"127.0.0.1:7502")
            .u64(self.time_precision)
            .u64(self.min_batch_size)
            .u8(TIME_INTERVAL)
            .opaque(2, b"")
            .u32(self.kind.id())
            .opaque(2, &vdaf)
            .opaque(2, b"");
        w.0
    }
}

/// An aggregator's public key, as it hands it out (4.4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HpkeConfig {
    pub id: u8,
    pub public: [u8; 32],
}

impl HpkeConfig {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::default();
        w.u8(self.id).u16(KEM_ID).u16(KDF_ID).u16(AEAD_ID);
        w.opaque(2, &self.public);
        w.0
    }
    pub fn decode(b: &[u8]) -> Result<HpkeConfig, String> {
        let mut r = R::new(b);
        let id = r.u8("hpke config id")?;
        let suite = [r.u16("kem")?, r.u16("kdf")?, r.u16("aead")?];
        if suite != [KEM_ID, KDF_ID, AEAD_ID] {
            return Err(format!("an HPKE suite we do not have: {suite:?}"));
        }
        let pk = r.opaque(2, "public key")?;
        r.done("hpke config")?;
        Ok(HpkeConfig {
            id,
            public: pk.try_into().map_err(|_| "a public key of 32 bytes")?,
        })
    }
}

// ---- a report ----

/// Sealed bytes and what is needed to open them (4.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sealed {
    pub config_id: u8,
    pub enc: Vec<u8>,
    pub payload: Vec<u8>,
}

impl Sealed {
    fn write(&self, w: &mut W) {
        w.u8(self.config_id)
            .opaque(2, &self.enc)
            .opaque(4, &self.payload);
    }
    fn read(r: &mut R) -> Result<Sealed, String> {
        Ok(Sealed {
            config_id: r.u8("config id")?,
            enc: r.opaque(2, "enc")?.to_vec(),
            payload: r.opaque(4, "sealed payload")?.to_vec(),
        })
    }
}

/// One report: one patient's measurement for one task (4.4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: [u8; 16],
    /// Days since 1 January 1970 (the time divided by the precision).
    pub time: u64,
    pub public_share: Vec<u8>,
    pub leader: Sealed,
    pub helper: Sealed,
}

impl Report {
    fn metadata(&self) -> Vec<u8> {
        let mut w = W::default();
        w.raw(&self.id).u64(self.time).opaque(2, b"");
        w.0
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::default();
        w.raw(&self.metadata()).opaque(4, &self.public_share);
        self.leader.write(&mut w);
        self.helper.write(&mut w);
        w.0
    }

    /// What the Leader passes on to the Helper (the draft's ReportShare):
    /// the public parts and the Helper's sealed share, not the Leader's.
    fn write_for_helper(&self, w: &mut W) {
        w.raw(&self.metadata()).opaque(4, &self.public_share);
        self.helper.write(w);
    }

    fn read_for_helper(r: &mut R) -> Result<Report, String> {
        let id = r.raw(16, "report id")?.try_into().expect("16 bytes");
        let time = r.u64("time")?;
        if !r.opaque(2, "public extensions")?.is_empty() {
            return Err("report extensions: none supported".into());
        }
        let public_share = r.opaque(4, "public share")?.to_vec();
        Ok(Report {
            id,
            time,
            public_share,
            leader: Sealed {
                config_id: 0,
                enc: vec![],
                payload: vec![],
            },
            helper: Sealed::read(r)?,
        })
    }

    fn read(r: &mut R) -> Result<Report, String> {
        let id = r.raw(16, "report id")?.try_into().expect("16 bytes");
        let time = r.u64("time")?;
        if !r.opaque(2, "public extensions")?.is_empty() {
            return Err("report extensions: none supported".into());
        }
        Ok(Report {
            id,
            time,
            public_share: r.opaque(4, "public share")?.to_vec(),
            leader: Sealed::read(r)?,
            helper: Sealed::read(r)?,
        })
    }

    pub fn decode(b: &[u8]) -> Result<Report, String> {
        let mut r = R::new(b);
        let rep = Report::read(&mut r)?;
        r.done("a report")?;
        Ok(rep)
    }
}

/// An upload: a task id and any number of reports.
pub fn encode_upload(task: &Task, reports: &[Report]) -> Vec<u8> {
    let mut w = W::default();
    w.raw(&task.id);
    for rep in reports {
        w.raw(&rep.encode());
    }
    w.0
}

pub fn decode_upload(b: &[u8]) -> Result<([u8; 32], Vec<Report>), String> {
    let mut r = R::new(b);
    let id = r.raw(32, "task id")?.try_into().expect("32 bytes");
    let mut reports = Vec::new();
    while r.at < b.len() {
        reports.push(Report::read(&mut r)?);
    }
    Ok((id, reports))
}

/// What is sealed into each input share: the task and the report's
/// public parts, which travel in the clear but cannot be changed (4.4.2).
fn input_share_aad(task: &Task, rep: &Report) -> Vec<u8> {
    let mut w = W::default();
    w.raw(&task.id).raw(&task.config()).raw(&rep.metadata());
    w.opaque(4, &rep.public_share);
    w.0
}

/// The label for a share sealed by a Client to `role`.
fn input_share_info(role: u8) -> Vec<u8> {
    [DRAFT, b" input share", &[CLIENT, role]].concat()
}

/// The label for an aggregate share sealed by `role` to the Collector.
fn agg_share_info(role: u8) -> Vec<u8> {
    [DRAFT, b" aggregate share", &[role, COLLECTOR]].concat()
}

/// The random bytes a Client needs for one report: an id, Prio3's rand,
/// and fresh input for each of the two seals.
pub fn report_rand_size(task: &Task) -> usize {
    16 + task.prio3().rand_size() + 32 + 32
}

/// A Client's work: split the measurement with Prio3 (the report id is
/// the nonce), wrap each input share, and seal it to its aggregator.
/// `tamper` adds 1 to the Leader's first number before sealing: a bad
/// report on purpose, chapter 13's Prio3Count_bad_meas_share.
pub fn make_report(
    task: &Task,
    leader: &HpkeConfig,
    helper: &HpkeConfig,
    measurement: u128,
    time_secs: u64,
    rand: &[u8],
    tamper: bool,
) -> Result<Report, String> {
    if rand.len() != report_rand_size(task) {
        return Err("make_report: report_rand_size(task) bytes".into());
    }
    let v = task.prio3();
    let (id, rest) = rand.split_at(16);
    let (prio_rand, ikm) = rest.split_at(v.rand_size());
    let (public, shares) = v.shard(&task.ctx(), measurement, id, prio_rand)?;
    let mut rep = Report {
        id: id.try_into().expect("16 bytes"),
        time: time_secs / task.time_precision,
        public_share: v.encode_public_share(&public),
        leader: Sealed {
            config_id: 0,
            enc: vec![],
            payload: vec![],
        },
        helper: Sealed {
            config_id: 0,
            enc: vec![],
            payload: vec![],
        },
    };
    let aad = input_share_aad(task, &rep);
    let mut plain = [
        v.encode_input_share(&shares[0]),
        v.encode_input_share(&shares[1]),
    ];
    if tamper {
        let f = v.field();
        let x = f.decode_vec(&plain[0][..f.size])?[0];
        plain[0][..f.size].copy_from_slice(&f.encode(f.add(x, 1)));
    }
    for (k, (cfg, role)) in
        [(leader, LEADER), (helper, HELPER)].iter().enumerate()
    {
        // The draft's PlaintextInputShare: no extensions, then the share.
        let mut p = W::default();
        p.opaque(2, b"").opaque(4, &plain[k]);
        let ikm_e = &ikm[32 * k..32 * k + 32];
        let (enc, ct) = hpke::seal(
            &cfg.public,
            &input_share_info(*role),
            &aad,
            &p.0,
            ikm_e,
        )?;
        let sealed = Sealed {
            config_id: cfg.id,
            enc,
            payload: ct,
        };
        if k == 0 {
            rep.leader = sealed;
        } else {
            rep.helper = sealed;
        }
    }
    Ok(rep)
}

// ---- the aggregators ----

/// Why one report was not counted (the draft's ReportError names).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportError {
    ReportReplayed = 2,
    HpkeUnknownConfigId = 4,
    HpkeDecryptError = 5,
    VdafVerifyError = 6,
    InvalidMessage = 7,
}

impl ReportError {
    pub fn name(self) -> &'static str {
        match self {
            ReportError::ReportReplayed => "report_replayed",
            ReportError::HpkeUnknownConfigId => "hpke_unknown_config_id",
            ReportError::HpkeDecryptError => "hpke_decrypt_error",
            ReportError::VdafVerifyError => "vdaf_verify_error",
            ReportError::InvalidMessage => "invalid_message",
        }
    }
    fn from_u8(x: u8) -> ReportError {
        match x {
            2 => ReportError::ReportReplayed,
            4 => ReportError::HpkeUnknownConfigId,
            5 => ReportError::HpkeDecryptError,
            6 => ReportError::VdafVerifyError,
            _ => ReportError::InvalidMessage,
        }
    }
}

/// Why a collection was refused (the draft's error names, 4.6.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectError {
    /// The interval is not whole days.
    BatchInvalid,
    /// Part of the interval was collected before.
    BatchOverlap,
    /// Fewer valid reports than the task's minimum batch size.
    InvalidBatchSize { have: u64, need: u64 },
    /// The Helper's count is not the Leader's.
    BatchMismatch { leader: u64, helper: u64 },
}

impl std::fmt::Display for CollectError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            CollectError::BatchInvalid => write!(f, "batchInvalid"),
            CollectError::BatchOverlap => {
                write!(f, "batchOverlap, already collected")
            }
            CollectError::InvalidBatchSize { have, need } => {
                write!(f, "invalidBatchSize, {have} reports, at least {need}")
            }
            CollectError::BatchMismatch { leader, helper } => write!(
                f,
                "batchMismatch, the Leader counts {leader}, the Helper {helper}"
            ),
        }
    }
}

/// A batch: whole days from `start` (days since 1970), `days` long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: u64,
    pub days: u64,
}

impl Interval {
    fn contains(&self, t: u64) -> bool {
        t >= self.start && t < self.start + self.days
    }
    fn overlaps(&self, o: &Interval) -> bool {
        self.start < o.start + o.days && o.start < self.start + self.days
    }
}

/// The Collector's question (the draft's CollectionJobReq, 4.6.1, with a
/// time-interval query and Prio3's empty aggregation parameter).
pub fn collect_request(q: Interval) -> Vec<u8> {
    let mut cfg = W::default();
    cfg.u64(q.start).u64(q.days);
    let mut w = W::default();
    w.u8(TIME_INTERVAL)
        .opaque(2, &cfg.0)
        .opaque(4, b"")
        .opaque(2, b"");
    w.0
}

pub fn read_collect_request(b: &[u8]) -> Result<Interval, String> {
    let mut r = R::new(b);
    if r.u8("batch mode")? != TIME_INTERVAL {
        return Err("only the time-interval batch mode".into());
    }
    let cfg = r.opaque(2, "query")?;
    let mut q = R::new(cfg);
    let i = Interval {
        start: q.u64("start")?,
        days: q.u64("duration")?,
    };
    q.done("query")?;
    if !r.opaque(4, "agg param")?.is_empty() {
        return Err("Prio3's aggregation parameter is empty".into());
    }
    r.opaque(2, "extensions")?;
    r.done("collect request")?;
    Ok(i)
}

/// What both aggregators keep: their key, the reports they counted, and
/// what has been collected.
pub struct Aggregator {
    pub role: u8,
    pub task: Task,
    pub keys: KeyPair,
    pub config_id: u8,
    pub verify_key: Vec<u8>,
    pub collector: [u8; 32],
    /// Report ids seen: each report is counted once (2.3).
    pub seen: HashSet<[u8; 16]>,
    /// Output shares of valid reports, with their days.
    pub outs: Vec<(u64, Vec<u128>)>,
    pub collected: Vec<Interval>,
}

impl Aggregator {
    pub fn new(
        role: u8,
        task: Task,
        keys: KeyPair,
        verify_key: &[u8],
        collector: [u8; 32],
    ) -> Aggregator {
        Aggregator {
            role,
            task,
            keys,
            config_id: role,
            verify_key: verify_key.to_vec(),
            collector,
            seen: HashSet::new(),
            outs: Vec::new(),
            collected: Vec::new(),
        }
    }

    pub fn hpke_config(&self) -> HpkeConfig {
        HpkeConfig {
            id: self.config_id,
            public: self.keys.public,
        }
    }

    /// Opens this aggregator's sealed share of a report.
    pub fn open_share(&self, rep: &Report) -> Result<InputShare, ReportError> {
        let sealed = if self.role == LEADER {
            &rep.leader
        } else {
            &rep.helper
        };
        if sealed.config_id != self.config_id {
            return Err(ReportError::HpkeUnknownConfigId);
        }
        let aad = input_share_aad(&self.task, rep);
        let info = input_share_info(self.role);
        let plain =
            hpke::open(&self.keys, &sealed.enc, &info, &aad, &sealed.payload)
                .map_err(|_| ReportError::HpkeDecryptError)?;
        let mut r = R::new(&plain);
        let share = (|| {
            r.opaque(2, "private extensions")?;
            let payload = r.opaque(4, "payload")?;
            r.done("plaintext input share")?;
            let id = if self.role == LEADER { 0 } else { 1 };
            self.task.prio3().decode_input_share(id, payload)
        })();
        share.map_err(|_| ReportError::InvalidMessage)
    }

    /// The valid reports in an interval, and this aggregator's sum of
    /// their output shares.
    fn batch(&self, q: Interval) -> (u64, Vec<u128>) {
        let outs: Vec<Vec<u128>> = self
            .outs
            .iter()
            .filter(|(t, _)| q.contains(*t))
            .map(|(_, o)| o.clone())
            .collect();
        (outs.len() as u64, self.task.prio3().aggregate(&outs))
    }

    /// The checks every collection passes first (4.6.1).
    pub fn check_batch(
        &self,
        q: Interval,
    ) -> Result<(u64, Vec<u128>), CollectError> {
        if q.days == 0 {
            return Err(CollectError::BatchInvalid);
        }
        if self.collected.iter().any(|c| c.overlaps(&q)) {
            return Err(CollectError::BatchOverlap);
        }
        let (n, agg) = self.batch(q);
        if n < self.task.min_batch_size {
            return Err(CollectError::InvalidBatchSize {
                have: n,
                need: self.task.min_batch_size,
            });
        }
        Ok((n, agg))
    }

    /// Seals this aggregator's aggregate share to the Collector (4.6.7)
    /// and marks the batch collected.
    pub fn seal_aggregate(
        &mut self,
        q: Interval,
        agg: &[u128],
        ikm: &[u8],
    ) -> Result<Sealed, String> {
        let f: Field = self.task.prio3().field();
        let aad = agg_share_aad(&self.task, q);
        let (enc, ct) = hpke::seal(
            &self.collector,
            &agg_share_info(self.role),
            &aad,
            &f.encode_vec(agg),
            ikm,
        )?;
        self.collected.push(q);
        Ok(Sealed {
            config_id: 0,
            enc,
            payload: ct,
        })
    }
}

fn agg_share_aad(task: &Task, q: Interval) -> Vec<u8> {
    [&task.id[..], &task.config(), &collect_request(q)].concat()
}

/// The Leader's half of one aggregation job: per report, either a reason
/// it is out already, or its verify state and the bytes for the Helper.
pub struct Job {
    pub ids: Vec<[u8; 16]>,
    pub times: Vec<u64>,
    pub states: Vec<Result<VerifyState, ReportError>>,
}

/// The Leader starts an aggregation job over `reports` (4.5.3.1): it
/// opens its own shares, makes its verifier shares, and writes for the
/// Helper each report's public parts, the Helper's sealed share (which
/// the Leader cannot open) and the Leader's verifier share.
pub fn leader_start(me: &mut Aggregator, reports: &[Report]) -> (Job, Vec<u8>) {
    let v = me.task.prio3();
    let ctx = me.task.ctx();
    let mut job = Job {
        ids: vec![],
        times: vec![],
        states: vec![],
    };
    let mut w = W::default();
    w.raw(&me.task.id);
    for rep in reports {
        let r = (|| {
            if !me.seen.insert(rep.id) {
                return Err(ReportError::ReportReplayed);
            }
            let share = me.open_share(rep)?;
            let public = v
                .decode_public_share(&rep.public_share)
                .map_err(|_| ReportError::InvalidMessage)?;
            v.verify_init(&me.verify_key, &ctx, 0, &rep.id, &public, &share)
                .map_err(|_| ReportError::VdafVerifyError)
        })();
        job.ids.push(rep.id);
        job.times.push(rep.time);
        match r {
            Ok((st, vs)) => {
                rep.write_for_helper(&mut w);
                w.opaque(4, &v.encode_verifier_share(&vs));
                job.states.push(Ok(st));
            }
            Err(e) => job.states.push(Err(e)),
        }
    }
    (job, w.0)
}

/// The Helper's half (4.5.3.2): per report, open its share, make its own
/// verifier share, add the two, and decide. Valid reports keep their
/// output shares here; the reply says, per report, "continue" with the
/// message for the Leader, or "reject" with a reason.
pub fn helper_aggregate(
    me: &mut Aggregator,
    job: &[u8],
) -> Result<Vec<u8>, String> {
    let v = me.task.prio3();
    let ctx = me.task.ctx();
    let mut r = R::new(job);
    if r.raw(32, "task id")? != me.task.id {
        return Err("an aggregation job for another task".into());
    }
    let mut w = W::default();
    while r.at < job.len() {
        let rep = Report::read_for_helper(&mut r)?;
        let leader_vs = r.opaque(4, "leader's verifier share")?;
        let verdict = (|| {
            if !me.seen.insert(rep.id) {
                return Err(ReportError::ReportReplayed);
            }
            let share = me.open_share(&rep)?;
            let bad = |_| ReportError::VdafVerifyError;
            let public = v
                .decode_public_share(&rep.public_share)
                .map_err(|_| ReportError::InvalidMessage)?;
            let (st, mine) = v
                .verify_init(&me.verify_key, &ctx, 1, &rep.id, &public, &share)
                .map_err(bad)?;
            let theirs = v.decode_verifier_share(leader_vs).map_err(bad)?;
            let msg = v
                .verifier_shares_to_message(&ctx, &[theirs, mine])
                .map_err(bad)?;
            let out = v.verify_next(&st, &msg).map_err(bad)?;
            me.outs.push((rep.time, out));
            Ok(msg.unwrap_or_default())
        })();
        w.raw(&rep.id);
        match verdict {
            Ok(msg) => w.u8(0).opaque(2, &msg),
            Err(e) => w.u8(1).u8(e as u8),
        };
    }
    Ok(w.0)
}

/// The Leader finishes the job with the Helper's reply (4.5.3.1): a
/// "continue" gives it its output share; a "reject" drops the report.
/// Returns each dropped report's id and reason.
pub fn leader_finish(
    me: &mut Aggregator,
    job: Job,
    reply: &[u8],
) -> Result<Vec<([u8; 16], ReportError)>, String> {
    let v = me.task.prio3();
    let mut r = R::new(reply);
    let mut dropped = Vec::new();
    for ((id, t), st) in job.ids.iter().zip(job.times).zip(job.states) {
        let st = match st {
            Ok(st) => st,
            Err(e) => {
                dropped.push((*id, e));
                continue;
            }
        };
        if r.raw(16, "report id")? != id {
            return Err("the Helper's reply is out of order".into());
        }
        if r.u8("verdict")? == 0 {
            let msg = v.decode_verifier_message(r.opaque(2, "message")?)?;
            match v.verify_next(&st, &msg) {
                Ok(out) => me.outs.push((t, out)),
                Err(_) => dropped.push((*id, ReportError::VdafVerifyError)),
            }
        } else {
            dropped.push((*id, ReportError::from_u8(r.u8("reason")?)));
        }
    }
    r.done("the Helper's reply")?;
    Ok(dropped)
}

/// The Leader asks the Helper for its aggregate share (4.6.4): the
/// Collector's request and the Leader's count of reports in the batch.
pub fn agg_share_request(q: Interval, count: u64) -> Vec<u8> {
    let mut w = W::default();
    w.opaque(2, &collect_request(q)).u64(count);
    w.0
}

/// The Helper's answer: the same checks as the Leader's, its count must
/// equal the Leader's, then its aggregate share sealed to the Collector.
pub fn helper_agg_share(
    me: &mut Aggregator,
    req: &[u8],
    ikm: &[u8],
) -> Result<Result<Sealed, CollectError>, String> {
    let mut r = R::new(req);
    let q = read_collect_request(r.opaque(2, "collect request")?)?;
    let leader = r.u64("report count")?;
    r.done("aggregate share request")?;
    let (n, agg) = match me.check_batch(q) {
        Ok(x) => x,
        Err(e) => return Ok(Err(e)),
    };
    if n != leader {
        return Ok(Err(CollectError::BatchMismatch { leader, helper: n }));
    }
    Ok(Ok(me.seal_aggregate(q, &agg, ikm)?))
}

/// The answer the Leader sends the Collector (4.6.1, CollectionJobResp).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    pub report_count: u64,
    pub interval: Interval,
    pub leader: Sealed,
    pub helper: Sealed,
}

impl Collection {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::default();
        w.u64(self.report_count)
            .u64(self.interval.start)
            .u64(self.interval.days);
        self.leader.write(&mut w);
        self.helper.write(&mut w);
        w.0
    }
    pub fn decode(b: &[u8]) -> Result<Collection, String> {
        let mut r = R::new(b);
        let c = Collection {
            report_count: r.u64("report count")?,
            interval: Interval {
                start: r.u64("start")?,
                days: r.u64("duration")?,
            },
            leader: Sealed::read(&mut r)?,
            helper: Sealed::read(&mut r)?,
        };
        r.done("collection")?;
        Ok(c)
    }
}

/// The smallest run of whole days holding every valid report of `q`.
pub fn tight_interval(me: &Aggregator, q: Interval) -> Interval {
    let days: Vec<u64> = me
        .outs
        .iter()
        .map(|(t, _)| *t)
        .filter(|t| q.contains(*t))
        .collect();
    match (days.iter().min(), days.iter().max()) {
        (Some(&lo), Some(&hi)) => Interval {
            start: lo,
            days: hi - lo + 1,
        },
        _ => q,
    }
}

/// The Collector opens both sealed aggregate shares: the Leader's, then
/// the Helper's, each a list of numbers on the task's clock.
pub fn collector_shares(
    task: &Task,
    me: &KeyPair,
    q: Interval,
    c: &Collection,
) -> Result<Vec<Vec<u128>>, String> {
    let f = task.prio3().field();
    let aad = agg_share_aad(task, q);
    let mut shares = Vec::new();
    for (role, s) in [(LEADER, &c.leader), (HELPER, &c.helper)] {
        let info = agg_share_info(role);
        let b = hpke::open(me, &s.enc, &info, &aad, &s.payload)?;
        shares.push(f.decode_vec(&b)?);
    }
    Ok(shares)
}

/// The Collector opens both aggregate shares and adds them: the answer.
pub fn collector_open(
    task: &Task,
    me: &KeyPair,
    q: Interval,
    c: &Collection,
) -> Result<Vec<u128>, String> {
    let shares = collector_shares(task, me, q, c)?;
    Ok(task.prio3().unshard(&shares))
}

/// Days since 1 January 1970 for a date (Howard Hinnant's days_from_civil).
pub fn day_number(y: i64, m: i64, d: i64) -> u64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as u64
}

/// A whole month in one process, for the tests and chapter 15's
/// exercise: every report made, aggregated by both aggregators, and
/// collected, as the processes of `huddle dap` do over the network. The
/// keys come from a seed.
pub struct Month {
    pub leader: Aggregator,
    pub helper: Aggregator,
    pub collector: KeyPair,
    pub coins: Random,
}

impl Month {
    pub fn new(task: &Task, seed: u64) -> Month {
        let mut coins = Random::Seeded(seed);
        let key = |c: &mut Random| KeyPair::derive(&random_bytes(c, 32));
        let collector = key(&mut coins);
        let verify = random_bytes(&mut coins, 32);
        let (lk, hk) = (key(&mut coins), key(&mut coins));
        Month {
            leader: Aggregator::new(
                LEADER,
                task.clone(),
                lk,
                &verify,
                collector.public,
            ),
            helper: Aggregator::new(
                HELPER,
                task.clone(),
                hk,
                &verify,
                collector.public,
            ),
            collector,
            coins,
        }
    }

    /// One Client's report of `m` on `day` (days since 1970); an error
    /// if `m` does not fit the task.
    pub fn report(
        &mut self,
        m: u128,
        day: u64,
        tamper: bool,
    ) -> Result<Report, String> {
        let t = &self.leader.task;
        let rand = random_bytes(&mut self.coins, report_rand_size(t));
        let (l, h) = (self.leader.hpke_config(), self.helper.hpke_config());
        make_report(t, &l, &h, m, day * DAY, &rand, tamper)
    }

    pub fn aggregate(&mut self, reports: &[Report]) -> usize {
        let (job, bytes) = leader_start(&mut self.leader, reports);
        // bytes made by this program: an error here is a bug, not input
        let reply = helper_aggregate(&mut self.helper, &bytes)
            .expect("the Helper reads the Leader's job");
        leader_finish(&mut self.leader, job, &reply)
            .expect("the Leader reads the Helper's reply")
            .len()
    }

    pub fn collect(
        &mut self,
        q: Interval,
    ) -> Result<(u64, Vec<u128>), CollectError> {
        let (n, agg) = self.leader.check_batch(q)?;
        let ikm = random_bytes(&mut self.coins, 64);
        let req = agg_share_request(q, n);
        let helper = helper_agg_share(&mut self.helper, &req, &ikm[32..])
            .expect("the Helper reads the Leader's request")?;
        let leader = self
            .leader
            .seal_aggregate(q, &agg, &ikm[..32])
            .expect("sealing to the Collector's key");
        let c = Collection {
            report_count: n,
            interval: tight_interval(&self.leader, q),
            leader,
            helper,
        };
        let c = Collection::decode(&c.encode()).expect("its own bytes");
        let t = self.leader.task.clone();
        let answer = collector_open(&t, &self.collector, q, &c)
            .expect("the Collector opens both shares");
        Ok((n, answer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    const NOV: Interval = Interval {
        start: 20_758,
        days: 30,
    };

    #[test]
    fn the_first_of_november_2026() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(day_number(2026, 11, 1), NOV.start);
        assert_eq!(day_number(2026, 12, 1), NOV.start + 30);
    }

    #[test]
    fn a_report_survives_its_bytes() {
        let task = Task::new("t", Kind::Sum { max: 511 }, 1);
        let mut m = Month::new(&task, 1);
        let rep = m.report(117, NOV.start, false).unwrap();
        assert_eq!(Report::decode(&rep.encode()).unwrap(), rep);
        let mut b = rep.encode();
        b.push(0);
        assert!(Report::decode(&b).is_err());
        assert!(Report::decode(&b[..40]).is_err());
    }

    #[test]
    fn the_leader_cannot_open_the_helpers_share() {
        let task = Task::new("t", Kind::Count, 1);
        let mut m = Month::new(&task, 2);
        let mut rep = m.report(1, NOV.start, false).unwrap();
        assert!(m.helper.open_share(&rep).is_ok());
        // the Leader's key on the Helper's box: refused
        rep.leader = rep.helper.clone();
        rep.leader.config_id = LEADER;
        assert_eq!(
            m.leader.open_share(&rep),
            Err(ReportError::HpkeDecryptError)
        );
    }

    #[test]
    fn a_changed_day_cannot_be_opened() {
        let task = Task::new("t", Kind::Count, 1);
        let mut m = Month::new(&task, 3);
        let mut rep = m.report(1, NOV.start, false).unwrap();
        rep.time += 1; // moved into another batch by whoever carried it
        assert_eq!(
            m.helper.open_share(&rep),
            Err(ReportError::HpkeDecryptError)
        );
        assert_eq!(
            m.leader.open_share(&rep),
            Err(ReportError::HpkeDecryptError)
        );
    }

    #[test]
    fn a_bad_report_is_rejected_and_a_replay_too() {
        let task = Task::new("t", Kind::Count, 1);
        let mut m = Month::new(&task, 4);
        let good = m.report(1, NOV.start, false).unwrap();
        let bad = m.report(1, NOV.start, true).unwrap();
        let three = [good.clone(), bad.clone(), good.clone()];
        let (job, bytes) = leader_start(&mut m.leader, &three);
        let reply = helper_aggregate(&mut m.helper, &bytes).unwrap();
        let dropped = leader_finish(&mut m.leader, job, &reply).unwrap();
        assert_eq!(
            dropped,
            vec![
                (bad.id, ReportError::VdafVerifyError),
                (good.id, ReportError::ReportReplayed)
            ]
        );
        assert_eq!(m.leader.outs.len(), 1);
        assert_eq!(m.helper.outs.len(), 1);
    }

    #[test]
    fn a_batch_below_the_minimum_is_refused() {
        let task = Task::new("t", Kind::Count, 10);
        let mut m = Month::new(&task, 5);
        let reports: Vec<Report> = (0..12)
            .map(|k| {
                m.report((k % 2) as u128, NOV.start + (k % 3), false)
                    .unwrap()
            })
            .collect();
        assert_eq!(m.aggregate(&reports), 0);
        let day1 = Interval {
            start: NOV.start,
            days: 1,
        };
        assert_eq!(
            m.collect(day1),
            Err(CollectError::InvalidBatchSize { have: 4, need: 10 })
        );
        assert_eq!(m.collect(NOV), Ok((12, vec![6])));
        // collected once: the same month, or any day in it, is refused
        assert_eq!(m.collect(NOV), Err(CollectError::BatchOverlap));
        assert_eq!(m.collect(day1), Err(CollectError::BatchOverlap));
    }

    #[test]
    fn the_helper_refuses_a_count_that_differs() {
        let task = Task::new("t", Kind::Count, 1);
        let mut m = Month::new(&task, 6);
        let reports: Vec<Report> = (0..3)
            .map(|_| m.report(1, NOV.start, false).unwrap())
            .collect();
        m.aggregate(&reports);
        let req = agg_share_request(NOV, 2); // the Leader leaves one out
        let r = helper_agg_share(&mut m.helper, &req, &[7; 32]).unwrap();
        assert_eq!(
            r,
            Err(CollectError::BatchMismatch {
                leader: 2,
                helper: 3
            })
        );
    }

    /// The referee for this chapter: over many random months, the
    /// collected answer is the plain sum of the valid measurements, and a
    /// batch below the minimum is refused.
    #[test]
    fn same_answer_as_plain_on_random_months() {
        let mut dice = Random::Seeded(20_261_215);
        let (mut answered, mut refused) = (0, 0);
        for round in 0..40 {
            let kind = match round % 3 {
                0 => Kind::Count,
                1 => Kind::Sum { max: 511 },
                _ => Kind::Histogram {
                    length: 5,
                    chunk: 2,
                },
            };
            let max: u64 = match kind {
                Kind::Count => 1,
                Kind::Sum { max } => max,
                Kind::Histogram { length, .. } => length as u64 - 1,
            };
            let task = Task::new(&format!("month {round}"), kind, 25);
            let mut m = Month::new(&task, 100 + round);
            let n = dice.below(60) as usize;
            let mut plain = vec![0u128; kind.output_len()];
            let mut reports = Vec::new();
            let mut good = 0;
            for _ in 0..n {
                let x = dice.below(max + 1);
                let bad = dice.below(10) == 0;
                reports.push(
                    m.report(x as u128, NOV.start + dice.below(30), bad)
                        .unwrap(),
                );
                if !bad {
                    good += 1;
                    match kind {
                        Kind::Histogram { .. } => plain[x as usize] += 1,
                        _ => plain[0] += x as u128,
                    }
                }
            }
            let dropped = m.aggregate(&reports);
            assert_eq!(dropped, n - good);
            match m.collect(NOV) {
                Ok((count, answer)) => {
                    assert!(good >= 25);
                    assert_eq!(count, good as u64);
                    assert_eq!(answer, plain);
                    answered += 1;
                }
                Err(e) => {
                    assert!(good < 25);
                    assert_eq!(
                        e,
                        CollectError::InvalidBatchSize {
                            have: good as u64,
                            need: 25
                        }
                    );
                    refused += 1;
                }
            }
        }
        println!("40 random months: {answered} answered, {refused} refused");
        assert!(answered > 5 && refused > 5);
    }
}
