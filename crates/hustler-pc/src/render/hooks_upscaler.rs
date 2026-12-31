//! The engine's upscaler, answered by AMD's for PCs (the player's "Upscaler", `LARP_UPSCALER=fsr`; `docs/PC_RENDER.md`, "FSR").
//!
//! The engine has two: one of its own, and on the smaller console AMD's, behind four functions of a library that is only there. Here its pick is
//! turned to the second, and [`super::super::fidelityfx`] is behind the four. How much of the picture's width and height is drawn is the same as for
//! its own (`scale.rs`).
use std::ffi::c_void;
use std::path::PathBuf;

use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use super::super::between;
use super::super::combed;
use super::super::fidelityfx::{self as ffx, Dispatch, Library, Upscaler};
use super::super::textures::Tex;
use super::*;

/// The engine's own, and AMD's, as its pick says them.
const OWN: u32 = 6;
const AMDS: u32 = 7;
/// What has to be among the pick's findings for AMD's.
const CAN: u8 = 0x40;
/// A side of what the engine draws is so many pixels, some times. It counts light in tiles of 16, but draws in multiples of 8 as well: 1920x1080 for
/// 3840x2160 is two to one both ways, where tiles made 1088 rows of it, 1.985 to one, which upscalers do worse on thin wires and hair. (The user's
/// idea; VIctory Bogdy 3.2 DELUXE has it so.) `LARP_PC_RENDER_STEP=16`: whole tiles, as before.
fn step() -> i32 {
    static STEP: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| if std::env::var("LARP_PC_RENDER_STEP").is_ok_and(|v| v.trim() == "16") { 16 } else { 8 });
    *STEP
}

slots! { O_RENDER_SIZE }

struct Fsr {
    library: Library,
    /// The library makes pictures between frames on this card.
    generates: bool,
    device: ID3D12Device,
    base: usize,
    findings: usize,
    scale: f32,
    /// Those the engine gave back, and when: the card may still use them.
    gone: Mutex<Vec<(Instant, Upscaler)>>,
    /// The library would not make one: the engine's own is picked from then on.
    refused: std::sync::atomic::AtomicBool,
}

static FSR: OnceLock<Fsr> = OnceLock::new();
/// How much it sharpens, 0 to 1: the bits of an `f32`.
static SHARPNESS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The sizes of the last picture as they were given to the library, for the panel (after grumpyOrange, hustler-amd exp-dev 35f36c3): sixteen bits
/// for a side, nought while there is none. The player's setting has no part in them.
struct Sizes {
    on: bool,
    packed: std::sync::atomic::AtomicU64,
}

impl Sizes {
    fn new(on: bool) -> Self {
        Self { on, packed: 0.into() }
    }

    fn set(&self, [w, h]: [u32; 2], [to_w, to_h]: [u32; 2]) {
        if self.on {
            self.packed.store([w, h, to_w, to_h].iter().fold(0, |all, &side| all << 16 | u64::from(side.min(0xffff))), Relaxed);
        }
    }

    fn clear(&self) {
        self.packed.store(0, Relaxed);
    }

    fn get(&self) -> Option<[u32; 4]> {
        let packed = self.packed.load(Relaxed);
        (packed != 0).then(|| [48, 32, 16, 0].map(|by| (packed >> by & 0xffff) as u32))
    }
}

/// (`LARP_PANEL_UPSCALER=0`: the panel does not say them.)
static SIZES: std::sync::LazyLock<Sizes> = std::sync::LazyLock::new(|| Sizes::new(std::env::var("LARP_PANEL_UPSCALER").map_or(true, |v| v.trim() != "0")));

/// What the last picture was drawn at, and what became of it.
pub(in super::super) fn sizes() -> Option<[u32; 4]> {
    SIZES.get()
}

/// What stands for the engine's context: it keeps the address.
struct Kept {
    upscaler: Mutex<Upscaler>,
    /// What it was made with: its flags, and the most it is given.
    made_with: (u32, [u32; 2]),
}

/// The library, if it makes pictures between frames as well ([`super::super::between`]).
pub(in super::super) fn generates() -> Option<&'static Library> {
    FSR.get().filter(|fsr| fsr.generates).map(|fsr| &fsr.library)
}

/// How much it sharpens from the next picture on.
pub(in super::super) fn sharpen(by: f32) {
    SHARPNESS.store(by.clamp(0.0, 1.0).to_bits(), Relaxed);
}

