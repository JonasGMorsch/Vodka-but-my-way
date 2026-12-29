use super::super::rays::own_buffer;
use super::super::testgpu::Gpu;
use super::*;

/// Numbers in a buffer that lists copy from place to place: what is in the last says in which order they ran.
struct Bench {
    gpu: Gpu,
    s: Arc<Submission>,
    places: ID3D12Resource,
}

impl Bench {
    fn new() -> Option<Bench> {
        let gpu = Gpu::get()?;
        let s = Arc::new(Submission::new(&gpu.device, gpu.queue.clone(), Mapper::new(&gpu.device).unwrap()).unwrap());
        let places = own_buffer(&gpu.device, 1024).unwrap();
        Some(Bench { gpu, s, places })
    }

    fn put(&self, numbers: &[u32]) {
        self.gpu.write_buffer(&self.places, 0, &numbers.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>());
    }

    fn has(&self, n: usize) -> Vec<u32> {
        self.gpu.read_buffer(&self.places, 0, 4 * n as u64).chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect()
    }

    /// A closed list that copies the number at `from` to `to`.
    fn copy(&self, compute: bool, from: u64, to: u64) -> Order {
        let o = self.s.open(compute).unwrap();
        let all = [D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC_ALL,
            SyncAfter: D3D12_BARRIER_SYNC_ALL,
            AccessBefore: D3D12_BARRIER_ACCESS_COMMON,
            AccessAfter: D3D12_BARRIER_ACCESS_COMMON,
        }];
        let group = [D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_GLOBAL,
            NumBarriers: 1,
            Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: all.as_ptr() },
        }];
        // SAFETY: a fresh list of ours; a buffer that lives as long as the test. (By way of a third place: a buffer is not copied onto itself.)
        unsafe {
            let between = own_buffer(&self.gpu.device, 256).unwrap();
            o.list.Barrier(&group);
            o.list.CopyBufferRegion(&between, 0, &self.places, 4 * from, 4);
            o.list.Barrier(&group);
            o.list.CopyBufferRegion(&self.places, 4 * to, &between, 0, 4);
            o.list.Barrier(&group);
            o.list.Close().unwrap();
            // (It goes when the process does.)
            std::mem::forget(between);
        }
        Order::Run(o)
    }

    /// Until `f` says so, with what the thread that follows the queues does.
    fn until(&self, what: &str, f: impl Fn() -> bool) {
        let began = Instant::now();
        while !f() {
            assert!(began.elapsed() < Duration::from_secs(5), "{what}");
            self.s.land();
            std::thread::sleep(Duration::from_micros(200));
        }
    }

    fn quiet(&self) {
        let said = self.gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }
}

#[test]
fn lists_the_card_is_through_with_are_begun_anew_ahead() {
    let Some(b) = Bench::new() else { return };
    b.put(&[5, 0, 0]);
    let done = Arc::new(Word::default());
    let pairs = |what: &[Mutex<Vec<usize>>; 2]| what.each_ref().map(|p| lock(p).len());
    // Two for graphics and one for dispatches, one after the other.
    let round = |value: u64| {
        b.s.go(0, vec![b.copy(false, 0, 1), b.copy(false, 1, 2)]);
        b.s.signal(0, &done, value);
        b.until("the batch", || done.now() == value);
        b.s.go(1, vec![b.copy(true, 2, 0)]);
        b.s.signal(1, &done, value + 1);
        b.until("the dispatches' batch", || done.now() == value + 1);
    };
    round(1);
    assert_eq!((pairs(&b.s.free), pairs(&b.s.ready)), ([2, 1], [0, 0]));
    // Nobody made them ready: whoever wants one begins it.
    round(3);
    assert_eq!((lock(&b.s.pairs).len(), b.s.counts.unready.load(Relaxed)), (3, 3));
    // The thread that does it, from now on (it ends with the process).
    let s = b.s.clone();
    std::thread::spawn(move || s.make_ready());
    b.until("they are ready", || pairs(&b.s.ready) == [2, 1]);
    round(5);
    b.until("they are ready again", || pairs(&b.s.ready) == [2, 1] && pairs(&b.s.free) == [0, 0]);
    round(7);
    assert_eq!((lock(&b.s.pairs).len(), b.s.counts.unready.load(Relaxed)), (3, 3), "none was made, none begun by who wanted it");
    assert_eq!(b.has(3), [5; 3]);
    b.quiet();
}

