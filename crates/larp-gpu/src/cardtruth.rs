//! What the card itself holds where a mesh record was read in title memory
//! (`LARP_CARD_TIMES`): behind each submission the records its lists were
//! recorded with are copied out of the heap's copy on the card and compared.
//! Title memory alone cannot say: where a shader wrote a record, it still
//! holds what was there before.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use crate::host::Host;

const MOST: usize = 8192;

struct Out {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    buffer: ID3D12Resource,
    /// The graphics fence's value behind it; the records copied.
    value: u64,
    records: Vec<Wanted>,
}
// SAFETY: free-threaded objects; the list is used under the lock alone.
unsafe impl Send for Out {}

#[derive(Clone, Copy)]
pub(crate) struct Wanted {
    pub at: u64,
    pub told: [u32; 3],
}

static WANTED: Mutex<Vec<Wanted>> = Mutex::new(Vec::new());
static OUTS: Mutex<Vec<Out>> = Mutex::new(Vec::new());
/// Records compared; empty in title memory; of those with groups on the
/// card: all, where the card wrote lately; empty in title memory where the
/// card wrote lately; not empty in title memory and others on the card.
static SEEN: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

pub(crate) fn want(records: impl Iterator<Item = Wanted>) {
    let mut wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner());
    wanted.extend(records);
    let over = wanted.len().saturating_sub(MOST);
    wanted.drain(..over);
}

/// Behind lists sent to the graphics queue.
pub(crate) fn after(host: &Host, queue: &ID3D12CommandQueue, fence: &ID3D12Fence, signal: impl FnOnce() -> Option<u64>) {
    let mut outs = OUTS.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: a plain query.
    let done = unsafe { fence.GetCompletedValue() };
    for out in outs.iter_mut().filter(|o| !o.records.is_empty() && o.value <= done) {
        look(out);
    }
    let records = std::mem::take(&mut *WANTED.lock().unwrap_or_else(|e| e.into_inner()));
    let Some(copy) = records.first().and_then(|r| crate::heapfeed::copy_holding(r.at, 12)) else { return };
    let i = match outs.iter().position(|o| o.records.is_empty()) {
        Some(i) => i,
        None if outs.len() < 64 => match new(host) {
            Some(out) => {
                outs.push(out);
                outs.len() - 1
            }
            None => return,
        },
        None => return,
    };
    let out = &mut outs[i];
    // SAFETY: the list's last work is done (its records were looked at); live
    // buffers, the heap's copy in the common state between submissions.
    let sent = unsafe {
        (|| -> windows::core::Result<()> {
            out.allocator.Reset()?;
            out.list.Reset(&out.allocator, None)?;
            for (i, r) in records.iter().enumerate() {
                out.list.CopyBufferRegion(&out.buffer, i as u64 * 16, &copy.buffer, copy.offset(r.at), 12);
            }
            out.list.Close()?;
            crate::residency::execute(queue, &[Some(out.list.cast()?)]);
            Ok(())
        })()
    };
    if sent.is_ok()
        && let Some(value) = signal()
    {
        out.value = value;
        out.records = records;
    }
}

fn new(host: &Host) -> Option<Out> {
    let buffer = host.read_back_buffer(crate::hostmem::Pool::FedHeap, MOST as u64 * 16)?;
    // SAFETY: plain creation.
    unsafe {
        let allocator: ID3D12CommandAllocator = host.device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).ok()?;
        let list: ID3D12GraphicsCommandList = host.device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).ok()?;
        list.Close().ok()?;
        Some(Out { allocator, list, buffer, value: 0, records: Vec::new() })
    }
}

fn look(out: &mut Out) {
    let records = std::mem::take(&mut out.records);
    let mut data = std::ptr::null_mut();
    // SAFETY: a read-back buffer the card is done with.
    if unsafe { out.buffer.Map(0, None, Some(&mut data)) }.is_err() {
        return;
    }
    for (i, r) in records.iter().enumerate() {
        // SAFETY: inside the buffer.
        let held = unsafe { data.cast::<[u32; 4]>().add(i).read_unaligned() };
        let (none, card_none) = (r.told.contains(&0), held[..3].contains(&0));
        let n = SEEN[0].fetch_add(1, Relaxed) + 1;
        if none {
            SEEN[1].fetch_add(1, Relaxed);
            let lately = crate::heapfeed::card_wrote_lately(r.at, 12);
            if lately {
                SEEN[4].fetch_add(1, Relaxed);
            }
            if !card_none {
                if lately {
                    SEEN[3].fetch_add(1, Relaxed);
                }
                if SEEN[2].fetch_add(1, Relaxed).is_multiple_of(4096) {
                    tracing::info!(at = format_args!("{:#x}", r.at), told = ?r.told, card = ?&held[..3], lately, "a mesh record empty in title memory has groups on the card");
                }
            }
        } else if held[..3] != r.told {
            if SEEN[5].fetch_add(1, Relaxed).is_multiple_of(4096) {
                tracing::info!(at = format_args!("{:#x}", r.at), told = ?r.told, card = ?&held[..3], "a mesh record is another on the card");
            }
        }
        if n.is_multiple_of(1 << 19) {
            tracing::info!(
                seen = ?SEEN.each_ref().map(|n| n.load(Relaxed)),
                "mesh records against the card's (LARP_CARD_TIMES): compared; empty in title memory; of those with groups on the card; \
                 of those where the card wrote lately; empty where the card wrote lately; not empty and other on the card"
            );
        }
    }
    // SAFETY: mapped above.
    unsafe { out.buffer.Unmap(0, None) };
}
