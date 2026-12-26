//! A mapped title image moved onto 2 MiB pages: its data only
//! (`LARP_LARGE_CODE_PAGES=data`, the default), its code as well (`=1`), or
//! nothing (`=0`).
//!
//! The title's code (95 MB) and globals (68 MB) are spread over some forty
//! thousand 4 KiB pages, far more than a core's page-lookup caches hold; the
//! console maps an executable in larger pages. The loader's view of the image
//! is taken away and the same bytes put back at the same addresses: whole
//! 2 MiB blocks of its code and of its writable data in large pages, all else
//! in ordinary ones with the protection it had. The module stays in the
//! loader's list, so its unwind tables, its TLS and its name go on working.
//!
//! The protection of a large page never changes (Windows refuses any but the
//! one it has), so the code's is read-write-execute from the start: what
//! patches code asks for exactly that, and gives back what it found.
//!
//! Needs the right to lock pages in memory. Without it, or without enough
//! free 2 MiB blocks, those bytes get ordinary pages.

use std::ops::Range;
use std::sync::OnceLock;

use anyhow::{Result, bail};
use larp_pe::ImageInfo;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, LUID};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_LARGE_PAGES, MEM_RESERVE, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS, PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, UnmapViewOfFile, VirtualAlloc,
    VirtualProtect, VirtualQuery,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const LARGE: usize = 2 << 20;
const EXECUTE: u32 = 0x2000_0000;
const WRITE: u32 = 0x8000_0000;

/// The moved image: its memory is no longer of the image type.
static MOVED: OnceLock<Range<usize>> = OnceLock::new();

/// Whether `at` lies in an image this module moved.
pub(crate) fn moved(at: usize) -> bool {
    MOVED.get().is_some_and(|r| r.contains(&at))
}

/// What of an image gets large pages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Large {
    /// Its writable data. A core keeps 32 large pages for data at hand, and
    /// 1,024 more behind them, against 8 for code (Haswell, Zen 2 is wider).
    Data,
    /// Its code too.
    CodeAndData,
}

/// What the switch asks for, if anything.
pub(crate) fn wanted() -> Option<Large> {
    match std::env::var("LARP_LARGE_CODE_PAGES").as_deref().map(str::trim) {
        Ok("1") => Some(Large::CodeAndData),
        Ok("0" | "off") => None,
        _ => Some(Large::Data),
    }
}

/// The whole 2 MiB blocks of the sections that hold writable data (and
/// code, if `what` says so), with the protection each gets for good.
fn blocks(base: usize, info: &ImageInfo, what: Large) -> Vec<(Range<usize>, u32)> {
    let mut out: Vec<(Range<usize>, u32)> = Vec::new();
    for s in &info.sections {
        let protect = match (s.characteristics & EXECUTE != 0, s.characteristics & WRITE != 0) {
            (true, _) if what == Large::Data => continue,
            (true, _) => PAGE_EXECUTE_READWRITE,
            (false, true) => PAGE_READWRITE,
            _ => continue,
        };
        let start = (base + s.rva as usize).next_multiple_of(LARGE);
        let end = (base + s.rva as usize + s.virtual_size as usize) / LARGE * LARGE;
        if start < end {
            out.push((start..end, protect));
        }
    }
    out.sort_by_key(|(r, _)| r.start);
    out
}

/// The committed parts of the view at `base` and their protections, and the
/// view's end.
fn parts(base: usize) -> (Vec<(Range<usize>, u32)>, usize) {
    let (mut out, mut at) = (Vec::new(), base);
    loop {
        // SAFETY: a zeroed MEMORY_BASIC_INFORMATION is valid.
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: reads the address space's bookkeeping only.
        let n = unsafe { VirtualQuery(at as *const _, &mut info, size_of_val(&info)) };
        if n == 0 || info.AllocationBase as usize != base {
            return (out, at);
        }
        let end = info.BaseAddress as usize + info.RegionSize;
        if info.State == MEM_COMMIT {
            let protect = match info.Protect {
                PAGE_WRITECOPY => PAGE_READWRITE,
                PAGE_EXECUTE_WRITECOPY => PAGE_EXECUTE_READWRITE,
                p => p,
            };
            out.push((at..end, protect));
        }
        at = end;
    }
}

