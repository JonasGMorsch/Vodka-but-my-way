//! Our lists on the card's queues, in the engine's order (`docs/PC_RENDER.md`, "Submission").
//!
//! The engine takes lists, closes them, publishes them in batches, and a thread of its own gives those to its queues. It still does, but the
//! lists and queues it has are ours ([`super::objects`]). A list of the engine's is no more than an order: which lists of ours run, which
//! word it waits for, which it writes behind that ([`Order`]). Its five queues are five of the card's, and each gets that order as it is.
//! (With one of the card's for the four that only have dispatches a frame took as long; and what waits there for a word that is written later
//! has to be held back here, for a queue that waits does nothing else.)
//!
//! **Words.** The engine's queues wait for each other with words in memory whose values only rise. On the card each is a fence
//! ([`Signals`]): the write is a signal, the wait a wait, and either may come first. The memory follows when the card has come that far,
//! which a thread sees to ([`Submission::work`]): the engine's processor looks at some, and at the words of the batches.
//!
//! A list and its memory are used again when the card is through with their batch. What was used last is used next, so that few are in use. To begin
//! them anew takes the driver up to half a millisecond after a long list, so a thread of its own does it ahead ([`Submission::make_ready`]).
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentThread, INFINITE, SetEvent, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_HIGHEST, WaitForSingleObject, WaitOnAddress,
    WakeByAddressAll,
};
use windows::core::Interface;

use super::clock;
use super::files::word;
use super::labels;
use super::live::Live;
use super::mapper::Mapper;
use super::objects;
use super::order::Part;
use super::recorder::{Lists, Open};
use super::slow::{self, On};
use crate::d3d::err;

/// The engine's queues: the one for graphics, four for dispatches alone.
pub(crate) const ENGINES: usize = 5;
/// With the one beside them ([`Submission::aside`]), which the engine knows nothing of: a queue of its that waits holds up nothing of ours.
const QUEUES: usize = ENGINES + 3;
const BESIDE: usize = ENGINES;
/// With `LARP_PC_UPSCALE_BESIDE=1` a frame's upscaling runs on a queue for dispatches of its own, what is behind it in the frame (and the present) on a second
/// queue that draws, and the engine's graphics queue goes on with the next frame meanwhile, as far as its first rays: the upscaling keeps the card's units
/// busy and hardly anything else, the first draws of a frame everything but those. (Off the game 2 ms of draws beside it cost nothing, the way from queue to
/// queue 0.5 ms: `what_an_upscaling_takes_beside_drawing`.)
const SCALE: usize = ENGINES + 1;
const END: usize = ENGINES + 2;
/// How often words are looked at that no signal of a batch tells of (milliseconds).
const LOOK: u32 = 1;

/// How long [`Submission::still`] waits for the card, and for lists that are not sent yet: another thread may be about to.
const THROUGH: Duration = Duration::from_millis(500);
/// How long shadow maps are held back for the lighting that may run beside them ([`super::order`]). The engine gives it 1.5 ms after them, and both 20 ms before
/// the card comes to them.
const HOLD: Duration = Duration::from_millis(4);
const UNSENT: Duration = Duration::from_millis(20);

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One thing the engine's list has its queue do.
pub(crate) enum Order {
    /// Run a list of ours.
    Run(Open),
    /// Go on when the word there is at least so much.
    Wait { address: u64, value: u64 },
    /// Write it when all before is done. Others may wait for it.
    Write { address: u64, value: u64 },
    /// The same for a word nobody waits for: it may be late.
    Note { address: u64, value: u32 },
}

/// The most a thread sleeps on a word before it looks again by itself (milliseconds): should nobody wake it, that costs a moment and not the game.
const ASLEEP: u32 = 25;

/// How the engine's threads waited for words of ours: over at once, soon, by our call, by the time ([`ASLEEP`]); how long they slept in all.
static WAITS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static SLEPT: AtomicU64 = AtomicU64::new(0);

/// A word of ours that the engine's processor looks at: how far a queue is.
#[repr(C, align(64))]
#[derive(Default)]
pub(crate) struct Word {
    value: AtomicU64,
    /// Events that somebody wants to be set, and from what value on.
    events: Mutex<Vec<(u64, usize)>>,
}

impl Word {
    pub(crate) fn address(&self) -> u64 {
        self.value.as_ptr() as u64
    }

    pub(crate) fn now(&self) -> u64 {
        self.value.load(Acquire)
    }

    pub(crate) fn reached(&self, value: u64) {
        self.value.store(value, Release);
        // Threads sleep on the word until it changes ([`Word::wait`]): Windows tells them, not the store.
        // SAFETY: an address is all this is: nothing is read there.
        unsafe { WakeByAddressAll(self.value.as_ptr().cast()) };
        lock(&self.events).retain(|&(from, event)| from > value || !set(event));
    }

    /// The calling thread sleeps until the word is at least `value`, compared as the engine does it: 56 bits, which may begin anew.
    pub(crate) fn wait(&self, value: u64) {
        let there = |now: u64| now.wrapping_sub(value) & 1 << 55 == 0;
        let over = |how: usize| {
            WAITS[how].fetch_add(1, Relaxed);
        };
        if there(self.now()) {
            return over(0);
        }
        // (Going to sleep and being woken takes longer than what is left of many of these waits.)
        for _ in 0..64 {
            std::hint::spin_loop();
            if there(self.now()) {
                return over(1);
            }
        }
        let since = Instant::now();
        let mut late = false;
        loop {
            let now = self.now();
            if there(now) {
                break;
            }
            // SAFETY: the word, and what it was, for as long as the call takes. (It comes back at once if that is not what is there any more.)
            late = unsafe { WaitOnAddress(self.value.as_ptr().cast(), (&raw const now).cast(), 8, Some(ASLEEP)) }.is_err();
        }
        SLEPT.fetch_add(since.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Card, since.elapsed());
        slow::span(since, "sleeps for the card", String::new);
        if let Some(clock) = clock::running() {
            clock.slept(self.address(), value, since);
        }
        over(if late { 3 } else { 2 });
    }