#[test]
fn what_runs_beside_the_graphics_queue_waits_for_it_and_only_who_wants_it_waits_back() {
    let Some(b) = Bench::new() else { return };
    let of = |order: Order, beside: bool, rays: bool| match order {
        Order::Run(o) => Order::Run(Open { beside, rays, ..o }),
        _ => unreachable!(),
    };
    let done = Arc::new(Word::default());
    for round in 1..=50u32 {
        b.put(&[round, 0, 0, 0, 0]);
        // 0 -> 1, beside that 1 -> 2 and 2 -> 3, and 3 -> 4 with rays.
        let list = vec![
            b.copy(false, 0, 1),
            of(b.copy(true, 1, 2), true, false),
            of(b.copy(true, 2, 3), true, false),
            of(b.copy(false, 3, 4), false, true),
        ];
        b.s.go(0, list);
        b.s.signal(0, &done, round.into());
        b.until("the batch", || done.now() == u64::from(round));
        assert_eq!(b.has(5), [round; 5]);
    }
    let waited = lock(&b.s.cards[0].going).beside;
    assert_eq!(waited, [100, 100], "two lists beside in each round, all waited for");
    // Nobody wants what the last one made: the batch's end waits for it.
    b.put(&[77, 0]);
    b.s.go(0, vec![of(b.copy(true, 0, 1), true, false)]);
    assert_eq!(lock(&b.s.cards[0].going).beside, [101, 100]);
    b.s.signal(0, &done, 51);
    b.until("the last batch", || done.now() == 51);
    assert_eq!(b.has(2), [77; 2]);
    b.until("all pairs back", || lock(&b.s.pairs).iter().all(|p| !p.begun));
    b.quiet();
}

/// The end of a batch does not hold the graphics queue up for what is built beside it; but nobody is told that the batch is through before that is.
#[test]
fn a_batch_ends_when_what_ran_beside_it_is_through_and_the_queue_goes_on() {
    let Some(b) = Bench::new() else { return };
    let (first, second) = (Arc::new(Word::default()), Arc::new(Word::default()));
    b.put(&[7, 0, 8, 0]);
    // SAFETY: a fence of the test's, which the queue beside waits for in front of everything.
    let gate: ID3D12Fence = unsafe {
        let gate: ID3D12Fence = b.gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        b.s.cards[BESIDE].queue.Wait(&gate, 1).unwrap();
        gate
    };
    let Order::Run(o) = b.copy(true, 0, 1) else { unreachable!() };
    b.s.go(0, vec![Order::Run(Open { beside: true, ..o })]);
    b.s.signal(0, &first, 1);
    b.s.go(0, vec![b.copy(false, 2, 3)]);
    b.s.signal(0, &second, 1);
    b.until("the graphics queue goes on", || b.has(4)[3] == 8);
    b.s.land();
    assert_eq!((b.has(2), first.now(), second.now()), (vec![7, 0], 0, 0), "nothing is through");
    // SAFETY: as above.
    unsafe { gate.Signal(1) }.unwrap();
    b.until("both batches", || (first.now(), second.now()) == (1, 1));
    assert_eq!(b.has(4), [7, 7, 8, 8]);
    b.until("all pairs back", || lock(&b.s.pairs).iter().all(|p| !p.begun));
    b.quiet();
}