/// Turns on this process's right to lock pages, where the user has it.
pub fn lock_pages_allowed() -> bool {
    let name: Vec<u16> = "SeLockMemoryPrivilege\0".encode_utf16().collect();
    // SAFETY: plain token calls on this process, with structures of ours.
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut luid = LUID { LowPart: 0, HighPart: 0 };
        let mut done = LookupPrivilegeValueW(std::ptr::null(), name.as_ptr(), &mut luid) != 0;
        if done {
            let wanted = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            // It succeeds without granting too: the last error tells.
            done = AdjustTokenPrivileges(token, 0, &wanted, 0, std::ptr::null_mut(), std::ptr::null_mut()) != 0
                && GetLastError() == 0;
        }
        CloseHandle(token);
        done
    }
}

/// `mb` MiB of zeroed memory in 2 MiB pages, or as much of it as Windows has
/// (halved until it fits): its address and length. Never given back.
///
/// Meant for the start of the program. Windows gathers and clears every page
/// inside the call, which took seconds when it was asked in the middle of a
/// drive.
pub fn large_memory(mb: usize) -> Option<(usize, usize)> {
    if mb == 0 || !lock_pages_allowed() {
        return None;
    }
    let mut len = (mb << 20) / LARGE * LARGE;
    while len >= 64 << 20 {
        // SAFETY: a fresh allocation of our own.
        let at = unsafe { VirtualAlloc(std::ptr::null(), len, MEM_RESERVE | MEM_COMMIT | MEM_LARGE_PAGES, PAGE_READWRITE) };
        if !at.is_null() {
            return Some((at as usize, len));
        }
        len = len / 2 / LARGE * LARGE;
    }
    None
}

