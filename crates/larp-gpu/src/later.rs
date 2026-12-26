//! Work of the title's mip update whose result nobody waits for, done on a
//! thread of its own (`LARP_MIPS_LATER=1`; off by default).
//!
//! The title's residency update runs on its render thread, and in the frames
//! that stream much the rest of the frame stands still until it returns: in
//! a drive one frame in six waited 3 ms or more for it. Nearly half of such
//! an update is the layer's: old handles released, and view slots whose wait
//! is over given back to the title's pool. Neither is read by the title
//! before the update returns, and both only free things, so they are safe
//! late: a handle's number is used again only once its release has run, and
//! a slot is not in the pool before its push.

use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};

type Work = Box<dyn FnOnce() + Send>;

pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_MIPS_LATER").is_ok_and(|v| v.trim() == "1"))
}

/// Runs `work` on the thread, in the order given; here and now if there is
/// no thread. One work's panic is said and does not end the thread.
pub fn run(work: impl FnOnce() + Send + 'static) {
    static LINE: OnceLock<Option<Sender<Work>>> = OnceLock::new();
    let line = LINE.get_or_init(|| {
        let (to, from) = channel::<Work>();
        let made = std::thread::Builder::new().name("larp-mips-later".into()).spawn(move || {
            for work in from {
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).is_err() {
                    tracing::error!("LARP_MIPS_LATER: a work panicked, the rest goes on");
                }
            }
        });
        match made {
            Ok(_) => {
                tracing::info!("mip releases and freed view slots go to a thread of their own (LARP_MIPS_LATER=1)");
                Some(to)
            }
            Err(e) => {
                tracing::warn!("LARP_MIPS_LATER: no thread ({e}), done in place");
                None
            }
        }
    });
    match line {
        Some(to) => {
            if let Err(back) = to.send(Box::new(work)) {
                (back.0)();
            }
        }
        None => work(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn work_runs_in_order_off_the_caller_and_outlives_a_panic() {
        let (to, from) = std::sync::mpsc::channel();
        let here = std::thread::current().id();
        super::run(|| panic!("on purpose"));
        for i in 0..100 {
            let to = to.clone();
            super::run(move || to.send((i, std::thread::current().id())).unwrap());
        }
        for i in 0..100 {
            let (n, thread) = from.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
            assert_eq!(n, i);
            assert_ne!(thread, here);
        }
    }
}