/// What needs nothing of the graphics queue runs beside it while that has not come so far; what needs something waits, also behind such a list.
#[test]
fn what_needs_nothing_of_the_graphics_queue_does_not_wait_for_it() {
    let Some(b) = Bench::new() else { return };
    let done = Arc::new(Word::default());
    b.put(&[7, 0, 8, 0, 0, 0]);
    // SAFETY: a fence of the test's, which the graphics queue waits for in front of everything.
    let gate: ID3D12Fence = unsafe {
        let gate: ID3D12Fence = b.gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
        b.s.cards[0].queue.Wait(&gate, 1).unwrap();
        gate
    };
    let of = |order: Order, early: bool| match order {
        Order::Run(o) => Order::Run(Open { beside: true, early, ..o }),
        _ => unreachable!(),
    };
    // 2 -> 4 on the graphics queue, which stands still; beside it 4 -> 5 behind it, and 0 -> 1 at once, though it comes later.
    b.s.go(0, vec![b.copy(false, 2, 4), of(b.copy(true, 4, 5), false), of(b.copy(true, 0, 1), true)]);
    b.s.signal(0, &done, 1);
    let beside = &b.s.cards[BESIDE];
    // SAFETY: a plain question.
    b.until("the early one", || unsafe { beside.done.GetCompletedValue() } == 1);
    std::thread::sleep(Duration::from_millis(20));
    b.s.land();
    // SAFETY: as above.
    assert_eq!((unsafe { beside.done.GetCompletedValue() }, done.now()), (1, 0), "the other one waits, and nobody is told of anything");
    // SAFETY: as above.
    unsafe { gate.Signal(1) }.unwrap();
    b.until("all of it", || done.now() == 1);
    assert_eq!(b.has(6), [7, 7, 8, 0, 8, 8]);
    b.quiet();
}

/// A frame's upscaling on its own queue: the next frame's lists go on beside it until the first with rays, a second batch, a word that is written or the next
/// upscaling; the frame's end comes behind it, and nobody is told that the frame is through before that is.
#[test]
fn the_next_frame_begins_beside_an_upscaling_and_waits_for_the_end_of_the_one_before() {
    let Some(b) = Bench::new() else { return };
    let of = |order: Order, upscales: bool, rays: bool| match order {
        Order::Run(o) => Order::Run(Open { upscales, rays, ..o }),
        _ => unreachable!(),
    };
    let value = |which: usize| unsafe { b.s.cards[which].done.GetCompletedValue() };
    // SAFETY: a fence of the test's, which the queue for upscalings waits for in front of each.
    let gate: ID3D12Fence = unsafe { b.gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.unwrap();
    let word = Box::leak(Box::new(0u64));
    for how in 0..4u64 {
        for turn in 1..=5u64 {
            let round = how * 5 + turn;
            let (first, second) = (Arc::new(Word::default()), Arc::new(Word::default()));
            let n = round as u32;
            b.put(&[n, 0, 0, 0, 0, 0, n + 100, 0]);
            // SAFETY: as above.
            unsafe { b.s.cards[SCALE].queue.Wait(&gate, round) }.unwrap();
            // 0 -> 1, upscaled 1 -> 2, and the frame's end 2 -> 3 in two calls of the engine's.
            b.s.go(0, vec![b.copy(false, 0, 1), of(b.copy(true, 1, 2), true, false), b.copy(false, 2, 3)]);
            b.s.sent(0);
            b.s.go(0, vec![b.copy(false, 3, 4)]);
            b.s.signal(0, &first, 1);
            let queue = b.s.shows_on(0).expect("the queue for ends");
            assert!(queue == b.s.cards[END].queue);
            b.s.shown();
            assert!(b.s.shows_on(0).is_none(), "the next frame's");
            // (The engine ends the frame's last batch behind its present.)
            b.s.signal(0, &Arc::default(), 1);
            // The next frame: 6 -> 7 beside it; then what waits, 4 -> 5.
            b.s.go(0, vec![b.copy(false, 6, 7)]);
            let behind = b.copy(false, 4, 5);
            match how {
                0 => b.s.go(0, vec![of(behind, false, true)]),
                1 => {
                    b.s.signal(0, &Arc::default(), 1);
                    b.s.go(0, vec![behind]);
                }
                2 => b.s.go(0, vec![Order::Write { address: std::ptr::from_ref(word) as u64, value: round }, behind]),
                _ => {
                    b.s.join();
                    b.s.go(0, vec![behind]);
                }
            }
            b.s.signal(0, &second, 1);
            // (Read by a queue of the test's own: the graphics queue waits.)
            let apart = Gpu { device: b.gpu.device.clone(), queue: unsafe { b.gpu.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()) }.unwrap() };
            let has = || -> Vec<u32> { apart.read_buffer(&b.places, 0, 32).chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect() };
            b.until("the next frame begins", || has()[7] == n + 100);
            std::thread::sleep(Duration::from_millis(3));
            b.s.land();
            assert_eq!((has()[1..6].to_vec(), first.now(), second.now()), (vec![n, 0, 0, 0, 0], 0, 0), "way {how}: nothing behind the upscaling");
            // SAFETY: as above.
            unsafe { gate.Signal(round) }.unwrap();
            b.until("both frames", || (first.now(), second.now()) == (1, 1));
            assert_eq!(has(), [n, n, n, n, n, n, n + 100, n + 100], "way {how}");
        }
    }
    assert_eq!(value(SCALE), 20);
    b.until("all pairs back", || lock(&b.s.pairs).iter().all(|p| !p.begun));
    // (The debug layer finds that queues share the buffer: they do, each its own numbers.)
    let said: Vec<_> = b.gpu.complaints().into_iter().filter(|c| !c.contains("on another Command Queue")).collect();
    assert_eq!(said, Vec::<String>::new());
}

