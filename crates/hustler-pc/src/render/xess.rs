//! Intel's frame generation, XeSS FG (`libxess_fg.dll`), with Intel's library for latency, XeLL (`libxell.dll`), which it wants on every card
//! (`docs/PC_RENDER.md`, "Frame generation"). On cards of others than Intel it makes one picture to each of the engine's.
//!
//! It is a chain of window buffers: Intel's stands in the place of ours ([`super::screen`]) and makes, paces and presents the pictures itself, on the
//! queue it was made for. Each present is told what [`super::between`] knows of the frame, the picture without what lies over it, and a number, which
//! XeLL hears too, with the marks of the frame's way. All marks are set in the present: they say nothing of the engine's own start of a frame.
//!
//! The descriptions are those of the public headers of Intel's XeSS SDK 3.0.2. How they are used was learnt from the `xefg.rs` of Sauce and RYUKI
//! (GPL-3), which have it from Thanos' larp. Nothing of Intel's is part of this program.
use std::ffi::{CStr, c_char, c_void};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::{DXGI_SWAP_CHAIN_DESC1, IDXGIFactory5, IDXGISwapChain3, IDXGISwapChain4};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
use windows::core::{GUID, HSTRING, Interface, PCSTR};

use super::between::Inputs;

type Handle = *mut c_void;

/// Flags of a chain (`xefg_swapchain_init_flags_t`).
const DEPTH_IS_INVERTED: u32 = 1;
const MOTION_IS_LARGE: u32 = 1 << 2;
const MOTION_IS_JITTERED: u32 = 1 << 4;
/// What a texture is (`xefg_swapchain_resource_type_t`).
const WITHOUT_INTERFACE: u32 = 0;
const DEPTH: u32 = 1;
const MOTION: u32 = 2;
/// It is read in the list it is named in, and not behind that.
const ONLY_NOW: u32 = 1;
/// The interface is what the window's buffer has more than the picture without it.
const INTERFACE_BY_DIFFERENCE: u32 = 4;
/// As many between two as the card can.
const AS_MANY_AS_CAN_BE: u32 = u32::MAX;
const WARNINGS: u32 = 2;
const ERRORS: u32 = 3;
/// The marks of a frame's way, in their order (`xell_latency_marker_type_t`).
const GAME_BEGINS: u32 = 0;
const GAME_ENDS: u32 = 1;
const SUBMIT_BEGINS: u32 = 2;
const SUBMIT_ENDS: u32 = 3;
const PRESENT_BEGINS: u32 = 4;
const PRESENT_ENDS: u32 = 5;
/// A frame that comes so much later has nothing to do with the one before.
const PAUSE: Duration = Duration::from_millis(160);

/// `xefg_swapchain_d3d12_init_params_t`.
#[repr(C)]
struct Init {
    chain: *mut c_void,
    flags: u32,
    most: u32,
    nodes: [u32; 2],
    buffers: *mut c_void,
    buffers_at: u64,
    textures: *mut c_void,
    textures_at: u64,
    pipelines: *mut c_void,
    interface: u32,
}

/// `xefg_swapchain_d3d12_resource_data_t`.
#[repr(C)]
struct Named {
    what: u32,
    lasts: u32,
    from: [u32; 2],
    size: [u32; 2],
    texture: *mut c_void,
    state: i32,
}

/// `xefg_swapchain_frame_constant_data_t`: matrices by rows and without jitter, motion times the scale in texels.
#[repr(C)]
struct Constants {
    view: [[f32; 4]; 4],
    projection: [[f32; 4]; 4],
    jitter: [f32; 2],
    motion_scale: [f32; 2],
    reset: u32,
    frame_ms: f32,
}

/// `xefg_swapchain_present_status_t`.
#[repr(C)]
#[derive(Default)]
struct Status {
    shown: u32,
    result: i32,
    on: u32,
}

/// `xefg_swapchain_properties_t`.
#[repr(C)]
#[derive(Default)]
struct Properties {
    descriptors: u32,
    buffers: u64,
    textures: u64,
    constants: u64,
    most: u32,
}

/// `xefg_swapchain_version_t`, `xell_version_t`.
#[repr(C)]
#[derive(Default)]
struct Version([u16; 4]);

/// `xell_sleep_params_t`: the least time from frame to frame, and in the lowest bit that latency is to be low.
#[repr(C)]
struct Sleep {
    least_us: u32,
    bits: u32,
}

