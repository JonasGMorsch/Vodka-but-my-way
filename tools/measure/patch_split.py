"""Port SUBMIT_SPLIT (foxhound / Biskwit d5bd9d8, GPL-3.0) into our host.rs, default off (VICTORY_SUBMIT_SPLIT=1).
Backups: victory-cache/backups/host.rs.pre-split, stamps.rs.pre-split."""
P = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\host.rs'
s = open(P, encoding='utf-8').read()


def rep(old, new, count=1):
    global s
    n = s.count(old)
    assert n == count, (n, old[:160])
    s = s.replace(old, new)


# --- 1. card_before -> card_take + card_record ---
a = s.index("    fn card_before(&self, declared: &[Declared], picked: &crate::picked::Ranges, flown: bool, until: u64) -> Option<CardPlan> {")
b = s.index("    /// With [`relay`]: whether the compare's result area is half taken by")
body = s[a:b]
p2_at = body.index("        // The changed bytes through the copy queue (`VICTORY_QUEUE2` bit")
p2 = body[p2_at:]
assert p2.count("        for (shadow, from, len) in looked {") == 1
p2 = p2.replace("        for (shadow, from, len) in looked {", "        for (shadow, from, len) in &looked {")
new = '''    fn card_before(&self, declared: &[Declared], picked: &crate::picked::Ranges, flown: bool, until: u64) -> Option<CardPlan> {
        // With the relay: the order of the queue is held from here until
        // what is taken is on the queue, and the taking is numbered.
        let mut order = relay().then(|| QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner()));
        let take = self.card_take(declared, picked, order.as_deref_mut())?;
        self.card_record(take, order, flown, until)
    }

    /// [`Host::card_before`]'s first half: what changed on the copies' CPU
    /// sides is taken, numbered with `order` (the order of the queue, which
    /// the caller holds), with its bytes as they are now ([`send`]); copies
    /// declared for the first time get the buffers of their hashes. With
    /// nothing to send or compare the take is empty (its number still goes
    /// to the queue, [`Host::card_record`]); `None`: no copies in the card's
    /// memory, or no work for them.
    fn card_take(&self, declared: &[Declared], picked: &crate::picked::Ranges, order: Option<&mut u64>) -> Option<CardTake> {
        use std::sync::Arc;
        if !crate::shadow::cards() {
            return None;
        }
        // The ranges this submission's shaders may write, per copy.
        let declared: Vec<Declared> = declared.iter().filter(|(shadow, _)| shadow.carded()).cloned().collect();
        let declared = if crate::picked::lands() { crate::picked::with(declared, &picked.written) } else { declared };
        // (Of a copy with a declared range here, that says it.)
        let looked: Vec<crate::picked::Range> =
            picked.looked.iter().filter(|l| !declared.iter().any(|(s, _)| Arc::ptr_eq(s, &l.0))).cloned().collect();
        let sent_as = match order {
            Some(order) => {
                *order += 1;
                *order
            }
            None => 0,
        };
        let gathering = crate::timeline::span("copies in the card's memory: what changed");
        let mut dirty = crate::shadow::card_dirty(sent_as);
        gathering.end();
        if declared.is_empty() && dirty.is_empty() && looked.is_empty() {
            return Some(CardTake { declared, looked, sent_as, dirty, whole: Vec::new(), own: None });
        }
        if CARD_WORK.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            return None;
        }
        // A copy whose shader writes are declared for the first time gets
        // its bytes from before, whole.
        let mut whole: Vec<Arc<crate::shadow::Shadow>> = Vec::new();
        for shadow in declared.iter().map(|d| &d.0).chain(looked.iter().map(|l| &l.0)) {
            if shadow.card_make_before(|size| {
                let before = self.uav_buffer(crate::shadow::card_hash_bytes(size))?;
                name(&before, || "title buffer on the card, hashes of its pieces".into());
                Some(before)
            }) {
                whole.push(shadow.clone());
                if !dirty.iter().any(|(s, _)| Arc::ptr_eq(s, shadow)) {
                    dirty.push((shadow.clone(), Vec::new()));
                }
            }
        }
        // The bytes as they are now, whatever later submissions put there.
        let taking = crate::timeline::span("copies in the card's memory: taken");
        let own = if send::own() { send::take(self, &dirty) } else { None };
        taking.end();
        Some(CardTake { declared, looked, sent_as, dirty, whole, own })
    }

    /// [`Host::card_before`]'s second half: the list that sends what was
    /// taken goes to the queue (`order`, if held, is let go once it is
    /// there), and the compare of the declared ranges is recorded. `until`:
    /// the fence value of the submission it goes ahead of.
    fn card_record(&self, take: CardTake, order: Option<std::sync::MutexGuard<'_, u64>>, flown: bool, until: u64) -> Option<CardPlan> {
        use std::sync::Arc;
        let CardTake { declared, looked, sent_as, dirty, whole, own } = take;
        // With fetches on a copy queue (`crate::queue2`, bit 1 of
        // `VICTORY_QUEUE2`): the send's number is signalled on the direct
        // queue behind the send, so that a fetch knows which sends the card
        // has finished (`Second::order_done`).
        let numbered = || {
            if sent_as != 0
                && let Some(second) = crate::queue2::second().filter(|s| s.fetches())
            {
                second.sent_up(&self.queue, sent_as);
            }
        };
        if declared.is_empty() && dirty.is_empty() && looked.is_empty() {
            numbered();
            return None;
        }
        let mut work = CARD_WORK.lock().unwrap_or_else(|e| e.into_inner());
        let work = work.as_mut()?;
        let mut used: Vec<(bool, Prelude)> = Vec::new();
        let mut looks = None;
'''
s = s[:a] + new + p2 + s[b:]

