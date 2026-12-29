//! The card's time of our lists, by what they do (`LARP_PC_RENDER_TIMES`: 1 by programs of dispatches and by targets of draws, 2 by programs of
//! draws too; without it there is no clock, and nothing of it is done). `LARP_PC_RENDER_TIMES_NAMED=<n>`: so many kinds are named.
//!
//! A list takes a timestamp of the card's wherever the kind of its work changes, and one at its end. When the card is through with it
//! ([`super::submit`] knows), the time between two of them is added to what the work was. Nothing waits for a timestamp. Work of two kinds that
//! overlaps on the card counts for the later one, and a queue's time holds whatever the other queue's work took from it.
//!
//! `LARP_PC_RENDER_TIMES_FILE=<file>`: one line for each frame too, to look at the slow ones by themselves ([`Frames`]). With `LARP_PC_RENDER_COUNTS=1` one for
//! each stretch of draws as well, with what the card counted in it ([`Counts`]).
use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::*;

use super::recorder::Open;
use crate::d3d::err;

/// Timestamps of a list at most: what comes behind the last but one counts for the kind before.
/// (With 64 a list of many dispatches booked most of its time under whatever came 63rd.)
const MARKS: usize = 1024;
/// Lists that have some, by their number.
const LISTS: usize = 512;
/// Marks full lists did not take.
static FULL: AtomicU64 = AtomicU64::new(0);
/// Kinds a report names, on the graphics queue and on the compute queue.
const NAMED: [usize; 2] = [36, 14];

/// The end of a list: what goes back to its layout between lists.
pub(crate) const HOME: u64 = 1;
pub(crate) const COPIES: u64 = 2;
pub(crate) const CLEARS: u64 = 3;
pub(crate) const ASIDE: u64 = 4;
pub(crate) const STRUCTURES: u64 = 5;
pub(crate) const INSTANCES: u64 = 6;
pub(crate) const UNPACKING: u64 = 7;
pub(crate) const SMALLER: u64 = 8;

/// What the frame's structures were made of, for the file of single frames: built, their triangles, brought up to date, their triangles, instances, made smaller, built early. (Counted
/// where they are recorded: about two frames before their times are in the file.)
pub(crate) static MADE: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

pub(crate) struct Clock {
    heap: ID3D12QueryHeap,
    answers: ID3D12Resource,
    /// The answers, for the processor.
    seen: usize,
    /// Ticks of a millisecond.
    rate: f64,
    sums: Mutex<Sums>,
    names: Mutex<HashMap<u64, String>>,
    frames: Option<Mutex<Frames>>,
    counts: Option<Counts>,
    /// The frame each list was begun in.
    begun: Vec<AtomicU64>,
    why: Why,
}

/// When the processor did what the graphics queue may stand still for, in the card's ticks. (Only while there is a file of single frames.)
struct Why {
    /// To ask for the card's time and the processor's of one moment.
    queue: ID3D12CommandQueue,
    start: Instant,
    /// The same moment for other files.
    wall: std::time::SystemTime,
    /// The card's time at `start`.
    zero: AtomicU64,
    /// Of each list: when it was begun, and handed over; when it was closed, and by what thread.
    lists: Vec<[AtomicU64; 4]>,
    each: bool,
    now: Mutex<Whys>,
}

#[derive(Default)]
struct Whys {
    /// What the graphics queue was told to wait for since the last list went to it: the word and its value.
    waits: Vec<(u64, u64)>,
    /// The same, by the list that went to it then.
    of: HashMap<usize, Vec<(u64, u64)>>,
    /// The last times the processor wrote a word that is waited for: the value and when.
    told: HashMap<u64, std::collections::VecDeque<(u64, u64)>>,
    /// Words that queues write, and which.
    wrote: HashMap<u64, usize>,
    /// Ends of batches by the word that says so: its value, the frame, the queue, how many ended in the frame before.
    ends: HashMap<u64, std::collections::VecDeque<(u64, u64, usize, u32)>>,
    /// The last frame a batch ended in, and how many did.
    ended: (u64, u32),
}

