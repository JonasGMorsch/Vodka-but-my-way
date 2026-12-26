//! Memory of the game's that the card can be shown where it lies ("Memory" in docs/PC_SYSTEM.md).
//!
//! The console's processors see the same memory. Here the card sees of the game's what the renderer opens for it (`render::space`), and
//! Windows opens memory in two ways, each with a catch. By its address: then it reads the first byte of every page and writes it back, and
//! what another thread wrote there in between is lost. (The engine's heap for small blocks keeps its books in just those places. It lost a
//! step of them now and then, and two threads had the same block.) By the handle of a section: then nobody's bytes are touched, but Windows
//! keeps the section for good, whatever is closed and even when the process is gone: each start of the game cost the PC 2 GB until its next.
//!
//! So a piece is opened by its address when it is new. Before anybody has it, there is nothing in it to lose.
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::{OnceLock, PoisonError, RwLock};
use std::time::Instant;

use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12Device13, ID3D12Heap, ID3D12Pageable};
use windows::core::Interface;

use super::memory::{PAGE, commit, end, large as large_pages, range};
use crate::d3d::err;
use crate::render::slow::{self, On};

/// Whole pages of 64 KiB, and the heap they are for the card (none: there was no card when they were new). They stay as long as the process does.
#[derive(Clone, Debug)]
pub(crate) struct Piece {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) heap: Option<ID3D12Heap>,
}

/// By where they begin.
static PIECES: RwLock<BTreeMap<usize, Piece>> = RwLock::new(BTreeMap::new());
/// Who opens them.
static CARD: OnceLock<ID3D12Device13> = OnceLock::new();

/// What is new from here on is opened with this device.
pub(crate) fn open_with(device: &ID3D12Device) -> Result<(), String> {
    let device = device.cast().map_err(err("a device that opens memory in place"))?;
    CARD.get_or_init(|| device);
    Ok(())
}

/// Whether what is new is shown to the card.
pub(super) fn card_is_there() -> bool {
    CARD.get().is_some()
}

/// The piece an address lies in. (None: nothing is there, or it came from somewhere else.)
pub(crate) fn around(address: usize) -> Option<Piece> {
    let pieces = PIECES.read().unwrap_or_else(PoisonError::into_inner);
    pieces.range(..=address).next_back().map(|(_, piece)| piece).filter(|piece| address < piece.to).cloned()
}

/// New memory in one piece, whole pages of 64 KiB. Its addresses begin on `align` (0: on such a page).
pub(crate) fn new(bytes: usize, align: usize) -> Option<usize> {
    let bytes = bytes.next_multiple_of(PAGE);
    range(bytes, align, false).filter(|&at| fill(at, bytes))
}

/// The same in pages of 2 MiB, for a heap that is large and wanted on such: the game's three general ones. Its own code then finds its addresses in
/// the processor's cache for them far more often (V7 measured 1.5 to 3 % less processor time a frame). `LARP_LARGE_TITLE_HEAPS=0`: never. None:
/// Windows has no such memory for us, or the card does not take it.
pub(crate) fn large(bytes: usize, align: usize) -> Option<usize> {
    const LEAST: usize = 64 << 20;
    if bytes < LEAST || align != 2 << 20 || std::env::var("LARP_LARGE_TITLE_HEAPS").is_ok_and(|v| v.trim() == "0") {
        return None;
    }
    let (bytes, began) = (bytes.next_multiple_of(2 << 20), Instant::now());
    let at = large_pages(bytes)?;
    let heap = match CARD.get().map(|card| opened(card, at, bytes)).transpose() {
        Ok(heap) => heap,
        Err(e) => {
            tracing::warn!("memory: the card is not shown {} MiB in pages of 2 MiB ({e}); ordinary ones instead", bytes >> 20);
            end(at);
            return None;
        }
    };
    tracing::info!("memory: {} MiB at {at:#x} in pages of 2 MiB, after {} ms", bytes >> 20, began.elapsed().as_millis());
    PIECES.write().unwrap_or_else(PoisonError::into_inner).insert(at, Piece { from: at, to: at + bytes, heap });
    Some(at)
}

