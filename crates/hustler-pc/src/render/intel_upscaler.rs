//! Intel's upscaler (XeSS SR) beside AMD's, for the player to choose while the game runs (the option "Upscaler", `docs/PC_RENDER.md`).
//!
//! The engine describes what it wants with AMD's structures ([`super::fidelityfx`]); this reads them. [`super::fidelityfx::Upscaler`] has one of these once
//! it was asked for: made on a thread of its own, for its programs take the driver a while, and AMD's goes on until it is there.
//!
//! The library's structures and which preset holds which ratio are those of `larp-gpu/src/xess.rs` (VODKA, GPL-3.0). Nothing of Intel's is part of this
//! program: `libxess.dll` is looked for in the folder of its frame generation (`LARP_XESS_PATH`, else `xess` beside the program).
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
use windows::core::{HSTRING, Interface, PCSTR};

use super::fidelityfx::{Dispatch, TEXTURES, WRITTEN};
use super::live::Live;

const FILE: &str = "libxess.dll";
type Handle = *mut c_void;

/// `xess_d3d12_init_params_t`.
#[repr(C)]
struct Init {
    output: [u32; 2],
    quality: i32,
    flags: u32,
    nodes: [u32; 2],
    /// Memory of ours it might use, and a store for its programs: none.
    heaps: [u64; 5],
}

/// `xess_d3d12_execute_params_t`.
#[repr(C)]
struct Execute {
    colour: *mut c_void,
    motion: *mut c_void,
    depth: *mut c_void,
    exposure: *mut c_void,
    responsive: *mut c_void,
    output: *mut c_void,
    jitter: [f32; 2],
    exposure_scale: f32,
    reset: u32,
    render: [u32; 2],
    /// Where each picture begins in its texture.
    from: [[u32; 2]; 6],
    heap: *mut c_void,
    heap_from: u32,
}

const _: () = {
    assert!(size_of::<Init>() == 64);
    assert!(std::mem::offset_of!(Execute, jitter) == 48);
    assert!(std::mem::offset_of!(Execute, render) == 64);
    assert!(std::mem::offset_of!(Execute, heap) == 120);
    assert!(size_of::<Execute>() == 136);
};

/// `xess_init_flags_t`.
const MOTION_OF_THE_OUTPUT: u32 = 1;
const DEPTH_INVERTED: u32 = 1 << 1;
const EXPOSURE_TEXTURE: u32 = 1 << 2;
const NOT_LINEAR: u32 = 1 << 6;
const MOTION_JITTERED: u32 = 1 << 7;
const OWN_EXPOSURE: u32 = 1 << 8;

/// Its flags for those the engine describes AMD's with (`FFX_UPSCALE_ENABLE_*`), with or without a texture that says the exposure.
fn flags(amds: u32, exposure: bool) -> u32 {
    let mut flags = if amds & 1 == 0 { NOT_LINEAR } else { 0 };
    for (theirs, ours) in [(1 << 1, MOTION_OF_THE_OUTPUT), (1 << 2, MOTION_JITTERED), (1 << 3, DEPTH_INVERTED)] {
        flags |= if amds & theirs != 0 { ours } else { 0 };
    }
    flags | if exposure && amds & (1 << 5) == 0 { EXPOSURE_TEXTURE } else { OWN_EXPOSURE }
}

/// The preset whose range of sizes holds a ratio of output to what is drawn, the tightest first. (Its "balanced" is twice, which AMD calls performance.)
fn preset(ratio: f32) -> i32 {
    [(1.01, 106), (1.51, 104), (1.71, 103), (2.01, 102), (2.31, 101)].into_iter().find(|&(most, _)| ratio <= most).map_or(100, |(_, preset)| preset)
}

struct Library {
    create: unsafe extern "C" fn(*mut c_void, *mut Handle) -> i32,
    destroy: unsafe extern "C" fn(Handle) -> i32,
    build: unsafe extern "C" fn(Handle, *mut c_void, bool, u32) -> i32,
    init: unsafe extern "C" fn(Handle, *const Init) -> i32,
    execute: unsafe extern "C" fn(Handle, *mut c_void, *const Execute) -> i32,
    motion_scale: unsafe extern "C" fn(Handle, f32, f32) -> i32,
    exposure_scale: unsafe extern "C" fn(Handle, f32) -> i32,
    version: [u16; 4],
}

