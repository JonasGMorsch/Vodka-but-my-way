//! The world stands still behind the page for saving, as behind the pause menu.
//!
//! The title has a switch that keeps the last picture of the world in place of a new one (`27e5980`): whoever wants it so has a bit in a word, and
//! while one is set, 19 of its 46 phases of drawing do nothing. The pause menu sets one. But "Save Game" and "Load Game" close the pause menu, which
//! takes its bit away, and open a page of their own, which sets none: behind a page that covers all of the screen the world was drawn anew at full
//! power (an RX 6800 at 3840x2160: 85 to 94% busy and 153 W, against 15 to 30% in the pause menu; 12/28/2026).
//!
//! The page is an entry of the queue of things to do with saves, which the title looks through once a frame (`1d79010`): the first one's kind is
//! [`PAGE`] while it is there. Behind each look the bit is set or taken away with the title's own switch, on its own thread, and only if the pause
//! menu was there a moment ago ([`LATELY`]): the page is opened from it. (Kind 0xC was taken for the page for loading until 12/29/2026. It is the
//! save the title makes by itself, once a minute: the picture stood still for a second each time, in the middle of play. Behind the page for loading the world is drawn, as the title has it.)
//! Our bit is the 2, which nothing else in the title's code names and which gets along with the menu's.
//!
//! `LARP_SAVE_PAGE_STILL=0`: as the title does it.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};

use hustler_pc::render::live::Live;

/// Looks through the queue; `push rsi; sub rsp, 20h`.
const LOOK: usize = 0x1D7_9010;
/// The first entry of the queue or null, by the title's own lock; the same beginning.
const FIRST: usize = 0x288_56E0;
const ENTRY: [u8; 5] = [0x56, 0x48, 0x83, 0xEC, 0x20];
/// `(the switch, whether the world is drawn, whose bit)`; `cmp byte [rcx+8], 1; jne; cmp qword [the phases], 0`.
const SWITCH: usize = 0x27E_5980;
const SWITCH_ENTRY: [u8; 9] = [0x80, 0x79, 0x08, 0x01, 0x75, 0x53, 0x48, 0x83, 0x3D];
/// Where the switch is: whether it is ready at +8, the bits at +0xc, whether something else decides for now at +0x18.
const SWITCHES: usize = 0x74F_8AB8;
/// The kind of an entry (at its +0xc) that is the page for saving. And what is at its +8 while it is being done.
const PAGE: u32 = 0xB;
const UNDER_WAY: u32 = 1;
const OURS: u32 = 2;
/// The pause menu's bit; with it ours is added to the word, with any other the title takes none.
const MENUS: u32 = 4;
/// So many looks (one a frame) after the pause menu was last there a page still comes from it.
const LATELY: u32 = 120;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static HELD: AtomicBool = AtomicBool::new(false);
/// Looks since the pause menu was there.
static SINCE_MENU: AtomicU32 = AtomicU32::new(u32::MAX);

#[derive(Debug, PartialEq, Clone, Copy)]
enum Turn {
    Hold,
    LetGo,
}

/// `first`: kind and state of the queue's first entry. `bits`: None: the switch is not to be touched now. `since`: looks since the
/// pause menu was there.
fn turn(first: Option<(u32, u32)>, bits: Option<u32>, held: bool, since: u32) -> Option<Turn> {
    let page = first.is_some_and(|(kind, state)| kind == PAGE && state == UNDER_WAY);
    match (page, held) {
        (true, false) if since <= LATELY && bits.is_some_and(|b| b & !(OURS | MENUS) == 0) => Some(Turn::Hold),
        // (Whatever became of the bits meanwhile: without ours the switch only says once more that the world is drawn.)
        (false, true) if bits.is_some() => Some(Turn::LetGo),
        _ => None,
    }
}

/// # Safety
/// `at` is readable and holds a `T`.
unsafe fn get<T: Copy>(at: usize) -> T {
    // SAFETY: the caller's.
    unsafe { (at as *const T).read_volatile() }
}

