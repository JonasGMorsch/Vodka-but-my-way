//! AMD's upscaler for PCs (`docs/PC_RENDER.md`, "FSR"): the library AMD gives out, loaded by its functions, and a context of its.
//!
//! The engine describes its upscaler with FidelityFX's public API, and AMD's library for PCs takes the same structures (`ffx_api.h`,
//! `ffx_upscale.h`, `dx12/ffx_api_dx12.h`): what is the console's in them (the device, the list, the textures) is replaced by ours, the rest
//! goes on as it is. Which FSR it is the library decides by the card and its driver.
//!
//! Nothing of AMD's is part of this program: without the library there is no FSR.
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
use windows::core::{HSTRING, Interface, PCSTR};

use super::calmed::Calmed;
use super::combed::Combed;
use super::fidelityfx_faster as faster;
use super::guessed::Guessed;
use super::intel_upscaler::{self, Beside};

/// What the functions answer.
pub(super) const DONE: u32 = 0;
pub(super) const FAILED: u32 = 1;
pub(super) const UNKNOWN: u32 = 2;
pub(super) const WRONG: u32 = 6;

/// Kinds of descriptions.
const GET_VERSIONS: u64 = 4;
const GET_PROVIDER: u64 = 6;
const BACKEND: u64 = 2;
pub(super) const CREATE: u64 = 0x1_0000;
pub(super) const DISPATCH: u64 = 0x1_0001;
const JITTER_PHASES: u64 = 0x1_0004;
const JITTER_OFFSET: u64 = 0x1_0005;
const MEMORY: u64 = 0x1_0008;
const HEADERS_VERSION: u64 = 0x1_000B;
/// Those of its frame generation (`ffx_framegeneration.h`).
const CREATE_BETWEEN: u64 = 0x2_0001;
const CONFIGURE_BETWEEN: u64 = 0x2_0002;
const DISPATCH_BETWEEN: u64 = 0x2_0003;
const PREPARE_BETWEEN: u64 = 0x2_000C;
const HEADERS_OF_BETWEEN: u64 = 0x2_000E;

/// The state a texture of ours is in at home (`FFX_API_RESOURCE_STATE_COMMON`). The library brings what it is given back to where it was.
const AT_HOME: u32 = 1;

/// What every description begins with.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Header {
    pub(super) kind: u64,
    next: *mut Header,
}

impl Header {
    const fn of(kind: u64) -> Header {
        Header { kind, next: std::ptr::null_mut() }
    }
}

/// `FfxApiResource`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Resource {
    pub(super) object: *mut c_void,
    dimension: u32,
    format: u32,
    width: u32,
    height: u32,
    depth: u32,
    mips: u32,
    flags: u32,
    usage: u32,
    state: u32,
}

impl Resource {
    const NONE: Resource =
        Resource { object: std::ptr::null_mut(), dimension: 0, format: 0, width: 0, height: 0, depth: 0, mips: 0, flags: 0, usage: 0, state: 0 };

    /// A texture of ours that is at home (`ffxApiGetResourceDX12`).
    pub(super) fn of(texture: &ID3D12Resource) -> Resource {
        // SAFETY: a texture that is there.
        let desc = unsafe { texture.GetDesc() };
        let depth = match desc.Format {
            DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_D32_FLOAT => 1 << 2,
            DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_D32_FLOAT_S8X24_UINT => 1 << 2 | 1 << 5,
            _ => 0,
        };
        let written = if desc.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) { 1 << 1 } else { 0 };
        Resource {
            object: texture.as_raw(),
            // (One of two dimensions: nothing else is given to an upscaler.)
            dimension: 2,
            format: format(desc.Format),
            width: desc.Width as u32,
            height: desc.Height,
            depth: u32::from(desc.DepthOrArraySize),
            mips: u32::from(desc.MipLevels),
            flags: 0,
            usage: depth | written,
            state: AT_HOME,
        }
    }
}

