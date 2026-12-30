"""Release counters for write-watch kernel askings (watch.rs), printed on the frame lines.
Backup: backups/watch.rs.pre-askcount."""
P = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\watch.rs'
s = open(P, encoding='utf-8').read()


def rep(old, new, count=1):
    global s
    n = s.count(old)
    assert n == count, (n, old[:120])
    s = s.replace(old, new)


# counters + line
rep('''/// Renderer port #6's line of the frame lines, per frame.
pub(crate) fn port_guard_line(frames: f64) {
''', '''/// Since the last frame line, in release builds too: kernel askings
/// (GetWriteWatch) made, of them refused; pages (of `PAGE`) they covered;
/// nanoseconds in them; pages found written; askings ahead (`ask_ahead`):
/// runs, pages of the ranges the runs hold, pages the runs asked about;
/// nanoseconds in the kernel askings of `ask_run` alone.
static ASKS: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

fn asks_count(what: usize, n: u64) {
    ASKS[what].fetch_add(n, std::sync::atomic::Ordering::Relaxed);
}

/// Renderer port #6's line of the frame lines, per frame.
pub(crate) fn port_guard_line(frames: f64) {
    let a: Vec<f64> = ASKS.iter().map(|c| c.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / frames).collect();
    let mb = |pages: f64| pages * PAGE as f64 / (1u64 << 20) as f64;
    tracing::info!(
        "write-watch askings per frame: {:.0} kernel calls ({:.1} refused), {:.0} MB covered, {:.2} ms in them, {:.0} pages written found; \\
         ahead: {:.1} runs holding {:.0} MB of ranges, asking {:.0} MB ({:.2} ms of the calls)",
        a[0],
        a[1],
        mb(a[2]),
        a[3] / 1e6,
        a[4],
        a[5],
        mb(a[6]),
        mb(a[7]),
        a[8] / 1e6
    );
''')

# kernel_written: count every call
rep('''        let mut granularity = 0;
        #[cfg(feature = "diagnostics")]
        let started = std::time::Instant::now();
        let keep = no_reset();''', '''        let mut granularity = 0;
        let timed = std::time::Instant::now();
        #[cfg(feature = "diagnostics")]
        let started = std::time::Instant::now();
        let keep = no_reset();''')
rep('''        } != 0;
        #[cfg(feature = "diagnostics")]
        {
            tally(10, u64::from(failed));
            tally(11, started.elapsed().as_nanos() as u64);
        }''', '''        } != 0;
        let ns = timed.elapsed().as_nanos() as u64;
        asks_count(0, 1);
        asks_count(1, u64::from(failed));
        asks_count(2, (last - first) as u64);
        asks_count(3, ns);
        if !failed {
            asks_count(4, count as u64);
        }
        if ASK_RUN.with(std::cell::Cell::get) {
            asks_count(8, ns);
        }
        #[cfg(feature = "diagnostics")]
        {
            tally(10, u64::from(failed));
            tally(11, started.elapsed().as_nanos() as u64);
        }''')

# ask_run flag
rep('''fn ask_run(pieces: &[(usize, usize)], asked: &mut Vec<(usize, usize)>, written: &mut Vec<(usize, u16)>) {
    if pieces.len() < 2 {
        return;
    }
    let first = pieces[0].0;
    let last = pieces.iter().map(|p| p.1).max().unwrap_or(first);
    if let Some(pages) = kernel_written(first, last) {''', '''thread_local! {
    /// The kernel asking under way is [`ask_run`]'s (for [`ASKS`]).
    static ASK_RUN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn ask_run(pieces: &[(usize, usize)], asked: &mut Vec<(usize, usize)>, written: &mut Vec<(usize, u16)>) {
    if pieces.len() < 2 {
        return;
    }
    let first = pieces[0].0;
    let last = pieces.iter().map(|p| p.1).max().unwrap_or(first);
    ASK_RUN.with(|r| r.set(true));
    let found = kernel_written(first, last);
    ASK_RUN.with(|r| r.set(false));
    if let Some(pages) = found {''')

# ahead stats
rep('''        runs.push(i..k);
        i = k;
    }
    for (a, w) in spread_each(runs.len(), |r| {''', '''        runs.push(i..k);
        i = k;
    }
    asks_count(5, runs.len() as u64);
    {
        // Pages the ranges hold, each once (`pieces` is sorted).
        let (mut held, mut upto) = (0usize, 0usize);
        for &(a, b) in &pieces {
            let a = a.max(upto);
            if b > a {
                held += b - a;
                upto = b;
            }
        }
        asks_count(6, held as u64);
    }
    for (a, w) in spread_each(runs.len(), |r| {''')
rep('''        asked.extend(a);
        written.extend(w);
    }
    note_hot(&written);
    if port_journal() {
        // Renderer port #7: the pages noted shared, under their parts; then''', '''        asked.extend(a);
        written.extend(w);
    }
    asks_count(7, asked.iter().map(|&(a, b)| (b - a) as u64).sum());
    note_hot(&written);
    if port_journal() {
        // Renderer port #7: the pages noted shared, under their parts; then''')
open(P, 'w', encoding='utf-8', newline='').write(s)
print('patched watch.rs')