/// It does wait for what the processor has not written yet, by the words the graphics queue waits for.
#[test]
fn what_needs_nothing_of_the_graphics_queue_waits_for_the_processor() {
    let Some(b) = Bench::new() else { return };
    let done = Arc::new(Word::default());
    let word = Box::new(AtomicU64::new(0));
    let address = word.as_ptr() as u64;
    let beside = &b.s.cards[BESIDE];
    // SAFETY: a plain question.
    let through = || unsafe { beside.done.GetCompletedValue() };
    for round in 1..=3u64 {
        b.put(&[round as u32, 0]);
        // (Seen to be written by the processor, as the engine's is from its first frame on.)
        b.s.told(address, round - 1);
        let Order::Run(o) = b.copy(true, 0, 1) else { unreachable!() };
        b.s.go(0, vec![Order::Wait { address, value: round }, Order::Run(Open { beside: true, early: true, ..o })]);
        b.s.signal(0, &done, round);
        std::thread::sleep(Duration::from_millis(10));
        b.s.land();
        assert_eq!((through(), done.now()), (round - 1, round - 1), "it is not there yet");
        word.store(round, Release);
        b.s.told(address, round);
        b.until("the list", || done.now() == round);
        assert_eq!(b.has(2), [round as u32; 2]);
    }
    assert_eq!(lock(&b.s.cards[0].going).words, [(address, 3)]);
    b.quiet();
}

#[test]
fn queues_wait_for_each_others_words_whichever_comes_first() {
    let Some(b) = Bench::new() else { return };
    let words = [AtomicU64::new(0), AtomicU64::new(0)];
    let at = [words[0].as_ptr() as u64, words[1].as_ptr() as u64];
    b.put(&[7, 0, 0, 0]);
    // The one that waits is given to its queue first; and the third for a word of the second's.
    b.s.go(2, vec![Order::Wait { address: at[1], value: 3 }, b.copy(true, 2, 3)]);
    b.s.sent(2);
    b.s.go(1, vec![Order::Wait { address: at[0], value: 3 }, b.copy(true, 1, 2), Order::Write { address: at[1], value: 3 }]);
    b.s.sent(1);
    // (Their batches end before what they wait for is given to anybody.)
    let done: [Arc<Word>; 3] = Default::default();
    b.s.signal(1, &done[1], 12);
    b.s.signal(2, &done[2], 13);
    std::thread::sleep(Duration::from_millis(20));
    b.s.land();
    assert_eq!(words[1].load(Relaxed), 0, "it ran before what it waits for");
    assert!(done.iter().all(|d| d.now() == 0), "a batch is through that has not begun");
    b.s.go(0, vec![b.copy(false, 0, 1), Order::Write { address: at[0], value: 3 }, Order::Note { address: at[0] + 4, value: 9 }]);
    b.s.signal(0, &done[0], 11);
    b.until("the queues are not through", || done.iter().map(|d| d.now()).eq([11, 12, 13]));
    assert_eq!(b.has(4), [7; 4]);
    assert_eq!(words.each_ref().map(|w| w.load(Relaxed)), [3 | 9 << 32, 3], "what the processor finds in memory");
    // (Two were waited for before anybody was seen to write them; nothing is left of that.)
    let s = &b.s.signals;
    assert_eq!([&s.waits, &s.writes, &s.strange, &s.fell, &s.gone].map(|c| c.load(Relaxed)), [2, 2, 2, 0, 0]);
    b.until("words are late for ever", || !s.any_late());
    // Everything of a batch goes out in as few calls as its waits and writes allow.
    let before = b.s.counts.calls[0].load(Relaxed);
    b.s.go(0, vec![b.copy(false, 0, 1), b.copy(false, 1, 2)]);
    b.s.go(0, vec![b.copy(false, 2, 3), Order::Write { address: at[0], value: 4 }, b.copy(false, 0, 1)]);
    b.s.sent(0);
    assert_eq!(b.s.counts.calls[0].load(Relaxed), before + 2);
    b.s.signal(0, &done[0], 12);
    b.until("the second batch", || done[0].now() == 12);
    assert_eq!(words[0].load(Relaxed), 4 , "the whole word is written");
    b.quiet();
}