/// A format by the library's own number for it (`ffxApiGetSurfaceFormatDX12`; 0: it has none).
fn format(of: DXGI_FORMAT) -> u32 {
    match of {
        DXGI_FORMAT_R32G32B32A32_TYPELESS => 1,
        DXGI_FORMAT_R32G32B32A32_FLOAT => 3,
        DXGI_FORMAT_R16G16B16A16_FLOAT => 4,
        DXGI_FORMAT_R32G32_FLOAT => 6,
        DXGI_FORMAT_R8_UINT => 7,
        DXGI_FORMAT_R32_UINT => 8,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => 9,
        DXGI_FORMAT_R8G8B8A8_UNORM => 10,
        DXGI_FORMAT_R8G8B8A8_SNORM => 11,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => 12,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => 13,
        DXGI_FORMAT_B8G8R8A8_UNORM => 14,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => 15,
        DXGI_FORMAT_R11G11B10_FLOAT => 16,
        DXGI_FORMAT_R10G10B10A2_UNORM => 17,
        DXGI_FORMAT_R16G16_FLOAT => 18,
        DXGI_FORMAT_R16G16_UINT => 19,
        DXGI_FORMAT_R16_FLOAT => 21,
        DXGI_FORMAT_R16_UINT => 22,
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_UNORM => 23,
        DXGI_FORMAT_R16_SNORM => 24,
        DXGI_FORMAT_R8_UNORM | DXGI_FORMAT_A8_UNORM => 25,
        DXGI_FORMAT_R8G8_UNORM => 26,
        DXGI_FORMAT_R8G8_UINT => 27,
        DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_FLOAT => 28,
        DXGI_FORMAT_R9G9B9E5_SHAREDEXP => 29,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => 30,
        DXGI_FORMAT_R32G32_TYPELESS => 31,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => 32,
        DXGI_FORMAT_R16G16_TYPELESS => 33,
        DXGI_FORMAT_R16_TYPELESS => 34,
        DXGI_FORMAT_R8_TYPELESS => 35,
        DXGI_FORMAT_R8G8_TYPELESS => 36,
        DXGI_FORMAT_R32_TYPELESS => 37,
        DXGI_FORMAT_R8_SNORM => 39,
        _ => 0,
    }
}

type Message = unsafe extern "C" fn(kind: u32, text: *const u16);

/// `ffxCreateContextDescUpscale`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Create {
    header: Header,
    pub(super) flags: u32,
    pub(super) render: [u32; 2],
    pub(super) output: [u32; 2],
    message: Option<Message>,
}

/// `ffxDispatchDescUpscale`; what says yes or no is a byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Dispatch {
    header: Header,
    pub(super) list: *mut c_void,
    /// Colour, depth, motion, exposure, what reacts, what is see-through; then what is written.
    pub(super) textures: [Resource; TEXTURES],
    pub(super) jitter: [f32; 2],
    pub(super) motion_scale: [f32; 2],
    pub(super) render: [u32; 2],
    pub(super) output: [u32; 2],
    sharpen: u8,
    sharpness: f32,
    pub(super) frame_ms: f32,
    pre_exposure: f32,
    pub(super) reset: u8,
    pub(super) near_far: [f32; 2],
    pub(super) angle: f32,
    metres: f32,
    flags: u32,
}

impl Dispatch {
    pub(super) fn pre_exposure(&self) -> f32 {
        self.pre_exposure
    }
}

pub(super) const TEXTURES: usize = 7;
/// What nothing can be done without: colour, depth, motion, the output.
pub(super) const NEEDED: [usize; 4] = [0, 1, 2, WRITTEN];
pub(super) const WRITTEN: usize = 6;

const _: () = {
    assert!(size_of::<Resource>() == 0x30);
    assert!(size_of::<Create>() == 0x30);
    assert!(std::mem::offset_of!(Dispatch, jitter) == 0x168);
    assert!(std::mem::offset_of!(Dispatch, sharpness) == 0x18C);
    assert!(std::mem::offset_of!(Dispatch, reset) == 0x198);
    assert!(size_of::<Dispatch>() == 0x1B0);
};