fn fine(what: &str, answer: i32) -> Result<(), String> {
    // (More than nought are warnings.)
    if answer >= 0 { Ok(()) } else { Err(format!("Intel's upscaler: {what} is answered with {answer}")) }
}

impl Library {
    fn load() -> Result<Library, String> {
        let named = std::env::var_os("LARP_XESS_PATH").filter(|v| !v.is_empty()).map(PathBuf::from);
        let beside = || std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("xess")));
        let file = named.or_else(beside).ok_or("nobody knows where it is (LARP_XESS_PATH)")?.join(FILE);
        if !file.is_file() {
            return Err(format!("there is no {}", file.display()));
        }
        let file = std::path::absolute(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        // SAFETY: a library the player put there.
        let module = unsafe { LoadLibraryExW(&HSTRING::from(file.as_path()), None, LOAD_WITH_ALTERED_SEARCH_PATH) }.map_err(|e| format!("{}: {e}", file.display()))?;
        macro_rules! function {
            ($name:literal) => {{
                // SAFETY: a library that is loaded, a name that ends with a zero; the function is as its header declares it.
                let found = unsafe { GetProcAddress(module, PCSTR($name.as_ptr().cast())) };
                let found = found.ok_or_else(|| format!("{} has no {}", file.display(), $name.to_string_lossy()))?;
                unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(found) }
            }};
        }
        let ask: unsafe extern "C" fn(*mut [u16; 4]) -> i32 = function!(c"xessGetVersion");
        let mut version = [0; 4];
        // SAFETY: room for the answer.
        fine("its version", unsafe { ask(&raw mut version) })?;
        Ok(Library {
            create: function!(c"xessD3D12CreateContext"),
            destroy: function!(c"xessDestroyContext"),
            build: function!(c"xessD3D12BuildPipelines"),
            init: function!(c"xessD3D12Init"),
            execute: function!(c"xessD3D12Execute"),
            motion_scale: function!(c"xessSetVelocityScale"),
            exposure_scale: function!(c"xessSetExposureMultiplier"),
            version,
        })
    }

    fn get() -> Result<&'static Library, String> {
        static ONE: OnceLock<Result<Library, String>> = OnceLock::new();
        ONE.get_or_init(Library::load).as_ref().map_err(Clone::clone)
    }
}

/// The player's choice.
static WANTED: AtomicBool = AtomicBool::new(false);

pub(super) fn want(intels: bool) {
    WANTED.store(intels, Relaxed);
}

/// Whether the next picture is to be Intel's. `LARP_PC_UPSCALER=1` (AMD's) or `2` (Intel's), live, stands before the option.
pub(super) fn wanted() -> bool {
    static TEST: Live = Live::new("LARP_PC_UPSCALER");
    TEST.get().map_or(WANTED.load(Relaxed), |n| n == 2)
}

/// What one is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct For {
    /// As the engine describes AMD's, and whether it gives an exposure.
    pub(super) flags: u32,
    pub(super) exposure: bool,
    pub(super) render: [u32; 2],
    pub(super) output: [u32; 2],
}

/// One of the library's, for one size of the picture. The card is through with it before it goes (the caller's to see to).
struct Context {
    library: &'static Library,
    handle: Handle,
    flags: u32,
}

// SAFETY: the library's object, used by one thread at a time (there is no way to it without `&mut`).
unsafe impl Send for Context {}

impl Context {
    fn new(device: &ID3D12Device, of: For) -> Result<Context, String> {
        let library = Library::get()?;
        let began = Instant::now();
        let mut handle = std::ptr::null_mut();
        // SAFETY: a device that is there, and room for the answer.
        fine("its making", unsafe { (library.create)(device.as_raw(), &raw mut handle) })?;
        let made = Context { library, handle, flags: flags(of.flags, of.exposure) };
        let ratio = (0..2).map(|i| of.output[i] as f32 / of.render[i].max(1) as f32).fold(0.0, f32::max);
        let init = Init { output: of.output, quality: preset(ratio), flags: made.flags, nodes: [1; 2], heaps: [0; 5] };
        // SAFETY: the context just made; the description is there for the call.
        unsafe {
            fine("the building of its programs", (library.build)(handle, std::ptr::null_mut(), true, made.flags))?;
            fine("its beginning", (library.init)(handle, &raw const init))?;
        }
        let [major, minor, patch, _] = library.version;
        tracing::info!("XeSS {major}.{minor}.{patch} upscales {:?} to {:?} (preset {}, flags {:#x}), made in {} ms", of.render, of.output, init.quality, made.flags, began.elapsed().as_millis());
        Ok(made)
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: made by the library, and nobody uses it any more.
        if let Err(why) = fine("its end", unsafe { (self.library.destroy)(self.handle) }) {
            tracing::warn!("{why}");
        }
    }
}