const _: () = {
    assert!(size_of::<Init>() == 72);
    assert!(size_of::<Named>() == 40);
    assert!(size_of::<Constants>() == 152);
    assert!(size_of::<Status>() == 12);
    assert!(size_of::<Properties>() == 40);
    assert!(size_of::<Version>() == 8);
    assert!(size_of::<Sleep>() == 8);
};

type Says = unsafe extern "C" fn(*const c_char, u32, *mut c_void);
type InitFrom = unsafe extern "C" fn(Handle, HWND, *const DXGI_SWAP_CHAIN_DESC1, *const c_void, *mut c_void, *mut c_void, *const Init) -> i32;

struct Library {
    create: unsafe extern "C" fn(*mut c_void, *mut Handle) -> i32,
    destroy: unsafe extern "C" fn(Handle) -> i32,
    log: unsafe extern "C" fn(Handle, u32, Says, *mut c_void) -> i32,
    latency: unsafe extern "C" fn(Handle, Handle) -> i32,
    init: InitFrom,
    chain: unsafe extern "C" fn(Handle, *const GUID, *mut *mut c_void) -> i32,
    properties: unsafe extern "C" fn(Handle, *mut Properties) -> i32,
    between: unsafe extern "C" fn(Handle, u32) -> i32,
    enable: unsafe extern "C" fn(Handle, u32) -> i32,
    name: unsafe extern "C" fn(Handle, *mut c_void, u32, *const Named) -> i32,
    constants: unsafe extern "C" fn(Handle, u32, *const Constants) -> i32,
    present_id: unsafe extern "C" fn(Handle, u32) -> i32,
    status: unsafe extern "C" fn(Handle, *mut Status) -> i32,
    xell_create: unsafe extern "C" fn(*mut c_void, *mut Handle) -> i32,
    xell_mode: unsafe extern "C" fn(Handle, *const Sleep) -> i32,
    xell_mark: unsafe extern "C" fn(Handle, u32, u32) -> i32,
    xell_sleep: unsafe extern "C" fn(Handle, u32) -> i32,
    versions: String,
}

impl Library {
    fn load(folder: &Path) -> Result<Library, String> {
        let open = |name: &str| {
            let file = std::path::absolute(folder.join(name)).map_err(|e| format!("{name}: {e}"))?;
            if !file.is_file() {
                return Err(format!("there is no {}", file.display()));
            }
            // SAFETY: a library the player put there; what it loads itself is looked for beside it.
            unsafe { LoadLibraryExW(&HSTRING::from(file.as_path()), None, LOAD_WITH_ALTERED_SEARCH_PATH) }.map_err(|e| format!("{}: {e}", file.display()))
        };
        // (XeLL first: the other one asks for it.)
        let (xell, fg) = (open("libxell.dll")?, open("libxess_fg.dll")?);
        macro_rules! function {
            ($of:expr, $name:literal) => {{
                // SAFETY: a library that is loaded, a name that ends with a zero; the function is as its header declares it.
                let found = unsafe { GetProcAddress($of, PCSTR($name.as_ptr().cast())) };
                let found = found.ok_or_else(|| format!("Intel's library has no {}", $name.to_string_lossy()))?;
                unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(found) }
            }};
        }
        let of: [unsafe extern "C" fn(*mut Version) -> i32; 2] = [function!(fg, c"xefgSwapChainGetVersion"), function!(xell, c"xellGetVersion")];
        let [fg_version, xell_version] = of.map(|ask| {
            let mut v = Version::default();
            // SAFETY: room for the answer.
            unsafe { ask(&raw mut v) };
            format!("{}.{}.{}", v.0[0], v.0[1], v.0[2])
        });
        Ok(Library {
            create: function!(fg, c"xefgSwapChainD3D12CreateContext"),
            destroy: function!(fg, c"xefgSwapChainDestroy"),
            log: function!(fg, c"xefgSwapChainSetLoggingCallback"),
            latency: function!(fg, c"xefgSwapChainSetLatencyReduction"),
            init: function!(fg, c"xefgSwapChainD3D12InitFromSwapChainDesc"),
            chain: function!(fg, c"xefgSwapChainD3D12GetSwapChainPtr"),
            properties: function!(fg, c"xefgSwapChainGetProperties"),
            between: function!(fg, c"xefgSwapChainSetNumInterpolatedFrames"),
            enable: function!(fg, c"xefgSwapChainSetEnabled"),
            name: function!(fg, c"xefgSwapChainD3D12TagFrameResource"),
            constants: function!(fg, c"xefgSwapChainTagFrameConstants"),
            present_id: function!(fg, c"xefgSwapChainSetPresentId"),
            status: function!(fg, c"xefgSwapChainGetLastPresentStatus"),
            xell_create: function!(xell, c"xellD3D12CreateContext"),
            xell_mode: function!(xell, c"xellSetSleepMode"),
            xell_mark: function!(xell, c"xellAddMarkerData"),
            xell_sleep: function!(xell, c"xellSleep"),
            versions: format!("{fg_version}, XeLL {xell_version}"),
        })
    }

    /// The one of this run: from the folder `LARP_XESS_PATH` names (`HUSTLER_XESS` in tests), else `xess` beside the program.
    fn get() -> Result<&'static Library, &'static str> {
        static ONE: OnceLock<Result<Library, String>> = OnceLock::new();
        let found = ONE.get_or_init(|| {
            let named = std::env::var_os(if cfg!(test) { "HUSTLER_XESS" } else { "LARP_XESS_PATH" }).filter(|v| !v.is_empty()).map(PathBuf::from);
            let beside = || std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("xess")));
            let found = named.or_else(beside).ok_or_else(|| "nobody knows where it is (LARP_XESS_PATH)".to_owned()).and_then(|folder| Library::load(&folder));
            match &found {
                Ok(library) => tracing::info!("frame generation: Intel's is there, {}", library.versions),
                Err(why) => tracing::warn!("frame generation: Intel's is not there, for {why}; AMD's stands in"),
            }
            found
        });
        found.as_ref().map_err(String::as_str)
    }
}