#[repr(C)]
struct Backend {
    header: Header,
    device: *mut c_void,
}

/// Which version of AMD's headers the descriptions are laid out by.
#[repr(C)]
#[derive(Clone, Copy)]
struct HeadersVersion {
    header: Header,
    version: u32,
}

#[repr(C)]
struct Versions {
    header: Header,
    of: u64,
    device: *mut c_void,
    count: *mut u64,
    ids: *mut u64,
    names: *mut *const i8,
}

#[repr(C)]
struct Provider {
    header: Header,
    id: u64,
    name: *const i8,
}

type Handle = *mut c_void;

/// The library.
pub(super) struct Library {
    create: unsafe extern "C" fn(*mut Handle, *mut Header, *const c_void) -> u32,
    destroy: unsafe extern "C" fn(*mut Handle, *const c_void) -> u32,
    query: unsafe extern "C" fn(*mut Handle, *mut Header) -> u32,
    dispatch: unsafe extern "C" fn(*mut Handle, *const Header) -> u32,
    configure: unsafe extern "C" fn(*mut Handle, *const Header) -> u32,
    /// The upscaler to make of those it has, by its number (0: as it likes).
    pick: u64,
}

/// Has the library make one version: the first thing behind the device.
const OVERRIDE_VERSION: u64 = 5;
#[repr(C)]
struct OfVersion {
    header: Header,
    id: u64,
}

/// # Safety
/// `text` ends with a zero, or is null.
unsafe fn text(text: *const i8) -> String {
    if text.is_null() {
        return "?".into();
    }
    // SAFETY: the caller's.
    unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy().into_owned()
}

impl Library {
    const FILE: &str = "amd_fidelityfx_loader_dx12.dll";

    /// Loads it from a folder. The versions of FSR it has for this card come with it, the one it takes first.
    pub(super) fn load(folder: &Path, device: &ID3D12Device) -> Result<(Library, Vec<String>), String> {
        let file = folder.join(Self::FILE);
        if !file.is_file() {
            return Err(format!("there is no {}", file.display()));
        }
        // (A whole path: the libraries it loads itself are looked for beside it.)
        let file = std::path::absolute(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        // SAFETY: a library the player put there.
        let module = unsafe { LoadLibraryExW(&HSTRING::from(file.as_path()), None, LOAD_WITH_ALTERED_SEARCH_PATH) }.map_err(|e| format!("{}: {e}", file.display()))?;
        let function = |name: &std::ffi::CStr| {
            // SAFETY: a library that is loaded, a name that ends with a zero.
            unsafe { GetProcAddress(module, PCSTR(name.as_ptr().cast())) }.ok_or_else(|| format!("{} has no {}", file.display(), name.to_string_lossy()))
        };
        // SAFETY: the library's functions, as its headers declare them.
        let mut library = unsafe {
            Library {
                pick: 0,
                create: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut Handle, *mut Header, *const c_void) -> u32>(function(c"ffxCreateContext")?),
                destroy: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut Handle, *const c_void) -> u32>(function(c"ffxDestroyContext")?),
                query: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut Handle, *mut Header) -> u32>(function(c"ffxQuery")?),
                dispatch: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut Handle, *const Header) -> u32>(function(c"ffxDispatch")?),
                configure: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut Handle, *const Header) -> u32>(function(c"ffxConfigure")?),
            }
        };
        let (ids, versions): (Vec<u64>, Vec<String>) = library.versions(device, CREATE).into_iter().unzip();
        let card = super::rays::ids(device);
        let amds = card[0] == 0x1002;
        faster::install(device, folder, amds, amds && larp_shader::emit::rdna2_device(card[1]))?;
        // (On RX 6000 cards 3.1 takes 0.94 ms where 4.1 takes 2.24, by V7's measurement on an RX 6800.)
        if let Some(i) = super::FSR_VERSION.get().and_then(|pick| pick(&versions, amds && larp_shader::emit::rdna2_device(card[1]))) {
            library.pick = ids[i];
            tracing::info!("FSR: {} is made, not the library's own pick (LARP_FSR_VERSION)", versions[i]);
        }
        if versions.is_empty() { Err(format!("{} has no upscaler for this card", file.display())) } else { Ok((library, versions)) }
    }

    /// The versions of frame generation it has for this card. None: its file is not there, or knows nothing of the card.
    pub(super) fn generators(&self, device: &ID3D12Device) -> Vec<String> {
        self.versions(device, CREATE_BETWEEN).into_iter().map(|(_, name)| name).collect()
    }

    fn versions(&self, device: &ID3D12Device, of: u64) -> Vec<(u64, String)> {
        let mut count = 0;
        let (ids, names) = (std::ptr::null_mut(), std::ptr::null_mut());
        let mut ask = Versions { header: Header::of(GET_VERSIONS), of, device: device.as_raw(), count: &raw mut count, ids, names };
        // SAFETY: a question without a context: first how many, then so many.
        unsafe {
            if (self.query)(std::ptr::null_mut(), &raw mut ask.header) != DONE || count == 0 {
                return Vec::new();
            }
            let (mut ids, mut names) = (vec![0u64; count as usize], vec![std::ptr::null::<i8>(); count as usize]);
            (ask.ids, ask.names) = (ids.as_mut_ptr(), names.as_mut_ptr());
            if (self.query)(std::ptr::null_mut(), &raw mut ask.header) != DONE {
                return Vec::new();
            }
            ids.into_iter().zip(names).take(count as usize).map(|(id, name)| (id, text(name))).collect()
        }
    }
}