#[test]
fn a_queue_waits_for_what_the_processor_writes() {
    for which in [0, 3] {
        for_the_processor(which);
    }
}

fn for_the_processor(which: usize) {
    let Some(b) = Bench::new() else { return };
    let words = [AtomicU64::new(0), AtomicU64::new(0)];
    let at = words.each_ref().map(|w| w.as_ptr() as u64);
    b.put(&[5, 0]);
    let done: Arc<Word> = Arc::default();
    let waits = |address: u64, value| {
        b.s.go(which, vec![Order::Wait { address, value }, b.copy(which != 0, 0, 1)]);
        b.s.signal(which, &done, value);
        std::thread::sleep(Duration::from_millis(20));
        b.s.land();
        assert_ne!(done.now(), value, "it did not wait");
    };
    // We are told of the first word.
    waits(at[0], 1);
    words[0].store(1, Release);
    b.s.told(at[0], 1);
    b.until("the word was told", || done.now() == 1);
    waits(at[0], 2);
    b.s.told(at[0], 2);
    b.until("the word was told again", || done.now() == 2);
    // Of the second nobody says anything: it is looked at.
    waits(at[1], 3);
    assert!(b.s.signals.any_late());
    words[1].store(4, Release);
    b.until("the word was looked at", || done.now() == 3);
    assert_eq!(b.has(2), [5, 5]);
    // One that was reached long ago holds nobody up.
    b.s.go(which, vec![Order::Wait { address: at[1], value: 4 }, b.copy(which != 0, 0, 1)]);
    b.s.signal(which, &done, 4);
    b.until("a word that was there", || done.now() == 4);
    b.quiet();
}