/// Not a word: what runs beside the graphics queue.
pub(crate) const BESIDE_IT: u64 = 1;

impl Why {
    fn new(queue: ID3D12CommandQueue) -> Why {
        let lists = (0..LISTS).map(|_| [const { AtomicU64::new(0) }; 4]).collect();
        let each = std::env::var("LARP_PC_RENDER_LISTS").is_ok_and(|v| v == "1");
        Why { queue, start: Instant::now(), wall: std::time::SystemTime::now(), zero: AtomicU64::new(0), lists, each, now: Mutex::default() }
    }

    /// Both clocks are looked at anew: they drift.
    fn looks(&self, rate: f64) {
        let (mut card, mut cpu) = (0, 0);
        let before = self.start.elapsed();
        // SAFETY: a plain query of a queue that lives.
        if unsafe { self.queue.GetClockCalibration(&mut card, &mut cpu) }.is_ok() {
            let then = (before + self.start.elapsed()).as_nanos() as f64 / 2e6;
            self.zero.store(card.saturating_sub((then * rate) as u64), Relaxed);
        }
    }

    fn time(&self, rate: f64) -> u64 {
        self.zero.load(Relaxed) + (self.start.elapsed().as_nanos() as f64 / 1e6 * rate) as u64
    }

    /// A time of the card's on the clock on the wall.
    fn wall(&self, at: u64, rate: f64) -> f64 {
        let wall = self.wall.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros() as f64;
        wall + (at as f64 - self.zero.load(Relaxed) as f64) / rate * 1000.0
    }

    /// The end of a `W` line for list `number`, before which the queue stood still from `since` on.
    fn says(&self, number: usize, since: u64, rate: f64) -> String {
        let ms = |t: u64| (t as f64 - since as f64) / rate;
        let of = |i: usize| match self.lists[number][i].load(Relaxed) {
            0 => "?".into(),
            t => format!("{:.2}", ms(t)),
        };
        let mut w = lock(&self.now);
        let waits: Vec<String> = w.of.remove(&number).unwrap_or_default().into_iter().map(|(address, value)| match (w.told.get(&address), w.wrote.get(&address)) {
            _ if address == BESIDE_IT => "b".into(),
            (Some(told), _) if told.iter().any(|t| t.0 >= value) => format!("t{:.2}", ms(told.iter().find(|t| t.0 >= value).map_or(0, |t| t.1))),
            (_, Some(queue)) => format!("q{queue}"),
            _ => "?".into(),
        }).collect();
        let wall = self.wall.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros() as f64;
        let when = wall + (since as f64 - self.zero.load(Relaxed) as f64) / rate * 1000.0;
        format!("{} {} {} {when:.0}", of(0), of(1), if waits.is_empty() { "-".into() } else { waits.join(",") })
    }
}

/// What the card counted in stretches of draws, to tell what their time goes to. In the file of single frames: `G <kind> <ms> <draws> <threads of mesh programs>
/// <triangles> <of them not cut away> <pixels shaded>`.
struct Counts {
    heap: ID3D12QueryHeap,
    answers: ID3D12Resource,
    seen: usize,
    /// Of each list: whether the last one still counts, and for each its mark and its draws.
    lists: Vec<Mutex<(bool, Vec<(usize, u64)>)>>,
}

impl Counts {
    /// Stretches of a list at most.
    const EACH: usize = 8;
    const SIZE: usize = size_of::<D3D12_QUERY_DATA_PIPELINE_STATISTICS1>();