/// A side of what is drawn for a side of the picture.
fn side(output: i32, scale: f32, step: i32) -> i32 {
    let steps = (f64::from(output) * f64::from(scale) / f64::from(step)).round() as i32;
    steps.min(output / step).max(1) * step
}

/// The functions of the console's library that ours stand for, if there is an upscaler behind them.
pub(in super::super) fn import(name: &str) -> Option<usize> {
    FSR.get()?;
    Some(match name {
        "ffxCreateContext" => create as *const () as usize,
        "ffxDestroyContext" => destroy as *const () as usize,
        "ffxQuery" => query as *const () as usize,
        "ffxDispatch" => dispatch as *const () as usize,
        _ => return None,
    })
}

/// Runs what the engine calls for; nothing unwinds into it.
fn answered(what: &'static str, f: impl FnOnce(&'static Fsr, &'static State) -> u32) -> u32 {
    let (Some(fsr), Some(s)) = (FSR.get(), STATE.get()) else { return ffx::FAILED };
    catch_unwind(AssertUnwindSafe(|| f(fsr, s))).unwrap_or_else(|_| {
        s.panicked(what);
        ffx::FAILED
    })
}

impl Fsr {
    /// Lets go of those the card is through with.
    fn sweep(&self, s: &State) {
        self.gone.lock().unwrap_or_else(|e| e.into_inner()).retain(|(when, _)| !s.r.lists.through(*when));
    }
}

extern "system" fn create(context: *mut *const Kept, desc: *const c_void, _allocate: usize) -> u32 {
    answered("an upscaler's making", |fsr, s| {
        // SAFETY: the engine's arguments.
        if context.is_null() || desc.is_null() || unsafe { ffx::kind(desc) } != ffx::CREATE {
            return ffx::WRONG;
        }
        fsr.sweep(s);
        // SAFETY: by its kind.
        let wants = unsafe { desc.cast::<ffx::Create>().read_unaligned() };
        let (render, output, flags) = (wants.render, wants.output, wants.flags);
        let began = Instant::now();
        // SAFETY: the engine's description.
        let (kept, answer) = match unsafe { Upscaler::new(&fsr.library, &fsr.device, desc) } {
            Ok(upscaler) => {
                between::upscaler_made(flags);
                tracing::info!("FSR: {} upscales {render:?} to {output:?} (flags {flags:#x}), made in {} ms", upscaler.name, began.elapsed().as_millis());
                (Box::into_raw(Box::new(Kept { upscaler: Mutex::new(upscaler), made_with: (flags, render) })).cast_const(), ffx::DONE)
            }
            Err(answer) => {
                tracing::error!("FSR: AMD's library makes no upscaler of {render:?} to {output:?} ({answer}): the picture stays as it was until the engine makes its own");
                fsr.refused.store(true, Relaxed);
                (std::ptr::null(), answer)
            }
        };
        // SAFETY: the engine's place for it, which it does not look at the answer for.
        unsafe { context.write(kept) };
        answer
    })
}

extern "system" fn destroy(context: *mut *const Kept, _allocate: usize) -> u32 {
    answered("an upscaler's end", |fsr, s| {
        // SAFETY: the engine's place with what [`create`] left there.
        let kept = if context.is_null() { std::ptr::null() } else { unsafe { context.replace(std::ptr::null()) } };
        if kept.is_null() {
            return ffx::WRONG;
        }
        // SAFETY: made by [`create`], and given back once.
        let kept = unsafe { Box::from_raw(kept.cast_mut()) };
        SIZES.clear();
        fsr.gone.lock().unwrap_or_else(|e| e.into_inner()).push((Instant::now(), kept.upscaler.into_inner().unwrap_or_else(|e| e.into_inner())));
        fsr.sweep(s);
        ffx::DONE
    })
}

/// # Safety
/// The engine's place with what [`create`] left there; it is not given back during the call.
unsafe fn kept<'a>(context: *mut *const Kept) -> Option<&'a Kept> {
    // SAFETY: the caller's.
    unsafe { if context.is_null() { None } else { context.read().as_ref() } }
}

extern "system" fn query(context: *mut *const Kept, ask: *mut c_void) -> u32 {
    answered("a question to an upscaler", |_, _| {
        // SAFETY: the engine's arguments.
        unsafe {
            match kept(context) {
                Some(k) if !ask.is_null() => k.upscaler.lock().unwrap_or_else(|e| e.into_inner()).answer(ask),
                _ => ffx::WRONG,
            }
        }
    })
}