/// Moves the image just mapped at `base`.
///
/// # Safety
/// No thread runs the image's code or uses its memory during the call, and
/// nothing has taken its view apart.
pub(crate) unsafe fn move_image(base: usize, info: &ImageInfo, what: Large) -> Result<()> {
    if !lock_pages_allowed() {
        tracing::info!("large code pages: this user may not lock pages in memory; the title keeps 4 KiB pages");
        return Ok(());
    }
    let (parts, end) = parts(base);
    let blocks = blocks(base, info, what);
    // The title has two marker sections (`.retplne`, `.voltbl`) without any
    // access: made readable for the copy, and closed again after the move.
    let readable = parts.iter().all(|(r, p)| {
        let mut old = 0;
        // SAFETY: pages of the view, which nobody uses.
        p & PAGE_GUARD == 0
            && (p & PAGE_NOACCESS == 0
                || unsafe { VirtualProtect(r.start as *const _, r.len(), PAGE_READONLY, &mut old) } != 0)
    });
    if blocks.is_empty() || !readable || blocks.last().is_some_and(|(r, _)| r.end > end) {
        tracing::warn!(blocks = blocks.len(), readable, "large code pages: the image cannot be moved; the title keeps 4 KiB pages");
        return Ok(());
    }
    let mut copy = vec![0u8; end - base];
    for (r, _) in &parts {
        // SAFETY: a committed, readable part of the view.
        unsafe { std::ptr::copy_nonoverlapping(r.start as *const u8, copy[r.start - base..].as_mut_ptr(), r.len()) };
    }
    // What lies between the blocks, in ordinary pages.
    let mut pieces: Vec<(Range<usize>, Option<u32>)> = Vec::new();
    let mut at = base;
    for (r, protect) in &blocks {
        if at < r.start {
            pieces.push((at..r.start, None));
        }
        pieces.push((r.clone(), Some(*protect)));
        at = r.end;
    }
    if at < end {
        pieces.push((at..end, None));
    }
    // SAFETY: the view the loader mapped; the caller promises nobody uses it.
    if unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: base as *mut _ }) } == 0 {
        tracing::warn!(error = %std::io::Error::last_os_error(), "large code pages: the view stays");
        return Ok(());
    }
    // From here on the image must come back, or the title cannot run. The
    // ordinary pieces first: they are quick, and pin the range's ends.
    let (mut large, mut small) = (0usize, 0usize);
    pieces.sort_by_key(|(_, protect)| protect.is_some());
    // Ends with the pieces that got ordinary pages.
    let mut ordinary = Vec::new();
    for (r, protect) in &pieces {
        let kind = MEM_RESERVE | MEM_COMMIT;
        // SAFETY: address space the view just left.
        let got = protect.map_or(std::ptr::null_mut(), |p| unsafe {
            VirtualAlloc(r.start as *const _, r.len(), kind | MEM_LARGE_PAGES, p)
        });
        if !got.is_null() {
            large += r.len();
            continue;
        }
        // SAFETY: as above.
        if unsafe { VirtualAlloc(r.start as *const _, r.len(), kind, PAGE_READWRITE) }.is_null() {
            bail!(
                "large code pages: {:#x} bytes of the title's image cannot be put back at {:#x}: {}",
                r.len(),
                r.start,
                std::io::Error::last_os_error()
            );
        }
        small += r.len();
        ordinary.push(r.clone());
    }
    // SAFETY: every byte of `[base, end)` is writable memory of ours.
    unsafe { std::ptr::copy_nonoverlapping(copy.as_ptr(), base as *mut u8, copy.len()) };
    // Never a large block: a change of the whole of one goes through, and
    // would shut its code to every patch after.
    for r in &ordinary {
        for (part, was) in &parts {
            let (from, to) = (part.start.max(r.start), part.end.min(r.end));
            if from >= to {
                continue;
            }
            let mut old = 0;
            // SAFETY: memory of ours.
            if unsafe { VirtualProtect(from as *const _, to - from, *was, &mut old) } == 0 {
                bail!("large code pages: protecting {from:#x} failed: {}", std::io::Error::last_os_error());
            }
        }
    }
    // SAFETY: the image's own range.
    unsafe { FlushInstructionCache(GetCurrentProcess(), base as *const _, end - base) };
    let _ = MOVED.set(base..end);
    tracing::info!(
        large_mb = large >> 20,
        small_mb = small >> 20,
        base = format_args!("{base:#x}"),
        "large code pages: the title's image is on 2 MiB pages"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::LibraryLoader::{DONT_RESOLVE_DLL_REFERENCES, GetProcAddress, LoadLibraryExW};

    /// A big system library, copied so that no one else has it mapped.
    #[test]
    fn a_moved_image_keeps_its_bytes_and_its_protections() {
        let bytes = std::fs::read(r"C:\Windows\System32\shell32.dll").unwrap();
        let dir = std::env::temp_dir().join(format!("larp-large-code-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("larp_moved_test.dll");
        std::fs::write(&path, &bytes).unwrap();
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: nothing of it runs.
        let base = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), DONT_RESOLVE_DLL_REFERENCES) };
        assert!(!base.is_null());
        let info = ImageInfo::parse(&bytes).unwrap();
        // SAFETY: an export's address, looked up in the mapped headers.
        let export = || unsafe { GetProcAddress(base, c"ShellExecuteW".as_ptr().cast()) }.map(|f| f as usize);
        let (before, _) = parts(base as usize);
        // Only what is committed: there may be holes between the sections.
        let read = || -> Vec<Vec<u8>> {
            // SAFETY: committed, readable parts of the image.
            before.iter().map(|(r, _)| unsafe { std::slice::from_raw_parts(r.start as *const u8, r.len()) }.to_vec()).collect()
        };
        let (bytes_before, export_before) = (read(), export());
        // SAFETY: no thread uses the library.
        unsafe { move_image(base as usize, &info, Large::CodeAndData) }.unwrap();
        assert!(bytes_before == read(), "the bytes changed");
        assert_eq!(export(), export_before);
        if !moved(base as usize) {
            return; // This user may not lock pages.
        }
        let protect_at = |at: usize| {
            // SAFETY: a zeroed MEMORY_BASIC_INFORMATION is valid; the call reads bookkeeping only.
            unsafe {
                let mut i: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
                VirtualQuery(at as *const _, &mut i, size_of_val(&i));
                i.Protect
            }
        };
        let blocks = blocks(base as usize, &info, Large::CodeAndData);
        assert!(!blocks.is_empty());
        for (part, protect) in &before {
            for at in part.clone().step_by(4096) {
                match blocks.iter().find(|(r, _)| r.contains(&at)) {
                    Some((_, p)) => assert_eq!(protect_at(at), *p, "{at:#x}"),
                    None => assert_eq!(protect_at(at), *protect, "{at:#x}"),
                }
            }
        }
        // A patch asks for read-write-execute and gives back what it found.
        let (code, _) = &blocks[0];
        let mut old = 0;
        // SAFETY: a page of the moved code, which nothing runs.
        unsafe {
            assert_ne!(VirtualProtect(code.start as *const _, 8, PAGE_EXECUTE_READWRITE, &mut old), 0);
            assert_ne!(VirtualProtect(code.start as *const _, 8, old, &mut old), 0);
        }
    }
}