/// What the library says while it works, the first of it.
unsafe extern "C" fn says(kind: u32, words: *const u16) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    if words.is_null() || SAID.fetch_add(1, Relaxed) >= 50 {
        return;
    }
    // SAFETY: words that end with a zero, there for the call.
    let words = unsafe { windows::core::PCWSTR(words).to_string() }.unwrap_or_default();
    tracing::warn!("FSR: AMD's library says ({}): {}", if kind == 0 { "an error" } else { "a warning" }, words.trim_end());
}

/// The kind of a description of the engine's.
///
/// # Safety
/// It is one, and there for the call.
pub(super) unsafe fn kind(description: *const c_void) -> u64 {
    // SAFETY: the caller's.
    unsafe { description.cast::<u64>().read_unaligned() }
}

/// An upscaler of the library's, for one size of the picture. The card is through with it before it goes (the caller's to see to).
pub(super) struct Upscaler {
    library: &'static Library,
    handle: Handle,
    /// The last frame was not upscaled, so what is remembered of the frames before does not fit the next.
    missed: bool,
    pub(super) name: String,
    /// Intel's for the same pictures, once the player asked for it; and whether the last one was its.
    device: ID3D12Device,
    made_with: (u32, [u32; 2], [u32; 2]),
    intels: Option<Beside>,
    by_intel: bool,
    /// Hair is combed before it, whoever makes the picture larger ([`Combed::before`]).
    pub(super) combed: Combed,
    /// So is its movement calmed ([`Calmed::before`]).
    pub(super) calmed: Calmed,
    guessed: Guessed,
}

// SAFETY: the library's object, used by one thread at a time (there is no way to it without `&mut`).
unsafe impl Send for Upscaler {}