/// The engine's words lie in a heap of more than a gigabyte. (Asked what is at such an address, Windows walks to the heap's end: a frame took
/// 110 ms instead of 20, two for every word.)
#[test]
fn a_word_in_a_large_heap_is_looked_at_in_no_time() {
    use windows::Win32::System::Memory::*;
    const BYTES: usize = 256 << 20;
    let Some(b) = Bench::new() else { return };
    // SAFETY: memory of our own, given back below; a word in it.
    let word = unsafe {
        let heap = VirtualAlloc(None, BYTES, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        assert!(!heap.is_null());
        for page in (0..BYTES).step_by(4096) {
            heap.cast::<u8>().add(page).write(1);
        }
        heap.cast::<u64>().write(0);
        AtomicU64::from_ptr(heap.cast())
    };
    let done: Arc<Word> = Arc::default();
    b.put(&[4, 0]);
    // For one that waits, and for one that the card wrote.
    b.s.go(0, vec![Order::Wait { address: word.as_ptr() as u64, value: 1 }, b.copy(false, 0, 1)]);
    b.s.signal(0, &done, 1);
    let best = |f: &dyn Fn()| {
        let took = |_| {
            let began = Instant::now();
            f();
            began.elapsed()
        };
        (0..20).map(took).min().unwrap()
    };
    let looks = best(&|| _ = b.s.land());
    assert!(looks < Duration::from_micros(150), "{looks:?} for a look at a word");
    word.store(1, Release);
    b.until("the word was looked at", || done.now() == 1);
    b.s.go(0, vec![Order::Write { address: word.as_ptr() as u64, value: 2 }]);
    b.s.signal(0, &done, 2);
    b.until("a batch that writes", || done.now() == 2);
    assert_eq!(word.load(Relaxed), 2);
    b.quiet();
    // SAFETY: nobody looks there any more.
    unsafe { VirtualFree(word.as_ptr().cast(), 0, MEM_RELEASE).unwrap() };
}

#[test]
fn lists_are_used_again_when_their_batch_is_through() {
    let Some(b) = Bench::new() else { return };
    let done: Arc<Word> = Arc::default();
    b.put(&[1, 2, 3]);
    for round in 1..=4 {
        b.s.go(0, (0..3).map(|_| b.copy(false, 0, 1)).collect());
        b.s.signal(0, &done, round);
        b.until("a round", || done.now() == round);
    }
    assert_eq!(lock(&b.s.pairs).len(), 3, "the lists of the first round do for all");
    // A list for dispatches does not go to the queue for graphics; one that is not to run is free again at once.
    b.s.go(0, vec![b.copy(true, 0, 1)]);
    b.s.forgotten(vec![b.copy(false, 0, 1), Order::Write { address: 0, value: 1 }]);
    b.s.waste(match b.copy(false, 0, 1) {
        Order::Run(o) => o,
        _ => unreachable!(),
    });
    // And one for a list of the engine's that is none of ours.
    let nobody = 5usize;
    match b.copy(false, 0, 1) {
        Order::Run(o) => b.s.send(o, std::ptr::from_ref(&nobody) as usize),
        _ => unreachable!(),
    }
    let c = &b.s.counts;
    assert_eq!([&c.wrong, &c.stale, &c.nowhere].map(|c| c.load(Relaxed)), [1, 1, 1]);
    assert_eq!(b.s.free.each_ref().map(|f| lock(f).len()), [3, 1]);
    assert!(b.s.line().contains("12+0+0+0+0+0+0+0 run in 4+0+0+0+0+0+0+0 calls"), "{}", b.s.line());
    b.quiet();
}

#[test]
fn who_sleeps_on_a_word_is_woken() {
    let waits = || super::WAITS.iter().map(|n| n.load(Relaxed)).collect::<Vec<_>>();
    let word: Arc<Word> = Arc::default();
    // (It counts in 56 bits: this is one before the count begins anew.)
    word.reached((1 << 56) - 1);
    let before = waits();
    word.wait((1 << 56) - 3);
    let sleeper = {
        let word = word.clone();
        std::thread::spawn(move || {
            let began = Instant::now();
            word.wait(1);
            began.elapsed()
        })
    };
    // (Not so long that it looks by itself.)
    std::thread::sleep(Duration::from_millis(10));
    word.reached(1 << 56);
    std::thread::sleep(Duration::from_millis(5));
    word.reached(1 << 56 | 1);
    let slept = sleeper.join().unwrap();
    assert!((Duration::from_millis(10)..Duration::from_millis(1000)).contains(&slept), "{slept:?}");
    let new: Vec<_> = waits().iter().zip(before).map(|(a, b)| a - b).collect();
    assert_eq!((new[0], new[1], new[2] + new[3]), (1, 0, 1), "{new:?}");
}

/// What lists use may go when none is begun that the card is not through with, and none is begun meanwhile.
#[test]
fn nothing_is_recorded_or_runs_while_something_goes() {
    let Some(b) = Bench::new() else { return };
    let still = |f: &mut dyn FnMut()| {
        let (began, mut ran) = (Instant::now(), 0);
        let how = b.s.still(&mut || {
            ran += 1;
            f();
        });
        assert_eq!(ran, usize::from(how.is_ok()));
        (how, began.elapsed())
    };
    b.put(&[7, 0]);
    assert_eq!(still(&mut || {}).0, Ok(()));
    // Not sent yet: another thread may be about to, but nobody waits for that for long.
    let list = b.copy(false, 0, 1);
    let (how, took) = still(&mut || {});
    assert!(how == Err([1, 0]) && (UNSENT..THROUGH / 2).contains(&took), "{how:?} {took:?}");
    // Sent, and behind a word that somebody writes in a while.
    let word = Box::leak(Box::new(AtomicU64::new(0)));
    let done: Arc<Word> = Arc::default();
    b.s.go(0, vec![Order::Wait { address: word.as_ptr() as u64, value: 1 }, list]);
    b.s.signal(0, &done, 1);
    let s = b.s.clone();
    let writer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        word.store(1, Relaxed);
        s.told(word.as_ptr() as u64, 1);
        // (What the thread that follows the queues does.)
        while done.now() == 0 {
            s.land();
        }
    });
    // Who wants to begin one meanwhile has to wait.
    let (s, asks, has) = (b.s.clone(), Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let theirs = (asks.clone(), has.clone());
    let mut other = None;
    let (how, took) = still(&mut || {
        let (s, (asks, has)) = (s.clone(), theirs.clone());
        other = Some(std::thread::spawn(move || {
            asks.store(1, Release);
            let open = s.open(false).unwrap();
            has.store(1, Release);
            open
        }));
        while theirs.0.load(Acquire) == 0 {
            std::thread::yield_now();
        }
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(theirs.1.load(Acquire), 0, "a list was begun");
    });
    assert!(how == Ok(()) && took >= Duration::from_millis(40), "it was not through: {how:?} {took:?}");
    writer.join().unwrap();
    assert_eq!(b.has(2), [7, 7]);
    let open = other.expect("it ran").join().unwrap();
    assert_eq!((asks.load(Acquire), has.load(Acquire)), (1, 1));
    // That one counts from now on, until it is clear that it will not run.
    assert_eq!(still(&mut || {}).0, Err([1, 0]));
    b.s.waste(open);
    assert_eq!(still(&mut || {}).0, Ok(()));
    b.quiet();
}

