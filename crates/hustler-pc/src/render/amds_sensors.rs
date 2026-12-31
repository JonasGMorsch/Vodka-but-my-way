//! How busy a Radeon card is, by AMD's driver (its library `atiadlxx.dll`, which comes with it): with everything that draws, not only the game.
//! A thread of its own asks twice a second; whoever wants to know gets the last answer.
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{PCSTR, s, w};

/// `ADLPMLogDataOutput`: for each sensor whether the card has it, and what it says.
#[repr(C)]
struct Sensors {
    bytes: i32,
    all: [[i32; 2]; 256],
}

/// `ADL_PMLOG_INFO_ACTIVITY_GFX`: percent.
const BUSY: usize = 19;

type Context = *mut c_void;
type Ask = unsafe extern "C" fn(Context, i32, *mut Sensors) -> i32;

/// The library's own memory comes from us, and it never gives any back that matters here.
extern "system" fn memory(bytes: i32) -> *mut c_void {
    let words = vec![0u64; bytes.max(8) as usize / 8 + 1].into_boxed_slice();
    Box::into_raw(words).cast()
}

struct Card {
    ask: Ask,
    context: Context,
    adapter: i32,
}

// SAFETY: one thread has it.
unsafe impl Send for Card {}

impl Card {
    fn find() -> Option<Card> {
        // SAFETY: the driver's library out of Windows' own folder, and its functions as its header has them.
        unsafe {
            let library = LoadLibraryExW(w!("atiadlxx.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let of = |name: PCSTR| GetProcAddress(library, name);
            type Begin = unsafe extern "C" fn(extern "system" fn(i32) -> *mut c_void, i32, *mut Context) -> i32;
            type Count = unsafe extern "C" fn(Context, *mut i32) -> i32;
            let begin: Begin = std::mem::transmute(of(s!("ADL2_Main_Control_Create"))?);
            let count: Count = std::mem::transmute(of(s!("ADL2_Adapter_NumberOfAdapters_Get"))?);
            let ask: Ask = std::mem::transmute(of(s!("ADL2_New_QueryPMLogData_Get"))?);
            let (mut context, mut n) = (std::ptr::null_mut(), 0);
            if begin(memory, 1, &mut context) != 0 || count(context, &mut n) != 0 {
                return None;
            }
            (0..n.min(64)).map(|adapter| Card { ask, context, adapter }).find(|c| c.busy().is_some())
        }
    }

    fn busy(&self) -> Option<f32> {
        let mut said = Sensors { bytes: size_of::<Sensors>() as i32, all: [[0; 2]; 256] };
        // SAFETY: as in [`Card::find`]; room for all sensors there are.
        let answer = unsafe { (self.ask)(self.context, self.adapter, &mut said) };
        let [there, percent] = said.all[BUSY];
        (answer == 0 && there != 0 && (0..=100).contains(&percent)).then_some(percent as f32)
    }
}

/// What the driver says is of one moment: 97, 60, 93 while the card did the same all along (12/31/2026). So the mean of the last two seconds is told.
#[derive(Default)]
struct Lately {
    said: std::collections::VecDeque<f32>,
}

impl Lately {
    const MOST: usize = 8;

    /// The mean with this one; no number where the driver has none any more.
    fn with(&mut self, now: Option<f32>) -> f32 {
        let Some(now) = now else {
            self.said.clear();
            return f32::NAN;
        };
        self.said.push_back(now);
        if self.said.len() > Self::MOST {
            self.said.pop_front();
        }
        self.said.iter().sum::<f32>() / self.said.len() as f32
    }
}

/// In percent, of the last two seconds; `None`: no card of AMD's says so (yet).
pub(super) fn busy() -> Option<f32> {
    static LAST: AtomicU32 = AtomicU32::new(f32::NAN.to_bits());
    static ASKS: OnceLock<()> = OnceLock::new();
    ASKS.get_or_init(|| {
        let work = || {
            let Some(card) = Card::find() else { return };
            let mut lately = Lately::default();
            loop {
                LAST.store(lately.with(card.busy()).to_bits(), Relaxed);
                std::thread::sleep(Duration::from_millis(250));
            }
        };
        let _ = std::thread::Builder::new().name("pc-card-busy".into()).spawn(work);
    });
    Some(f32::from_bits(LAST.load(Relaxed))).filter(|b| !b.is_nan())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_moment_does_not_swing_the_number() {
        let mut lately = Lately::default();
        assert_eq!(lately.with(Some(90.0)), 90.0);
        (0..7).for_each(|_| drop(lately.with(Some(90.0))));
        assert_eq!(lately.with(Some(50.0)), 85.0);
        // (Eight later ones, and it is forgotten.)
        assert_eq!((0..8).map(|_| lately.with(Some(90.0))).last(), Some(90.0));
        assert!(lately.with(None).is_nan());
        assert_eq!(lately.with(Some(10.0)), 10.0);
    }

    /// For people: what it says, and how long that takes.
    #[test]
    #[ignore = "a measurement"]
    fn what_the_driver_says() {
        let Some(card) = Card::find() else { return println!("no card of AMD's") };
        for _ in 0..5 {
            let began = std::time::Instant::now();
            let busy = card.busy();
            println!("adapter {}: {busy:?} percent, asked in {:?}", card.adapter, began.elapsed());
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}
