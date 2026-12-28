//! What AMD's compiler makes of every program set of the game's pipelines: registers, and bytes of a thread's own memory (values that found no register and
//! lie in the card's memory instead). A tool: AMD's analyzer interface, in one process, with the renderer's own signatures and states. (`spill_all.py` starts
//! five programs for each and stands in a line at the driver: 0.8 a second.) Interface: GPUOpen's Radeon GPU Analyzer, `AmdExtD3DShaderAnalyzerApi.h`, MIT.
use std::ffi::c_void;

use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMPUTE_PIPELINE_STATE_DESC, D3D12_PIPELINE_STATE_STREAM_DESC, D3D12_SHADER_BYTECODE, ID3D12Device, ID3D12PipelineState, ID3D12RootSignature,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{GUID, HRESULT, IUnknown, Interface, s, w};

const FACTORY: GUID = GUID::from_u128(0x014937ec_9288_446f_a9ac_d75a8e3a984f);
/// With descriptions as streams, and mesh programs. (The driver 32.0.21045 for RX 6000 has only the one before; the library RGA brings along has it.)
const ANALYZER4: GUID = GUID::from_u128(0x7710e672_392f_47ea_bec5_44cdac25cab3);
const ANALYZER3: GUID = GUID::from_u128(0xd54ea359_be21_40a5_89ff_4e81acad88a1);

/// `AmdExtD3DShaderStats`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Stats {
    pub stages: u32,
    /// (What follows is a structure of its own in the header, on eight bytes.)
    _rest: u32,
    pub vgprs: u32,
    pub sgprs: u32,
    pub group_most: u32,
    pub group_bytes: usize,
    pub spilled: usize,
    pub physical: [u32; 2],
    pub available: [u32; 2],
    pub isa: usize,
}
const _: () = assert!(std::mem::size_of::<Stats>() == 64 && std::mem::offset_of!(Stats, spilled) == 32);

/// `AmdExtD3DComputeShaderStats`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Compute {
    of: Stats,
    group: [u32; 3],
}

pub(super) struct Analyzer(IUnknown, bool);
// SAFETY: made to be called from many threads, as the device it belongs to.
unsafe impl Send for Analyzer {}
// SAFETY: as above.
unsafe impl Sync for Analyzer {}

type Create = unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
type CreateOf = unsafe extern "system" fn(*mut c_void, *mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
type Pipeline = unsafe extern "system" fn(*mut c_void, *const D3D12_PIPELINE_STATE_STREAM_DESC, *const GUID, *mut *mut c_void, *mut *mut c_void) -> HRESULT;
type Whole = unsafe extern "system" fn(*mut c_void, *const D3D12_COMPUTE_PIPELINE_STATE_DESC, *const GUID, *mut *mut c_void, *mut *mut c_void) -> HRESULT;
type Read = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT;

impl Analyzer {
    /// The function at this place of the interface's table.
    unsafe fn at(this: &IUnknown, place: usize) -> usize {
        // SAFETY: the caller's; a COM object begins with its table.
        unsafe { (*this.as_raw().cast::<*const usize>()).add(place).read() }
    }

    pub(super) fn new(device: &ID3D12Device) -> Result<Self, String> {
        // SAFETY: AMD's interface as its header has it.
        unsafe {
            let library = LoadLibraryW(w!("amdxc64.dll")).map_err(|e| e.to_string())?;
            let create: Create = std::mem::transmute(GetProcAddress(library, s!("AmdExtD3DCreateInterface")).ok_or("no such function")?);
            let mut at = std::ptr::null_mut();
            create(device.as_raw(), &FACTORY, &mut at).ok().map_err(|e| e.to_string())?;
            let factory = IUnknown::from_raw(at);
            let create: CreateOf = std::mem::transmute(Self::at(&factory, 3));
            let streams = create(factory.as_raw(), device.as_raw(), &ANALYZER4, &mut at).is_ok();
            if !streams {
                create(factory.as_raw(), device.as_raw(), &ANALYZER3, &mut at).ok().map_err(|e| e.to_string())?;
            }
            Ok(Self(IUnknown::from_raw(at), streams))
        }
    }

    /// It takes streams, and so mesh programs.
    pub(super) fn takes_all(&self) -> bool {
        self.1
    }

    /// A compute program alone.
    pub(super) fn compute(&self, signature: &ID3D12RootSignature, code: &[u8]) -> windows::core::Result<Vec<Stats>> {
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            // SAFETY: a borrowed pointer to it, for as long as the call takes.
            pRootSignature: unsafe { std::mem::transmute_copy(signature) },
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
            ..Default::default()
        };
        // SAFETY: as in `made`.
        unsafe {
            let make: Whole = std::mem::transmute(Self::at(&self.0, 8));
            let (mut state, mut handle, mut all) = (std::ptr::null_mut(), std::ptr::null_mut(), Compute::default());
            make(self.0.as_raw(), &desc, &ID3D12PipelineState::IID, &mut state, &mut handle).ok()?;
            let _state = ID3D12PipelineState::from_raw(state);
            let read: Read = std::mem::transmute(Self::at(&self.0, 10));
            read(self.0.as_raw(), handle, (&raw mut all).cast()).ok()?;
            Ok(vec![all.of])
        }
    }

    /// Makes the pipeline, and says what became of its programs: vertex, task, hull, domain, geometry, mesh and pixel, or the compute program alone.
    pub(super) fn made(&self, desc: &D3D12_PIPELINE_STATE_STREAM_DESC, compute: bool) -> windows::core::Result<(ID3D12PipelineState, Vec<Stats>)> {
        // SAFETY: as above; the places are counted in the header.
        unsafe {
            let make: Pipeline = std::mem::transmute(Self::at(&self.0, 25));
            let (mut state, mut handle) = (std::ptr::null_mut(), std::ptr::null_mut());
            make(self.0.as_raw(), desc, &ID3D12PipelineState::IID, &mut state, &mut handle).ok()?;
            let state = ID3D12PipelineState::from_raw(state);
            let read: Read = std::mem::transmute(Self::at(&self.0, if compute { 10 } else { 26 }));
            if compute {
                let mut all = Compute::default();
                read(self.0.as_raw(), handle, (&raw mut all).cast()).ok()?;
                return Ok((state, vec![all.of]));
            }
            let mut all = [Stats::default(); 7];
            read(self.0.as_raw(), handle, (&raw mut all).cast()).ok()?;
            Ok((state, all.to_vec()))
        }
    }
}
