//! How large the title draws its world under its temporal upscaler (the player's "Upscaler mode"; `LARP_PC_SCALE` wins over it).
//!
//! The title draws at two thirds of the output's width and height and leaves the rest to an upscaler of its own: a number in the code that
//! sets that upscaler up. A console that shows 3840x2160 draws 2560x1440 that way; a PC that shows 2560x1440 gets 1706x960. With
//! `LARP_PC_SCALE=1` it draws every pixel of the output, and its upscaler is left with what it does besides, the smoothing of edges. The
//! title makes its targets for the number it finds, so it is changed before the title runs.
//!
//! It can be changed while the title runs as well ("Upscaler mode" of F10). The title makes all its targets anew when one of its own settings wants
//! that, at the end of a frame, and the first thing it does then is to ask for the sizes: there it finds the new number. A byte of the title's asks
//! for it, and it is set where the render thread begins a frame, for the title looks at the frame's end; set at another time, the title would do it
//! while its other thread is at the next frame already. `LARP_PC_SCALE_LIVE=0`: from the next start on only, as before.
//!
//! (After grumpyOrange, hustler-amd exp-dev a4c4cb5, GPL-3.0. The two places are Sauce's, `larp-game`.)
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::*};
use std::time::Instant;

/// The upscaler's settings: `mov dword ptr [rcx + 0x90], 0.6667`, in the image of the one build the crate knows.
const SETTING: usize = 0x28F_1E78;
const TWO_THIRDS: f32 = f32::from_bits(0x3F2A_AAAB);
/// What the title itself cuts a scale to.
const LEAST: f32 = 0.2;

/// The scale the title has, and the one it is to have: the bits of an `f32`, nought before it has one.
struct Changing {
    has: AtomicU32,
    wants: AtomicU32,
}

impl Changing {
    const fn new() -> Self {
        Self { has: AtomicU32::new(0), wants: AtomicU32::new(0) }
    }

    fn begins(&self, scale: f32) {
        self.wants.store(scale.to_bits(), Relaxed);
        self.has.store(scale.to_bits(), Release);
    }

    fn has(&self) -> Option<f32> {
        Some(self.has.load(Acquire)).filter(|&bits| bits != 0).map(f32::from_bits)
    }

    /// Whether that is another than was asked for before.
    fn ask(&self, scale: f32) -> bool {
        self.has().is_some() && self.wants.swap(scale.to_bits(), Relaxed) != scale.to_bits()
    }

    fn waits(&self) -> bool {
        self.wants.load(Relaxed) != self.has.load(Relaxed)
    }

    /// What was asked for counts from here on: the scale before, and that one.
    fn take(&self) -> Option<(f32, f32)> {
        let wants = self.wants.load(Relaxed);
        let had = self.has.swap(wants, AcqRel);
        (had != wants).then(|| (f32::from_bits(had), f32::from_bits(wants)))
    }

    /// It cannot be done.
    fn stays(&self, scale: f32) {
        self.begins(scale);
    }
}

static SCALE: Changing = Changing::new();
static BASE: AtomicUsize = AtomicUsize::new(0);
/// The title's byte that asks for all targets anew.
static REQUEST: AtomicUsize = AtomicUsize::new(0);
static O_SIZES: AtomicUsize = AtomicUsize::new(0);
static O_BEGINS: AtomicUsize = AtomicUsize::new(0);

/// The instruction that sets `scale`.
fn sets(scale: f32) -> [u8; 10] {
    let mut code = [0xC7, 0x81, 0x90, 0, 0, 0, 0, 0, 0, 0];
    code[6..].copy_from_slice(&scale.to_bits().to_le_bytes());
    code
}

/// What `LARP_PC_SCALE` asks for; `None`: the title's own.
fn asked(value: Option<&str>) -> Result<Option<f32>, String> {
    let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else { return Ok(None) };
    match value.parse::<f32>() {
        Ok(scale) if (LEAST..=1.0).contains(&scale) => Ok(Some(scale)),
        _ => Err(format!("LARP_PC_SCALE={value}: a scale is a number from {LEAST} to 1")),
    }
}

