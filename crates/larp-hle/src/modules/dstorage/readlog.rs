//! `LARP_READ_LOG=<file>`: every storage request as it ends, one line each:
//! ms since the first, file (its base name; `mem`), offset, source and
//! destination bytes, options, the destination's address, how it was served.
//! For finding what is read again and again (`victory-cache/scripts/reads.py`).

use std::io::Write;
use std::sync::OnceLock;
use std::time::Instant;

use larp_core::sync::Mutex;

use super::Request;
use super::stats::Served;

struct Log {
    since: Instant,
    out: Mutex<std::io::BufWriter<std::fs::File>>,
}

pub(super) fn ended(request: &Request, served: Served) {
    static LOG: OnceLock<Option<Log>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let file = std::fs::File::create(std::env::var_os("LARP_READ_LOG")?).ok()?;
        let mut out = std::io::BufWriter::with_capacity(1 << 20, file);
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let _ = writeln!(out, "# {clock}");
        Some(Log { since: Instant::now(), out: Mutex::new(out) })
    });
    let Some(log) = log else { return };
    let name = super::file_id(request).and_then(super::store::FileId::basename).unwrap_or("mem");
    let served = match served {
        Served::Plain => 'p',
        Served::Decoded => 'd',
        Served::Stored => 's',
        Served::Failed => 'f',
    };
    let ms = log.since.elapsed().as_millis();
    let mut out = log.out.lock().unwrap_or_else(|e| e.into_inner());
    let _ = writeln!(
        out,
        "{ms} {name} {} {} {} {:x} {:x} {served}",
        request.offset, request.source_size, request.destination_size, request.options, request.destination as usize
    );
}

/// Who asks: the title's name for a large request and the calls that led to
/// it, the third to the eighth time the same bytes are asked for.
pub(super) fn asked(request: &Request) {
    use std::collections::HashMap;
    use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
    static LOG: OnceLock<Option<Mutex<(std::fs::File, HashMap<(usize, u64), u32>)>>> = OnceLock::new();
    let log = LOG.get_or_init(|| {
        let mut path = std::env::var_os("LARP_READ_LOG")?;
        path.push(".asks");
        Some(Mutex::new((std::fs::File::create(path).ok()?, HashMap::new())))
    });
    let Some(log) = log else { return };
    if request.destination_size < 1 << 20 {
        return;
    }
    let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
    let times = log.1.entry((request.source as usize, request.offset)).or_insert(0);
    *times += 1;
    let times = *times;
    if !(3..=8).contains(&times) {
        return;
    }
    let mut frames = [std::ptr::null_mut(); 40];
    // SAFETY: as many frames as the array has.
    let n = unsafe { RtlCaptureStackBackTrace(1, 40, frames.as_mut_ptr(), std::ptr::null_mut()) } as usize;
    let title = if request.name.is_null() {
        "-".into()
    } else {
        // SAFETY: the title's name for its request, a C string.
        unsafe { std::ffi::CStr::from_ptr(request.name) }.to_string_lossy().replace(['\n', ' '], "_")
    };
    let chain: Vec<String> = frames[..n].iter().map(|f| format!("{:x}", *f as usize)).collect();
    let _ = writeln!(log.0, "{} {} {times} {title} {:x} {}", request.offset, request.destination_size, request.tag, chain.join(" "));
}