enum Stands {
    Asked(std::thread::JoinHandle<Result<Context, String>>),
    There(Context),
    /// It cannot be had, or failed: AMD's does it for as long as the engine keeps this size.
    Gone,
}

/// Intel's beside AMD's, for one size of the picture.
pub(super) struct Beside {
    stands: Stands,
    of: For,
    /// When it last made a picture, or was asked for.
    used: Instant,
}

/// Not used for so long it goes: its memory is some hundred megabytes, and a player who compares the two is to find it still there.
const RESTS: Duration = Duration::from_secs(30);

impl Drop for Beside {
    /// On a thread of its own: giving its memory back is one call of the library's, and no frame is to stand still for it. (The card is through with it:
    /// it was not used for [`RESTS`], or the caller waited.)
    fn drop(&mut self) {
        let stands = std::mem::replace(&mut self.stands, Stands::Gone);
        if !matches!(stands, Stands::Gone) {
            let gone = std::thread::Builder::new().name("pc-xess-end".into()).spawn(move || match stands {
                Stands::Asked(at_work) => drop(at_work.join()),
                there => drop(there),
            });
            if let Err(e) = gone {
                tracing::warn!("XeSS: no thread to give its memory back ({e})");
            }
        }
    }
}

impl Beside {
    /// Has it made; the call does not wait.
    pub(super) fn ask(device: &ID3D12Device, of: For) -> Beside {
        let device = device.clone();
        let made = std::thread::Builder::new().name("pc-xess".into()).spawn(move || Context::new(&device, of));
        Beside { stands: made.map_or(Stands::Gone, Stands::Asked), of, used: Instant::now() }
    }

    /// Nobody wants its pictures now: whether it has rested long enough to go.
    pub(super) fn rested(&self) -> bool {
        self.used.elapsed() > RESTS
    }

    /// Whether it can take a picture now.
    pub(super) fn ready(&mut self) -> bool {
        if matches!(&self.stands, Stands::Asked(at_work) if at_work.is_finished())
            && let Stands::Asked(at_work) = std::mem::replace(&mut self.stands, Stands::Gone)
        {
            match at_work.join().unwrap_or_else(|_| Err("its making panicked".into())) {
                Ok(context) => self.stands = Stands::There(context),
                Err(why) => tracing::warn!("XeSS: AMD's upscaler stays, for {why}"),
            }
        }
        matches!(self.stands, Stands::There(_))
    }

    /// Records the upscaling the engine describes, with textures of ours that are at home and are there again afterwards. The list has other heaps and
    /// another program then. `false`: nothing of worth is in it, and this one is not asked again.
    ///
    /// # Safety
    /// The textures are there until the card is through with the list.
    pub(super) unsafe fn record(&mut self, engines: &Dispatch, list: &ID3D12GraphicsCommandList7, textures: &[Option<ID3D12Resource>; TEXTURES], reset: bool) -> bool {
        self.used = Instant::now();
        let Stands::There(context) = &self.stands else { return false };
        // SAFETY: the caller's.
        match unsafe { context.record(engines, list, textures, reset, self.of) } {
            Ok(()) => true,
            Err(why) => {
                tracing::warn!("XeSS: AMD's upscaler from here on, for {why}");
                // (The lists before may still be with the card: it goes with the rest of this size, not now.)
                if let Stands::There(context) = std::mem::replace(&mut self.stands, Stands::Gone) {
                    std::mem::forget(context);
                }
                false
            }
        }
    }
}

