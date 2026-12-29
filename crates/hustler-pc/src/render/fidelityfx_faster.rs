//! The same picture from AMD's upscaler in less of the card's time.
//!
//! Its textures are made to be drawn into as well as written by shaders, and it never draws: the card packs such a texture, and its last pass writes
//! every other pixel both ways, which a packed one takes badly. `LARP_FSR_PLAIN=0`: as the library asks.
//!
//! Its programs may be had in a faster form: `faster\<hash>.dxil` beside the library, `<hash>` that of the program it gives. They are made on the
//! player's own PC out of the library's (`scripts/improve/fsr`), and one it does not know, from another version, is left as it is.
//! `LARP_FSR_FASTER=0`: none.
//!
//! FSR 4.1.2 on an RX 6800, 1920x1080 to 3840x2160, off the game (`the_passes_of_an_upscaling`): 3.93 ms as it is, 3.80 without the mark, 3.53 with both.
//! The picture is the same to the last bit.
//!
//! The library makes both by the functions in the device's table. Ours stand in two places of it, and do nothing for anybody but a thread that is
//! inside a call of the library's ([`within`]).
use std::cell::Cell;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
use windows::core::{GUID, HRESULT, Interface};

use crate::d3d::err;

/// Their places in `ID3D12Device`'s table.
const COMPUTE_PIPELINE: usize = 11;
const COMMITTED: usize = 27;
static BEFORE: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

thread_local! { static WITHIN: Cell<bool> = const { Cell::new(false) }; }

struct How {
    plain: bool,
    programs: Option<PathBuf>,
}

static HOW: OnceLock<How> = OnceLock::new();
/// Textures made without the mark, programs seen, and those of them that were had in a faster form.
static DONE: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];

/// Runs a call of the library's.
pub(super) fn within<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            WITHIN.set(self.0);
        }
    }
    let _back = Back(WITHIN.replace(true));
    f()
}

/// What became of it so far: (textures, programs, faster ones).
pub(super) fn done() -> [u32; 3] {
    [0, 1, 2].map(|i| DONE[i].load(Relaxed))
}

