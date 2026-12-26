//! Raw buffer views written by the layer itself (`LARP_OWN_VIEWS`, on).
//!
//! A fast drive makes some 3,000 raw views a frame. Microsoft's runtime
//! checks each and hands it to the driver, about a microsecond a view at
//! 2.3 GHz, for 32 bytes that say only an address and a length. Radeon's
//! driver (measured on an RX 6800) gives as a heap's CPU handle the
//! address of a record of its own for the slot:
//!
//! - where the slot's hardware view lies (32 bytes: address, length, and
//!   one word that is the same for every raw view; the rest zeros);
//! - where 32 more bytes lie, zeros for a buffer;
//! - its object for the resource;
//! - twice the view's byte offset in it.
//!
//! None of that is promised, so nothing is assumed: [`form`] has the
//! runtime make views of two buffers in a heap of each sort, and unless
//! every byte of each is what is written here, the runtime goes on making
//! them all. The first view of a buffer in a list is always the runtime's:
//! it gives the driver's object for the buffer, and is compared once more.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R32_TYPELESS, DXGI_SAMPLE_DESC};
use windows::core::Interface;

type Words = [u32; 8];

/// What a CPU handle of the driver's points to.
#[repr(C)]
#[derive(Clone, Copy)]
struct Record {
    view: *mut Words,
    more: *mut Words,
    resource: usize,
    twice: u64,
}
const _: () = assert!(size_of::<Record>() == 32);

/// A buffer the list holds until it has run, so that its address names no
/// other one meanwhile. `va` 0: its views are left to the runtime.
#[derive(Clone, Copy, Default)]
struct Known {
    buffer: usize,
    resource: usize,
    va: u64,
    width: u64,
}

/// The buffers of one host list. Dropped with the list's holds.
#[derive(Default)]
pub(crate) struct OwnViews {
    known: [Known; 16],
}

#[inline]
fn words(va: u64, len: u32, form: u32) -> Words {
    [va as u32, (va >> 32) as u32 & 0xffff, len, form, 0, 0, 0, 0]
}

impl Known {
    /// Whether the view can be written here, else the runtime is asked (and
    /// refuses what it refuses).
    #[inline]
    fn takes(&self, offset: u64, len: u32) -> bool {
        self.va != 0 && offset.is_multiple_of(16) && offset.checked_add(u64::from(len)).is_some_and(|end| end <= self.width)
    }

    /// The buffer of a view the runtime just made at `at`, if all of it is
    /// as [`write`] would have written it. What the card reads is looked at
    /// for the first [`LOOKED`] buffers only: it lies in mapped card memory,
    /// where a read costs more than the views it saves. One that differs
    /// starts the count again.
    #[cold]
    fn learn(buffer: &ID3D12Resource, offset: u64, len: u32, form: u32, at: D3D12_CPU_DESCRIPTOR_HANDLE) -> Self {
        const LOOKED: u32 = 4096;
        static LOOKS: AtomicU32 = AtomicU32::new(0);
        let mut known = Self { buffer: buffer.as_raw() as usize, ..Default::default() };
        // SAFETY: a live buffer; [`form`] found the driver's handles to be
        // addresses of records whose two pointers are mapped.
        unsafe {
            let va = buffer.GetGPUVirtualAddress();
            let record = std::ptr::read(at.ptr as *const Record);
            if record.twice != offset * 2 || record.resource == 0 {
                return known;
            }
            if LOOKS.load(Relaxed) < LOOKED {
                if std::ptr::read_volatile(record.view) != words(va + offset, len, form)
                    || std::ptr::read_volatile(record.more) != [0; 8]
                {
                    LOOKS.store(0, Relaxed);
                    return known;
                }
                LOOKS.fetch_add(1, Relaxed);
            }
            (known.resource, known.va, known.width) = (record.resource, va, buffer.GetDesc().Width);
        }
        known
    }

    /// # Safety
    /// `at`: a slot of a view heap of ours nobody else writes, on a device
    /// [`form`] answered for; the buffer is alive.
    #[inline]
    unsafe fn write(&self, offset: u64, len: u32, form: u32, at: D3D12_CPU_DESCRIPTOR_HANDLE) {
        let record = at.ptr as *mut Record;
        // SAFETY: the caller's.
        unsafe {
            let Record { view, more, .. } = std::ptr::read(record);
            // (Mapped card memory in a heap shaders see: whole stores, no reads.)
            std::ptr::write_volatile(view, words(self.va + offset, len, form));
            std::ptr::write_volatile(more, [0; 8]);
            (*record).resource = self.resource;
            (*record).twice = offset * 2;
        }
    }
}

impl OwnViews {
    /// `len` bytes from `offset` of `buffer` as a raw view (`desc` says the
    /// same) into the slot `at`, as [`crate::byteviews::srv`]. The list
    /// holds `buffer` until it has run.
    #[inline]
    pub(crate) fn raw(
        &mut self,
        device: &ID3D12Device,
        buffer: &ID3D12Resource,
        offset: u64,
        len: u32,
        desc: &D3D12_SHADER_RESOURCE_VIEW_DESC,
        at: D3D12_CPU_DESCRIPTOR_HANDLE,
    ) -> bool {
        let Some(form) = form(device) else {
            return crate::byteviews::srv(device, buffer, desc, 4, at);
        };
        let id = buffer.as_raw() as usize;
        let known = &mut self.known[(id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize >> 60];
        if known.buffer == id && known.takes(offset, len) {
            // SAFETY: the list's own slot, a buffer it holds.
            unsafe { known.write(offset, len, form, at) };
            return true;
        }
        let made = crate::byteviews::srv(device, buffer, desc, 4, at);
        if made && known.buffer != id {
            *known = Known::learn(buffer, offset, len, form, at);
        }
        made
    }
}

/// The word every raw view of the driver's has in common, if its views are
/// what is written here. Asked of the host device once.
#[inline]
fn form(device: &ID3D12Device) -> Option<u32> {
    static FORM: OnceLock<Option<u32>> = OnceLock::new();
    *FORM.get_or_init(|| {
        if cfg!(any(test, feature = "diagnostics", not(target_arch = "x86_64")))
            || !crate::perf_flags::env_default_on("LARP_OWN_VIEWS", "raw buffer views written without the runtime")
        {
            return None;
        }
        let found = probe(device);
        tracing::info!(on = found.is_ok(), why = found.as_ref().err(), "raw buffer views written without the runtime: the driver's form");
        found.ok()
    })
}

fn mapped(at: usize, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::*;
    if at == 0 || !at.is_multiple_of(8) {
        return false;
    }
    // SAFETY: plain data, written by the call.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: asks about an address, of any value.
    let asked = unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) };
    asked != 0
        && info.State == MEM_COMMIT
        && info.Protect & 0xff == PAGE_READWRITE
        && at + len <= info.BaseAddress as usize + info.RegionSize
}