/// Something a list may have in it goes when the card is through with all that were begun before that was taken away.
#[test]
fn it_is_known_when_all_lists_of_a_time_are_through() {
    let Some(b) = Bench::new() else { return };
    b.put(&[7, 0]);
    let early = Instant::now();
    let list = b.copy(false, 0, 1);
    let then = Instant::now();
    assert!(b.s.through(early) && !b.s.through(then));
    let done: Arc<Word> = Arc::default();
    b.s.go(0, vec![list]);
    b.s.signal(0, &done, 1);
    while done.now() == 0 {
        b.s.land();
    }
    assert!(b.s.through(then) && b.has(2) == [7, 7]);
    // Another in the same memory is another.
    let open = b.s.open(false).unwrap();
    assert!(open.number == 0 && b.s.through(then) && !b.s.through(Instant::now()));
    b.s.waste(open);
    assert!(b.s.through(Instant::now()));
    b.quiet();
}

/// With the thread that follows them.
#[test]
fn a_thread_follows_the_queues() {
    let Some(b) = Bench::new() else { return };
    let s = b.s.clone();
    // (It goes on until the test's process ends.)
    std::thread::spawn(move || s.work());
    let word = Box::leak(Box::new(AtomicU64::new(0)));
    let done: Arc<Word> = Arc::default();
    b.put(&[8, 0]);
    let began = Instant::now();
    for n in 1..=200u64 {
        b.s.go(1, vec![b.copy(true, 0, 1), Order::Write { address: word.as_ptr() as u64, value: n }]);
        b.s.signal(1, &done, n);
        while done.now() < n {
            assert!(began.elapsed() < Duration::from_secs(10), "batch {n}");
            std::hint::spin_loop();
        }
        assert_eq!(word.load(Relaxed), n, "a batch is through before a word it wrote is in memory");
    }
    println!("{:.0} us for a batch there and back", began.elapsed().as_micros() as f64 / 200.0);
    b.quiet();
}