# --- 2. split infrastructure after LINE_LANDED ---
anchor = "static LINE_LANDED: std::sync::Condvar = std::sync::Condvar::new();\n"
infra = anchor + r'''
/// Whether a submission's preparing and its sending are done by two threads
/// in a row (opt-in with `VICTORY_SUBMIT_SPLIT=1`; unset or anything else:
/// one thread does both, exactly as before): the line's thread prepares the
/// next submission while [`sender`] sends this one. Only with the relay's
/// second stage ([`relay_exact`]), its fetches on the copy queue
/// ([`relay_copy`]), the sends taken at preparing (`send::own`) and no
/// `VICTORY_QUEUE2` (its numbered sends are signalled on the direct queue);
/// without any of those the switch does nothing. If the relay's copy queue
/// could not be made the fetches go to the drawing queue, which takes every
/// flight as on the queue already: then nothing more is published
/// ([`NO_COPY_QUEUE`]).
///
/// Ported from foxhound, which carried it from Biskwit/VIctory-reloaded
/// (commit d5bd9d8, "perf(host): prepare a submission while one is sent",
/// GPL-3.0-or-later). Without its `VICTORY_OFF_LINE` (the slots of steps on
/// the card stay written by the line's thread, as before).
///
/// The line's thread prepares as before, takes what goes up to copies in the
/// card's memory ([`Host::card_take`], numbered in the queue's order), puts
/// the placed copies' bytes into their references and lands the descriptor
/// copies it staged (their sources are in its own ring). Then it publishes
/// the submission under the submission lock: its fence value, and its
/// flight, bottom-of-pipe writes and declared ranges in [`LINE`]; the rest
/// goes to [`SPLIT_SENDS`]. The sender takes them in that order, records what
/// was taken ([`Host::card_record`]), gives the flight its compare plan,
/// waits for the heaps' records, makes the slots that waited for textures,
/// sends the lists and signals the fence value.
///
/// Order: no submission of ours goes to the queue ahead of a published one.
/// Every other one (waited for, the present's copy) first waits, under the
/// submission lock, until every one published was sent ([`wait_sent`]), and
/// gets a higher fence value. The sender never takes the submission lock.
fn split_send() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var_os("VICTORY_SUBMIT_SPLIT").is_some_and(|v| v == "1");
        let on = asked && relay_exact() && relay_copy() && send::own() && crate::queue2::second().is_none();
        if asked && !on {
            tracing::warn!(
                "VICTORY_SUBMIT_SPLIT=1 does nothing here: it needs VICTORY_RELAY=2 (or unset with the relay), VICTORY_RELAY_COPY=1, \
                 the sends taken at preparing (VICTORY_SEND_OWN) and no VICTORY_QUEUE2"
            );
        }
        on
    }) && !NO_COPY_QUEUE.load(Ordering::Acquire)
}

/// The relay's fetches have no copy queue ([`split_send`] publishes nothing
/// from then on).
static NO_COPY_QUEUE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What [`Host::submit`] took for copies in the card's memory, for
/// [`Host::card_record`].
struct CardTake {
    declared: Vec<Declared>,
    looked: Vec<crate::picked::Range>,
    sent_as: u64,
    dirty: Vec<(std::sync::Arc<crate::shadow::Shadow>, Vec<(usize, usize)>)>,
    whole: Vec<std::sync::Arc<crate::shadow::Shadow>>,
    own: Option<send::Own>,
}

/// A published submission ([`split_send`]), for [`sender`].
struct Handoff {
    /// Its number among the submissions started, and its fence value.
    number: u64,
    fence: u64,
    lists: Vec<Option<ID3D12CommandList>>,
    /// Where each run's lists begin in `lists`, and the runs at which
    /// another part begins.
    firsts: Vec<usize>,
    parts: Vec<usize>,
    take: Option<CardTake>,
    flown: bool,
    heaps: crate::descriptor::SyncedHeaps,
    /// `crate::port_journal::on()` when it was prepared.
    heaps_on: bool,
}

// SAFETY: D3D12 objects are free-threaded; a handoff is touched by the
// thread that publishes it and then by the sender alone.
unsafe impl Send for Handoff {}

/// With [`split_send`]: the submissions published and not taken by [`sender`]
/// yet, oldest first; how many were published, and how many sent.
static SPLIT_SENDS: Mutex<(std::collections::VecDeque<Box<Handoff>>, u64, u64)> =
    Mutex::new((std::collections::VecDeque::new(), 0, 0));
static SENDS_MOVED: std::sync::Condvar = std::sync::Condvar::new();

/// Since the last frame-rate line, of [`sender`]: submissions sent,
/// microseconds it worked, of them waiting for landings; microseconds other
/// submissions waited for it ([`wait_sent`]).
static SEND_STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// Whether anything was ever published ([`publish`]); until then
/// [`wait_sent`] has nothing to wait for and does not take [`SPLIT_SENDS`].
static EVER_PUBLISHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A submission is published ([`split_send`]): the sender sends it.
fn publish(handoff: Box<Handoff>) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        if let Err(e) = std::thread::Builder::new().name("victory-send".into()).spawn(sender) {
            fail(format_args!("no thread to send prepared submissions (VICTORY_SUBMIT_SPLIT): {e}"));
        }
        tracing::info!("submissions are sent by a thread of their own, the next one prepared meanwhile (VICTORY_SUBMIT_SPLIT)");
    });
    EVER_PUBLISHED.store(true, Ordering::Release);
    let mut sends = SPLIT_SENDS.lock().unwrap_or_else(|e| e.into_inner());
    sends.0.push_back(handoff);
    sends.1 += 1;
    drop(sends);
    SENDS_MOVED.notify_all();
}

/// Waits until [`sender`] has sent every submission published so far.
/// Called under the submission lock, as publishing is.
fn wait_sent() {
    if !EVER_PUBLISHED.load(Ordering::Acquire) {
        return;
    }
    let mut sends = SPLIT_SENDS.lock().unwrap_or_else(|e| e.into_inner());
    if sends.1 == sends.2 {
        return;
    }
    let waiting = std::time::Instant::now();
    let _waiting = crate::timeline::span("waiting for published submissions to be sent");
    while sends.1 != sends.2 {
        sends = SENDS_MOVED.wait(sends).unwrap_or_else(|e| e.into_inner());
    }
    SEND_STATS[3].fetch_add(waiting.elapsed().as_micros() as u64, Ordering::Relaxed);
}

/// The thread that sends published submissions ([`split_send`]), in order.
fn sender() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL};
    crate::cores::keep_on_fast_cores("victory-send");
    // SAFETY: this thread's own priority.
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
    // It does work the line of the title's submissions waits for.
    crate::queue::no_drain_here();
    let Some(host) = host() else {
        fail(format_args!("no host for the thread that sends prepared submissions (VICTORY_SUBMIT_SPLIT)"));
    };
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        loop {
            let handoff = {
                let mut sends = SPLIT_SENDS.lock().unwrap_or_else(|e| e.into_inner());
                loop {
                    if let Some(handoff) = sends.0.pop_front() {
                        break handoff;
                    }
                    sends = SENDS_MOVED.wait(sends).unwrap_or_else(|e| e.into_inner());
                }
            };
            host.send_published(*handoff);
            SPLIT_SENDS.lock().unwrap_or_else(|e| e.into_inner()).2 += 1;
            SENDS_MOVED.notify_all();
        }
    }));
    if ended.is_err() {
        // Nothing published would ever be sent, nor land.
        fail(format_args!("the thread that sends prepared submissions panicked (VICTORY_SUBMIT_SPLIT)"));
    }
}

/// As [`relay_wait`], for [`sender`], which does not hold the submission
/// lock: the wait alone, none of the lock holder's counts.
fn sender_wait(done: impl Fn(&Line) -> bool) {
    let mut line = line();
    if done(&line) {
        return;
    }
    let _waiting = crate::timeline::span("waiting for landings: lists in the air");
    while !done(&line) {
        line = LINE_LANDED.wait(line).unwrap_or_else(|e| e.into_inner());
    }
}
'''
rep(anchor, infra)