/// The number a program goes by (FNV-1a, 64 bits, of its whole container).
pub(super) fn number(code: &[u8]) -> u64 {
    code.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

type Committed = unsafe extern "system" fn(
    *mut c_void,
    *const D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_FLAGS,
    *const D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_STATES,
    *const D3D12_CLEAR_VALUE,
    *const GUID,
    *mut *mut c_void,
) -> HRESULT;

/// Its flags if it is one that shaders write and that is marked for drawing too: without that mark.
fn unmarked(desc: &D3D12_RESOURCE_DESC) -> Option<D3D12_RESOURCE_FLAGS> {
    let both = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
    (desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && desc.Flags.contains(both)).then(|| D3D12_RESOURCE_FLAGS(desc.Flags.0 & !D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET.0))
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn committed(
    device: *mut c_void,
    heap: *const D3D12_HEAP_PROPERTIES,
    flags: D3D12_HEAP_FLAGS,
    desc: *const D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
    clear: *const D3D12_CLEAR_VALUE,
    kind: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    // SAFETY: what stood in this place of the table; the arguments are the caller's, but for a description of ours that lives for the call.
    unsafe {
        let own: Committed = std::mem::transmute::<usize, Committed>(BEFORE[1].load(Relaxed));
        if WITHIN.get() && HOW.get().is_some_and(|h| h.plain) && !desc.is_null() && state != D3D12_RESOURCE_STATE_RENDER_TARGET {
            if let Some(flags_of_it) = unmarked(&*desc) {
                let plain = D3D12_RESOURCE_DESC { Flags: flags_of_it, ..*desc };
                let answer = own(device, heap, flags, &plain, state, std::ptr::null(), kind, out);
                if answer.is_ok() {
                    DONE[0].fetch_add(1, Relaxed);
                    return answer;
                }
            }
        }
        own(device, heap, flags, desc, state, clear, kind, out)
    }
}

type Pipeline = unsafe extern "system" fn(*mut c_void, *const D3D12_COMPUTE_PIPELINE_STATE_DESC, *const GUID, *mut *mut c_void) -> HRESULT;

unsafe extern "system" fn pipeline(device: *mut c_void, desc: *const D3D12_COMPUTE_PIPELINE_STATE_DESC, kind: *const GUID, out: *mut *mut c_void) -> HRESULT {
    // SAFETY: as above; the program is read as long as its description says it is.
    unsafe {
        let own: Pipeline = std::mem::transmute::<usize, Pipeline>(BEFORE[0].load(Relaxed));
        if WITHIN.get() && !desc.is_null() && !(*desc).CS.pShaderBytecode.is_null() {
            DONE[1].fetch_add(1, Relaxed);
            if let Some(folder) = HOW.get().and_then(|h| h.programs.as_deref()) {
                let code = std::slice::from_raw_parts((*desc).CS.pShaderBytecode.cast::<u8>(), (*desc).CS.BytecodeLength);
                if let Ok(faster) = std::fs::read(folder.join(format!("{:016x}.dxil", number(code)))) {
                    // (A copy whose root signature is not counted: it is the caller's.)
                    let mut with = std::mem::ManuallyDrop::new(std::ptr::read(desc));
                    with.CS = D3D12_SHADER_BYTECODE { pShaderBytecode: faster.as_ptr().cast(), BytecodeLength: faster.len() };
                    let answer = own(device, &raw const *with, kind, out);
                    if answer.is_ok() {
                        DONE[2].fetch_add(1, Relaxed);
                        return answer;
                    }
                    tracing::warn!("FSR: the card does not take the faster form of {:016x} ({answer:?}): the library's own", number(code));
                }
            }
        }
        own(device, desc, kind, out)
    }
}

/// Stands ours into the device's table, once. `amds`: the card is AMD's; `rdna2`: one the faster programs were timed on.
pub(super) fn install(device: &ID3D12Device, library: &Path, amds: bool, rdna2: bool) -> Result<(), String> {
    let wants = |name: &str, own: bool| std::env::var(name).map_or(own, |v| v.trim() != "0");
    let programs = Some(library.join("faster")).filter(|folder| wants("LARP_FSR_FASTER", rdna2) && folder.is_dir());
    let how = How { plain: wants("LARP_FSR_PLAIN", amds), programs };
    if !how.plain && how.programs.is_none() || HOW.set(how).is_err() {
        return Ok(());
    }
    // SAFETY: the table of a device that is there, which stays as long as Direct3D does. A place in it is written as a whole, with a function of the
    // type it has, and what stood there is known before.
    unsafe {
        let table = *device.as_raw().cast::<*mut usize>();
        for (i, (at, ours)) in [(COMPUTE_PIPELINE, pipeline as *const () as usize), (COMMITTED, committed as *const () as usize)].into_iter().enumerate() {
            let place = table.add(at);
            let mut was = PAGE_PROTECTION_FLAGS(0);
            VirtualProtect(place.cast(), 8, PAGE_READWRITE, &mut was).map_err(err("the device's functions"))?;
            BEFORE[i].store(place.read(), Relaxed);
            place.write_volatile(ours);
            let _ = VirtualProtect(place.cast(), 8, was, &mut was);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_written_and_marked_for_drawing_loses_the_mark() {
        let of = |dimension, flags| unmarked(&D3D12_RESOURCE_DESC { Dimension: dimension, Flags: flags, ..Default::default() });
        let (target, written) = (D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
        assert_eq!(of(D3D12_RESOURCE_DIMENSION_TEXTURE2D, target | written), Some(written));
        assert_eq!(of(D3D12_RESOURCE_DIMENSION_TEXTURE2D, target), None);
        assert_eq!(of(D3D12_RESOURCE_DIMENSION_TEXTURE2D, written), None);
        assert_eq!(of(D3D12_RESOURCE_DIMENSION_BUFFER, target | written), None);
    }

    #[test]
    fn a_program_goes_by_its_number() {
        assert_eq!(number(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(number(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn the_call_is_over_when_it_is_over() {
        assert!(!WITHIN.get());
        within(|| {
            within(|| assert!(WITHIN.get()));
            assert!(WITHIN.get());
        });
        assert!(!WITHIN.get());
    }
}
