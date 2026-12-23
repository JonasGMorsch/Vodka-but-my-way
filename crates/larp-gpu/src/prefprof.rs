//! Env-gated (`LARP_PREP_PROF=1`) timing breakdown of submission preparation
//! and the fed heap's send path. Only submit-thread scopes are timed, so the
//! counters stay off the title's and translators' hot paths.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

pub(crate) const SUB_TOTAL: usize = 0;
pub(crate) const SUB_PRE: usize = 1;
pub(crate) const SUB_EARLY: usize = 2;
pub(crate) const SUB_ASK: usize = 3;
pub(crate) const SUB_RUN_DEFERRED: usize = 4;
pub(crate) const SUB_PRELUDE_QUEUE: usize = 5;
pub(crate) const SUB_FLUSH_PRELUDE: usize = 6;
pub(crate) const SUB_FLUSH_PRELUDE_CALLS: usize = 7;
pub(crate) const SUB_BATCH_FLUSH: usize = 8;
pub(crate) const SUB_SNAPSHOT_TAKE: usize = 9;
pub(crate) const SUB_TEX_SEND: usize = 10;
pub(crate) const SUB_FINAL_SEND: usize = 11;
pub(crate) const SUB_SIGNAL: usize = 12;
pub(crate) const SUB_CLOSE_JOIN: usize = 13;
pub(crate) const SUB_SEND_GROUPS: usize = 14;
pub(crate) const SUB_COUNT: usize = 15;
pub(crate) const PRE_LOCK_WAIT: usize = 16;
pub(crate) const PRE_SETUP: usize = 17;
pub(crate) const PRE_SWEEP: usize = 18;
pub(crate) const PRE_ORDER: usize = 19;
pub(crate) const PRE_OBJECT: usize = 20;
pub(crate) const PRE_SHADOW: usize = 21;
pub(crate) const PRE_REST: usize = 22;
pub(crate) const TEX_MIPS: usize = 23;
pub(crate) const TEX_MIPS_MAINT: usize = 24;
pub(crate) const TEX_MIPS_TAKE: usize = 25;
pub(crate) const TEX_DRAIN: usize = 26;
pub(crate) const TEX_DUE: usize = 27;
pub(crate) const TEX_LINGER: usize = 28;
pub(crate) const TEX_POOLHEAP: usize = 29;
pub(crate) const TEX_OBJECTS: usize = 30;
pub(crate) const HEAP_SEND_TOTAL: usize = 31;
pub(crate) const HEAP_SEND_EARLY: usize = 32;
pub(crate) const HEAP_SEND_FINAL: usize = 33;
pub(crate) const HEAPFEED_SEND: usize = 34;
pub(crate) const HEAP_FLUSH_PENDING: usize = 35;
pub(crate) const HEAP_TAKE_ALL: usize = 36;
pub(crate) const HEAP_TAKE_QUEUED: usize = 37;
pub(crate) const HEAP_PARTITION: usize = 38;
pub(crate) const HEAP_FLUSH_SHARDED: usize = 39;
pub(crate) const HEAP_COPY_RECORD: usize = 40;
pub(crate) const HEAP_LIE: usize = 41;
pub(crate) const HEAP_RETIRE: usize = 42;
pub(crate) const HEAP_SEND_COPIES: usize = 43;
pub(crate) const HEAP_SEND_BYTES: usize = 44;
pub(crate) const HEAP_SMALL_WRITES: usize = 45;
pub(crate) const HEAP_BLOCKS: usize = 46;
pub(crate) const OBJ_USED: usize = 47;
pub(crate) const TEX_OBJ_SEARCH: usize = 48;
pub(crate) const TEX_MIPS_RESOLVE: usize = 49;
pub(crate) const TEX_MIPS_CLOSE: usize = 50;
pub(crate) const TEX_DRAIN_TAKE: usize = 51;
pub(crate) const TEX_DRAIN_REC: usize = 52;
pub(crate) const FINAL_PIECES: usize = 53;
pub(crate) const FINAL_SMALL: usize = 54;
pub(crate) const FINAL_COPY: usize = 55;
pub(crate) const FINAL_PRELUDE: usize = 56;
pub(crate) const PREL_FED: usize = 57;
pub(crate) const PREL_BAR: usize = 58;
pub(crate) const PREL_FILLS: usize = 59;
pub(crate) const MIPS_DRIVER: usize = 60;
pub(crate) const DRAIN_DRIVER: usize = 61;
pub(crate) const OBJ_DRIVER: usize = 62;
pub(crate) const TAIL_RETIRE: usize = 63;
pub(crate) const TAIL_MIRRORS: usize = 64;
pub(crate) const TAIL_REMAKES: usize = 65;
const N: usize = 66;

static C: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static FRAMES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_PREP_PROF").as_deref() == Ok("1"))
}

#[inline]
pub(crate) fn add(i: usize, v: u64) {
    C[i].fetch_add(v, Relaxed);
}