# --- 3. Sent gets the handoff ---
rep('''    /// Its bottom-of-pipe writes.
    writes: Vec<(usize, crate::queue::Written, usize)>,
}

/// A submission on the card that has not been waited for''', '''    /// Its bottom-of-pipe writes.
    writes: Vec<(usize, crate::queue::Written, usize)>,
    /// Published ([`split_send`]): the rest, for [`sender`], once it is in
    /// the line.
    handoff: Option<Box<Handoff>>,
}

/// A submission on the card that has not been waited for''')
rep('''                own,
                texture_back_ranges,
                writes,
            };
            working(was_working);
            return Some((submitted, sent));''', '''                own,
                texture_back_ranges,
                writes,
                handoff: None,
            };
            working(was_working);
            return Some((submitted, sent));''')

# --- 4. submit ---
rep("    fn submit<'a>(&'a self, runs: &[&HostList], parts: &[usize], late: bool) -> Option<(std::sync::MutexGuard<'a, u64>, Sent)> {",
    "    fn submit<'a>(&'a self, runs: &[&HostList], parts: &[usize], late: bool, publish: bool) -> Option<(std::sync::MutexGuard<'a, u64>, Sent)> {")
rep('''        let mut submitted = self.submitted.lock().unwrap_or_else(|e| e.into_inner());
        let was_working = working(true);
        submitting(1, runs.len());''', '''        let mut submitted = self.submitted.lock().unwrap_or_else(|e| e.into_inner());
        // What goes to the queue from here goes behind what was published
        // (`VICTORY_SUBMIT_SPLIT`; unset: nothing ever is, and this returns
        // at once).
        if !publish {
            wait_sent();
        }
        let was_working = working(true);
        submitting(1, runs.len());''')