/// Intel's library is there. (It is looked for when somebody asks first.)
pub(super) fn there() -> bool {
    Library::get().is_ok()
}

/// More than nought are warnings.
fn fine(what: &str, answer: i32) -> Result<(), String> {
    if answer >= 0 { Ok(()) } else { Err(format!("Intel's frame generation: {what} is answered with {answer}")) }
}

unsafe extern "C" fn says(text: *const c_char, level: u32, _: *mut c_void) {
    if text.is_null() {
        return;
    }
    // SAFETY: a text that ends with a zero, there for the call.
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    if level >= ERRORS { tracing::warn!("XeSS FG: {text}") } else { tracing::info!("XeSS FG: {text}") }
}

/// XeLL for the device, once and for good: it has to outlive every chain.
fn latency(library: &'static Library, device: &ID3D12Device) -> Result<Handle, String> {
    static MADE: OnceLock<Result<usize, String>> = OnceLock::new();
    let made = MADE.get_or_init(|| {
        let mut handle = null_mut();
        // SAFETY: a live device, room for the handle; then the context that was made.
        unsafe {
            fine("XeLL for this card", (library.xell_create)(device.as_raw(), &raw mut handle))?;
            // (Without low latency nothing is generated. How fast frames may come is the engine's own affair.)
            fine("XeLL's low latency", (library.xell_mode)(handle, &Sleep { least_us: 0, bits: 1 }))?;
        }
        Ok(handle as usize)
    });
    made.clone().map(|h| h as Handle)
}

/// What a chain has to be made for: the flags of frames like this one.
pub(super) fn kind(of: &Inputs) -> u32 {
    kind_of(of.flags)
}

/// The same by the flags the engine's upscaler was made with, which say it before the first frame does.
pub(super) fn kind_of(flags: u32) -> u32 {
    // (By AMD's numbers, as the engine names them.)
    [(1 << 3, DEPTH_IS_INVERTED), (1 << 1, MOTION_IS_LARGE), (1 << 2, MOTION_IS_JITTERED)].iter().filter(|(amds, _)| flags & amds != 0).map(|(_, f)| f).sum()
}

/// The generation behind a chain of Intel's. The chain and its buffers go first, and the card is through with them (the caller's to see to).
pub(super) struct Intel {
    library: &'static Library,
    fg: Handle,
    latency: Handle,
    pub(super) kind: u32,
    on: bool,
    /// The number of the frame that is presented next.
    id: u32,
    last: Option<Instant>,
}

// SAFETY: only used under the screen's lock.
unsafe impl Send for Intel {}