impl Upscaler {
    /// The one the engine describes: with our device in the place of its, and the library's words into our log. (The number the library answers
    /// otherwise.)
    ///
    /// # Safety
    /// `engines` is a description of the kind [`CREATE`] with what hangs on it, there for the call.
    pub(super) unsafe fn new(library: &'static Library, device: &ID3D12Device, engines: *const c_void) -> Result<Upscaler, u32> {
        // SAFETY: the caller's.
        let mut create = unsafe { engines.cast::<Create>().read_unaligned() };
        let mut version = HeadersVersion { header: Header::of(HEADERS_VERSION), version: 0 };
        let mut backend = Backend { header: Header::of(BACKEND), device: device.as_raw() };
        let mut next = create.header.next;
        // (Two hang on it: the console's device and the version.)
        for _ in 0..8 {
            if next.is_null() {
                break;
            }
            // SAFETY: the next of the engine's chain.
            let header = unsafe { next.read_unaligned() };
            if header.kind == HEADERS_VERSION {
                // SAFETY: by its kind.
                version.version = unsafe { next.cast::<HeadersVersion>().read_unaligned() }.version;
                backend.header.next = &raw mut version.header;
                break;
            }
            next = header.next;
        }
        let mut picked = OfVersion { header: Header { kind: OVERRIDE_VERSION, next: backend.header.next }, id: library.pick };
        if library.pick != 0 {
            backend.header.next = &raw mut picked.header;
        }
        create.header = Header { kind: CREATE, next: &raw mut backend.header };
        create.message = Some(says);
        let mut handle = std::ptr::null_mut();
        // SAFETY: a chain of ours that is there for the call.
        match faster::within(|| unsafe { (library.create)(&raw mut handle, &raw mut create.header, std::ptr::null()) }) {
            DONE if !handle.is_null() => {}
            DONE => return Err(FAILED),
            failed => return Err(failed),
        }
        let mut upscaler = Upscaler { library, handle, missed: false, name: String::new(), device: device.clone(), made_with: (create.flags, create.render, create.output), intels: None, by_intel: false, combed: Combed::default(), calmed: Calmed::default(), guessed: Guessed::default() };
        let mut ask = Provider { header: Header::of(GET_PROVIDER), id: 0, name: std::ptr::null() };
        // SAFETY: a question about the context just made; the name is the library's for good.
        upscaler.name = unsafe { if (library.query)(&raw mut upscaler.handle, &raw mut ask.header) == DONE { text(ask.name) } else { "?".into() } };
        Ok(upscaler)
    }

    /// Answers what the engine asks of its upscaler: how it is to move the camera within a pixel, and what memory it takes.
    ///
    /// # Safety
    /// `ask` is a question of the engine's, there for the call, with room for the answers it names.
    pub(super) unsafe fn answer(&mut self, ask: *mut c_void) -> u32 {
        // SAFETY: the caller's.
        let size = match unsafe { kind(ask) } {
            JITTER_PHASES => 0x20,
            JITTER_OFFSET => 0x28,
            MEMORY => 0x18,
            _ => return UNKNOWN,
        };
        let mut own = [0u64; 5];
        // SAFETY: a description of that size, into one of ours that has room for the largest; what hangs on it stays behind.
        unsafe {
            std::ptr::copy_nonoverlapping(ask.cast::<u8>().cast_const(), own.as_mut_ptr().cast::<u8>(), size);
            own[1] = 0;
            (self.library.query)(&raw mut self.handle, own.as_mut_ptr().cast())
        }
    }

    pub(super) fn missed(&mut self) {
        self.missed = true;
    }