    fn new(device: &ID3D12Device) -> Result<Counts, String> {
        let count = (LISTS * Self::EACH) as u32;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
        let desc = super::space::buffer_desc(u64::from(count) * Self::SIZE as u64, D3D12_RESOURCE_FLAG_NONE);
        let (mut queries, mut answers): (Option<ID3D12QueryHeap>, Option<ID3D12Resource>) = (None, None);
        // SAFETY: plain creations; the descriptions live for the calls. The buffer stays mapped as long as it lives.
        unsafe {
            let of = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS1, Count: count, NodeMask: 0 };
            device.CreateQueryHeap(&of, &mut queries).map_err(err("counts"))?;
            device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut answers)
                .map_err(err("room for counts"))?;
            let (heap, answers) = (queries.ok_or("no counts")?, answers.ok_or("no room for counts")?);
            let mut seen = std::ptr::null_mut();
            answers.Map(0, None, Some(&mut seen)).map_err(err("counts for the processor"))?;
            Ok(Counts { heap, answers, seen: seen as usize, lists: (0..LISTS).map(|_| Mutex::default()).collect() })
        }
    }

    /// The stretch that counts ends here.
    fn ends(&self, open: &Open, list: &mut (bool, Vec<(usize, u64)>)) {
        if std::mem::take(&mut list.0) {
            let n = (open.number * Self::EACH + list.1.len() - 1) as u32;
            // SAFETY: a list that is open, where this one was begun.
            unsafe { open.list.EndQuery(&self.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS1, n) };
        }
    }
}

/// The file of single frames: `F <frame> <ms from the end of the last one to its own on the graphics queue> <graphics queue's ms> <compute queues' ms>`, then
/// ` <queue><kind>=<ms>` for each kind that took a hundredth of a millisecond, and what its structures were made of ([`MADE`]); `K <kind> <name>` before a kind is there the
/// first time. `W <frame> <ms> <kind before> <kind behind> <how far into the frame, ms> <list begun> <list handed over> <waits> <when>`: the graphics queue did nothing between two of
/// its lists for a tenth of a millisecond and more; the times of the list behind are ms from the start of the pause (below zero: before it). Waits: what the queue was told to wait
/// for before that list, by commas: `t<ms>` a word the processor wrote then, `q<n>` one of queue n's, `b` what runs beside it, `?` a word nobody was seen to write; `-` none. When: the start of the pause, microseconds since 1970.
/// `S <frame> <ms> <frame it waited for> <queue> <which end of a batch in that frame> <thread> <when>`: a thread of the engine's slept until the card was through with a batch.
/// `L <frame> <queue> <begun> <closed> <handed over> <card begins> <card ends> <first kind> <last kind> <thread>`: each list, microseconds since 1970 (`LARP_PC_RENDER_LISTS=1`). A list belongs to the frame it was begun in, whenever the card is through with it. (Until 12/27/2026 a line had what the card was done with between two ends of
/// frames: a long frame had half of the next one in it, and every pass seemed to take longer in it.)
struct Frames {
    file: std::io::BufWriter<std::fs::File>,
    number: u64,
    said: std::collections::HashSet<u64>,
    /// Those that are not written yet, by number.
    now: std::collections::BTreeMap<u64, Frame>,
    /// When the last one that was written ended on the graphics queue.
    ended: u64,
}

#[derive(Default)]
struct Frame {
    kinds: HashMap<(usize, u64), u64>,
    busy: [u64; 2],
    ended: u64,
    made: [u64; 7],
    /// Pauses between lists of the graphics queue: ticks, the kinds before and behind, and when.
    pauses: Vec<(u64, u64, u64, u64, String)>,
}

/// The frame that is recorded now, for [`Clock::mark`].
static FRAME: AtomicU64 = AtomicU64::new(0);

impl Frames {
    /// So many frames later all of one is there. (The card is three behind at the most.)
    const LATER: u64 = 8;

    fn wanted() -> Option<Mutex<Frames>> {
        let path = std::env::var_os("LARP_PC_RENDER_TIMES_FILE")?;
        let file = std::fs::File::create(&path).inspect_err(|why| tracing::warn!(%why, "PC renderer: no file for the frames' times")).ok()?;
        let file = std::io::BufWriter::with_capacity(1 << 20, file);
        Some(Mutex::new(Frames { file, number: 0, said: Default::default(), now: Default::default(), ended: 0 }))
    }

