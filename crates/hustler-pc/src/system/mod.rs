//! The game's memory, its files and its window, as the direct renderer needs them (docs of its origin: Hustler, PC_SYSTEM.md): memory the card can
//! be shown where it lies, reads that go straight into the renderer's buffers, and the window it presents to. Everything else the game asks of the
//! system stays V7's (`larp-hle`): sound, input, saves, the player, tasks, threads.
mod ending;
mod files;
mod imports;
mod layouts;
mod memory;
pub(crate) mod pieces;
mod reads;
mod store;
mod streamed;
pub(crate) use streamed::in_use;
mod streams;
pub(crate) mod window;

use std::ffi::{CStr, c_char};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};

pub use ending::end;
pub(crate) use ending::{gone, lost};
pub(crate) use imports::Ours;
pub(crate) use larp_core::patience::Patience;
pub(crate) use memory::{Allocate, Free, allocator};
pub use window::Messages;

const UPSCALER: &str = "amd_fidelityfx_loader_xbox.dll";

/// What V7 says of the game before it runs.
pub struct Game<'a> {
    /// The libraries that came with the game: where they are mapped, and what they are.
    pub libraries: Vec<(usize, &'a larp_pe::ImageInfo)>,
    /// The folder with its files, and the one for what it needs only for a while.
    pub folder: PathBuf,
    pub temporary: PathBuf,
    /// Where textures are kept as they are once unpacked, and how many bytes of them; nothing: they are unpacked each time.
    pub unpacked: Option<(PathBuf, u64)>,
    /// Where the older layer keeps the same: it is read there too.
    pub lent: Option<PathBuf>,
    /// How many bytes of the world the game should aim to have in memory; nothing: as many as it wants to.
    pub stream_budget: Option<u64>,
    /// Marks of 64 bits for each 256 bytes from an address on, none of them 0; none: this processor makes none.
    pub marks: Option<fn(*const u8, &mut [u64]) -> bool>,
    /// Which of AMD's upscalers to make, by their names, on an RX 6000 card or another; none: the library's own pick.
    pub fsr_version: fn(&[String], bool) -> Option<usize>,
    /// Around the turn of the frame heaps: V7's threads give out pieces of blocks of their own, which end there.
    pub around_turn: fn(&mut dyn FnMut()),
    /// How much of its upscaler's bias the game's textures get: all of it less so many levels, or none ([`crate::render`], `samplers.rs`).
    pub texture_bias: Option<f32>,
    /// Has Intel's frame generation make its lists for a compute queue, and says whether it does.
    pub intel_computes: fn(&windows::Win32::Graphics::Direct3D12::ID3D12Device) -> bool,
    /// The driver's own way to have the pad read late.
    pub anti_lag: crate::render::anti_lag::AntiLag,
    /// What lies over a picture of this size: the performance panel, the menu, notices.
    pub panels: fn([u32; 2]) -> Vec<std::sync::Arc<larp_overlay::Flat>>,
    /// Who gets the window's messages for keys and the mouse.
    pub messages: Messages,
    /// Ends the game in good order.
    pub leave: fn(i32),
}

pub(crate) fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the game's program is mapped.
static BASE: AtomicUsize = AtomicUsize::new(0);
pub(crate) fn base() -> usize {
    BASE.load(Relaxed)
}

/// A text of the game's, if it gave one.
fn text(at: *const c_char) -> Option<String> {
    // SAFETY: nothing, or a text with an end.
    (!at.is_null()).then(|| unsafe { CStr::from_ptr(at) }.to_string_lossy().into_owned())
}