/// Memory in one piece behind whole pages of a range that have none.
pub(super) fn fill(at: usize, bytes: usize) -> bool {
    if !commit(at, bytes) {
        return false;
    }
    let began = Instant::now();
    let heap = CARD.get().and_then(|card| match opened(card, at, bytes) {
        Ok(heap) => Some(heap),
        Err(e) => {
            tracing::error!("memory: the card cannot be shown {bytes:#x} bytes at {at:#x}: {e}");
            None
        }
    });
    slow::spent(On::Memory, began.elapsed());
    PIECES.write().unwrap_or_else(PoisonError::into_inner).insert(at, Piece { from: at, to: at + bytes, heap });
    true
}

fn opened(card: &ID3D12Device13, at: usize, bytes: usize) -> windows::core::Result<ID3D12Heap> {
    // SAFETY: memory of ours that nobody else knows of yet.
    unsafe {
        let heap: ID3D12Heap = card.OpenExistingHeapFromAddress1(at as *const c_void, bytes)?;
        // (Much of it the card is never shown: until it is, Windows may do with the pages as with any other. See `render::space`.)
        card.Evict(&[Some(heap.cast::<ID3D12Pageable>()?)])?;
        Ok(heap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_leads_to_its_piece() {
        let at = new(3 * PAGE + 1, 2 << 20).unwrap();
        assert!(at.is_multiple_of(2 << 20) && at >= 1 << 32 && at + 4 * PAGE < 1 << 40);
        let piece = around(at + 4 * PAGE - 1).unwrap();
        assert_eq!((piece.from, piece.to), (at, at + 4 * PAGE));
        assert!(around(at - 1).is_none_or(|p| p.from != at) && around(at + 4 * PAGE).is_none_or(|p| p.from != at));
        // SAFETY: memory of this test's: it is there to its last byte, and empty.
        unsafe {
            let last = (at + 4 * PAGE - 1) as *mut u8;
            assert_eq!(last.read(), 0);
            last.write(5);
        }
    }

    /// The card reads what lies in pages of 2 MiB where it lies.
    #[test]
    fn the_card_sees_large_pages() {
        use windows::Win32::Graphics::Direct3D12::*;
        let Some(gpu) = crate::render::testgpu::Gpu::get() else { return };
        open_with(&gpu.device).unwrap();
        let bytes = 66u64 << 20;
        let Some(at) = large(bytes as usize - 5, 2 << 20) else {
            println!("no pages of 2 MiB for this account, or the card does not take them");
            return;
        };
        let piece = around(at + bytes as usize - 1).unwrap();
        assert_eq!((piece.from, piece.to), (at, at + bytes as usize));
        let heap = piece.heap.expect("a heap of the card's");
        let flags = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS | D3D12_RESOURCE_FLAG_ALLOW_CROSS_ADAPTER;
        // SAFETY: memory of this test's, a buffer over it that goes first, and the card is through with it after each reading.
        unsafe {
            gpu.device.MakeResident(&[Some(heap.cast::<ID3D12Pageable>().unwrap())]).unwrap();
            let mut over: Option<ID3D12Resource> = None;
            gpu.device.CreatePlacedResource(&heap, 0, &crate::render::space::buffer_desc(bytes, flags), D3D12_RESOURCE_STATE_COMMON, None, &mut over).unwrap();
            let over = over.unwrap();
            for (off, value) in [(0usize, 7u32), ((35 << 20) + 12, 8), (bytes as usize - 4, 9)] {
                ((at + off) as *mut u32).write_volatile(value);
                assert_eq!(gpu.read_buffer(&over, off as u64, 4), value.to_le_bytes());
            }
        }
        println!("the card has a heap over 66 MiB of large pages");
    }

    #[test]
    fn pieces_fill_a_range_in_any_order() {
        let at = range(16 * PAGE, 0, false).unwrap();
        // From the middle, up to its neighbours, at both ends, and one that is all there is between two others.
        for (first, pages) in [(6, 2), (8, 1), (0, 1), (15, 1), (3, 3), (1, 2)] {
            assert!(around(at + first * PAGE).is_none() && fill(at + first * PAGE, pages * PAGE), "pages {first} to {}", first + pages);
            let piece = around(at + (first + pages) * PAGE - 1).unwrap();
            assert_eq!((piece.from, piece.to), (at + first * PAGE, at + (first + pages) * PAGE));
            // SAFETY: memory of this test's.
            unsafe { ((at + first * PAGE) as *mut usize).write(first) };
        }
        assert!(around(at + 9 * PAGE).is_none() && around(at + 14 * PAGE).is_none());
        // SAFETY: as above.
        assert!([0, 1, 3, 6, 8, 15].iter().all(|&first| unsafe { ((at + first * PAGE) as *const usize).read() } == first));
    }
}