    /// `event` is set as soon as the word is at least `value`.
    pub(crate) fn tell(&self, value: u64, event: usize) {
        let mut events = lock(&self.events);
        // (Under the lock: what is reached meanwhile finds it there.)
        if self.now() >= value {
            set(event);
        } else {
            events.push((value, event));
        }
    }
}

/// Sets an event of the engine's. `true`: it is done with.
fn set(event: usize) -> bool {
    // SAFETY: an event the engine gave us for this.
    let _ = unsafe { SetEvent(HANDLE(event as *mut _)) };
    true
}

/// A list and the memory its commands are in.
struct Pair {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList7,
    kind: usize,
    /// It is begun, and the card is not through with it; and whether it was sent to a queue.
    begun: bool,
    sent: bool,
    since: Instant,
}

/// Something of the graphics queue that is held back.
enum Kept {
    List(Open),
    /// The end of a batch behind it: this word says so much then.
    End(Arc<Word>, u64),
}

/// What goes out with the next call, and what is told of with the next signal.
#[derive(Default)]
struct Going {
    /// Of the graphics queue: shadow maps and what stays behind them, in their order, until lighting comes that runs beside them ([`super::order`]); since when;
    /// and whether something overtook them.
    kept: Vec<Kept>,
    since: Option<Instant>,
    overtaken: bool,
    /// Lighting runs beside the queue, and nothing but what was held back was given since.
    lit: bool,
    group: Vec<Option<ID3D12CommandList>>,
    ran: Vec<(usize, Vec<u64>)>,
    notes: Vec<(u64, u32)>,
    signalled: u64,
    /// Of the graphics queue: the signal behind the last list beside it, and that of the last it waited for.
    beside: [u64; 2],
    /// Lists for the queue beside it that wait for this one, each with the signal it waits for (which is on its way already): early ones go in front of them.
    held: Vec<(Open, u64)>,
    /// The words it waited for so far, each with the last value: what the engine had the card wait for before it reads what the processor writes.
    words: Vec<(u64, u64)>,
    /// How many batches ended since the last list beside it was given, none of them with rays.
    ended: u32,
    /// What comes is the end of a frame whose upscaling runs on its own queue: it goes to [`END`].
    ending: bool,
    /// Of the graphics queue: the last signal there, and the last it waited for; and that of the last upscaling.
    end: [u64; 2],
    scaled: u64,
    /// The frame is shown: how many batches of the next ended since.
    next: Option<u32>,
}

/// So many batches may end while structures are still built beside them, at the most. (A frame has nine; there are rays in the third or fourth. In a frame without any,
/// the next one's work must not come to what the builds still read.)
const BATCHES: u32 = 8;

/// What happens when a queue has come to signal `n`.
struct Landing {
    n: u64,
    /// The pairs that are free again, and what was in them ([`Open::marks`]).
    ran: Vec<(usize, Vec<u64>)>,
    notes: Vec<(u64, u32)>,
    word: Arc<Word>,
    value: u64,
    /// What ran beside it has to be through as well: how far those queues are then (0: nothing did).
    others: [(usize, u64); 3],
}

/// One of the card's queues.
struct Card {
    queue: ID3D12CommandQueue,
    kind: usize,
    done: ID3D12Fence,
    going: Mutex<Going>,
    landing: Mutex<VecDeque<Landing>>,
}

/// Since the start.
#[derive(Default)]
pub(crate) struct Counts {
    ran: [AtomicU64; QUEUES],
    calls: [AtomicU64; QUEUES],
    signals: AtomicU64,
    /// Lists that never ran: the engine's began anew or was none of ours, or they are of the wrong kind for the queue.
    stale: AtomicU64,
    nowhere: AtomicU64,
    wrong: AtomicU64,
    /// Time in the queues' `ExecuteCommandLists`.
    microseconds: AtomicU64,
    /// The longest time from a list's beginning until the card was through with it, in microseconds, since the last line. (What lists use is given
    /// back some frames after its last use: they have to be through by then.)
    longest: AtomicU64,
    /// Lists that were begun anew when somebody wanted one, not ahead of that, and the microseconds that took.
    unready: AtomicU64,
    waited: AtomicU64,
}

/// The last batch each queue was through with, and when. ([`slow::SPANS`].)
static LANDED: [Mutex<(u64, Option<Instant>)>; QUEUES] = [const { Mutex::new((0, None)) }; QUEUES];
/// Microseconds each had nothing to do, and how many times. (Likewise.)
static IDLE: [[AtomicU64; 2]; QUEUES] = [const { [const { AtomicU64::new(0) }; 2] }; QUEUES];

/// See the module.
pub(crate) struct Submission {
    device: ID3D12Device1,
    /// Who puts memory behind addresses our lists use: the queues wait for it.
    mapper: Arc<Mapper>,
    pairs: Mutex<Vec<Pair>>,
    /// Pairs nobody uses, by kind: as the card left them, and begun anew.
    free: [Mutex<Vec<usize>>; 2],
    ready: [Mutex<Vec<usize>>; 2],
    /// Whether there are more of the first kind since [`Self::make_ready`] looked.
    more: (Mutex<bool>, Condvar),
    cards: [Card; QUEUES],
    signals: Signals,
    /// Something is held back ([`Going::kept`]): the thread that follows the queues looks after it.
    holds: AtomicBool,
    /// How far the graphics queue is that lists beside it may go on, with the last number; and a word nobody looks at.
    given: (ID3D12Fence, AtomicU64),
    nobody: Arc<Word>,
    pub(crate) counts: Counts,
}