/// The variable's, or the player's.
fn chosen() -> Result<Option<f32>, String> {
    Ok(asked(std::env::var("LARP_PC_SCALE").ok().as_deref())?.or_else(crate::settings::drawn_part))
}

/// The part of the picture's width and height that is drawn, asked for or not: what the title has, once it has one.
pub(crate) fn wanted() -> Result<f32, String> {
    SCALE.has().map_or_else(|| Ok(chosen()?.unwrap_or(TWO_THIRDS)), Ok)
}

/// Whether it can be changed while the title runs.
pub(crate) fn live() -> bool {
    static LIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LIVE.get_or_init(|| std::env::var("LARP_PC_SCALE_LIVE").map_or(true, |v| v.trim() != "0"))
}

/// The player wants another (none: the title's own) while the title runs.
pub(crate) fn ask(scale: Option<f32>) {
    if REQUEST.load(Acquire) != 0 && !matches!(asked(std::env::var("LARP_PC_SCALE").ok().as_deref()), Ok(Some(_))) {
        let scale = scale.unwrap_or(TWO_THIRDS);
        SCALE.ask(scale);
    }
}

/// Something else that can only change where the title makes all its pictures anew: whether it wants to, and what does it, on the title's thread with
/// nothing on the way to the card.
pub struct Remade {
    pub waits: fn() -> bool,
    pub change: fn(),
}

static OTHERS: std::sync::Mutex<Vec<Remade>> = std::sync::Mutex::new(Vec::new());

/// Whether it can: not without [`install`]'s hooks (`LARP_PC_SCALE_LIVE=0`).
pub fn at_remaking(other: Remade) -> bool {
    let can = REQUEST.load(Acquire) != 0;
    if can {
        OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(other);
    }
    can
}

fn others_wait() -> bool {
    OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|o| (o.waits)())
}

/// The title is about to ask for its sizes, with nothing on the way to the card.
fn taken() -> Option<Instant> {
    let (had, wants) = SCALE.take()?;
    // SAFETY: the title's code, which this thread is about to run and no other one runs; the bytes are compared.
    match unsafe { larp_loader::patch(BASE.load(Relaxed) + SETTING, &sets(had), &sets(wants)) } {
        Ok(()) => {
            let memory = crate::render::card_memory_used().map_or(0, |[has, _]| has >> 20);
            tracing::info!("the title draws its world at {wants} of the output's width and height from here on ({had} before); the game has {memory} MiB of the card's memory");
            Some(Instant::now())
        }
        Err(why) => {
            tracing::error!("the title's scale stays {had}: {why}");
            SCALE.stays(had);
            None
        }
    }
}

extern "system" fn sizes() {
    OTHERS.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().filter(|o| (o.waits)()).for_each(|o| (o.change)());
    let began = taken();
    // SAFETY: the title's function, stored before this one could be called; it takes nothing.
    let original: extern "system" fn() = unsafe { std::mem::transmute(O_SIZES.load(Acquire)) };
    original();
    if let Some(began) = began {
        tracing::debug!("the title's sizes took {} us", began.elapsed().as_micros());
    }
}

/// The render thread begins a frame.
extern "system" fn begins(token: u64) -> u64 {
    crate::render::late::posted(token);
    // (Every change has the title give up all its pictures: the next one waits until most of those are gone.)
    if (SCALE.waits() || others_wait()) && crate::render::pictures_given_up() < crate::settings::GIVEN_UP {
        // SAFETY: the title's own byte, which its code sets in the same way.
        unsafe { (REQUEST.load(Relaxed) as *mut u8).write_volatile(1) };
    }
    // SAFETY: the title's function with its own argument, stored before this one could be called.
    let original: extern "system" fn(u64) -> u64 = unsafe { std::mem::transmute(O_BEGINS.load(Acquire)) };
    original(token)
}