rep("        if flown && self.card_results_low() {\n            let settling = std::time::Instant::now();\n            self.settle(&mut submitted, WHY_MOST);",
    "        // (Published: the thread that sends it waits, for the flights it sent.)\n        if flown && !publish && self.card_results_low() {\n            let settling = std::time::Instant::now();\n            self.settle(&mut submitted, WHY_MOST);")
rep("        let card = self.card_before(&declared, &picked, flown, *submitted + 1);\n",
    '''        // Published: what goes up is taken here, before the next
        // submission's steps and refreshes write the CPU sides ([`send`]);
        // the list that sends it is recorded by the thread that sends.
        let (card, take) = if publish {
            (None, self.card_take(&declared, &picked, Some(&mut *QUEUE_ORDER.lock().unwrap_or_else(|e| e.into_inner()))))
        } else {
            (self.card_before(&declared, &picked, flown, *submitted + 1), None)
        };
''')
rep('''        stage.next("submit: waiting for the heaps' records");
        let heaps_began = std::time::Instant::now();
        drop(heaps_synced);''', '''        if publish {
            // The view copies this thread staged land now: their sources are
            // in its own ring.
            crate::descriptor::host::flush_staged_copies();
            // Its fence value now, under the lock: what is sent later, by
            // any thread, signals a higher one.
            *submitted += 1;
            let back = crate::picked::with(declared, &picked.written);
            let mut texture_back_ranges = Vec::new();
            for list in runs {
                texture_back_ranges.extend(list.deferred().texture_backs.iter().map(crate::texback::Back::range));
            }
            let writes = runs.iter().flat_map(|l| l.deferred().writes.clone()).collect();
            SUBMISSION_US[0].fetch_add(started.elapsed().saturating_sub(settled).as_micros() as u64, Ordering::Relaxed);
            submitting(0, 0);
            #[cfg(feature = "diagnostics")]
            crate::copystat::submission_ends(lock);
            let handoff = Handoff {
                number: this_submission,
                fence: *submitted,
                lists,
                firsts,
                parts,
                take,
                flown,
                heaps: heaps_synced,
                heaps_on,
            };
            let sent = Sent {
                number: this_submission,
                card: None,
                back,
                own,
                texture_back_ranges,
                writes,
                handoff: Some(Box::new(handoff)),
            };
            working(was_working);
            return Some((submitted, sent));
        }
        let _ = take;
        stage.next("submit: waiting for the heaps' records");
        let heaps_began = std::time::Instant::now();
        drop(heaps_synced);''')