impl Submission {
    /// `graphics`: the card's queue that runs the engine's graphics queue. Those for its compute queues are made here.
    pub(crate) fn new(device: &ID3D12Device, graphics: ID3D12CommandQueue, mapper: Arc<Mapper>) -> Result<Submission, String> {
        let card = |queue: ID3D12CommandQueue, kind| -> Result<Card, String> {
            // SAFETY: a plain creation.
            let done = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.map_err(err("a fence for our lists"))?;
            Ok(Card { queue, kind, done, going: Mutex::default(), landing: Mutex::default() })
        };
        let compute = || {
            let desc = D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_COMPUTE, ..Default::default() };
            // SAFETY: a plain creation.
            card(unsafe { device.CreateCommandQueue(&desc) }.map_err(err("a queue for dispatches"))?, 1)
        };
        Ok(Submission {
            cards: [card(graphics, 0)?, compute()?, compute()?, compute()?, compute()?, compute()?, compute()?, {
                let desc = D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() };
                // SAFETY: a plain creation.
                card(unsafe { device.CreateCommandQueue(&desc) }.map_err(err("a queue for frames' ends"))?, 0)?
            }],
            // SAFETY: a plain creation.
            given: (unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.map_err(err("a fence for lists beside"))?, AtomicU64::new(0)),
            nobody: Arc::default(),
            device: device.cast().map_err(err("a device that waits for several fences"))?,
            mapper,
            pairs: Mutex::default(),
            free: Default::default(),
            ready: Default::default(),
            more: Default::default(),
            signals: Signals::new(device)?,
            holds: AtomicBool::new(false),
            counts: Counts::default(),
        })
    }

    /// The card's queue for one of the engine's.
    pub(crate) fn queue(&self, which: usize) -> &ID3D12CommandQueue {
        &self.cards[which].queue
    }

    /// The engine's queue `which` is given a list with this in it. (It may stay here until [`Self::sent`].)
    pub(crate) fn go(&self, which: usize, orders: Vec<Order>) {
        let card = &self.cards[which];
        let mut g = lock(&card.going);
        for order in orders {
            match order {
                Order::Run(open) if which == 0 => self.in_order(&mut g, open),
                Order::Run(open) => self.run(which, &mut g, open),
                Order::Wait { address, value } => {
                    self.released(which, &mut g);
                    self.flush(which, &mut g);
                    labels::went("waits", which, address, value);
                    if let Some(clock) = clock::running().filter(|_| card.kind == 0) {
                        clock.waits(address, value);
                    }
                    self.signals.wait(&card.queue, address, value);
                    if g.ending {
                        self.send_the_end(&mut g);
                        self.signals.wait(&self.cards[END].queue, address, value);
                    }
                    match g.words.iter_mut().find(|w| w.0 == address) {
                        Some(w) => w.1 = value,
                        None => g.words.push((address, value)),
                    }
                }
                Order::Write { address, value } => {
                    // (Its value only rises: one queue writes it.)
                    self.released(which, &mut g);
                    self.joined(&mut g, 2);
                    self.flush(which, &mut g);
                    // (A queue of the engine's that waits for this may send rays.)
                    if (1..ENGINES).any(|q| self.counts.ran[q].load(Relaxed) != 0) {
                        self.caught_up(which, &mut g);
                    }
                    labels::went("writes", which, address, value);
                    if let Some(clock) = clock::running() {
                        clock.writes(address, value, Some(which));
                    }
                    self.signals.write(&card.queue, address, value);
                }
                Order::Note { address, value } => g.notes.push((address, value)),
            }
        }
        self.let_go(&mut g);
    }

    /// A list goes to queue `which`, behind all that was given it.
    fn run(&self, which: usize, g: &mut Going, open: Open) {
        let card = &self.cards[which];
        if open.upscales && which == 0 {
            return self.upscale(g, open);
        }
        if g.ending && !open.rays && !open.beside {
            return self.at_the_end(g, open);
        }
        if open.beside && card.kind == 0 {
            return self.aside(which, g, open);
        }
        if open.rays {
            self.joined(g, 0);
            self.caught_up(which, g);
        } else if g.next.is_some_and(|n| n != 0) {
            self.joined(g, 1);
        }
        let kind = {
            let pair = &mut lock(&self.pairs)[open.number];
            pair.sent = true;
            pair.kind
        };
        match open.list.cast::<ID3D12CommandList>() {
            Ok(list) if kind == card.kind => {
                super::between::sent(&open.list);
                super::listing::ran(open.name, which);
                labels::went("run", which, open.name, 0);
                g.group.push(Some(list));
                g.ran.push((open.number, open.marks));
                self.counts.ran[which].fetch_add(1, Relaxed);
            }
            _ => self.lost(open, &self.counts.wrong),
        }
    }

    /// The graphics queue's next list: shadow maps are held back until lighting comes that needs nothing of them, and what finishes the surfaces for that goes
    /// in front of them ([`super::order`]).
    fn in_order(&self, g: &mut Going, open: Open) {
        match open.part {
            Part::Light => self.lights(g, open),
            Part::Shadows => {
                // (A second lot of them stays behind whatever went before it.)
                if g.lit || g.overtaken {
                    self.released(0, g);
                }
                self.hold(g, Kept::List(open));
            }
            Part::Held if !g.kept.is_empty() => self.hold(g, Kept::List(open)),
            Part::Between | Part::Surfaces if !g.kept.is_empty() => {
                g.overtaken = true;
                self.run(0, g, open);
            }
            _ => {
                self.released(0, g);
                self.run(0, g, open);
            }
        }
    }

    fn hold(&self, g: &mut Going, what: Kept) {
        g.kept.push(what);
        if g.since.is_none() {
            g.since = Some(Instant::now());
            self.holds.store(true, Release);
            // SAFETY: an event that lives as long as `self`: its thread is to look at the time.
            let _ = unsafe { SetEvent(self.signals.wake.0) };
        }
    }

    /// What was held back goes to the graphics queue.
    fn let_fall(&self, g: &mut Going) {
        (g.since, g.overtaken) = (None, false);
        self.holds.store(false, Release);
        for kept in std::mem::take(&mut g.kept) {
            match kept {
                Kept::List(open) => self.run(0, g, open),
                Kept::End(word, value) => self.ends(0, g, &word, value),
            }
        }
    }

    /// What comes now has to be behind all that was given before it, in the engine's order.
    fn released(&self, which: usize, g: &mut Going) {
        if which != 0 {
            return;
        }
        if !g.kept.is_empty() {
            SHADES[2].fetch_add(1, Relaxed);
            self.let_fall(g);
        }
        if std::mem::take(&mut g.lit) {
            self.caught_up(0, g);
        }
    }

    /// Lighting that needs no shadow map: beside the graphics queue, as soon as that is through with all it was given so far, but for the shadow maps held back.
    /// Those go behind that, and run beside this.
    fn lights(&self, g: &mut Going, open: Open) {
        let kind = {
            let pair = &mut lock(&self.pairs)[open.number];
            pair.sent = true;
            pair.kind
        };
        let card = &self.cards[BESIDE];
        let list = match open.list.cast::<ID3D12CommandList>() {
            Ok(list) if kind == card.kind => list,
            _ => return self.lost(open, &self.counts.wrong),
        };
        if !g.lit {
            // (It may trace rays, and reads what the frame before left behind.)
            self.joined(g, 0);
            self.let_go(g);
            self.flush(0, g);
            let n = self.given.1.fetch_add(1, Relaxed) + 1;
            // SAFETY: a fence that lives as long as `self`. (If one of these fails the device is gone, and the next call says it.)
            unsafe {
                let _ = self.cards[0].queue.Signal(&self.given.0, n);
                let _ = card.queue.Wait(&self.given.0, n);
            }
            SHADES[0].fetch_add(1, Relaxed);
        }
        super::between::sent(&open.list);
        super::listing::ran(open.name, BESIDE);
        labels::went("run", BESIDE, open.name, 0);
        self.runs_beside(g, open, list);
        g.lit = true;
        if !g.kept.is_empty() {
            SHADES[1].fetch_add(1, Relaxed);
            self.let_fall(g);
            // (Now, and not with the call's end: they are what runs beside it.)
            self.flush(0, g);
        }
    }

    /// Shadow maps are not held back for ever, should no lighting come. (The thread that follows the queues.)
    fn overdue(&self) {
        if self.holds.load(Acquire) {
            let mut g = lock(&self.cards[0].going);
            if g.since.is_some_and(|s| s.elapsed() >= HOLD) {
                SHADES[3].fetch_add(1, Relaxed);
                self.let_fall(&mut g);
                self.flush(0, &mut g);
            }
        }
    }

    /// A frame's upscaling: behind all the graphics queue was given so far, on its own queue. What comes is the frame's end.
    fn upscale(&self, g: &mut Going, open: Open) {
        self.joined(g, 3);
        self.flush(0, g);
        let kind = {
            let pair = &mut lock(&self.pairs)[open.number];
            pair.sent = true;
            pair.kind
        };
        let card = &self.cards[SCALE];
        let list = match open.list.cast::<ID3D12CommandList>() {
            Ok(list) if kind == card.kind => list,
            _ => return self.lost(open, &self.counts.wrong),
        };
        labels::went("run", SCALE, open.name, 0);
        let n = self.given.1.fetch_add(1, Relaxed) + 1;
        let mut other = lock(&card.going);
        // SAFETY: fences that live as long as `self`. (If one of these fails the device is gone, and the next call says it.)
        unsafe {
            let _ = self.cards[0].queue.Signal(&self.given.0, n);
            let _ = card.queue.Wait(&self.given.0, n);
        }
        other.group.push(Some(list));
        other.ran.push((open.number, open.marks));
        self.counts.ran[SCALE].fetch_add(1, Relaxed);
        g.scaled = self.behind(SCALE, &mut other, &self.nobody, 0);
        // SAFETY: as above.
        let _ = unsafe { self.cards[END].queue.Wait(&card.done, g.scaled) };
        (g.ending, g.next) = (true, None);
        OVERLAPS[0].fetch_add(1, Relaxed);
    }

    /// A list behind the upscaling.
    fn at_the_end(&self, g: &mut Going, open: Open) {
        self.flush(0, g);
        let kind = {
            let pair = &mut lock(&self.pairs)[open.number];
            pair.sent = true;
            pair.kind
        };
        match open.list.cast::<ID3D12CommandList>() {
            Ok(list) if kind == self.cards[END].kind => {
                super::between::sent(&open.list);
                super::listing::ran(open.name, END);
                labels::went("run", END, open.name, 0);
                let mut other = lock(&self.cards[END].going);
                other.group.push(Some(list));
                other.ran.push((open.number, open.marks));
                self.counts.ran[END].fetch_add(1, Relaxed);
            }
            _ => self.lost(open, &self.counts.wrong),
        }
    }

    /// What the queue for frames' ends was given goes out, with a signal behind it.
    fn send_the_end(&self, g: &mut Going) {
        g.end[0] = self.behind(END, &mut lock(&self.cards[END].going), &self.nobody, 0);
    }

    /// The graphics queue goes on when the frame's end is done; all that comes is its again. `why`: for the log.
    fn joined(&self, g: &mut Going, why: usize) {
        if g.ending {
            self.send_the_end(g);
            g.ending = false;
        }
        g.next = None;
        let [last, seen] = g.end;
        if last > seen {
            self.flush(0, g);
            g.end[1] = last;
            OVERLAPS[1 + why].fetch_add(1, Relaxed);
            // SAFETY: as in `aside`.
            let _ = unsafe { self.cards[0].queue.Wait(&self.cards[END].done, last) };
        }
    }

    /// The engine shows a frame: the queue its picture is made on, if that is not the graphics queue. [`Self::shown`] has to follow.
    pub(crate) fn shows_on(&self, which: usize) -> Option<ID3D12CommandQueue> {
        let mut g = lock(&self.cards[0].going);
        self.released(which, &mut g);
        (which == 0 && g.ending).then(|| {
            self.send_the_end(&mut g);
            self.cards[END].queue.clone()
        })
    }

    /// The present needs the graphics queue after all: it waits for the frame's end.
    pub(crate) fn join(&self) {
        let mut g = lock(&self.cards[0].going);
        self.released(0, &mut g);
        self.joined(&mut g, 4);
    }

    /// The present is with the queues: what comes is the next frame.
    pub(crate) fn shown(&self) {
        let mut g = lock(&self.cards[0].going);
        if g.ending {
            // (With what the present had it do.)
            self.send_the_end(&mut g);
            (g.ending, g.next) = (false, Some(0));
        }
    }

    /// The list runs on the queue beside the engine's, as soon as queue `which` is through with all it was given so far. (An [`Open::early`] one: as soon as
    /// the words are written which that queue was told to wait for.)
    fn aside(&self, which: usize, g: &mut Going, open: Open) {
        if !open.early {
            self.flush(which, g);
        }
        let kind = {
            let pair = &mut lock(&self.pairs)[open.number];
            pair.sent = true;
            pair.kind
        };
        let card = &self.cards[BESIDE];
        let Ok(list) = open.list.cast::<ID3D12CommandList>() else { return self.lost(open, &self.counts.wrong) };
        if kind != card.kind {
            return self.lost(open, &self.counts.wrong);
        }
        super::between::sent(&open.list);
        super::listing::ran(open.name, BESIDE);
        labels::went("run", BESIDE, open.name, 0);
        if open.early {
            // (Lists go to the card before the processor is through with what they read: the engine has the queue wait for a word once a frame.)
            g.words.iter().for_each(|&(address, value)| self.signals.wait(&card.queue, address, value));
            self.runs_beside(g, open, list);
        } else {
            let n = self.given.1.fetch_add(1, Relaxed) + 1;
            // SAFETY: a fence that lives as long as `self`. (If it fails the device is gone, and the next call says it.)
            let _ = unsafe { self.cards[which].queue.Signal(&self.given.0, n) };
            g.held.push((open, n));
        }
    }

    /// Those that were held back for early ones go to the queue beside.
    fn let_go(&self, g: &mut Going) {
        for (open, n) in std::mem::take(&mut g.held) {
            // SAFETY: as above.
            let _ = unsafe { self.cards[BESIDE].queue.Wait(&self.given.0, n) };
            // (Seen to be one of these when it came.)
            if let Ok(list) = open.list.cast::<ID3D12CommandList>() {
                self.runs_beside(g, open, list);
            }
        }
    }

    fn runs_beside(&self, g: &mut Going, open: Open, list: ID3D12CommandList) {
        let mut other = lock(&self.cards[BESIDE].going);
        other.group.push(Some(list));
        other.ran.push((open.number, open.marks));
        self.counts.ran[BESIDE].fetch_add(1, Relaxed);
        g.beside[0] = self.behind(BESIDE, &mut other, &self.nobody, 0);
        g.ended = 0;
    }

    /// Queue `which` goes on when all that was sent beside it is done.
    fn caught_up(&self, which: usize, g: &mut Going) {
        self.let_go(g);
        let [last, seen] = g.beside;
        if last > seen {
            self.flush(which, g);
            g.beside[1] = last;
            if let Some(clock) = clock::running().filter(|_| self.cards[which].kind == 0) {
                clock.waits(clock::BESIDE_IT, last);
            }
            // SAFETY: as in `aside`.
            let _ = unsafe { self.cards[which].queue.Wait(&self.cards[BESIDE].done, last) };
        }
    }

    /// That was all of a call of the engine's: it goes out.
    pub(crate) fn sent(&self, which: usize) {
        let mut g = lock(&self.cards[which].going);
        self.flush(which, &mut g);
        if g.ending {
            self.send_the_end(&mut g);
        }
    }

    fn flush(&self, which: usize, g: &mut Going) {
        if g.group.is_empty() {
            return;
        }
        let queue = &self.cards[which].queue;
        let began = Instant::now();
        // (If that fails the device is gone, and the next call says it.)
        let _ = self.mapper.before(queue);
        slow::span(began, "waits for mappings", String::new);
        self.idled(which, g.signalled);
        let calls = Instant::now();
        if let Some(clock) = clock::running().filter(|_| self.cards[which].kind == 0) {
            clock.handed(g.ran.iter().map(|r| r.0));
        }
        // SAFETY: closed lists of the queue's kind, which nobody records into before the card is through with them.
        unsafe { queue.ExecuteCommandLists(&g.group) };
        slow::span(calls, "hands over lists", || format!(" {which}x{}", g.group.len()));
        labels::went("called", which, began.elapsed().as_micros() as u64, g.group.len() as u64);
        g.group.clear();
        self.counts.calls[which].fetch_add(1, Relaxed);
        self.counts.microseconds.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
        slow::spent(On::Lists, began.elapsed());
    }

    /// A list is about to go to queue `which`: had that one nothing to do? (Only while anybody wants to know.)
    fn idled(&self, which: usize, signalled: u64) {
        if *slow::SPANS && self.cards[which].landing.try_lock().is_ok_and(|l| l.is_empty()) {
            let (n, at) = *lock(&LANDED[which]);
            if let Some(at) = at.filter(|_| n == signalled) {
                IDLE[which][0].fetch_add(at.elapsed().as_micros() as u64, Relaxed);
                IDLE[which][1].fetch_add(1, Relaxed);
                slow::span(at, "a queue had nothing to do", || format!(" {which}"));
            }
        }
    }

    /// The engine wants `word` to say `value` when its queue has come so far: the end of a batch.
    pub(crate) fn signal(&self, which: usize, word: &Arc<Word>, value: u64) {
        let mut g = lock(&self.cards[which].going);
        if which == 0 && !g.kept.is_empty() {
            // (Its lists that overtook them are told of with it: a little later than they are through.)
            return self.hold(&mut g, Kept::End(word.clone(), value));
        }
        self.ends(which, &mut g, word, value);
    }

    /// See [`Self::signal`].
    fn ends(&self, which: usize, g: &mut Going, word: &Arc<Word>, value: u64) {
        // (What a frame used is given back some frames after its end: nothing of it runs on beside that. The engine is told only when both are through; the queue
        // itself goes on. It stood still here until 12/27/2026, 1.3 ms of every frame, with shadow maps and more to draw before the first ray.)
        self.let_go(g);
        g.ended += 1;
        if g.ending {
            self.send_the_end(g);
        }
        // (The frame that was shown says that it ends behind its present: with nothing of the next in it.)
        if !g.ran.is_empty() {
            g.next = g.next.map(|n| n + 1);
        }
        if AHEAD.get() == Some(0) || g.ended > BATCHES {
            self.caught_up(which, g);
        }
        self.behind(which, g, word, value);
    }

    /// Sends out what queue `which` was given, and a signal behind it: its number. `word` says `value` then.
    fn behind(&self, which: usize, g: &mut Going, word: &Arc<Word>, value: u64) -> u64 {
        let card = &self.cards[which];
        self.flush(which, g);
        g.signalled += 1;
        let n = g.signalled;
        labels::went("ends", which, word.address(), value);
        if let Some(clock) = clock::running() {
            clock.batch_ends(word.address(), value, which);
        }
        let (ran, notes) = (std::mem::take(&mut g.ran), std::mem::take(&mut g.notes));
        lock(&card.landing).push_back(Landing { n, ran, notes, word: word.clone(), value, others: [(BESIDE, g.beside[0]), (SCALE, g.scaled), (END, g.end[0])] });
        self.counts.signals.fetch_add(1, Relaxed);
        // SAFETY: the queue's own fence. (If it fails the device is gone, and the next call says it.)
        let _ = unsafe { card.queue.Signal(&card.done, n) };
        n
    }

    /// The engine's processor wrote a word that a queue may wait for.
    pub(crate) fn told(&self, address: u64, value: u64) {
        labels::went("told", 0, address, value);
        if let Some(clock) = clock::running() {
            clock.writes(address, value, None);
        }
        self.signals.told(address, value);
    }

    /// Does what waited for the card, as far as it has come. How far that is.
    pub(crate) fn land(&self) -> [u64; QUEUES] {
        // SAFETY: plain queries. (A device that is gone says all ones: nothing of it matters any more.)
        let done = std::array::from_fn(|which| unsafe { self.cards[which].done.GetCompletedValue() });
        // (Behind that: a batch that is through finds the words it wrote in memory before its own is.)
        self.signals.look();
        let through: [u64; QUEUES] = done;
        for (which, (card, &done)) in self.cards.iter().zip(&done).enumerate() {
            loop {
                let l = {
                    let mut landing = lock(&card.landing);
                    if landing.front().is_none_or(|l| l.n > done || l.others.iter().any(|&(queue, n)| n > through[queue])) {
                        break;
                    }
                    landing.pop_front().expect("just seen")
                };
                for (pair, marks) in &l.ran {
                    if let Some(clock) = clock::running() {
                        clock.landed(card.kind, *pair, marks);
                    }
                    self.give_back(*pair);
                }
                for &(address, value) in &l.notes {
                    if word(address & !7).is_some() {
                        // SAFETY: memory of the title's, which its card's queue was told to write.
                        unsafe { AtomicU32::from_ptr(address as *mut u32) }.store(value, Release);
                    }
                }
                if *slow::SPANS {
                    *lock(&LANDED[which]) = (l.n, Some(Instant::now()));
                }
                labels::went("through", card.kind, l.word.address(), l.value);
                l.word.reached(l.value);
            }
        }
        done
    }

    /// Follows the queues until the process ends.
    pub(crate) fn work(&self) {
        // SAFETY: this thread's own. (The engine's threads wait for what it writes.)
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
        let fences: [Option<ID3D12Fence>; QUEUES] = std::array::from_fn(|which| Some(self.cards[which].done.clone()));
        let mut gone = false;
        loop {
            let done = self.land();
            self.overdue();
            if done.contains(&u64::MAX) {
                if !std::mem::replace(&mut gone, true) {
                    tracing::error!("PC renderer: the card's device is gone: nothing that was sent to it comes back{}", super::parts::most());
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            let next = done.map(|d| d + 1);
            // SAFETY: fences and an event that live as long as `self`; as many values as fences. (It is set at once if one is there by now.)
            let asked = unsafe {
                self.device.SetEventOnMultipleFenceCompletion(
                    fences.as_ptr(),
                    next.as_ptr(),
                    QUEUES as u32,
                    D3D12_MULTIPLE_FENCE_WAIT_FLAG_ANY,
                    self.signals.wake.0,
                )
            };
            let limit = if asked.is_err() || self.signals.any_late() || self.holds.load(Acquire) { LOOK } else { INFINITE };
            // SAFETY: as above.
            unsafe { WaitForSingleObject(self.signals.wake.0, limit) };
        }
    }

    /// Whether the card is through with every list that was begun before `when`, and none of those is still being written.
    pub(crate) fn through(&self, when: Instant) -> bool {
        lock(&self.pairs).iter().all(|p| !p.begun || p.since > when)
    }

    fn give_back(&self, pair: usize) {
        let kind = {
            let pair = &mut lock(&self.pairs)[pair];
            (pair.begun, pair.sent) = (false, false);
            self.counts.longest.fetch_max(pair.since.elapsed().as_micros() as u64, Relaxed);
            pair.kind
        };
        lock(&self.free[kind]).push(pair);
        *lock(&self.more.0) = true;
        self.more.1.notify_one();
    }

    /// Begins a pair anew that nobody uses.
    fn anew(&self, number: usize) -> Result<(), String> {
        let (allocator, list) = {
            let p = &lock(&self.pairs)[number];
            (p.allocator.clone(), p.list.clone())
        };
        // SAFETY: the card is through with them, and nobody else has them.
        unsafe {
            allocator.Reset().map_err(err("a list's memory again"))?;
            list.Reset(&allocator, None).map_err(err("a list again"))
        }
    }

    /// Begins those anew that are not, so far. `false`: the device is gone.
    pub(crate) fn all_ready(&self) -> bool {
        for (free, ready) in self.free.iter().zip(&self.ready) {
            loop {
                let Some(number) = lock(free).pop() else { break };
                if self.anew(number).is_err() {
                    // (Whoever wants one says what is wrong.)
                    lock(free).push(number);
                    return false;
                }
                lock(ready).push(number);
            }
        }
        true
    }

    /// Begins lists anew as soon as the card is through with them, until the process ends.
    pub(crate) fn make_ready(&self) {
        // SAFETY: this thread's own.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
        while self.all_ready() {
            let mut more = lock(&self.more.0);
            while !std::mem::take(&mut *more) {
                more = self.more.1.wait(more).unwrap_or_else(|e| e.into_inner());
            }
        }
    }

    /// A list of ours that will not run.
    fn lost(&self, open: Open, how: &AtomicU64) {
        how.fetch_add(1, Relaxed);
        self.give_back(open.number);
    }

    /// What the engine's list had in it when it began anew.
    pub(crate) fn forgotten(&self, orders: Vec<Order>) {
        for order in orders {
            if let Order::Run(open) = order {
                self.lost(open, &self.counts.stale);
            }
        }
    }

    pub(crate) fn line(&self) -> String {
        let c = &self.counts;
        let n = |v: &AtomicU64| v.load(Relaxed);
        let all = |v: &[AtomicU64]| v.iter().map(|v| n(v).to_string()).collect::<Vec<_>>().join("+");
        let (open, oldest) = lock(&self.pairs).iter().filter(|p| p.begun).fold((0, Duration::ZERO), |(n, o), p| (n + 1, o.max(p.since.elapsed())));
        format!(
            "lists: {} run in {} calls, on the graphics queue, the four compute queues, the one beside them, that for upscalings and that for the ends of frames; {:.1} ms in those calls; {} signals; {} lists made, {} begun anew only \
             when wanted, {:.1} ms; the card was \
             through with one {} ms after its beginning at the latest since the last line, {open} are begun now, the oldest {} ms ago; {} \
             never ran because the engine's list began anew, {} had none to run in, {} of the wrong kind; {}; the engine's threads waited for a queue {} times \
             (over at once + soon + woken + not woken), {:.0} ms asleep in all{}",
            all(&c.ran),
            all(&c.calls),
            n(&c.microseconds) as f64 / 1000.0,
            n(&c.signals),
            lock(&self.pairs).len(),
            n(&c.unready),
            n(&c.waited) as f64 / 1000.0,
            c.longest.swap(0, Relaxed) / 1000,
            oldest.as_millis(),
            n(&c.stale),
            n(&c.nowhere),
            n(&c.wrong),
            self.signals.line(),
            all(&WAITS),
            n(&SLEPT) as f64 / 1000.0,
            if n(&OVERLAPS[0]) != 0 { format!("; upscalings beside the next frame, and what ended that: {}, views of the depth's copy {}", all(&OVERLAPS), n(&super::recorder::COPIES_READ)) } else { String::new() } + &if SHADES.iter().any(|v| n(v) != 0) { format!("; lighting beside, with shadow maps held back for it, those let go for something else, for nothing came: {}", all(&SHADES)) } else { String::new() } + &if *slow::SPANS {
                let dry = |q: &[AtomicU64; 2]| format!("{} ms in {} times", n(&q[0]) / 1000, n(&q[1]));
                format!("; the queues had nothing to do: {}", IDLE.iter().map(dry).collect::<Vec<_>>().join(" + "))
            } else {
                String::new()
            },
        )
    }
}

/// Frames whose upscaling ran on its own queue; and what the graphics queue waited for their ends for: rays, a second batch, a word it writes, the next
/// upscaling, a present of its own.
static OVERLAPS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Lighting that ran beside the graphics queue, and with shadow maps held back for it; shadow maps that went in the engine's order after all, for something
/// came that is not known to need nothing of them, and for nothing came ([`HOLD`]).
static SHADES: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// `LARP_PC_RAYS_BESIDE=0`: structures for rays are built on the graphics queue, as they were.
static RAYS_BESIDE: Live = Live::new("LARP_PC_RAYS_BESIDE");
/// `LARP_PC_RAYS_AHEAD=0`: the graphics queue waits for them at the end of the batch already, not only in front of its first rays.
static AHEAD: Live = Live::new("LARP_PC_RAYS_AHEAD");

impl Lists for Submission {
    fn beside(&self) -> bool {
        RAYS_BESIDE.get() != Some(0)
    }

    fn upscales(&self) -> bool {
        static SET: Live = Live::new("LARP_PC_UPSCALE_BESIDE");
        SET.get() == Some(1)
    }

    fn through(&self, when: Instant) -> bool {
        Submission::through(self, when)
    }

    fn open(&self, compute: bool) -> Result<Open, String> {
        let kind = usize::from(compute);
        let ready = lock(&self.ready[kind]).pop();
        let number = match ready {
            Some(number) => Some(number),
            None => {
                let number = lock(&self.free[kind]).pop();
                if let Some(number) = number {
                    let began = Instant::now();
                    self.anew(number)?;
                    self.counts.unready.fetch_add(1, Relaxed);
                    self.counts.waited.fetch_add(began.elapsed().as_micros() as u64, Relaxed);
                }
                number
            }
        };
        if let Some(number) = number {
            let p = &mut lock(&self.pairs)[number];
            (p.begun, p.since) = (true, Instant::now());
            return Ok(Open { list: p.list.clone(), number, name: 0, marks: Vec::new(), crumbs: Vec::new(), beside: false, early: false, rays: false, upscales: false, part: Default::default() });
        }
        let kind_of = [D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_LIST_TYPE_COMPUTE][kind];
        // SAFETY: plain creations.
        let (allocator, list) = unsafe {
            let allocator: ID3D12CommandAllocator = self.device.CreateCommandAllocator(kind_of).map_err(err("memory for a list"))?;
            let list: ID3D12GraphicsCommandList = self.device.CreateCommandList(0, kind_of, &allocator, None).map_err(err("a list"))?;
            (allocator, list.cast::<ID3D12GraphicsCommandList7>().map_err(err("a list that knows barriers"))?)
        };
        let mut pairs = lock(&self.pairs);
        pairs.push(Pair { allocator, list: list.clone(), kind, begun: true, sent: false, since: Instant::now() });
        Ok(Open { list, number: pairs.len() - 1, name: 0, marks: Vec::new(), crumbs: Vec::new(), beside: false, early: false, rays: false, upscales: false, part: Default::default() })
    }

    fn send(&self, open: Open, token: usize) {
        // SAFETY: the list a context of the engine's has open.
        match unsafe { objects::List::at(token) } {
            Some(list) => list.put(Order::Run(open)),
            None => self.lost(open, &self.counts.nowhere),
        }
    }

    fn waste(&self, open: Open) {
        self.give_back(open.number);
    }

    fn still(&self, f: &mut dyn FnMut()) -> Result<(), [usize; 2]> {
        let began = Instant::now();
        loop {
            {
                // (Whoever begins a list needs these.)
                let pairs = lock(&self.pairs);
                let sent = pairs.iter().filter(|p| p.begun && p.sent).count();
                let unsent = pairs.iter().filter(|p| p.begun).count() - sent;
                if unsent + sent == 0 {
                    f();
                    return Ok(());
                }
                if began.elapsed() >= if unsent != 0 { UNSENT } else { THROUGH } {
                    return Err([unsent, sent]);
                }
            }
            // (The thread that follows the queues gives them back.)
            std::thread::sleep(Duration::from_micros(200));
        }
    }
}

/// An event, given back in the end.
struct Event(HANDLE);

// SAFETY: a handle of the process, for any of its threads.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: ours.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// A word of the engine's, as the card has it.
struct Signal {
    fence: ID3D12Fence,
    /// Whether somebody signals the fence as the word is written: a queue, or [`Signals::told`].
    followed: bool,
    last: u64,
}

/// A word and its fence that do not say the same yet.
struct Late {
    address: u64,
    value: u64,
    fence: ID3D12Fence,
    /// The card writes it: the memory follows the fence. Else a queue waits for one that nobody was seen to write: the fence follows the memory.
    by_card: bool,
}

/// The words the engine's queues wait for each other with, by address.
struct Signals {
    device: ID3D12Device,
    all: Mutex<HashMap<u64, Signal>>,
    late: Mutex<Vec<Late>>,
    any: AtomicBool,
    wake: Event,
    waits: AtomicU64,
    writes: AtomicU64,
    told: AtomicU64,
    /// Waits for words nobody was seen to write; writes of less than was there; words whose memory was gone.
    strange: AtomicU64,
    fell: AtomicU64,
    gone: AtomicU64,
}

impl Signals {
    fn new(device: &ID3D12Device) -> Result<Signals, String> {
        // SAFETY: a plain creation.
        let wake = Event(unsafe { CreateEventW(None, false, false, None) }.map_err(err("an event for our lists"))?);
        Ok(Signals {
            device: device.clone(),
            all: Mutex::default(),
            late: Mutex::default(),
            any: AtomicBool::new(false),
            wake,
            waits: AtomicU64::new(0),
            writes: AtomicU64::new(0),
            told: AtomicU64::new(0),
            strange: AtomicU64::new(0),
            fell: AtomicU64::new(0),
            gone: AtomicU64::new(0),
        })
    }

    /// The word's fence, for one who writes `value` or waits (`None`); and whether anybody was seen to write it (now, or before).
    fn fence(&self, address: u64, value: Option<u64>) -> Option<(ID3D12Fence, bool)> {
        let mut all = lock(&self.all);
        let s = match all.entry(address) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                // SAFETY: a plain creation. (If it fails the device is gone, and the next call says it.)
                let fence = unsafe { self.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.ok()?;
                e.insert(Signal { fence, followed: false, last: 0 })
            }
        };
        if let Some(value) = value {
            if value < s.last {
                self.fell.fetch_add(1, Relaxed);
            }
            s.last = value;
            if !std::mem::replace(&mut s.followed, true) {
                // From now on it is signalled as it is written: nothing may set it to what the memory said some time ago.
                lock(&self.late).retain(|l| l.by_card || l.address != address);
            }
        }
        Some((s.fence.clone(), s.followed))
    }

    fn write(&self, queue: &ID3D12CommandQueue, address: u64, value: u64) {
        self.writes.fetch_add(1, Relaxed);
        let Some((fence, _)) = self.fence(address, Some(value)) else { return };
        // SAFETY: a fence that lives as long as `self`.
        let _ = unsafe { queue.Signal(&fence, value) };
        self.is_late(Late { address, value, fence, by_card: true });
    }

    fn wait(&self, queue: &ID3D12CommandQueue, address: u64, value: u64) {
        self.waits.fetch_add(1, Relaxed);
        let Some((fence, followed)) = self.fence(address, None) else { return };
        // SAFETY: as above, and a plain query.
        let there = unsafe {
            let _ = queue.Wait(&fence, value);
            fence.GetCompletedValue() >= value
        };
        // (One that was set once and for all is waited for again and again.)
        if !followed && !there {
            self.strange.fetch_add(1, Relaxed);
            self.is_late(Late { address, value, fence, by_card: false });
        }
    }

    fn told(&self, address: u64, value: u64) {
        self.told.fetch_add(1, Relaxed);
        let Some((fence, _)) = self.fence(address, Some(value)) else { return };
        // SAFETY: as above.
        let _ = unsafe { fence.Signal(value) };
    }

    fn is_late(&self, l: Late) {
        lock(&self.late).push(l);
        if !self.any.swap(true, Release) {
            // SAFETY: ours.
            let _ = unsafe { SetEvent(self.wake.0) };
        }
    }

    fn any_late(&self) -> bool {
        self.any.load(Acquire)
    }

    /// Lets memory and fences say the same.
    fn look(&self) {
        if !self.any_late() {
            return;
        }
        let mut late = lock(&self.late);
        late.retain(|l| {
            // SAFETY: a plain query.
            if l.by_card && unsafe { l.fence.GetCompletedValue() } < l.value {
                return true;
            }
            let Some(now) = word(l.address) else {
                self.gone.fetch_add(1, Relaxed);
                return false;
            };
            if l.by_card {
                // SAFETY: memory of the title's with a word its queues use, which is there.
                unsafe { AtomicU64::from_ptr(l.address as *mut u64) }.store(l.value, Release);
                labels::went("in memory", 0, l.address, l.value);
                return false;
            }
            if now >= l.value {
                // SAFETY: nobody else signals it (see [`Self::fence`], which takes this lock).
                let _ = unsafe { l.fence.Signal(now) };
            }
            now < l.value
        });
        self.any.store(!late.is_empty(), Release);
    }

    fn line(&self) -> String {
        let n = |v: &AtomicU64| v.load(Relaxed);
        format!(
            "{} words between the queues: {} waits, {} writes of the card's, {} of the processor's; {} waits for one nobody was seen to write, {} \
             writes of less than was there, {} words whose memory was gone",
            lock(&self.all).len(),
            n(&self.waits),
            n(&self.writes),
            n(&self.told),
            n(&self.strange),
            n(&self.fell),
            n(&self.gone),
        )
    }
}

#[cfg(test)]
#[path = "submit_tests.rs"]
mod tests;
