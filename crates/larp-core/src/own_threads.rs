//! The threads of this process, asked of the process itself.
//!
//! The usual way, a Toolhelp snapshot, holds the threads of every process on
//! the PC, and each step through it maps and unmaps a view in this one, for
//! which everybody who needs memory waits. With 6,400 threads on a PC that
//! is 60 ms a look; this is under 0.1 ms. Tequila's players had frames of 50
//! to 200 ms from it every five seconds; found and first cured there by
//! mayathaim-hue (tequila 209).

/// The numbers of this process's threads, but for the calling one. Empty if
/// Windows does not say.
#[cfg(windows)]
pub fn own_threads() -> Vec<u32> {
    // A list is cut short where the thread it goes on from has ended meanwhile.
    (0..20).find_map(|_| whole_list()).unwrap_or_default()
}

#[cfg(not(windows))]
pub fn own_threads() -> Vec<u32> {
    Vec::new()
}

#[cfg(windows)]
fn whole_list() -> Option<Vec<u32>> {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "ntdll", kind = "raw-dylib")]
    unsafe extern "system" {
        /// Opens the thread behind `thread` in the list of `process` (null: its first).
        fn NtGetNextThread(process: Handle, thread: Handle, access: u32, attributes: u32, flags: u32, next: *mut Handle) -> i32;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn GetCurrentThreadId() -> u32;
        fn GetThreadId(thread: Handle) -> u32;
        fn WaitForSingleObject(object: Handle, ms: u32) -> u32;
        fn CloseHandle(object: Handle) -> i32;
    }
    /// `THREAD_QUERY_LIMITED_INFORMATION | SYNCHRONIZE`
    const ACCESS: u32 = 0x0800 | 0x0010_0000;
    const NO_MORE_ENTRIES: i32 = 0x8000_001A_u32 as i32;
    const STILL_THERE: u32 = 0x102;
    // SAFETY: a plain query.
    let me = unsafe { GetCurrentThreadId() };
    let (mut ids, mut last) = (Vec::with_capacity(256), std::ptr::null_mut());
    loop {
        let mut next = std::ptr::null_mut();
        // SAFETY: from a thread that is open (or none) to the next one, which is open then; the former is closed behind that, once.
        let (status, ended) = unsafe {
            let status = NtGetNextThread(GetCurrentProcess(), last, ACCESS, 0, 0, &mut next);
            let ended = status != 0 && !last.is_null() && WaitForSingleObject(last, 0) != STILL_THERE;
            if !last.is_null() {
                CloseHandle(last);
            }
            (status, ended)
        };
        if status != 0 {
            return (status == NO_MORE_ENTRIES && !ended).then_some(ids);
        }
        // SAFETY: it is open.
        let id = unsafe { GetThreadId(next) };
        if id != 0 && id != me {
            ids.push(id);
        }
        last = next;
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::{own_threads, whole_list};
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::{Barrier, Mutex};

    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    #[test]
    fn threads_that_stay_are_in_every_list_while_others_come_and_go() {
        const STAY: usize = 40;
        let (over, here, stop) = (AtomicBool::new(false), Barrier::new(STAY + 1), Barrier::new(STAY + 1));
        let ids = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..STAY {
                s.spawn(|| {
                    // SAFETY: a plain query.
                    ids.lock().unwrap().push(unsafe { GetCurrentThreadId() });
                    here.wait();
                    stop.wait();
                });
            }
            s.spawn(|| {
                while !over.load(SeqCst) {
                    std::thread::spawn(|| ()).join().unwrap();
                }
            });
            here.wait();
            let ids = ids.lock().unwrap().clone();
            let whole = (0..1000).filter_map(|_| whole_list()).filter(|l| ids.iter().all(|id| l.contains(id))).count();
            let lists = (0..200).map(|_| own_threads()).filter(|l| ids.iter().all(|id| l.contains(id))).count();
            over.store(true, SeqCst);
            stop.wait();
            assert!(whole > 300, "{whole}");
            assert_eq!(lists, 200);
        });
        // SAFETY: a plain query.
        assert!(!own_threads().contains(&unsafe { GetCurrentThreadId() }));
    }
}