extern "system" fn look() {
    let base = BASE.load(Relaxed);
    // SAFETY: the title's own functions and objects, on the thread it looks through the queue with. An entry is there until the next look at least.
    unsafe {
        std::mem::transmute::<usize, extern "system" fn()>(ORIGINAL.load(Relaxed))();
        let entry = std::mem::transmute::<usize, extern "system" fn() -> usize>(base + FIRST)();
        let first = (entry != 0).then(|| (get::<u32>(entry + 0xc), get::<u32>(entry + 8)));
        let held = HELD.load(Relaxed);
        let switch = get::<usize>(base + SWITCHES);
        let bits = (switch != 0 && get::<u8>(switch + 8) == 1 && get::<u8>(switch + 0x18) == 0).then(|| get::<u32>(switch + 0xc));
        // (Counted at every look: the menu takes its bit away before the page is there.)
        let since = if bits.is_some_and(|b| b & MENUS != 0) { 0 } else { SINCE_MENU.load(Relaxed).saturating_add(1) };
        SINCE_MENU.store(since, Relaxed);
        // (Turned off while the game runs: as if the page were not there.)
        static STILL: Live = Live::new("LARP_SAVE_PAGE_STILL");
        let Some(turn) = turn(first.filter(|_| STILL.get() != Some(0)), bits, held, since) else { return };
        std::mem::transmute::<usize, extern "system" fn(usize, u8, u32)>(base + SWITCH)(switch, u8::from(turn == Turn::LetGo), OURS);
        HELD.store(turn == Turn::Hold, Relaxed);
        tracing::info!("title: the world {} (page {:x?}, bits {:x?} -> {:#x})", if turn == Turn::Hold { "stands still behind a page for saves" } else { "is drawn again" }, first, bits, get::<u32>(switch + 0xc));
    }
}

pub(super) fn wanted() -> bool {
    super::env_default_on("LARP_SAVE_PAGE_STILL")
}

pub(super) fn install(base: usize) {
    if !wanted() {
        return;
    }
    for (at, code) in [(LOOK, &ENTRY[..]), (FIRST, &ENTRY[..]), (SWITCH, &SWITCH_ENTRY[..])] {
        // SAFETY: code of the image verified by its hash; only read.
        if unsafe { std::slice::from_raw_parts((base + at) as *const u8, code.len()) } != code {
            tracing::warn!("title: other code at {at:#x}, the world is drawn behind the pages for saves");
            return;
        }
    }
    BASE.store(base, Relaxed);
    // SAFETY: whole instructions of the verified image without a branch, not running yet; the function takes nothing and gives nothing back.
    match unsafe { larp_loader::detour(base + LOOK, &ENTRY, &[], look as *const () as usize, &ORIGINAL) } {
        Ok(()) => tracing::info!("title: the world stands still behind the pages for saving and loading (LARP_SAVE_PAGE_STILL)"),
        Err(e) => tracing::warn!("title: the pages for saves not patched: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_that_is_open_holds_the_world() {
        for kind in 0..0x17 {
            let page = kind == 0xB;
            assert_eq!(turn(Some((kind, 1)), Some(0), false, 1), page.then_some(Turn::Hold), "{kind:#x}");
            // The page goes, or the same entry is over, or another comes to the front.
            assert_eq!(turn(Some((kind, 1)), Some(OURS), true, 1), (!page).then_some(Turn::LetGo), "{kind:#x}");
            for state in [0, 2, 3] {
                assert_eq!(turn(Some((kind, state)), Some(0), false, 1), None);
                assert_eq!(turn(Some((kind, state)), Some(OURS), true, 1), Some(Turn::LetGo));
            }
        }
        assert_eq!(turn(None, Some(OURS), true, 1), Some(Turn::LetGo));
        assert_eq!(turn(None, Some(0), false, 1), None);
    }

    #[test]
    fn the_bits_of_others_are_left_alone() {
        // The menu's and ours lie in the word together; next to any other the title takes no second one.
        assert_eq!(turn(Some((0xB, 1)), Some(MENUS), false, 1), Some(Turn::Hold));
        for other in [8, 0x40, 8 | MENUS] {
            assert_eq!(turn(Some((0xB, 1)), Some(other), false, 1), None);
        }
        // Not ready, or something else decides: it is tried again at the next look.
        assert_eq!(turn(Some((0xB, 1)), None, false, 1), None);
        assert_eq!(turn(None, None, true, 1), None);
        // Somebody took all bits away meanwhile: once is enough, and it is let go in the end.
        assert_eq!(turn(Some((0xB, 1)), Some(0), true, 1), None);
        assert_eq!(turn(None, Some(0), true, 1), Some(Turn::LetGo));
    }

    #[test]
    fn nothing_in_the_middle_of_play_holds_the_world() {
        // The title's own save, whenever it comes; and a page nobody opened from the menu.
        for since in [0, 1, LATELY, LATELY + 1, u32::MAX] {
            assert_eq!(turn(Some((0xC, 1)), Some(0), false, since), None);
            assert_eq!(turn(Some((0xB, 1)), Some(0), false, since), (since <= LATELY).then_some(Turn::Hold));
            // Once held it is let go when the page goes, however long that took.
            assert_eq!(turn(None, Some(OURS), true, since), Some(Turn::LetGo));
        }
    }
}