/// The context whose list of the engine's this is.
fn recorded_by(s: &State, list: usize) -> Option<usize> {
    let all = s.contexts.read().unwrap_or_else(|e| e.into_inner());
    // SAFETY: contexts of the engine's, which are there for good. (Those of other threads may change under the look: they have other lists.)
    all.keys().copied().find(|ctx| list != 0 && unsafe { get::<usize>(ctx + GRAPHICS_BLOCK + block::LIST) } == list)
}

extern "system" fn dispatch(context: *mut *const Kept, desc: *const c_void) -> u32 {
    answered("an upscaling", |fsr, s| {
        // SAFETY: the engine's arguments.
        let Some(k) = (unsafe { kept(context) }) else { return ffx::WRONG };
        // SAFETY: as above.
        if desc.is_null() || unsafe { ffx::kind(desc) } != ffx::DISPATCH {
            return ffx::WRONG;
        }
        // SAFETY: by its kind.
        let wants = unsafe { desc.cast::<Dispatch>().read_unaligned() };
        let mut upscaler = k.upscaler.lock().unwrap_or_else(|e| e.into_inner());
        let mut missed = |why: &str| {
            upscaler.missed();
            s.r.why(&format!("an upscaling: {why}"));
            ffx::FAILED
        };
        let textures: [Option<Arc<Tex>>; ffx::TEXTURES] =
            std::array::from_fn(|i| s.r.textures_of(wants.textures[i].object as usize, i == ffx::WRITTEN));
        if let Some(none) = ffx::NEEDED.into_iter().find(|&i| textures[i].is_none()) {
            return missed(&format!("there is no texture of ours for its number {none}"));
        }
        if !textures[ffx::WRITTEN].as_ref().is_some_and(|t| t.written()) {
            return missed("shaders cannot write what it is to go to");
        }
        let Some(ctx) = recorded_by(s, wants.list as usize) else { return missed("nobody records the list it is to go to") };
        let resources = textures.each_ref().map(|t| t.as_ref().map(|t| t.resource.clone()));
        let hair = combed::noted();
        let all: Vec<_> = textures.iter().flatten().chain(hair.iter().flatten()).cloned().collect();
        // Hair is combed in the engine's queue: the next frame writes what it reads again.
        let mut combs = std::mem::take(&mut upscaler.combed);
        let mut comb = |list: &_, camera: Option<&between::Camera>| {
            let (colour, hair) = (resources[0].as_ref()?, hair.as_ref()?);
            let Some(eye) = camera.and_then(|c| c.eye(wants.near_far, wants.angle)) else {
                s.r.why("hair is not combed: nobody knows where the camera is");
                return None;
            };
            let sight = combed::Sight { eye, angle: wants.angle, aspect: wants.output[0] as f32 / wants.output[1].max(1) as f32 };
            // SAFETY: an open list in the engine's queue; the textures are at home in it and outlive it, as all do that lists use.
            unsafe { combs.before(&fsr.device, list, colour, hair.each_ref().map(|t| &t.resource), wants.render, sight) }
        };
        let mut calms = std::mem::take(&mut upscaler.calmed);
        let mut calm = |list: &_| {
            let (movement, hair) = (resources[2].as_ref()?, hair.as_ref()?);
            // SAFETY: as above.
            unsafe { calms.before(&fsr.device, list, movement, &hair[0].resource) }
        };
        let mut answer = None;
        let generates = between::maker().is_some();
        if !generates {
            between::rest(&*s.r.lists);
        }
        // Beside the next frame's first draws: those write the depth and the motion again, so the library reads the copies that are made for generated pictures.
        if generates && s.r.lists.upscales() {
            let mut own = resources.clone();
            with(ctx, false, "an upscaling beside", |r| {
                let lent: Vec<_> = [0, ffx::WRITTEN].into_iter().filter_map(|i| resources[i].clone()).collect();
                let [_, Some(depth), Some(motion), ..] = &resources else { return };
                let (said, given) = (std::cell::Cell::new(None), std::cell::RefCell::new(&mut own));
                // SAFETY: the engine's call: this thread has the context. The textures outlive the list, as all do that lists use; the copies are the ring's.
                unsafe {
                    r.aside_twice(
                        &lent,
                        |list| {
                            let camera = between::Camera::now(fsr.base);
                            if let Some(picture) = comb(list, camera.as_ref()) {
                                given.borrow_mut()[0] = Some(picture);
                            }
                            let calmed = calm(list);
                            match between::note(&fsr.device, &*s.r.lists, list, [depth, calmed.as_ref().unwrap_or(motion)], &wants, k.made_with, camera) {
                                Ok([depth, motion]) => {
                                    let mut own = given.borrow_mut();
                                    (own[1], own[2]) = (Some(depth), Some(motion));
                                    said.set(Some(()));
                                }
                                Err(why) => s.r.why(&format!("frame generation: {why}")),
                            }
                        },
                        |list| answer = Some(upscaler.record(&wants, list, &given.borrow(), f32::from_bits(SHARPNESS.load(Relaxed)))),
                    );
                }
                // (The frame's last programs look at the depth, too: the picture's colours by how far everything is.)
                if said.get().is_some()
                    && answer.is_some()
                    && let (Some(tex), Some(copy)) = (&textures[1], &own[1])
                {
                    r.sees_instead(tex.clone(), copy.clone());
                }
            });
        }
        if answer.is_none() {
            with(ctx, false, "an upscaling", |r| {
                // SAFETY: the engine's call: this thread has the context. The textures outlive the list, as all do that lists use.
                unsafe {
                    r.aside(&all, |list| {
                        let mut given = resources.clone();
                        if let Some(picture) = comb(list, between::Camera::now(fsr.base).as_ref()) {
                            given[0] = Some(picture);
                        }
                        if let Some(movement) = calm(list) {
                            given[2] = Some(movement);
                        }
                        answer = Some(upscaler.record(&wants, list, &given, f32::from_bits(SHARPNESS.load(Relaxed))));
                        if let (true, Some(ffx::DONE), [_, Some(depth), Some(motion), ..]) = (generates, answer, &given) {
                            let camera = between::Camera::now(fsr.base);
                            if let Err(why) = between::note(&fsr.device, &*s.r.lists, list, [depth, motion], &wants, k.made_with, camera) {
                                s.r.why(&format!("frame generation: {why}"));
                            }
                        }
                    })
                };
            });
        }
        (upscaler.combed, upscaler.calmed) = (combs, calms);
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| {
            let of = |t: &Option<Arc<Tex>>| t.as_ref().map_or("-".into(), |t| format!("{}x{} f{}", t.title.width, t.title.height, t.format));
            let list = textures.iter().map(of).collect::<Vec<_>>().join(", ");
            tracing::info!("FSR: the first upscaling, {:?} to {:?}, answered {answer:?}; colour, depth, motion, exposure, reactive, see-through, output: {list}", wants.render, wants.output);
        });
        match answer {
            Some(ffx::DONE) => {
                SIZES.set(wants.render, wants.output);
                ffx::DONE
            }
            Some(failed) => {
                s.r.why(&format!("an upscaling: AMD's library answers {failed}"));
                failed
            }
            None => {
                upscaler.missed();
                ffx::FAILED
            }
        }
    })
}

