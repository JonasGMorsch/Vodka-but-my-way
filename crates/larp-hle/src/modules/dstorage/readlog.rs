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
        Some(Log { since: Instant::now(), out: Mutex::new(std::io::BufWriter::with_capacity(1 << 20, file)) })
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