    /// Records the upscaling the engine describes into a list of ours, with textures of ours that are at home and are there again afterwards. The
    /// list has other heaps and another program then.
    ///
    /// # Safety
    /// The textures are there until the card is through with the list.
    pub(super) unsafe fn record(&mut self, engines: &Dispatch, list: &ID3D12GraphicsCommandList7, textures: &[Option<ID3D12Resource>; TEXTURES], sharpness: f32) -> u32 {
        // SAFETY: the caller's; it goes with this upscaler.
        let combed = unsafe { self.guessed.before(&self.device, engines, list, textures) };
        let mut own;
        let textures = match combed {
            Some(picture) => {
                own = textures.clone();
                own[0] = Some(picture);
                &own
            }
            None => textures,
        };
        if intel_upscaler::wanted() {
            let (flags, render, output) = self.made_with;
            let of = intel_upscaler::For { flags, exposure: textures[3].is_some(), render, output };
            let intels = self.intels.get_or_insert_with(|| Beside::ask(&self.device, of));
            if intels.ready() {
                // (What it remembers is of its own last picture.)
                let reset = engines.reset != 0 || self.missed || !self.by_intel;
                // SAFETY: the caller's.
                self.by_intel = unsafe { intels.record(engines, list, textures, reset) };
                if self.by_intel {
                    self.missed = false;
                    return DONE;
                }
            }
        }
        // (What failed stays until the engine makes its pictures anew: it is not asked for again with every frame.)
        if !intel_upscaler::wanted() && self.intels.as_ref().is_some_and(Beside::rested) {
            self.intels = None;
        }
        // (So does AMD's.)
        self.missed |= std::mem::take(&mut self.by_intel);
        let own = Dispatch {
            header: Header::of(DISPATCH),
            list: list.as_raw(),
            textures: std::array::from_fn(|i| textures[i].as_ref().map_or(Resource::NONE, Resource::of)),
            sharpen: u8::from(sharpness > 0.0),
            sharpness,
            reset: u8::from(engines.reset != 0 || self.missed),
            ..*engines
        };
        // SAFETY: the library's context, a list that is open and the caller's textures.
        // (Its programs are made with the first.)
        let answer = faster::within(|| unsafe { (self.library.dispatch)(&raw mut self.handle, &raw const own.header) });
        self.missed = answer != DONE;
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| {
            let [textures, programs, faster] = faster::done();
            tracing::info!("FSR: {textures} of its textures are made without the mark for drawing, {faster} of its {programs} programs in a faster form (LARP_FSR_PLAIN, LARP_FSR_FASTER)");
        });
        answer
    }
}

impl Drop for Upscaler {
    fn drop(&mut self) {
        // SAFETY: made by the library, and nobody uses it any more.
        let answer = unsafe { (self.library.destroy)(&raw mut self.handle, std::ptr::null()) };
        if answer != DONE {
            tracing::warn!("FSR: an upscaler does not go ({answer})");
        }
    }
}

// ---------------------------------------------------------------------------
// Frame generation
// ---------------------------------------------------------------------------

/// `ffxCreateContextDescFrameGeneration`.
#[repr(C)]
struct CreateBetween {
    header: Header,
    flags: u32,
    picture: [u32; 2],
    render: [u32; 2],
    format: u32,
}

/// `ffxConfigureDescFrameGeneration`. Nobody is called back: the pictures are shown by ourselves.
#[repr(C)]
struct ConfigureBetween {
    header: Header,
    chain: *mut c_void,
    callbacks: [*mut c_void; 4],
    enabled: u8,
    beside: u8,
    without_interface: Resource,
    flags: u32,
    only_generated: u8,
    part: [i32; 4],
    frame: u64,
}

/// `ffxDispatchDescFrameGenerationPrepareV2`.
#[repr(C)]
struct PrepareBetween {
    header: Header,
    frame: u64,
    flags: u32,
    list: *mut c_void,
    render: [u32; 2],
    jitter: [f32; 2],
    motion_scale: [f32; 2],
    frame_ms: f32,
    reset: u8,
    near_far: [f32; 2],
    angle: f32,
    metres: f32,
    depth: Resource,
    motion: Resource,
    eye: Eye,
}

/// `ffxDispatchDescFrameGeneration`.
#[repr(C)]
struct DispatchBetween {
    header: Header,
    list: *mut c_void,
    picture: Resource,
    outputs: [Resource; 4],
    count: u32,
    reset: u8,
    transfer: u32,
    luminance: [f32; 2],
    part: [i32; 4],
    frame: u64,
}

const _: () = {
    assert!(size_of::<CreateBetween>() == 40);
    assert!(size_of::<ConfigureBetween>() == 144);
    assert!(size_of::<PrepareBetween>() == 232);
    assert!(size_of::<DispatchBetween>() == 312);
};