    /// The frame that was recorded until now is over.
    fn ends(&mut self, names: &HashMap<u64, String>, rate: f64) {
        self.now.entry(self.number).or_default().made = MADE.each_ref().map(|n| n.swap(0, Relaxed));
        self.number += 1;
        FRAME.store(self.number, Relaxed);
        while let Some(first) = self.now.first_entry()
            && first.key() + Self::LATER <= self.number
        {
            let (number, frame) = first.remove_entry();
            self.writes(number, frame, names, rate);
        }
        // (A title that ends does not take its statics down.)
        if self.number % 30 == 0 {
            let _ = self.file.flush();
        }
    }

    fn writes(&mut self, number: u64, frame: Frame, names: &HashMap<u64, String>, rate: f64) {
        let ms = |ticks: u64| ticks as f64 / rate;
        let mut all: Vec<_> = frame.kinds.into_iter().filter(|(_, ticks)| ms(*ticks) >= 0.01).collect();
        all.sort_unstable();
        let mut text = String::new();
        for ((_, kind), _) in &all {
            if self.said.insert(*kind) {
                text += &format!("K {kind:x} {}\n", names.get(kind).map_or("?", |n| n.as_str()));
            }
        }
        for (ticks, before, behind, at, why) in &frame.pauses {
            text += &format!("W {number} {:.3} {before:x} {behind:x} {:.3} {why}\n", ms(*ticks), ms(at.saturating_sub(self.ended)));
        }
        let took = if self.ended == 0 { 0 } else { frame.ended.saturating_sub(self.ended) };
        self.ended = self.ended.max(frame.ended);
        text += &format!("F {number} {:.3} {:.3} {:.3}", ms(took), ms(frame.busy[0]), ms(frame.busy[1]));
        for ((queue, kind), ticks) in &all {
            text += &format!(" {queue}{kind:x}={:.3}", ms(*ticks));
        }
        text += &format!(" made={}\n", frame.made.map(|n| n.to_string()).join(","));
        let _ = self.file.write_all(text.as_bytes());
    }
}

/// Since the last report.
#[derive(Default)]
struct Sums {
    frames: u64,
    queues: [Queue; 2],
    /// Ticks and stretches of a kind, by queue.
    kinds: HashMap<(usize, u64), (u64, u64)>,
    /// Lists beyond [`LISTS`].
    without: u64,
}