/// Shadow maps are held back until the lighting comes: the list that finishes the surfaces overtakes them, they run while the lighting still does, and what is
/// behind both waits for both. The word of the batch they were in is told when they are through.
#[test]
fn shadow_maps_run_beside_the_lighting_that_needs_none() {
    let Some(b) = Bench::new() else { return };
    let of = |order: Order, part: Part| match order {
        Order::Run(o) => Order::Run(Open { part, beside: part == Part::Light, ..o }),
        _ => unreachable!(),
    };
    // SAFETY: a fence of the test's, which the queue beside waits for in front of the lighting.
    let gate: ID3D12Fence = unsafe { b.gpu.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.unwrap();
    let apart = Gpu { device: b.gpu.device.clone(), queue: unsafe { b.gpu.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()) }.unwrap() };
    let has = || -> Vec<u32> { apart.read_buffer(&b.places, 0, 32).chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect() };
    for round in 1..=8u32 {
        let (first, second) = (Arc::new(Word::default()), Arc::new(Word::default()));
        b.put(&[round, 0, 0, 0, 0, 0, 0, 0]);
        // SAFETY: as above.
        unsafe { b.s.cards[BESIDE].queue.Wait(&gate, u64::from(round)) }.unwrap();
        // The shadow maps copy what the surfaces' list brings, so they find it only if that went first: 1 -> 2, held 2 -> 3, surfaces 0 -> 1.
        b.s.go(0, vec![of(b.copy(false, 1, 2), Part::Shadows)]);
        b.s.go(0, vec![of(b.copy(false, 2, 3), Part::Held), of(b.copy(false, 0, 1), Part::Surfaces)]);
        b.s.sent(0);
        b.s.signal(0, &first, 1);
        assert_eq!(first.now(), 0);
        // The lighting in two lists, 1 -> 4 -> 5; and what is behind all of it, 5 -> 6 and 3 -> 7.
        b.s.go(0, vec![of(b.copy(true, 1, 4), Part::Light)]);
        b.s.go(0, vec![of(b.copy(true, 4, 5), Part::Light), b.copy(false, 5, 6), b.copy(false, 3, 7)]);
        b.s.sent(0);
        b.s.signal(0, &second, 1);
        b.until("the shadow maps", || has()[3] == round);
        std::thread::sleep(Duration::from_millis(3));
        b.s.land();
        assert_eq!((has(), second.now()), (vec![round, round, round, round, 0, 0, 0, 0], 0), "nothing of the lighting or behind it");
        // SAFETY: as above.
        unsafe { gate.Signal(u64::from(round)) }.unwrap();
        b.until("all of it", || (first.now(), second.now()) == (1, 1));
        assert_eq!(has(), [round; 8]);
    }
    b.until("all pairs back", || lock(&b.s.pairs).iter().all(|p| !p.begun));
    // (See above: each queue has numbers of its own.)
    let said: Vec<_> = b.gpu.complaints().into_iter().filter(|c| !c.contains("on another Command Queue")).collect();
    assert_eq!(said, Vec::<String>::new());
}

/// Shadow maps nothing known comes behind go in the engine's order: in front of a list nobody knows, of a word that is written, of a present; and by themselves
/// when nothing comes at all.
#[test]
fn shadow_maps_are_not_held_back_for_what_is_not_known() {
    let Some(b) = Bench::new() else { return };
    let shadows = |order: Order| match order {
        Order::Run(o) => Order::Run(Open { part: Part::Shadows, ..o }),
        _ => unreachable!(),
    };
    let word = Box::leak(Box::new(0u64));
    for how in 0..5u32 {
        let done = Arc::new(Word::default());
        let n = how + 1;
        b.put(&[n, 0, 0]);
        // 0 -> 1, and behind it 1 -> 2.
        b.s.go(0, vec![shadows(b.copy(false, 0, 1))]);
        b.s.sent(0);
        assert_eq!(lock(&b.s.cards[0].going).kept.len(), 1);
        match how {
            0 => b.s.go(0, vec![b.copy(false, 1, 2)]),
            1 => b.s.go(0, vec![Order::Write { address: std::ptr::from_ref(word) as u64, value: 1 }, b.copy(false, 1, 2)]),
            2 => {
                assert!(b.s.shows_on(0).is_none());
                b.s.go(0, vec![b.copy(false, 1, 2)]);
            }
            3 => {
                b.s.join();
                b.s.go(0, vec![b.copy(false, 1, 2)]);
            }
            _ => {
                b.s.signal(0, &done, 1);
                b.s.overdue();
                assert_eq!(lock(&b.s.cards[0].going).kept.len(), 2, "not yet");
                std::thread::sleep(HOLD);
                b.s.overdue();
            }
        }
        assert!(lock(&b.s.cards[0].going).kept.is_empty() && !b.s.holds.load(Acquire), "way {how}");
        if how != 4 {
            b.s.signal(0, &done, 1);
        }
        b.until("all of it", || done.now() == 1);
        assert_eq!(b.has(3), if how == 4 { [n, n, 0] } else { [n; 3] }, "way {how}");
    }
    b.quiet();
}
