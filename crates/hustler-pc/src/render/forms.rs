//! Other forms of compute programs beside the pack's, each timed on the card in the game's own frames. For tests only.
//!
//! `LARP_PC_FORMS=<folder>` with `<hash>.<n>.dxil`, n from 1: the same program by other rules of the translator, with the same bindings. As soon as the
//! pipeline of a program is made, those of its forms are made behind it, by threads of their own. After every report of the card's times (`LARP_PC_RENDER_EVERY` frames) all
//! programs take their next form at once; a program with fewer forms than the turn has numbers runs as the pack has it, and so all do at turn 0. The
//! report says which turn it was: so one start, standing still, times hundreds of forms, each against its own program a few seconds before and after.
//! `LARP_PC_FORM_TURNS=<n>`: so many turns in a round (else as many as the program with the most forms has, and 0).
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use windows::Win32::Graphics::Direct3D12::ID3D12PipelineState;

/// The files by program and number.
static FILES: LazyLock<HashMap<u64, Vec<(u32, PathBuf)>>> = LazyLock::new(|| {
    let mut all: HashMap<u64, Vec<(u32, PathBuf)>> = HashMap::new();
    let Some(folder) = std::env::var_os("LARP_PC_FORMS") else { return all };
    for file in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        if let Some((hash, n)) = named(&file.file_name().to_string_lossy()) {
            all.entry(hash).or_default().push((n, file.path()));
        }
    }
    let forms: usize = all.values().map(Vec::len).sum();
    tracing::warn!(folder = %PathBuf::from(folder).display(), programs = all.len(), forms, "PC renderer: a test: compute programs run in other forms by turns");
    all
});
static TURN: AtomicU32 = AtomicU32::new(0);
static MADE: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);

fn named(file: &str) -> Option<(u64, u32)> {
    let (hash, n) = file.strip_suffix(".dxil")?.split_once('.')?;
    let n = n.parse().ok().filter(|&n| n > 0)?;
    (hash.len() == 16).then(|| u64::from_str_radix(hash, 16).ok().map(|h| (h, n))).flatten()
}

/// How many turns a round has.
fn turns() -> u32 {
    static ALL: LazyLock<u32> = LazyLock::new(|| {
        let most = FILES.values().flatten().map(|(n, _)| n + 1).max().unwrap_or(1);
        std::env::var("LARP_PC_FORM_TURNS").ok().and_then(|n| n.trim().parse().ok()).filter(|&n| n > 0).unwrap_or(most)
    });
    *ALL
}

/// The other forms of one pipeline, by number.
#[derive(Default)]
pub(super) struct Forms(OnceLock<Vec<OnceLock<ID3D12PipelineState>>>);

type Job = Box<dyn FnOnce() + Send>;

/// Forms are made by threads of their own: nobody who waits for a pipeline has to wait for its forms too.
fn beside(job: Job) {
    static QUEUE: LazyLock<Mutex<Sender<Job>>> = LazyLock::new(|| {
        let (to, from) = channel::<Job>();
        let from = Arc::new(Mutex::new(from));
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            let from = from.clone();
            let work = move || {
                loop {
                    let job = from.lock().unwrap_or_else(PoisonError::into_inner).recv();
                    let Ok(job) = job else { return };
                    job();
                }
            };
            let _ = std::thread::Builder::new().name("pc-forms".into()).spawn(work);
        }
        Mutex::new(to)
    });
    let _ = QUEUE.lock().unwrap_or_else(PoisonError::into_inner).send(job);
}

impl Forms {
    /// How many numbers there are for program `hash`, once: none if it has no forms, or somebody has them made already.
    fn room(&self, hash: u64) -> Option<&'static [(u32, PathBuf)]> {
        let files = FILES.get(&hash)?;
        let most = files.iter().map(|(n, _)| *n as usize).max()?;
        self.0.set((0..=most).map(|_| OnceLock::new()).collect()).ok()?;
        Some(files)
    }

    fn put(&self, n: u32, file: &Path, made: Result<ID3D12PipelineState, String>) {
        match made {
            Ok(state) => {
                // (The log must not fall silent while hundreds are compiled: whoever watches takes that for a hang.)
                let made = MADE.fetch_add(1, Relaxed) + 1;
                if made % 50 == 0 {
                    tracing::info!(made, "PC renderer: forms of programs are being made");
                }
                if let Some(place) = self.0.get().and_then(|all| all.get(n as usize)) {
                    let _ = place.set(state);
                }
            }
            Err(why) => {
                REFUSED.fetch_add(1, Relaxed);
                tracing::warn!(why, file = %file.display(), "PC renderer: a form of a program cannot be made");
            }
        }
    }

    /// The one whose turn it is. None: the pack's own.
    #[inline]
    pub(super) fn now(&self) -> Option<&ID3D12PipelineState> {
        self.0.get()?.get(TURN.load(Relaxed) as usize)?.get()
    }
}

/// Has the forms of program `hash` made, if there are any: `of` finds them in what `whose` is, `make` has the code of one.
pub(super) fn make<T: Send + Sync + 'static>(
    whose: &Arc<T>,
    hash: u64,
    of: fn(&T) -> &Forms,
    make: impl Fn(&T, &[u8]) -> Result<ID3D12PipelineState, String> + Send + Sync + 'static,
) {
    let Some(files) = of(whose).room(hash) else { return };
    let make = Arc::new(make);
    for (n, file) in files {
        let (whose, make) = (whose.clone(), make.clone());
        beside(Box::new(move || {
            let code = std::fs::read(file).map_err(|e| e.to_string()).and_then(|code| if code.starts_with(b"DXBC") { Ok(code) } else { Err("no program".to_owned()) });
            of(&whose).put(*n, file, code.and_then(|code| make(&whose, &code)));
        }));
    }
}

/// Behind a report: what it was a report of, and on to the next turn.
pub(super) fn turn() -> Option<String> {
    if FILES.is_empty() {
        return None;
    }
    let now = TURN.load(Relaxed);
    TURN.store((now + 1) % turns(), Relaxed);
    Some(format!("the times above are of turn {now} of {}; {} forms made, {} refused", turns(), MADE.load(Relaxed), REFUSED.load(Relaxed)))
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn a_file_says_its_program_and_number() {
        assert_eq!(named("a53a7977fe762268.12.dxil"), Some((0xa53a_7977_fe76_2268, 12)));
        for other in ["a53a7977fe762268.0.dxil", "a53a7977fe762268.dxil", "a53a7977.1.dxil", "a53a7977fe762268.1.bindings", "x.1.dxil"] {
            assert_eq!(named(other), None, "{other}");
        }
    }
}