#[derive(Default, Clone, Copy)]
struct Queue {
    first: u64,
    last: u64,
    busy: u64,
    lists: u64,
    /// What the last list ended with.
    kind: u64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Clock {
    pub(crate) fn new(device: &ID3D12Device) -> Result<Clock, String> {
        let count = (MARKS * LISTS) as u32;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_READBACK, ..Default::default() };
        let desc = super::space::buffer_desc(u64::from(count) * 8, D3D12_RESOURCE_FLAG_NONE);
        // SAFETY: plain creations; the descriptions live for the calls. The buffer stays mapped as long as it lives.
        unsafe {
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default()).map_err(err("a queue to ask"))?;
            let rate = queue.GetTimestampFrequency().map_err(err("the card's clock"))? as f64 / 1000.0;
            let mut marks: Option<ID3D12QueryHeap> = None;
            let of = D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: count, NodeMask: 0 };
            device.CreateQueryHeap(&of, &mut marks).map_err(err("timestamps"))?;
            let mut answers: Option<ID3D12Resource> = None;
            device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut answers)
                .map_err(err("room for timestamps"))?;
            let (heap, answers) = (marks.ok_or("no timestamps")?, answers.ok_or("no room for timestamps")?);
            let mut seen = std::ptr::null_mut();
            answers.Map(0, None, Some(&mut seen)).map_err(err("timestamps for the processor"))?;
            Ok(Clock { heap, answers, seen: seen as usize, rate, sums: Mutex::default(), names: Mutex::default(), frames: Frames::wanted(), counts: None, begun: (0..LISTS).map(|_| AtomicU64::new(0)).collect(), why: Why::new(queue) })
        }
    }

    /// What is recorded from here on is work of this kind; `name` says what that is, the first time.
    pub(crate) fn mark(&self, open: &mut Open, kind: u64, name: impl FnOnce() -> String) {
        if open.number < LISTS && open.marks.len() >= MARKS - 1 && open.marks.last() != Some(&kind) {
            FULL.fetch_add(1, Relaxed);
        }
        if open.number >= LISTS || open.marks.len() >= MARKS - 1 || open.marks.last() == Some(&kind) {
            if let Some(c) = self.counts.as_ref().filter(|_| open.number < LISTS) {
                let mut list = lock(&c.lists[open.number]);
                if list.0 && let Some(last) = list.1.last_mut() {
                    last.1 += 1;
                }
            }
            return;
        }
        if open.marks.is_empty() {
            self.begun[open.number].store(FRAME.load(Relaxed), Relaxed);
            if self.frames.is_some() {
                self.why.lists[open.number][0].store(self.why.time(self.rate), Relaxed);
                self.why.lists[open.number][1].store(0, Relaxed);
            }
        }
        if let Some(c) = &self.counts {
            let mut list = lock(&c.lists[open.number]);
            if open.marks.is_empty() {
                *list = Default::default();
            }
            c.ends(open, &mut list);
        }
        // SAFETY: a list that is open; a place of its own in the heap.
        unsafe { open.list.EndQuery(&self.heap, D3D12_QUERY_TYPE_TIMESTAMP, (open.number * MARKS + open.marks.len()) as u32) };
        open.marks.push(kind);
        let mut names = lock(&self.names);
        let name = names.entry(kind).or_insert_with(name);
        if let Some(c) = &self.counts
            && name.starts_with("draws")
        {
            let mut list = lock(&c.lists[open.number]);
            if list.1.len() < Counts::EACH {
                let n = (open.number * Counts::EACH + list.1.len()) as u32;
                // SAFETY: a list for graphics that is open; a place of its own in the heap.
                unsafe { open.list.BeginQuery(&c.heap, D3D12_QUERY_TYPE_PIPELINE_STATISTICS1, n) };
                list.1.push((open.marks.len() - 1, 1));
                list.0 = true;
            }
        }
    }

    /// The list is closed next.
    pub(crate) fn close(&self, open: &mut Open) {
        if open.marks.is_empty() {
            return;
        }
        if self.why.each && open.number < LISTS {
            // SAFETY: a plain query.
            let me = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
            self.why.lists[open.number][2].store(self.why.time(self.rate), Relaxed);
            self.why.lists[open.number][3].store(me.into(), Relaxed);
        }
        if let Some(c) = self.counts.as_ref().filter(|_| open.number < LISTS) {
            let mut list = lock(&c.lists[open.number]);
            c.ends(open, &mut list);
            let first = open.number * Counts::EACH;
            if !list.1.is_empty() {
                // SAFETY: a list that is open; the answers have a place for each.
                unsafe {
                    open.list.ResolveQueryData(
                        &c.heap,
                        D3D12_QUERY_TYPE_PIPELINE_STATISTICS1,
                        first as u32,
                        list.1.len() as u32,
                        &c.answers,
                        (first * Counts::SIZE) as u64,
                    )
                };
            }
        }
        let first = (open.number * MARKS) as u32;
        let count = open.marks.len() as u32;
        // SAFETY: as above; the answers have a place for each.
        unsafe {
            open.list.EndQuery(&self.heap, D3D12_QUERY_TYPE_TIMESTAMP, first + count);
            open.list.ResolveQueryData(&self.heap, D3D12_QUERY_TYPE_TIMESTAMP, first, count + 1, &self.answers, u64::from(first) * 8);
        }
    }

    /// These lists go to the graphics queue now, those of them that did not yet.
    pub(crate) fn handed(&self, lists: impl Iterator<Item = usize>) {
        if self.frames.is_none() {
            return;
        }
        let now = self.why.time(self.rate);
        let mut waits = None;
        for number in lists.filter(|n| *n < LISTS) {
            if self.why.lists[number][1].compare_exchange(0, now, Relaxed, Relaxed).is_ok() {
                let mut w = lock(&self.why.now);
                let of = waits.take().unwrap_or_else(|| std::mem::take(&mut w.waits));
                w.of.insert(number, of);
            }
        }
    }

    /// The graphics queue is told to wait for a word, or for [`BESIDE_IT`].
    pub(crate) fn waits(&self, address: u64, value: u64) {
        if self.frames.is_some() {
            lock(&self.why.now).waits.push((address, value));
        }
    }

    /// A batch of queue `which` ends; `word` says `value` when the card is through.
    pub(crate) fn batch_ends(&self, word: u64, value: u64, which: usize) {
        if self.frames.is_none() {
            return;
        }
        let frame = FRAME.load(Relaxed);
        let mut w = lock(&self.why.now);
        w.ended = if w.ended.0 == frame { (frame, w.ended.1 + 1) } else { (frame, 0) };
        let nth = w.ended.1;
        let ends = w.ends.entry(word).or_default();
        ends.push_back((value, frame, which, nth));
        if ends.len() > 64 {
            ends.pop_front();
        }
    }

    /// A thread of the engine's slept since `since` until `word` said `value`.
    pub(crate) fn slept(&self, word: u64, value: u64, since: Instant) {
        let Some(f) = &self.frames else { return };
        let of = lock(&self.why.now).ends.get(&word).and_then(|e| e.iter().find(|e| e.0 >= value).copied());
        let (_, frame, queue, nth) = of.unwrap_or((0, 0, 9, 0));
        let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros();
        let me: String = format!("{:?}", std::thread::current().id()).chars().filter(char::is_ascii_digit).collect();
        let text = format!("S {} {:.3} {frame} {queue} {nth} {me} {when}\n", FRAME.load(Relaxed), since.elapsed().as_secs_f64() * 1000.0);
        let _ = lock(f).file.write_all(text.as_bytes());
    }

    /// The processor wrote a word, or queue `by` will.
    pub(crate) fn writes(&self, address: u64, value: u64, by: Option<usize>) {
        if self.frames.is_none() {
            return;
        }
        let now = self.why.time(self.rate);
        let mut w = lock(&self.why.now);
        match by {
            Some(queue) => {
                w.wrote.insert(address, queue);
            }
            None => {
                let told = w.told.entry(address).or_default();
                told.push_back((value, now));
                if told.len() > 16 {
                    told.pop_front();
                }
            }
        }
    }

    /// The card is through with list `number`, which ran on `queue` behind those that were told of before.
    pub(crate) fn landed(&self, queue: usize, number: usize, marks: &[u64]) {
        let mut s = lock(&self.sums);
        if number >= LISTS || marks.is_empty() {
            s.without += 1;
            return;
        }
        // SAFETY: the answers of this list, which the card has written: its list is through, and is not used again before this call is.
        let at = unsafe { std::slice::from_raw_parts((self.seen as *const u64).add(number * MARKS), marks.len() + 1) };
        for (i, &kind) in marks.iter().enumerate() {
            let k = s.kinds.entry((queue, kind)).or_default();
            k.0 += at[i + 1].saturating_sub(at[i]);
            k.1 += 1;
        }
        if let Some(f) = &self.frames {
            let mut f = lock(f);
            let frame = f.now.entry(self.begun[number].load(Relaxed)).or_default();
            for (i, &kind) in marks.iter().enumerate() {
                *frame.kinds.entry((queue, kind)).or_default() += at[i + 1].saturating_sub(at[i]);
            }
            if queue == 0 {
                frame.ended = frame.ended.max(at[marks.len()]);
            }
            if let Some(c) = &self.counts {
                let list = std::mem::take(&mut *lock(&c.lists[number]));
                // SAFETY: as above.
                let says = unsafe { std::slice::from_raw_parts((c.seen as *const D3D12_QUERY_DATA_PIPELINE_STATISTICS1).add(number * Counts::EACH), list.1.len()) };
                for (&(i, draws), s) in list.1.iter().zip(says).filter(|((i, _), _)| *i < marks.len()) {
                    let ms = at[i + 1].saturating_sub(at[i]) as f64 / self.rate;
                    let text = format!("G {:x} {ms:.4} {draws} {} {} {} {}\n", marks[i], s.MSInvocations, s.CInvocations, s.CPrimitives, s.PSInvocations);
                    let _ = f.file.write_all(text.as_bytes());
                }
            }
        }
        let q = &mut s.queues[queue];
        let (from, to) = (at[0], at[marks.len()]);
        if let Some(f) = self.frames.as_ref().filter(|_| self.why.each) {
            let [begun, handed, closed, thread] = self.why.lists[number].each_ref().map(|t| t.load(Relaxed));
            let [begun, closed, handed, from, to] = [begun, closed, handed, from, to].map(|t| self.why.wall(t, self.rate));
            let text = format!(
                "L {} {queue} {begun:.0} {closed:.0} {handed:.0} {from:.0} {to:.0} {:x} {:x} {thread}\n",
                self.begun[number].load(Relaxed),
                marks[0],
                marks[marks.len() - 1]
            );
            let _ = lock(f).file.write_all(text.as_bytes());
        }
        if q.lists == 0 {
            (q.first, q.last) = (from, from);
        }
        q.lists += 1;
        let (still, before) = (from.saturating_sub(q.last), std::mem::replace(&mut q.kind, marks[marks.len() - 1]));
        let busy = to.saturating_sub(from.max(q.last));
        q.busy += busy;
        q.last = q.last.max(to);
        if let Some(f) = &self.frames {
            let mut f = lock(f);
            let frame = f.now.entry(self.begun[number].load(Relaxed)).or_default();
            frame.busy[queue] += busy;
            if queue == 0 && still as f64 / self.rate >= 0.1 {
                frame.pauses.push((still, before, marks[0], from, self.why.says(number, from - still, self.rate)));
            }
        }
    }

    pub(crate) fn frame(&self) {
        lock(&self.sums).frames += 1;
        if let Some(f) = &self.frames {
            self.why.looks(self.rate);
            lock(f).ends(&lock(&self.names), self.rate);
        }
    }

    /// The time since the last report, per frame.
    pub(crate) fn line(&self) -> String {
        let s = std::mem::take(&mut *lock(&self.sums));
        let names = lock(&self.names);
        let frames = s.frames.max(1) as f64;
        let ms = |ticks: u64| ticks as f64 / self.rate / frames;
        let mut text = format!("the card's time per frame over {} frames ({} lists had no clock, {} marks did not fit):", s.frames, s.without, FULL.swap(0, Relaxed));
        for (n, q) in s.queues.iter().enumerate() {
            let mut kinds: Vec<(u64, u64, u64)> = s.kinds.iter().filter(|((of, _), _)| *of == n).map(|((_, k), (t, c))| (*t, *c, *k)).collect();
            kinds.sort_by_key(|k| std::cmp::Reverse(k.0));
            let shown = kinds.len().min(named(n));
            text.push_str(&format!(
                " the {} queue worked {:.2} ms of {:.2} in {:.0} lists, {:.2} ms of it in {} kinds more than these:",
                ["graphics", "compute"][n],
                ms(q.busy),
                ms(q.last - q.first),
                q.lists as f64 / frames,
                ms(kinds[shown..].iter().map(|k| k.0).sum()),
                kinds.len() - shown,
            ));
            for (ticks, count, kind) in &kinds[..shown] {
                let name = names.get(kind).map_or("?", |n| n.as_str());
                text.push_str(&format!(" | {:.3} ms ({:.1}x) {name}", ms(*ticks), *count as f64 / frames));
            }
            text.push(';');
        }
        text
    }
}