# --- 5. callers ---
rep("        let _ = self.submit(runs, &[], false);", "        let _ = self.submit(runs, &[], false, false);")
rep("        let _ = self.submit(&[list], &[], false);", "        let _ = self.submit(&[list], &[], false, false);")
rep("        let Some((submitted, sent)) = self.submit(&[list], &[], true) else {", "        let Some((submitted, sent)) = self.submit(&[list], &[], true, false) else {")
rep("host.submit(&[&a], &[], true)", "host.submit(&[&a], &[], true, false)")
rep("host.submit(&[&b], &[], true)", "host.submit(&[&b], &[], true, false)")
rep('''            self.submit(&runs, parts, true)
        };
        let Some((mut submitted, sent)) = sent else {
            // (Not reached: a submission sent ahead always comes back.)
            crate::list::recycle(lists, &order);
            return;
        };
        let told''', '''            self.submit(&runs, parts, true, split_send())
        };
        let Some((mut submitted, mut sent)) = sent else {
            // (Not reached: a submission sent ahead always comes back.)
            crate::list::recycle(lists, &order);
            return;
        };
        let handoff = sent.handoff.take();
        let told''')
rep('''            *flying >= late_most()
        };
        LATE_STATS[0].fetch_add(1, Ordering::Relaxed);
        RELAY_MOVED.notify_one();
        if told && !late_writes() {''', '''            *flying >= late_most()
        };
        // Published: in the air from here on; the sender sends it.
        if let Some(handoff) = handoff {
            publish(handoff);
        }
        LATE_STATS[0].fetch_add(1, Ordering::Relaxed);
        RELAY_MOVED.notify_one();
        if told && !late_writes() {''')