/// Which upscaler the engine takes, by the one it would (`engine/small.rs` stands before its pick). AMD's is a library of the console's: without one
/// for PCs the engine's own does the work.
pub(crate) fn picked(own: u32) -> u32 {
    let Some(fsr) = FSR.get() else { return if own == AMDS { OWN } else { own } };
    // SAFETY: a byte of the engine's, which its pick has filled.
    let can = unsafe { (fsr.findings as *const u8).read_volatile() } & CAN != 0;
    let picked = match own {
        OWN | AMDS if can && !fsr.refused.load(Relaxed) => AMDS,
        AMDS => OWN,
        other => other,
    };
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| tracing::info!("FSR: the engine picks upscaler {own}, and gets {picked}"));
    picked
}

/// How large what AMD's upscales is drawn. (The larger console's is the whole picture.)
extern "system" fn render_size(of: usize, width: *mut i32, height: *mut i32, output_width: i32, output_height: i32) -> i32 {
    let own = original!(O_RENDER_SIZE, fn(usize, *mut i32, *mut i32, i32, i32) -> i32, of, width, height, output_width, output_height);
    let Some(fsr) = FSR.get() else { return own };
    // (The player may have changed it since: the engine asks whenever it makes its pictures anew.)
    let scale = crate::scale::wanted().unwrap_or(fsr.scale);
    let [w, h] = [output_width, output_height].map(|output| side(output, scale, step()));
    // SAFETY: the engine's places for the answer, which its function has just written.
    unsafe {
        width.write(w);
        height.write(h);
    }
    h
}