// SAFETY: D3D12 objects are free-threaded; a list's place among the answers is its own.
unsafe impl Send for Clock {}
// SAFETY: as above.
unsafe impl Sync for Clock {}

static CLOCK: OnceLock<Option<Clock>> = OnceLock::new();

/// 0: no clock is wanted.
pub(crate) fn wanted() -> u32 {
    static WANTED: OnceLock<u32> = OnceLock::new();
    *WANTED.get_or_init(|| std::env::var("LARP_PC_RENDER_TIMES").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(0))
}

/// Kinds a report names of a queue.
fn named(queue: usize) -> usize {
    static ALL: OnceLock<Option<usize>> = OnceLock::new();
    ALL.get_or_init(|| std::env::var("LARP_PC_RENDER_TIMES_NAMED").ok()?.trim().parse().ok()).unwrap_or(NAMED[queue])
}

/// Starts the clock, if one is wanted.
pub(crate) fn start(device: &ID3D12Device) {
    CLOCK.get_or_init(|| {
        if wanted() == 0 {
            return None;
        }
        let mut clock = Clock::new(device).inspect_err(|why| tracing::warn!(why, "PC renderer: no clock of the card's")).ok()?;
        if clock.frames.is_some() && std::env::var("LARP_PC_RENDER_COUNTS").is_ok_and(|v| v.trim() == "1") {
            clock.counts = Counts::new(device).inspect_err(|why| tracing::warn!(why, "PC renderer: no counts of the card's")).ok();
        }
        Some(clock)
    });
}