/// Changes the scale, if one is asked for, and has it change later.
///
/// # Safety
/// The image at `base` is the build this crate is for, mapped, and none of its code runs yet.
pub unsafe fn install(base: usize) -> Result<(), String> {
    let scale = chosen()?;
    if let Some(scale) = scale {
        // SAFETY: the caller's; the bytes are compared first.
        unsafe { larp_loader::patch(base + SETTING, &sets(TWO_THIRDS), &sets(scale)) }.map_err(|e| format!("the title's scale: {e}"))?;
        tracing::info!("the title draws its world at {scale} of the output's width and height (its own: {TWO_THIRDS})");
    }
    if live() {
        SCALE.begins(scale.unwrap_or(TWO_THIRDS));
        BASE.store(base, Relaxed);
        // SAFETY: the caller's.
        unsafe { changes(base) }?;
    }
    Ok(())
}

/// # Safety
/// As [`install`].
unsafe fn changes(base: usize) -> Result<(), String> {
    let hooks = larp_game::hooks::hooks(crate::title::BUILD).ok_or("the title's scale: this build is not known")?;
    let (Some(mode), Some(frame)) = (&hooks.upscaler_mode, &hooks.post_frame_token) else {
        return Err("the title's scale: where this build makes its pictures anew is not known".into());
    };
    for (f, ours, original) in [(&mode.reset_sizes, sizes as *const () as usize, &O_SIZES), (frame, begins as *const () as usize, &O_BEGINS)] {
        // SAFETY: the caller's; the function of this build, compared before it is changed.
        unsafe { larp_loader::detour(base + f.rva, f.entry, f.rip_relative, ours, original) }.map_err(|e| format!("the title's scale at {:#x}: {e}", f.rva))?;
    }
    REQUEST.store(base + mode.reset_request, Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_scale_the_title_keeps_is_taken() {
        assert_eq!(asked(None), Ok(None));
        assert_eq!(asked(Some("  ")), Ok(None));
        assert_eq!(asked(Some(" 1 ")), Ok(Some(1.0)));
        assert_eq!(asked(Some("0.77")), Ok(Some(0.77)));
        for wrong in ["1.5", "0", "0.1", "-1", "NaN", "inf", "full"] {
            assert!(asked(Some(wrong)).is_err(), "{wrong}");
        }
    }

    #[test]
    fn what_is_asked_counts_once_the_title_takes_it() {
        let of = Changing::new();
        // Before the title has its first scale nobody can ask for another.
        assert!(!of.ask(0.5) && !of.waits() && of.take().is_none() && of.has().is_none());
        of.begins(1.0);
        assert_eq!((of.has(), of.waits()), (Some(1.0), false));
        assert!(!of.ask(1.0) && !of.waits());
        assert!(of.ask(0.5) && of.waits());
        assert_eq!(of.has(), Some(1.0));
        // Of two in quick succession the last one counts.
        assert!(of.ask(TWO_THIRDS));
        assert_eq!(of.take(), Some((1.0, TWO_THIRDS)));
        assert_eq!((of.has(), of.waits(), of.take()), (Some(TWO_THIRDS), false, None));
        // There and back before the title looked: nothing is to be done.
        assert!(of.ask(0.5) && of.ask(TWO_THIRDS) && !of.waits());
        // It could not be done: it stays as it was, and is not asked for again and again.
        of.ask(0.5);
        let (was, _) = of.take().unwrap();
        of.stays(was);
        assert_eq!((of.has(), of.waits()), (Some(TWO_THIRDS), false));
    }

    #[test]
    fn the_instruction_is_the_title_s_with_another_number() {
        assert_eq!(sets(TWO_THIRDS), [0xC7, 0x81, 0x90, 0x00, 0x00, 0x00, 0xAB, 0xAA, 0x2A, 0x3F]);
        assert_eq!(sets(1.0), [0xC7, 0x81, 0x90, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F]);
    }
}