/// `FFX_FRAMEGENERATION_FLAG_NO_SWAPCHAIN_CONTEXT_NOTIFY`: the window's buffers are none of AMD's.
const NO_CHAIN_OF_ITS: u32 = 1 << 3;
/// `FFX_FRAMEGENERATION_VERSION` of the headers these descriptions are laid out by (4.0.2).
const BETWEEN_VERSION: u32 = 4 << 22 | 2;
/// What a context for upscaling and one for frame generation are both told by the same bits: motion as large as the output, motion with the jitter
/// in it, depth the other way round, depth without an end.
const ALIKE: u32 = 0b1_1110;
/// `FFX_FRAMEGENERATION_ENABLE_ASYNC_WORKLOAD_SUPPORT`: the generation may run on another queue while the next frame is prepared.
const BESIDE: u32 = 1;

/// Where the camera is in the world and which way it looks: its place, then its axes, each one long.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Eye {
    pub(super) at: [f32; 3],
    pub(super) up: [f32; 3],
    pub(super) right: [f32; 3],
    pub(super) forward: [f32; 3],
}

/// What a picture between two frames is made of besides the pictures: textures of ours at home, and the words the engine has for its upscaler.
pub(super) struct Between<'a> {
    pub(super) depth: &'a ID3D12Resource,
    pub(super) motion: &'a ID3D12Resource,
    pub(super) render: [u32; 2],
    pub(super) jitter: [f32; 2],
    pub(super) motion_scale: [f32; 2],
    pub(super) frame_ms: f32,
    pub(super) near_far: [f32; 2],
    pub(super) angle: f32,
    pub(super) eye: Eye,
}

/// AMD's frame generation for pictures of one size and format. It is driven by hand: its own chain of buffers, which would show the pictures in our
/// place, is not made. The card is through with it before it goes (the caller's to see to).
pub(super) struct Generator {
    library: &'static Library,
    handle: Handle,
    /// The number of the next frame: one more each time, or it begins anew.
    next: u64,
    /// The generation runs beside the next frame ([`Self::generate`] on a list of another queue).
    beside: bool,
    pub(super) name: String,
}

// SAFETY: as for [`Upscaler`].
unsafe impl Send for Generator {}

impl Generator {
    /// `render`: the largest that is drawn; `upscaler`: the flags the engine's upscaler was made with; `beside`: [`Self::generate`] gets lists of
    /// another queue than [`Self::prepare`].
    pub(super) fn new(
        library: &'static Library,
        device: &ID3D12Device,
        picture: [u32; 2],
        kind: DXGI_FORMAT,
        render: [u32; 2],
        upscaler: u32,
        beside: bool,
    ) -> Result<Generator, String> {
        let mut backend = Backend { header: Header::of(BACKEND), device: device.as_raw() };
        let mut version = HeadersVersion { header: Header { kind: HEADERS_OF_BETWEEN, next: &raw mut backend.header }, version: BETWEEN_VERSION };
        let header = Header { kind: CREATE_BETWEEN, next: &raw mut version.header };
        let mut create = CreateBetween { header, flags: upscaler & ALIKE | if beside { BESIDE } else { 0 }, picture, render, format: format(kind) };
        let mut handle = std::ptr::null_mut();
        // SAFETY: a chain of ours that is there for the call.
        let answer = unsafe { (library.create)(&raw mut handle, &raw mut create.header, std::ptr::null()) };
        if answer != DONE || handle.is_null() {
            return Err(format!("AMD's library makes no frame generation of {picture:?} from {render:?} ({answer})"));
        }
        let mut made = Generator { library, handle, next: 0, beside, name: String::new() };
        let mut ask = Provider { header: Header::of(GET_PROVIDER), id: 0, name: std::ptr::null() };
        // SAFETY: as for an upscaler.
        made.name = unsafe { if (library.query)(&raw mut made.handle, &raw mut ask.header) == DONE { text(ask.name) } else { "?".into() } };
        Ok(made)
    }

