"""shadow::card_dirty: read only the copies that changed (a list each copy joins when first touched)
instead of scanning every copy in the card's memory at every submission (prof231: 10.5% of victory-submit CPU,
3535 copies x ~28 submissions/frame). VICTORY_CARD_DIRTY_SCAN=1 = old scan. Backup: backups/shadow.rs.pre-touchlist."""
P = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\shadow.rs'
s = open(P, encoding='utf-8').read()


def rep(old, new, count=1):
    global s
    n = s.count(old)
    assert n == count, (n, old[:120])
    s = s.replace(old, new)


rep('''/// The copies in the card's memory.
static CARDED: Mutex<Vec<std::sync::Weak<Shadow>>> = Mutex::new(Vec::new());
''', '''/// The copies in the card's memory.
static CARDED: Mutex<Vec<std::sync::Weak<Shadow>>> = Mutex::new(Vec::new());

/// The copies in the card's memory by their `id`, for [`card_dirty`].
static CARD_IDS: Mutex<Option<std::collections::HashMap<u64, std::sync::Weak<Shadow>>>> = Mutex::new(None);

/// The `id`s of copies in the card's memory touched since [`card_dirty`]
/// last took them: each joins once, when its `touched` goes from unset to
/// set (under its `dirty` lock), so [`card_dirty`] reads these and not
/// every copy (3535 copies at ~28 submissions a frame in prof231, 10.5% of
/// the submitting thread). `VICTORY_CARD_DIRTY_SCAN=1`: every copy is
/// looked at, as before.
static TOUCHED: Mutex<Vec<u64>> = Mutex::new(Vec::new());

fn dirty_scan() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CARD_DIRTY_SCAN").is_some_and(|v| v == "1"))
}

/// A copy in the card's memory is made: [`CARDED`] and [`CARD_IDS`] hold it.
fn note_carded(shadow: &Arc<Shadow>) {
    let weak = Arc::downgrade(shadow);
    CARD_IDS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .insert(shadow.id, weak.clone());
    CARDED.lock().unwrap_or_else(|e| e.into_inner()).push(weak);
}
''')

rep('''        if shadow.card.is_some() {
            CARDED.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(&shadow));
        }''', '''        if shadow.card.is_some() {
            note_carded(&shadow);
        }''')
rep('''    let shadow = Arc::new(shadow);
    CARDED.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(&shadow));
    Some(shadow)''', '''    let shadow = Arc::new(shadow);
    note_carded(&shadow);
    Some(shadow)''')
rep('''    if shadow.card.is_some() {
        CARDED.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(&shadow));
    }''', '''    if shadow.card.is_some() {
        note_carded(&shadow);
    }''')
assert 'CARDED.lock().unwrap_or_else(|e| e.into_inner()).push(' in s  # only inside note_carded now
assert s.count('.push(Arc::downgrade(&shadow))') == 0

rep('''        // (Under the lock: what takes the list sees it or finds it set.)
        card.touched.store(true, Ordering::Release);''', '''        // (Under the lock: what takes the list sees it or finds it set.)
        if !card.touched.swap(true, Ordering::AcqRel) && !dirty_scan() {
            TOUCHED.lock().unwrap_or_else(|e| e.into_inner()).push(self.id);
        }''')

old_fn_start = 'pub(crate) fn card_dirty(sent_as: u64) -> Vec<(Arc<Shadow>, Vec<(usize, usize)>)> {\n'
a = s.index(old_fn_start)
b = s.index('\n}\n', a) + 3
new_fn = '''pub(crate) fn card_dirty(sent_as: u64) -> Vec<(Arc<Shadow>, Vec<(usize, usize)>)> {
    let fetched = RELAY_FETCHED.load(Ordering::Acquire);
    // A copy's changed ranges, taken (empty if it was not touched).
    let take = |shadow: &Shadow| -> Vec<(usize, usize)> {
        shadow
            .card
            .as_ref()
            .filter(|c| c.touched.swap(false, Ordering::AcqRel))
            .map(|c| {
                let mut dirty = c.dirty.lock().unwrap_or_else(|e| e.into_inner());
                let ranges = joined(std::mem::take(&mut *dirty));
                if relay() {
                    let mut sent = c.sent.lock().unwrap_or_else(|e| e.into_inner());
                    sent.forget(fetched);
                    sent.note_joined(sent_as, ranges.clone());
                }
                ranges
            })
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    if !dirty_scan() {
        let mut ids = std::mem::take(&mut *TOUCHED.lock().unwrap_or_else(|e| e.into_inner()));
        // (In the order the copies were made, as the scan had them.)
        ids.sort_unstable();
        ids.dedup();
        let shadows: Vec<Arc<Shadow>> = {
            let mut map = CARD_IDS.lock().unwrap_or_else(|e| e.into_inner());
            let map = map.get_or_insert_with(Default::default);
            ids.iter()
                .filter_map(|id| match map.get(id).and_then(std::sync::Weak::upgrade) {
                    Some(shadow) => Some(shadow),
                    None => {
                        map.remove(id);
                        None
                    }
                })
                .collect()
        };
        for shadow in shadows {
            let ranges = take(&shadow);
            if !ranges.is_empty() {
                out.push((shadow, ranges));
            }
        }
        // Copies let go are dropped from the lists now and then.
        static CALLS: AtomicU64 = AtomicU64::new(0);
        if CALLS.fetch_add(1, Ordering::Relaxed) % 1024 == 1023 {
            CARDED.lock().unwrap_or_else(|e| e.into_inner()).retain(|w| w.strong_count() > 0);
            if let Some(map) = CARD_IDS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                map.retain(|_, w| w.strong_count() > 0);
            }
        }
        return out;
    }
    let mut carded = CARDED.lock().unwrap_or_else(|e| e.into_inner());
    carded.retain(|weak| {
        let Some(shadow) = weak.upgrade() else {
            return false;
        };
        let ranges = take(&shadow);
        if !ranges.is_empty() {
            out.push((shadow, ranges));
        }
        true
    });
    out
}
'''
s = s[:a] + new_fn + s[b:]
open(P, 'w', encoding='utf-8', newline='').write(s)
print('patched shadow.rs')