impl Intel {
    /// The chain for a window, and what is behind it. Nobody else has buffers of the window.
    pub(super) fn chain(
        device: &ID3D12Device,
        queue: &ID3D12CommandQueue,
        factory: &IDXGIFactory5,
        window: HWND,
        desc: &DXGI_SWAP_CHAIN_DESC1,
        kind: u32,
    ) -> Result<(IDXGISwapChain3, Intel), String> {
        let library = Library::get()?;
        let latency = latency(library, device)?;
        let mut intel = Intel { library, fg: null_mut(), latency, kind, on: false, id: 1, last: None };
        let init = Init {
            chain: null_mut(),
            flags: kind,
            most: AS_MANY_AS_CAN_BE,
            nodes: [0; 2],
            buffers: null_mut(),
            buffers_at: 0,
            textures: null_mut(),
            textures_at: 0,
            pipelines: null_mut(),
            interface: INTERFACE_BY_DIFFERENCE,
        };
        let (mut chain, mut can) = (null_mut(), Properties::default());
        // SAFETY: live objects and descriptions that are there for the calls; the chain that comes back is ours to give back.
        let chain = unsafe {
            fine("a context for this card", (library.create)(device.as_raw(), &raw mut intel.fg))?;
            (library.log)(intel.fg, WARNINGS, says, null_mut());
            fine("XeLL beside it", (library.latency)(intel.fg, latency))?;
            fine("a window's buffers", (library.init)(intel.fg, window, desc, std::ptr::null(), queue.as_raw(), factory.as_raw(), &raw const init))?;
            fine("the chain of a window", (library.chain)(intel.fg, &IDXGISwapChain4::IID, &raw mut chain))?;
            if chain.is_null() {
                return Err("Intel's frame generation: no chain came back".into());
            }
            IDXGISwapChain4::from_raw(chain)
        };
        // SAFETY: the context that was made.
        unsafe {
            fine("what the card can", (library.properties)(intel.fg, &raw mut can))?;
            fine("one picture between two", (library.between)(intel.fg, 1))?;
        }
        tracing::info!("frame generation: Intel's {}, which can make {} between two here; flags {kind:#x}", library.versions, can.most);
        Ok((chain.cast().map_err(|e| format!("Intel's chain: {e}"))?, intel))
    }

    fn mark(&self, what: u32) {
        // SAFETY: XeLL's context is there for the whole run. (A mark it does not take is a frame without a generated picture, which the status says.)
        unsafe { (self.library.xell_mark)(self.latency, self.id, what) };
    }

    /// The next frame begins: XeLL waits here for as long as the frame would wait behind others.
    pub(super) fn begin(&self) {
        // SAFETY: as for a mark.
        unsafe { (self.library.xell_sleep)(self.latency, self.id) };
        [GAME_BEGINS, GAME_ENDS, SUBMIT_BEGINS].into_iter().for_each(|m| self.mark(m));
    }

    /// Says what is known of the frame, in the list that draws it: `picture` is what the window gets, without what lies over it, at home.
    ///
    /// # Safety
    /// An open list of ours; the textures live until it has run.
    pub(super) unsafe fn tell(&mut self, list: &ID3D12GraphicsCommandList7, of: &Inputs, picture: &ID3D12Resource, size: [u32; 2]) -> Result<(), String> {
        let now = Instant::now();
        let took = self.last.replace(now).map(|last| now.saturating_duration_since(last));
        let Some((view, projection)) = of.eye.map(|eye| matrices(&eye, of.near_far, of.angle, of.aspect)) else {
            return self.pause();
        };
        let constants = Constants {
            view,
            projection,
            jitter: of.jitter,
            motion_scale: of.motion_scale,
            reset: (of.anew || !self.on || took.is_none_or(|t| t > PAUSE)).into(),
            frame_ms: took.map_or(0.0, |t| t.as_secs_f32() * 1000.0),
        };
        // (`D3D12_RESOURCE_STATE_COMMON` is what home is called there.)
        let name = |what, texture: &ID3D12Resource, size| Named { what, lasts: ONLY_NOW, from: [0; 2], size, texture: texture.as_raw(), state: D3D12_RESOURCE_STATE_COMMON.0 };
        let motion_size = if self.kind & MOTION_IS_LARGE != 0 { size } else { of.render };
        let named = [name(DEPTH, &of.copies.depth, of.render), name(MOTION, &of.copies.motion, motion_size), name(WITHOUT_INTERFACE, picture, size)];
        // SAFETY: the caller's, and descriptions that are there for the calls.
        unsafe {
            for one in &named {
                fine("a texture of the frame", (self.library.name)(self.fg, list.as_raw(), self.id, one))?;
            }
            fine("the frame's numbers", (self.library.constants)(self.fg, self.id, &raw const constants))?;
        }
        self.enable(true)
    }

    /// Nothing is generated for this frame.
    pub(super) fn pause(&mut self) -> Result<(), String> {
        self.enable(false)
    }