    /// Records what the generation needs of a frame's depth and motion, which are at home before and after: the frame's number, for
    /// [`Self::generate`]. With `reset` nothing is remembered of the frames before. The list has other heaps and another program then.
    ///
    /// # Safety
    /// An open direct list; the textures are there until the card is through with it.
    pub(super) unsafe fn prepare(&mut self, list: &ID3D12GraphicsCommandList7, size: [u32; 2], of: &Between, reset: bool) -> Result<u64, String> {
        let (frame, part) = (self.next, [0, 0, size[0] as i32, size[1] as i32]);
        self.next += 1;
        let configure = ConfigureBetween {
            header: Header::of(CONFIGURE_BETWEEN),
            chain: std::ptr::null_mut(),
            callbacks: [std::ptr::null_mut(); 4],
            enabled: 1,
            beside: self.beside.into(),
            without_interface: Resource::NONE,
            flags: NO_CHAIN_OF_ITS,
            only_generated: 0,
            part,
            frame,
        };
        let prepare = PrepareBetween {
            header: Header::of(PREPARE_BETWEEN),
            frame,
            flags: NO_CHAIN_OF_ITS,
            list: list.as_raw(),
            render: of.render,
            jitter: of.jitter,
            motion_scale: of.motion_scale,
            frame_ms: of.frame_ms,
            reset: reset.into(),
            near_far: of.near_far,
            angle: of.angle,
            metres: 0.0,
            depth: Resource::of(of.depth),
            motion: Resource::of(of.motion),
            eye: of.eye,
        };
        // SAFETY: the library's context, descriptions that are there for the calls, a list that is open and the caller's textures.
        unsafe {
            answered("its configuration", (self.library.configure)(&raw mut self.handle, &raw const configure.header))?;
            answered("the preparation", (self.library.dispatch)(&raw mut self.handle, &raw const prepare.header))?;
        }
        Ok(frame)
    }

    /// Records the making of the picture between the last one given and `picture` into `output`; both are at home before and after. `frame` is what
    /// [`Self::prepare`] said, with the same `reset`: what comes out then is of no use. The list has other heaps and another program afterwards.
    ///
    /// # Safety
    /// An open list that runs behind the preparation's: a direct one, or one for compute if the generation was made for that. The textures are there
    /// until the card is through with it.
    pub(super) unsafe fn generate(
        &mut self,
        list: &ID3D12GraphicsCommandList7,
        size: [u32; 2],
        [picture, output]: [&ID3D12Resource; 2],
        reset: bool,
        frame: u64,
    ) -> Result<(), String> {
        let generate = DispatchBetween {
            header: Header::of(DISPATCH_BETWEEN),
            list: list.as_raw(),
            picture: Resource::of(picture),
            outputs: [Resource::of(output), Resource::NONE, Resource::NONE, Resource::NONE],
            count: 1,
            reset: reset.into(),
            // (The colours are kept as an ordinary screen takes them, `FFX_API_BACKBUFFER_TRANSFER_FUNCTION_SRGB`.)
            transfer: 0,
            luminance: [0.0; 2],
            part: [0, 0, size[0] as i32, size[1] as i32],
            frame,
        };
        // SAFETY: as above.
        unsafe { answered("the generation", (self.library.dispatch)(&raw mut self.handle, &raw const generate.header)) }
    }
}

fn answered(what: &str, answer: u32) -> Result<(), String> {
    if answer == DONE { Ok(()) } else { Err(format!("AMD's frame generation: {what} is answered with {answer}")) }
}

impl Drop for Generator {
    fn drop(&mut self) {
        // SAFETY: as for an upscaler.
        let answer = unsafe { (self.library.destroy)(&raw mut self.handle, std::ptr::null()) };
        if answer != DONE {
            tracing::warn!("FSR: a frame generation does not go ({answer})");
        }
    }
}

#[cfg(test)]
#[path = "fidelityfx_tests.rs"]
mod tests;
