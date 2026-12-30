p='crates/larp-gpu/src/draw.rs'
s=open(p,encoding='utf-8',newline='').read(); crlf='\r\n' in s
s=s.replace('\r\n','\n')
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
# 1. split the look-ups out of the pass
a='''        // The counts before anything is resolved: what this pass finds
'''
b='''        // Per host copy, the span its picked views cover ([`Picks`]' own).
        let views = picks.views;
'''
i=s.index(a); j=s.index(b); assert s.count(a)==1 and s.count(b)==1
body=s[i:j]
s=s[:i]+'''        picks.title = std::ptr::from_ref(heap) as usize;
        let looked = catch_up(picks, heap, host);
'''+s[j:]
rep('HEAP_PASS_VIEWS[0].fetch_add(slots.len() as u64, Ordering::Relaxed);','HEAP_PASS_VIEWS[0].fetch_add(looked as u64, Ordering::Relaxed);')
rep('''                slots = slots.len(),
                views,
                copies = spans.len(),''','''                slots = looked,
                views,
                copies = spans.len(),''')
import textwrap
fn='''/// Looks again at the slots something named since `picks` last looked, and
/// brings the slots' descriptors and `picks`' indexes and spans up to date:
/// all of the pass that no list takes part in. How many slots it looked at.
fn catch_up(
    picks: &mut Picks,
    heap: &crate::descriptor::Heap,
    host: &crate::descriptor::host::HostHeap,
) -> usize {
'''+textwrap.indent(textwrap.dedent(body),'    ')+'''    slots.len()
}

/// `LARP_HEAP_PASS_AHEAD` (default on): the first part of a frame that asks
/// for the heap's pass has the look-ups ([`catch_up`]) begun on a thread of
/// their own and owes the pass like every other part. The first part to
/// close runs it, and finds only what changed since. Inline, the look-ups
/// held up one part, often the submission's longest, by 4 to 11 ms.
fn heap_pass_ahead() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !cfg!(any(test, feature = "diagnostics")) && defer_wait() && opt_flag("LARP_HEAP_PASS_AHEAD"))
}

/// Passes caught up ahead of their owner, and their microseconds.
pub(crate) static HEAP_AHEAD: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Has the look-ups for `stamp`'s pass begun, once per stamp. Whether they
/// were, by this call or an earlier one: false leaves the pass to the caller.
fn look_ahead(host: &crate::descriptor::host::HostHeap, stamp: u64) -> bool {
    static BEGUN: AtomicU64 = AtomicU64::new(0);
    static ASK: std::sync::OnceLock<Option<std::sync::mpsc::Sender<usize>>> = std::sync::OnceLock::new();
    if BEGUN.load(Ordering::Acquire) >= stamp {
        return true;
    }
    let ask = ASK.get_or_init(|| {
        let (ask, asked) = std::sync::mpsc::channel::<usize>();
        std::thread::Builder::new()
            .name("larp-heap-ahead".into())
            .spawn(move || {
                crate::host::frame_thread();
                for key in asked {
                    let started = std::time::Instant::now();
                    let mut kept = HEAP_PICKS.lock().unwrap_or_else(|e| e.into_inner());
                    // No entry before the heap's first pass, nor once the heap
                    // is being destroyed.
                    let Some(picks) = kept.as_mut().and_then(|kept| kept.get_mut(&key)) else {
                        continue;
                    };
                    let title = picks.title;
                    if title == 0 {
                        continue;
                    }
                    // SAFETY: a pass set `title` to the heap that owns the host
                    // heap `key` names. The heap's drop takes the entry out
                    // under this lock before any of its fields go
                    // ([`forget_heap`]), so while the entry is there and the
                    // lock held, the heap is whole.
                    let heap = crate::descriptor::heap(title as This);
                    let Some(host) = heap.host() else {
                        continue;
                    };
                    catch_up(picks, heap, host);
                    // Built here, not by the part that closes first.
                    picks.published_spans();
                    drop(kept);
                    HEAP_AHEAD[0].fetch_add(1, Ordering::Relaxed);
                    HEAP_AHEAD[1].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
                }
            })
            .ok()
            .map(|_| ask)
    });
    let Some(ask) = ask else {
        return false;
    };
    if BEGUN.fetch_max(stamp, Ordering::AcqRel) < stamp {
        return ask.send(std::ptr::from_ref(host) as usize).is_ok();
    }
    true
}

'''
rep('const WATCH_BUCKET_SHIFT: u32 = 20;\n',fn+'const WATCH_BUCKET_SHIFT: u32 = 20;\n')
rep('''struct Picks<T = crate::shadow::Shadow> {
    passes: u64,
''','''struct Picks<T = crate::shadow::Shadow> {
    passes: u64,
    /// The title's heap the host heap belongs to, by its address; 0 before
    /// the first pass.
    title: usize,
''')
rep('''        Self {
            passes: 0,
            seq: 0,
''','''        Self {
            passes: 0,
            title: 0,
            seq: 0,
''')
# 2. owe the pass instead of running it inline
rep('''        match HEAP_PASS.turn(stamp, !defer_wait()) {
            PassTurn::Done => {}
            PassTurn::Owed => {
''','''        let turn = if heap_pass_ahead()
            && HEAP_PASS.completed.load(Ordering::Acquire) < stamp
            && look_ahead(host, stamp)
        {
            PassTurn::Owed
        } else {
            HEAP_PASS.turn(stamp, !defer_wait())
        };
        match turn {
            PassTurn::Done => {}
            PassTurn::Owed => {
''')
open(p,'w',encoding='utf-8',newline='').write(s.replace('\n','\r\n') if crlf else s)
# 3. switch name known to the manifest, the counter line at info
p='crates/larp-gpu/src/pipeline/manifest.rs'
m=open(p,encoding='utf-8',newline='').read()
assert m.count('"LARP_HEAP_PASS_DEFER_WAIT",')==2
m=m.replace('"LARP_HEAP_PASS_DEFER_WAIT",','"LARP_HEAP_PASS_DEFER_WAIT", "LARP_HEAP_PASS_AHEAD",')
open(p,'w',encoding='utf-8',newline='').write(m)
p='crates/larp-gpu/src/host.rs'
h=open(p,encoding='utf-8',newline='').read(); c='\r\n' in h; h=h.replace('\r\n','\n')
a='''            tracing::debug!(
                "heap buffer views picked by index per frame:'''
assert h.count(a)==1
h=h.replace(a,'''            let ahead = [0, 1].map(|i| crate::draw::HEAP_AHEAD[i].swap(0, Ordering::Relaxed) as f64 / frames);
            tracing::info!(
                "heap pass looked ahead per frame: {:.2} times, {:.2} ms",
                ahead[0],
                ahead[1] / 1e3,
            );
'''+a.replace('debug','info'))
open(p,'w',encoding='utf-8',newline='').write(h.replace('\n','\r\n') if c else h)