# --- 6. send_published, before send_late ---
rep("    fn send_late(&self, lists: Vec<crate::list::Detached>, order: Vec<usize>, parts: &[usize]) {\n",
'''    /// [`sender`]: the rest of [`Host::submit`] for a published submission
    /// ([`split_send`]), without the submission lock.
    fn send_published(&self, mut h: Handoff) {
        let began = std::time::Instant::now();
        // The compare's results start from the beginning only when no plan
        // is out: until every flight ahead of this one has landed (each has
        // been sent by now, by this thread or under the lock before it was
        // published), so the wait ends.
        if h.flown && self.card_results_low() {
            let waiting = std::time::Instant::now();
            sender_wait(|line| !line.settling && !line.line.iter().any(|l| matches!(l, Late::Run(f) if f.fence < h.fence)));
            SEND_STATS[2].fetch_add(waiting.elapsed().as_micros() as u64, Ordering::Relaxed);
        }
        let card = h.take.take().and_then(|take| self.card_record(take, None, h.flown, h.fence));
        if let Some(check) = card.as_ref().and_then(|c| c.check.clone()) {
            h.lists.push(Some(check));
        }
        // The plan goes with its flight before the card can reach it.
        if let Some(card) = card {
            let mut line = line();
            match line.line.iter_mut().find_map(|l| match l {
                Late::Run(f) if f.number == h.number => Some(f),
                _ => None,
            }) {
                Some(flight) => flight.card = Some(card),
                None => fail(format_args!("a published submission is not in the line (VICTORY_SUBMIT_SPLIT)")),
            }
        }
        let heaps_began = std::time::Instant::now();
        drop(h.heaps);
        crate::port_journal::heaps_waited(heaps_began.elapsed().as_nanos() as u64, h.heaps_on);
        // The slots that waited for a texture's host copy, before the
        // lists that may read them run.
        crate::descriptor::make_waiting();
        let cuts: Vec<usize> = h.parts.iter().filter_map(|&n| h.firsts.get(n).copied()).collect();
        let cuts = if one_send() { Vec::new() } else { cuts };
        // SAFETY: closed lists; the fence is ours, and its value was given
        // under the submission lock, in the order of this thread's sends.
        let signalled = unsafe {
            let mut from = 0;
            for to in cuts.into_iter().chain([h.lists.len()]) {
                self.queue.ExecuteCommandLists(&h.lists[from..to]);
                SENDS.fetch_add(1, Ordering::Relaxed);
                from = to;
            }
            self.queue.Signal(&self.fence, h.fence)
        };
        awake::sent(&self.device);
        self.card_sent();
        if let Err(e) = signalled {
            fail(format_args!("a submission sent ahead could not be followed by a signal ({e})"));
        }
        SEND_STATS[0].fetch_add(1, Ordering::Relaxed);
        SEND_STATS[1].fetch_add(began.elapsed().as_micros() as u64, Ordering::Relaxed);
    }

    fn send_late(&self, lists: Vec<crate::list::Detached>, order: Vec<usize>, parts: &[usize]) {
''')

# --- 7. frame line ---
rep('''fn late_line(frames: f64) {
    if !late() {
        return;
    }
''', '''fn late_line(frames: f64) {
    if !late() {
        return;
    }
    let sends: Vec<f64> = SEND_STATS.iter().map(|s| s.swap(0, Ordering::Relaxed) as f64 / frames).collect();
    if sends[0] > 0.0 || EVER_PUBLISHED.load(Ordering::Relaxed) {
        tracing::info!(
            "the thread that sends prepared submissions, per frame (VICTORY_SUBMIT_SPLIT): {:.1} sent, it worked {:.1} ms, \\
             {:.1} of them waiting for landings; other submissions waited {:.1} ms for it",
            sends[0],
            sends[1] / 1000.0,
            sends[2] / 1000.0,
            sends[3] / 1000.0
        );
    }
''')

# --- 8. no copy queue ---
rep('''            Some(Err(e)) => {
                tracing::warn!(error = %e, "no copy queue: what shaders wrote to the card's memory is fetched on the drawing queue");
                (self.make_prelude()?, None)''', '''            Some(Err(e)) => {
                tracing::warn!(error = %e, "no copy queue: what shaders wrote to the card's memory is fetched on the drawing queue");
                NO_COPY_QUEUE.store(true, Ordering::Release);
                if EVER_PUBLISHED.load(Ordering::Acquire) {
                    fail(format_args!("the relay has no copy queue, and submissions were published (VICTORY_SUBMIT_SPLIT)"));
                }
                (self.make_prelude()?, None)''')
open(P, 'w', encoding='utf-8', newline='').write(s)
print('patched host.rs')

Q = r'@WORK@\victory-fork-privado-AMD-BR-main\crates\victory-gpu\src\host\stamps.rs'
t = open(Q, encoding='utf-8').read()
old = "            let mut submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());\n            *submitted += 1;\n"
assert t.count(old) == 1
t = t.replace(old, "            let mut submitted = host.submitted.lock().unwrap_or_else(|e| e.into_inner());\n            super::wait_sent();\n            *submitted += 1;\n")
open(Q, 'w', encoding='utf-8', newline='').write(t)
print('patched stamps.rs')