    fn enable(&mut self, on: bool) -> Result<(), String> {
        if self.on != on {
            // SAFETY: the context that was made.
            fine("on and off", unsafe { (self.library.enable)(self.fg, on.into()) })?;
            self.on = on;
        }
        Ok(())
    }

    /// Whether the frame that is presented next gets a generated picture.
    pub(super) fn on(&self) -> bool {
        self.on
    }

    /// The frame's list is sent, and its present is next.
    pub(super) fn before_present(&self) {
        self.mark(SUBMIT_ENDS);
        // SAFETY: the context that was made.
        unsafe { (self.library.present_id)(self.fg, self.id) };
        self.mark(PRESENT_BEGINS);
    }

    /// It is presented: how many pictures the window gets for it.
    pub(super) fn after_present(&mut self) -> Result<u32, String> {
        self.mark(PRESENT_ENDS);
        self.id = self.id.wrapping_add(1).max(1);
        let mut status = Status::default();
        // SAFETY: the context that was made, and room for the answer.
        unsafe { (self.library.status)(self.fg, &raw mut status) };
        if self.on {
            fine("a frame", status.result)?;
        }
        Ok(status.shown.max(1))
    }
}

impl Drop for Intel {
    fn drop(&mut self) {
        if !self.fg.is_null() {
            // SAFETY: made here, and its chain is gone (the caller's).
            let answer = unsafe { (self.library.destroy)(self.fg) };
            if answer < 0 {
                tracing::warn!("Intel's frame generation does not go ({answer})");
            }
        }
    }
}

/// From the world to the eye, and from there to the screen, for rows of points. The eye looks along what is not its third axis.
fn matrices(eye: &super::fidelityfx::Eye, [first, second]: [f32; 2], angle: f32, aspect: f32) -> ([[f32; 4]; 4], [[f32; 4]; 4]) {
    let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    let axes = [eye.right, eye.up, eye.forward.map(|v| -v)];
    let row = |i: usize| [axes[0][i], axes[1][i], axes[2][i], 0.0];
    let [x, y, z] = axes.map(|axis| -dot(eye.at, axis));
    let view = [row(0), row(1), row(2), [x, y, z, 1.0]];
    let tall = 1.0 / (angle / 2.0).tan();
    // (`first` is where the depth is nought, `second` where it is one: the far one first if it is the other way round.)
    let (far, near) = (first, second);
    let (a, b) = if far >= f32::MAX || far.is_infinite() { (0.0, near) } else { (near / (far - near), near * far / (far - near)) };
    (view, [[tall / aspect, 0.0, 0.0, 0.0], [0.0, tall, 0.0, 0.0], [0.0, 0.0, a, -1.0], [0.0, 0.0, b, 0.0]])
}

#[cfg(test)]
mod tests {
    use super::super::fidelityfx::Eye;
    use super::*;

    fn times(p: [f32; 4], m: &[[f32; 4]; 4]) -> [f32; 4] {
        [0, 1, 2, 3].map(|c| (0..4).map(|r| p[r] * m[r][c]).sum())
    }

    #[test]
    fn a_point_ahead_is_in_the_middle_of_the_screen_and_its_depth_goes_from_one_to_nought() {
        // At (10, 20, 30), looking along the second axis of the world, with its third up.
        let eye = Eye { at: [10.0, 20.0, 30.0], up: [0.0, 0.0, 1.0], right: [1.0, 0.0, 0.0], forward: [0.0, 1.0, 0.0] };
        let (view, projection) = matrices(&eye, [100.0, 0.5], std::f32::consts::FRAC_PI_2, 2.0);
        let on_screen = |p: [f32; 3]| {
            let [x, y, z, w] = times(times([p[0], p[1], p[2], 1.0], &view), &projection);
            [x / w, y / w, z / w]
        };
        let near = |a: [f32; 3], b: [f32; 3]| assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4), "{a:?} {b:?}");
        near(on_screen([10.0, 20.5, 30.0]), [0.0, 0.0, 1.0]);
        near(on_screen([10.0, 120.0, 30.0]), [0.0, 0.0, 0.0]);
        // 90 degrees from the lowest to the highest, twice as wide as tall: a point as far up as ahead is at the edge, one to the right half way.
        let [x, y, _] = on_screen([20.0, 30.0, 40.0]);
        assert!((x - 0.5).abs() < 1e-4 && (y - 1.0).abs() < 1e-4, "{x} {y}");
    }

    #[test]
    fn without_the_library_it_is_said() {
        assert!(Library::load(Path::new("nowhere")).is_err_and(|why| why.contains("libxell.dll")));
    }
}