fn probe(device: &ID3D12Device) -> Result<u32, &'static str> {
    const SLOTS: u32 = 64;
    const WIDTH: u64 = 4 << 20;
    let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
    // SAFETY: asks for a number.
    if unsafe { device.GetDescriptorHandleIncrementSize(kind) } != 32 {
        return Err("a slot is not 32 bytes");
    }
    let buffer = || -> Option<ID3D12Resource> {
        let mut made = None;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: WIDTH,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        // SAFETY: plain creation of a buffer.
        unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made) }.ok()?;
        made
    };
    let (Some(a), Some(b)) = (buffer(), buffer()) else { return Err("no buffer to try") };
    let mut form = None;
    for flags in [D3D12_DESCRIPTOR_HEAP_FLAG_NONE, D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE] {
        let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: kind, NumDescriptors: SLOTS, Flags: flags, NodeMask: 0 };
        // SAFETY: plain creation of a heap.
        let Ok(heap) = (unsafe { device.CreateDescriptorHeap::<ID3D12DescriptorHeap>(&desc) }) else { return Err("no heap to try") };
        // SAFETY: a live heap.
        let start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() }.ptr;
        if !mapped(start, SLOTS as usize * 32) {
            return Err("a handle is no address");
        }
        let mut resources = [0usize; 2];
        let mut x = 88_172_645_463_325_252u64;
        for i in 0..512u32 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let which = (x & 1) as usize;
            let buffer = [&a, &b][which];
            let offset = (x >> 8) % (WIDTH - 16) & !15;
            let most = (WIDTH - offset) as u32;
            let len = (((x >> 36) as u32 % if i & 2 == 0 { most } else { most.min(4096) }) & !3).max(4);
            let view = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_R32_TYPELESS,
                ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Buffer: D3D12_BUFFER_SRV {
                        FirstElement: offset / 4,
                        NumElements: len / 4,
                        StructureByteStride: 0,
                        Flags: D3D12_BUFFER_SRV_FLAG_RAW,
                    },
                },
            };
            let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: start + (i % SLOTS) as usize * 32 };
            if !crate::byteviews::srv(device, buffer, &view, 4, at) {
                return Err("a view was refused");
            }
            // SAFETY: inside the slots found mapped above.
            let record = unsafe { std::ptr::read(at.ptr as *const Record) };
            if i < SLOTS && !(mapped(record.view as usize, 32) && mapped(record.more as usize, 32)) {
                return Err("a record's pointers are not mapped");
            }
            // SAFETY: the slot's own memory, found mapped at its first view.
            let word = *form.get_or_insert_with(|| unsafe { std::ptr::read_volatile(record.view) }[3]);
            let known = Known::learn(buffer, offset, len, word, at);
            if known.va == 0 {
                return Err("a view is other than the one expected");
            }
            if resources[which] == 0 {
                resources[which] = known.resource;
            }
            if resources[which] != known.resource || resources[0] == resources[1] {
                return Err("a buffer's object is not its own");
            }
        }
    }
    form.ok_or("nothing tried")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_view_says_the_buffer_offset_and_length_and_leaves_the_slots_pointers() {
        let (mut view, mut more) = ([7u32; 8], [7u32; 8]);
        let mut record = Record { view: &mut view, more: &mut more, resource: 1, twice: 2 };
        let known = Known { buffer: 5, resource: 0x1234, va: 0x3_1010_0000, width: 0x2_0000 };
        let at = D3D12_CPU_DESCRIPTOR_HANDLE { ptr: std::ptr::from_mut(&mut record) as usize };
        let pointers = (record.view, record.more);
        // SAFETY: the record and its two targets are this test's.
        unsafe { known.write(0x1230, 0x1_0004, 0x3101_4fac, at) };
        // SAFETY: as above.
        let now = unsafe { std::ptr::read_volatile(&record) };
        assert_eq!((now.view, now.more), pointers);
        assert_eq!((now.resource, now.twice), (0x1234, 0x2460));
        // (The bytes Radeon's driver wrote for this very view.)
        assert_eq!(view, [0x1010_1230, 3, 0x1_0004, 0x3101_4fac, 0, 0, 0, 0]);
        assert_eq!(more, [0; 8]);
    }

    #[test]
    fn only_views_the_runtime_would_take_are_written_here() {
        let known = Known { buffer: 5, resource: 6, va: 1 << 32, width: 4096 };
        assert!(known.takes(0, 4096) && known.takes(4080, 16));
        assert!(!known.takes(4080, 20) && !known.takes(8, 4) && !known.takes(u64::MAX & !15, 32));
        assert!(!Known { va: 0, ..known }.takes(0, 4));
    }
}