/// The clock, if it runs.
#[inline]
pub(crate) fn running() -> Option<&'static Clock> {
    CLOCK.get()?.as_ref()
}

#[cfg(test)]
mod tests {
    use super::super::testgpu::Gpu;
    use super::*;
    use windows::core::Interface;

    /// Lists with work of two kinds: each has its time, the queue's is no more than from the first list's beginning to the last one's end, and a report
    /// begins anew.
    #[test]
    fn a_list_says_how_long_the_card_took_for_each_kind_of_work() {
        let Some(gpu) = Gpu::get() else { return };
        let clock = Clock::new(&gpu.device).expect("a clock");
        let bytes = 32 << 20;
        let made = |n: u8| super::super::testgpu::committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, bytes, [D3D12_RESOURCE_FLAG_NONE; 2][usize::from(n)]);
        let (from, to) = (made(0), made(1));
        for number in [3usize, 7] {
            let mut marks = Vec::new();
            gpu.run(|list| {
                let mut open = Open { list: list.cast().unwrap(), number, name: 0, marks: Vec::new(), crumbs: Vec::new(), beside: false, early: false, rays: false, upscales: false, part: Default::default() };
                clock.mark(&mut open, 11, || "a large copy".into());
                // SAFETY: buffers of this size; nobody else uses them.
                unsafe { open.list.CopyBufferRegion(&to, 0, &from, 0, bytes) };
                clock.mark(&mut open, 11, || unreachable!("it is the same kind"));
                clock.mark(&mut open, 12, || "a small one".into());
                // SAFETY: as above.
                unsafe { open.list.CopyBufferRegion(&to, 0, &from, 0, 256) };
                clock.close(&mut open);
                marks = open.marks;
            });
            assert_eq!(marks, [11, 12]);
            clock.landed(0, number, &marks);
        }
        clock.landed(1, LISTS, &[11]);
        (0..2).for_each(|_| clock.frame());
        {
            let s = lock(&clock.sums);
            let (large, small, q) = (s.kinds[&(0, 11)], s.kinds[&(0, 12)], s.queues[0]);
            assert_eq!((large.1, small.1, q.lists, s.without), (2, 2, 2, 1));
            assert!(large.0 > small.0, "{large:?} {small:?}");
            assert!(q.busy >= large.0 && q.busy <= q.last - q.first, "{} of {}", q.busy, q.last - q.first);
        }
        let line = clock.line();
        assert!(line.contains("over 2 frames") && line.contains("a large copy") && line.contains("a small one"), "{line}");
        assert!(clock.line().contains("over 0 frames") && lock(&clock.sums).kinds.is_empty());
        let said = gpu.complaints();
        assert!(said.is_empty(), "{}", said.join(" | "));
    }
}