/// Counts one presented frame for the report's per-frame averages.
#[inline]
pub(crate) fn tick() {
    if on() {
        FRAMES.fetch_add(1, Relaxed);
    }
}

/// Times a scope into slot `i` when `LARP_PREP_PROF=1`; no-op otherwise.
pub(crate) struct T {
    i: usize,
    at: Option<Instant>,
}
impl T {
    #[inline]
    pub(crate) fn new(i: usize) -> Self {
        Self { i, at: on().then(Instant::now) }
    }
}
impl Drop for T {
    #[inline]
    fn drop(&mut self) {
        if let Some(at) = self.at.take() {
            add(self.i, at.elapsed().as_micros() as u64);
        }
    }
}

pub(crate) fn report() {
    if !on() {
        return;
    }
    let frames = FRAMES.swap(0, Relaxed) as f64;
    if frames < 1.0 {
        return;
    }
    let v: [f64; N] = std::array::from_fn(|i| C[i].swap(0, Relaxed) as f64 / frames);
    let (cards_n, cards_bytes) = crate::heapfeed::cards_own_summary();
    let us = |i: usize| v[i];
    let n = |i: usize| v[i];
    tracing::info!(
        "prep prof per frame: submit {:.0}us ({} calls) = pre {:.0} [lock {:.0} setup {:.0} sweep {:.0} rest {:.0} order {:.0} obj {:.0} shadow {:.0}] | early {:.0} | ask {:.0} | deferred {:.0} | preq {:.0} | flushpre {:.0} ({}x) [fed {:.0} bar {:.0} fills {:.0}] | batchflush {:.0} | snaptake {:.0} | texsend {:.0} [mips {:.0} (maint {:.0} take {:.0} resolve {:.0} close {:.0} drv {:.0}) drain {:.0} (take {:.0} rec {:.0} drv {:.0} tail ret {:.0} mir {:.0} rem {:.0}) due {:.0} linger {:.0} pool {:.0} obj {:.0} (used {} search {:.0} drv {:.0})] | finalsend {:.0} [pieces {:.0} small {:.0} copy {:.0} prelude {:.0}] | signal {:.0} | closejoin {:.0} || after prep: sendgroups {:.0} || heap: host send {:.0} (early {:.0}, final {:.0}) feed send {:.0} [flushpending {:.0} takeall {:.0} takequeued {:.0} partition {:.0} flushsharded {:.0} record {:.0} lie {:.0} retire {:.0}] copies {:.0} {:.0}KB smallwrites {:.0} blocks {:.0} | cards_own {} ranges {:.2} MB",
        us(SUB_TOTAL), n(SUB_COUNT), us(SUB_PRE), us(PRE_LOCK_WAIT), us(PRE_SETUP), us(PRE_SWEEP),
        us(PRE_REST), us(PRE_ORDER), us(PRE_OBJECT), us(PRE_SHADOW),
        us(SUB_EARLY), us(SUB_ASK), us(SUB_RUN_DEFERRED), us(SUB_PRELUDE_QUEUE), us(SUB_FLUSH_PRELUDE),
        n(SUB_FLUSH_PRELUDE_CALLS), us(PREL_FED), us(PREL_BAR), us(PREL_FILLS),
        us(SUB_BATCH_FLUSH), us(SUB_SNAPSHOT_TAKE),
        us(SUB_TEX_SEND), us(TEX_MIPS), us(TEX_MIPS_MAINT), us(TEX_MIPS_TAKE), us(TEX_MIPS_RESOLVE),
        us(TEX_MIPS_CLOSE), us(MIPS_DRIVER), us(TEX_DRAIN), us(TEX_DRAIN_TAKE), us(TEX_DRAIN_REC), us(DRAIN_DRIVER),
        us(TAIL_RETIRE), us(TAIL_MIRRORS), us(TAIL_REMAKES), us(TEX_DUE), us(TEX_LINGER), us(TEX_POOLHEAP), us(TEX_OBJECTS), n(OBJ_USED), us(TEX_OBJ_SEARCH), us(OBJ_DRIVER),
        us(SUB_FINAL_SEND), us(FINAL_PIECES), us(FINAL_SMALL), us(FINAL_COPY), us(FINAL_PRELUDE),
        us(SUB_SIGNAL), us(SUB_CLOSE_JOIN), us(SUB_SEND_GROUPS),
        us(HEAP_SEND_TOTAL), us(HEAP_SEND_EARLY), us(HEAP_SEND_FINAL), us(HEAPFEED_SEND),
        us(HEAP_FLUSH_PENDING), us(HEAP_TAKE_ALL), us(HEAP_TAKE_QUEUED), us(HEAP_PARTITION),
        us(HEAP_FLUSH_SHARDED), us(HEAP_COPY_RECORD), us(HEAP_LIE), us(HEAP_RETIRE),
        n(HEAP_SEND_COPIES), n(HEAP_SEND_BYTES) / 1024.0, n(HEAP_SMALL_WRITES), n(HEAP_BLOCKS),
        cards_n, cards_bytes as f64 / (1024.0 * 1024.0),
    );
}