/// Puts AMD's upscaler in the engine's place, if it is asked for and can be had; if not, nothing is changed and the log says why.
///
/// # Safety
/// As [`super::install`].
pub(super) unsafe fn install(base: usize, device: &ID3D12Device) -> Result<(), String> {
    if crate::settings::amds_upscaler() != Some(true) {
        return Ok(());
    }
    let beside = || std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("fsr")));
    let named = std::env::var_os("LARP_FSR_PATH").filter(|v| !v.is_empty()).map(PathBuf::from);
    let found = named.or_else(beside).ok_or_else(|| "nobody knows where its library is (LARP_FSR_PATH)".to_owned()).and_then(|folder| Library::load(&folder, device));
    let (library, versions) = match found {
        Ok(found) => found,
        Err(why) => {
            tracing::warn!("FSR: the engine keeps its own upscaler, for {why}");
            return Ok(());
        }
    };
    let Some(at) = larp_game::hooks::hooks(crate::title::BUILD).and_then(|h| h.upscaler_mode) else {
        return Err("FSR: where this build picks its upscaler is not known".into());
    };
    let scale = crate::scale::wanted()?;
    let generators = library.generators(device);
    tracing::info!("frame generation: for this card there is {}", if generators.is_empty() { "nothing (amd_fidelityfx_framegeneration_dx12.dll beside AMD's upscaler)".into() } else { generators.join(", ") });
    let fsr = Fsr { library, generates: !generators.is_empty(), device: device.clone(), base, findings: base + at.caps, scale, gone: Mutex::default(), refused: false.into() };
    if FSR.set(fsr).is_err() {
        return Err("FSR is there already".into());
    }
    let f = &at.render_size;
    // SAFETY: the caller's; the function of this build, compared before it is changed.
    unsafe { larp_loader::detour(base + f.rva, f.entry, f.rip_relative, render_size as *const () as usize, &O_RENDER_SIZE) }
        .map_err(|e| format!("FSR: the upscaler's size at {:#x}: {e}", f.rva))?;
    tracing::info!("FSR: in the place of the engine's upscaler, drawn at {scale} of the width and height, sharpened by {}; for this card there is {}", f32::from_bits(SHARPNESS.load(Relaxed)), versions.join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_library_the_engine_does_it_itself() {
        assert_eq!([5, OWN, AMDS].map(picked), [5, OWN, OWN]);
    }

    #[test]
    fn what_is_drawn_is_whole_tiles_and_never_more_than_the_picture() {
        let of = |[w, h]: [i32; 2], scale| [side(w, scale, 16), side(h, scale, 16)];
        assert_eq!(of([2560, 1440], 2.0 / 3.0), [1712, 960]);
        assert_eq!(of([2560, 1440], 1.0), [2560, 1440]);
        assert_eq!(of([2560, 1440], 0.5), [1280, 720]);
        // (1080 lines are 67 tiles and a half.)
        assert_eq!(of([1920, 1080], 1.0), [1920, 1072]);
        assert_eq!(of([20, 20], 0.2), [16, 16]);
        // In steps of 8 half of 2160 and all of 1080 are what they are.
        let of = |[w, h]: [i32; 2], scale| [side(w, scale, 8), side(h, scale, 8)];
        assert_eq!([of([3840, 2160], 0.5), of([1920, 1080], 1.0), of([2560, 1440], 0.5)], [[1920, 1080], [1920, 1080], [1280, 720]]);
    }

    #[test]
    fn the_sizes_are_those_of_the_last_picture() {
        let sizes = Sizes::new(true);
        assert_eq!(sizes.get(), None);
        sizes.set([1712, 960], [2560, 1440]);
        assert_eq!(sizes.get(), Some([1712, 960, 2560, 1440]));
        sizes.set([3840, 2160], [3840, 2160]);
        assert_eq!(sizes.get(), Some([3840, 2160, 3840, 2160]));
        // Its upscaler is gone: nothing is known until the next picture.
        sizes.clear();
        assert_eq!(sizes.get(), None);
        let off = Sizes::new(false);
        off.set([1712, 960], [2560, 1440]);
        assert_eq!(off.get(), None);
    }

    #[test]
    fn without_a_library_nobody_stands_for_the_consoles() {
        assert_eq!(import("ffxDispatch"), None);
        assert_eq!(create(std::ptr::null_mut(), std::ptr::null(), 0), ffx::FAILED);
        assert_eq!(dispatch(std::ptr::null_mut(), std::ptr::null()), ffx::FAILED);
    }
}