/// A function of one of Windows' own libraries. `name` ends in a zero.
fn of_windows(library: &CStr, name: &str) -> Option<usize> {
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExA};
    debug_assert!(name.ends_with('\0'));
    // SAFETY: names with an end; the system's own folder alone is looked in.
    unsafe {
        let module = LoadLibraryExA(library.as_ptr().cast(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if module.is_null() { None } else { GetProcAddress(module, name.as_ptr()).map(|at| at as *const () as usize) }
    }
}

/// Whether the disk of a folder has room for what is kept only to save time. The last of it belongs to the saves, and to Windows.
pub(crate) fn roomy(folder: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    const STAYS: u64 = 4 << 30;
    let name: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: a text with an end, and a place of ours.
    let known = unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(name.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    known == 0 || free >= STAYS
}

/// Puts memory, files, window and the console's graphics library into the program's address slots and in the place of the engine's functions.
/// Behind `V7`'s own binding of its imports, whose answers for these are written over.
///
/// # Safety
/// The program of [`crate::title::BUILD`], which `info` describes, is mapped at `base`; its imports are bound and nothing of it runs yet.
pub(crate) unsafe fn install(base: usize, info: &larp_pe::ImageInfo, game: Game<'_>) -> Result<(), String> {
    BASE.store(base, Relaxed);
    let _ = crate::render::AROUND_TURN.set(game.around_turn);
    if let Some(marks) = game.marks {
        let _ = crate::render::MARKS.set(marks);
    }
    let _ = crate::render::TEXTURE_BIAS.set(game.texture_bias);
    let _ = crate::panels::OVER.set(game.panels);
    let _ = crate::render::INTEL_COMPUTES.set(game.intel_computes);
    let _ = crate::render::anti_lag::BY.set(game.anti_lag);
    let asked = streamed::Asked { target: game.stream_budget, awaited: reads::into };
    let store = game.unpacked.as_ref().and_then(|(folder, bytes)| {
        let store = store::Store::open(folder, *bytes).map(|store| if let Some(lent) = &game.lent { store.lent(lent) } else { store });
        store.inspect_err(|why| tracing::warn!("files: textures are unpacked each time, for {} cannot be used: {why}", folder.display())).ok()
    });
    let processors = std::thread::available_parallelism().map_or(4, |n| n.get());
    // `LARP_PC_READ_BEHIND=1`: extra lower-priority reading threads behind the first ones (default: old single group of 2-6).
    let reading = if std::env::var("LARP_PC_READ_BEHIND").is_ok_and(|v| v.trim() == "1") {
        // SAFETY: a plain query into our own structure.
        let memory = unsafe {
            let mut status: windows_sys::Win32::System::SystemInformation::MEMORYSTATUSEX = std::mem::zeroed();
            status.dwLength = size_of_val(&status) as u32;
            (windows_sys::Win32::System::SystemInformation::GlobalMemoryStatusEx(&mut status) != 0).then_some(status.ullTotalPhys >> 30)
        };
        let workers = std::env::var("LARP_DSTORAGE_WORKERS").ok().and_then(|v| v.trim().parse::<usize>().ok());
        reads::Threads::of(workers, processors, memory)
    } else {
        reads::Threads { first: (processors / 4).clamp(2, 6), behind: 0 }
    };
    reads::install(reading, store)?;
    window::tell(game.messages);
    ending::by(game.leave);
    let ours = [memory::imports(base), files::imports(), window::imports(), layouts::imports(), crate::render::libraries::imports()].concat();
    let mut places = imports::places(info, &ours)?;
    // The upscaler's library: the console's knows one size of picture only.
    places.extend(imports::of_library(info, UPSCALER).filter_map(|(slot, name)| Some((slot, crate::render::upscaler(&name.to_string())?))));
    // The game's own libraries (its films) hand memory to and fro with it.
    let shared = memory::imports(base);
    let theirs: Vec<_> = game.libraries.iter().map(|&(at, info)| (at, imports::places_there(info, &shared))).collect();
    // SAFETY: by contract.
    unsafe {
        window::watched(base);
        files::install(base, &game.folder, &game.temporary)?;
        streams::install(base)?;
        memory::install(base)?;
        streamed::install(base, asked)?;
        crate::render::read_back::install(base)?;
        crate::render::resources::install(base)?;
        for (at, places) in &theirs {
            imports::fill(*at, places)?;
        }
        imports::fill(base, &places)
    }
}

/// How the game's memory and files stand, for the log.
pub(crate) fn line() -> Option<String> {
    Some(format!("system: {}; {}; {}", streamed::line(), reads::line(), memory::line()))
}