impl Context {
    /// # Safety
    /// As [`Beside::record`].
    unsafe fn record(&self, engines: &Dispatch, list: &ID3D12GraphicsCommandList7, textures: &[Option<ID3D12Resource>; TEXTURES], reset: bool, of: For) -> Result<(), String> {
        let [Some(colour), Some(depth), Some(motion), exposure, ..] = textures else { return Err("a texture that is missing".into()) };
        let Some(output) = &textures[WRITTEN] else { return Err("no texture to write to".into()) };
        if engines.output != of.output || (0..2).any(|i| engines.render[i] == 0 || engines.render[i] > of.render[i]) {
            return Err(format!("a picture of {:?} to {:?}, and it was made for {:?} to {:?}", engines.render, engines.output, of.render, of.output));
        }
        let exposure = exposure.as_ref().filter(|_| self.flags & EXPOSURE_TEXTURE != 0);
        if self.flags & EXPOSURE_TEXTURE != 0 && exposure.is_none() {
            return Err("an exposure that is missing".into());
        }
        let pre = engines.pre_exposure();
        let scale = if pre.is_finite() && pre > 0.0 { pre.recip() } else { 1.0 };
        let [x, y] = engines.motion_scale.map(|s| if s == 0.0 { 1.0 } else { s });
        let reads = [Some(colour), Some(depth), Some(motion), exposure].into_iter().flatten().map(|t| (t, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE));
        let lent: Vec<_> = reads.chain([(output, D3D12_RESOURCE_STATE_UNORDERED_ACCESS)]).collect();
        let execute = Execute {
            colour: colour.as_raw(),
            motion: motion.as_raw(),
            depth: depth.as_raw(),
            exposure: exposure.map_or(std::ptr::null_mut(), Interface::as_raw),
            responsive: std::ptr::null_mut(),
            output: output.as_raw(),
            jitter: engines.jitter,
            exposure_scale: 1.0,
            reset: reset.into(),
            render: engines.render,
            from: [[0; 2]; 6],
            heap: std::ptr::null_mut(),
            heap_from: 0,
        };
        // SAFETY: textures the caller lends, at home before and after.
        unsafe { turn(list, &lent, false) };
        // SAFETY: the library's context, a list that is open and textures in the states it asks for.
        let answer = unsafe {
            fine("how motion is counted", (self.library.motion_scale)(self.handle, x, y))
                .and_then(|()| fine("the exposure", (self.library.exposure_scale)(self.handle, scale)))
                .and_then(|()| fine("a picture", (self.library.execute)(self.handle, list.as_raw(), &raw const execute)))
        };
        // SAFETY: as above.
        unsafe { turn(list, &lent, true) };
        answer
    }
}

/// Turns textures from home to the states they are used in, or back.
///
/// # Safety
/// The list is open; they are at home, or in those states, and live until the card is through with it.
pub(super) unsafe fn turn(list: &ID3D12GraphicsCommandList7, lent: &[(&ID3D12Resource, D3D12_RESOURCE_STATES)], back: bool) {
    let all: Vec<_> = lent.iter().map(|&(t, state)| turned(t, state, back)).collect();
    // SAFETY: the caller's.
    unsafe { list.ResourceBarrier(&all) };
    // (Each barrier holds its texture.)
    for b in all {
        // SAFETY: a barrier of [`turned`]'s, which is used no more.
        let of = std::mem::ManuallyDrop::into_inner(unsafe { b.Anonymous.Transition });
        drop(std::mem::ManuallyDrop::into_inner(of.pResource));
    }
}

/// From home to `state`, or back.
fn turned(texture: &ID3D12Resource, state: D3D12_RESOURCE_STATES, back: bool) -> D3D12_RESOURCE_BARRIER {
    let [before, after] = if back { [state, D3D12_RESOURCE_STATE_COMMON] } else { [D3D12_RESOURCE_STATE_COMMON, state] };
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: std::mem::ManuallyDrop::new(Some(texture.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_the_size_is_a_preset_of_its_own() {
        // 1920x1080 for 3840x2160, then what modes of AMD's draw, and the whole.
        assert_eq!([2.0, 1.5, 1.7, 3.0, 1.0, 2.25].map(preset), [102, 104, 103, 100, 106, 101]);
    }

    #[test]
    fn its_flags_follow_the_engines() {
        // As the engine asks AMD's: bright pictures, depth from far to near, an exposure of its own.
        assert_eq!(flags(1 | 1 << 3, true), DEPTH_INVERTED | EXPOSURE_TEXTURE);
        assert_eq!(flags(1 | 1 << 3, false), DEPTH_INVERTED | OWN_EXPOSURE);
        assert_eq!(flags(1 | 1 << 5, true), OWN_EXPOSURE);
        assert_eq!(flags(1 << 1 | 1 << 2, true), NOT_LINEAR | MOTION_OF_THE_OUTPUT | MOTION_JITTERED | EXPOSURE_TEXTURE);
    }

    #[test]
    fn the_switch_stands_before_the_option() {
        want(true);
        assert!(wanted());
        want(false);
        assert!(!wanted());
    }
}
