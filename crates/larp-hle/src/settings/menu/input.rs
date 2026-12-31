//! Edges, repeat and capture for a single GameInput poll.

use super::*;
use crate::modules::gameinput::{is_alt, mnk};
use crate::settings::state;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

impl Rebind {
    pub(super) fn next_key(&mut self, raw_vks: &[u8]) -> Option<u8> {
        self.ignored.retain(|key| raw_vks.contains(key));
        if raw_vks.contains(&0x0D) && raw_vks.iter().copied().any(is_alt) {
            // Ignore both halves of the fullscreen shortcut until each lifts.
            self.pending_alt = None;
            for &vk in raw_vks {
                if (vk == 0x0D || is_alt(vk)) && !self.ignored.contains(&vk) {
                    self.ignored.push(vk);
                }
            }
        }
        let mut fresh = raw_vks.iter().copied().filter(|vk| *vk != 0 && !self.ignored.contains(vk));
        let key = fresh.clone().find(|&vk| !matches!(vk, 0x10..=0x12 | 0xA0..=0xA5)).or_else(|| fresh.next());
        if key.is_some_and(is_alt) {
            self.pending_alt = key;
            return None;
        }
        key.or_else(|| self.pending_alt.take())
    }
}

/// The menu's share of a poll of the input (without raw keyboard keys).
pub fn input(held: u32, anything: bool) -> bool {
    input_with_keys(held, anything, &[])
}

/// The menu's share of a poll of the input: `held` actions, `anything` pressed,
/// and `raw_vks` (currently held keyboard virtual keys for live key rebinding).
/// Returns true if the title is to get no input from this poll.
pub fn input_with_keys(held: u32, anything: bool, raw_vks: &[u8]) -> bool {
    input_with_pad_ids(held, anything, raw_vks, [0; BACK_PADS], 0).0
}

/// Return full capture and the individual closing presses still hidden
/// from gameplay together, using the same poll and connection identities.
/// `buttons` are the pad's own, for binding an action row: a bit each in the
/// order remapping has.
pub(crate) fn input_with_pad_ids(
    held: u32, anything: bool, raw_vks: &[u8], ids: [u64; BACK_PADS], buttons: u16,
) -> (bool, u32) {
    let mut guard = state();
    let Some(s) = guard.as_mut() else {
        return (false, 0);
    };
    s.menu.pad_buttons = buttons;
    if let Some(taken) = pathtracing::poll(s, held, raw_vks, Instant::now()) {
        return (taken, s.menu.swallow.as_ref().map_or(0, |hold| hold.sources));
    }
    let taken = poll_with_pad_ids(s, held, anything, raw_vks, ids);
    (taken, s.menu.swallow.as_ref().map_or(0, |hold| hold.sources))
}

/// Another window was in front at the last poll.
static AWAY: AtomicBool = AtomicBool::new(false);

/// Before each poll: whether our window is in front. If it is not, pads still
/// play the title, and they work F10, our rows in the pause menu and "Quit
/// game" as well (12/30/2026: those opened and then took nothing). Keyboard and
/// mouse are the other window's. True: this poll is to take no input at all.
pub(crate) fn focus(front: bool) -> bool {
    if !front && pathtracing::suspend() {
        return true;
    }
    if AWAY.swap(!front, Relaxed) != front {
        return false;
    }
    let mut guard = state();
    if let Some(s) = guard.as_mut() {
        if front {
            // What is still down on return is not a new press.
            s.menu.held = !0;
        } else if s.menu.open {
            suspend_at(s, Instant::now());
        }
    }
    false
}

/// F10 is open as the window goes behind another: what keyboard and mouse had begun is over, and what is still down is no new press.
pub(super) fn suspend_at(s: &mut State, now: Instant) {
    s.menu.held = !0;
    s.menu.repeat = None;
    pointer::cancel();
    let mut dirty = mouse::poll(s, None, now) | act(s, Action::Release, now);
    dirty |= std::mem::take(&mut s.menu.armed);
    if s.menu.rebind.take().is_some() | s.menu.pad_rebind.take().is_some() {
        mnk::set_capturing_rebind(false);
        s.menu.report(Ok(()), "Rebind cancelled.");
        dirty = true;
    }
    view::refresh(s, now, dirty);
}

pub(super) fn poll_with_pad_ids(
    s: &mut State, held: u32, anything: bool, raw_vks: &[u8], ids: [u64; BACK_PADS],
) -> bool {
    // Retire a replaced connection permanently, even if it returns during grace.
    // Leave the navigation mask alone so uninterrupted B is still one Back edge.
    if let Some(hold) = &mut s.menu.swallow {
        for (slot, (&old, &new)) in s.menu.back_ids.iter().zip(&ids).enumerate() {
            if old != new {
                hold.sources &= !(PAD_BACK << slot);
            }
        }
    }
    s.menu.back_ids = ids;
    poll(s, held, anything, raw_vks)
}

pub(super) fn poll(s: &mut State, held: u32, anything: bool, raw_vks: &[u8]) -> bool {
    poll_at(s, held, anything, raw_vks, Instant::now())
}

pub(super) fn poll_at(s: &mut State, held: u32, anything: bool, raw_vks: &[u8], now: Instant) -> bool {
    // Switching between Escape and B without releasing both is still one
    // Back action, but a different button must not prolong the closing press.
    let escape_pressed = held & BACK != 0 && s.menu.held & BACK == 0;
    let mut pressed = held & !s.menu.held & !BACK_SOURCES;
    if held & BACK_SOURCES != 0 && s.menu.held & BACK_SOURCES == 0 {
        pressed |= BACK;
    }
    s.menu.held = held;

    if let Some(until) = s.menu.asking {
        if pressed & CONFIRM != 0 {
            s.menu.asking = None;
            change::close_now();
            return true;
        }
        let back = pressed & BACK != 0;
        if pressed == 0 && now < until {
            return true;
        }
        unasked(s);
        if back {
            // (The title is not to go back as well.)
            s.menu.swallow = Some(CloseHold { sources: held & BACK_SOURCES, deadline: now + SWALLOW_MAX });
            return true;
        }
    }

    // F10 always wins, even during the release wait or a simultaneous click.
    if pressed & TOGGLE != 0 {
        if s.menu.open {
            act(s, Action::Close(TOGGLE), now);
        } else {
            s.menu.open = true;
            s.menu.swallow = None;
            pointer::set_open(true);
            view::refresh(s, now, true);
        }
        return true;
    }

    if s.menu.rebind.is_some() {
        let down = pointer::take().is_some_and(|p| p.down);
        let changed = capture(s, escape_pressed, held & CONFIRM != 0 || down, raw_vks);
        view::refresh(s, now, changed);
        return true;
    }
    if s.menu.pad_rebind.is_some() {
        let down = pointer::take().is_some_and(|p| p.down);
        let changed = capture_button(s, escape_pressed, held & CONFIRM != 0 || down, now);
        view::refresh(s, now, changed);
        return true;
    }

    // One of our rows in the title's pause menu: the press is ours, not the title's.
    if !s.menu.open && s.menu.swallow.is_none() && pressed & CONFIRM != 0
        && let Some(entry) = crate::pausemenu::confirm()
    {
        match entry {
            crate::pausemenu::Entry::Settings => {
                s.menu.open = true;
                pointer::set_open(true);
                view::refresh(s, now, true);
            }
            crate::pausemenu::Entry::Quit => ask_to_quit(s, now),
        }
        return true;
    }

    let first_person = pressed & FIRST_PERSON != 0;
    if first_person {
        change::flush(s);
        change::first_person(s);
    }
    if !s.menu.open {
        if let Some(hold) = &mut s.menu.swallow {
            hold.sources &= held;
            if anything && now < hold.deadline {
                return true;
            }
            // The grace period is bounded even if Escape, F10 or a single
            // pad's B never comes up. GameInput filters just those sources.
            if hold.sources == 0 {
                s.menu.swallow = None;
            }
        }
        return false;
    }
    let mut dirty = first_person;
    let keys = repeat(&mut s.menu, held, pressed, now);
    if let Some(action) = navigation(&s.menu, keys)
        && (s.menu.drag.is_none() || matches!(action, Action::Close(_)))
    {
        dirty |= s.menu.hover.take().is_some();
        s.menu.reveal = matches!(action, Action::Select(_) | Action::Step(_) | Action::Press | Action::Reset);
        dirty |= act(s, action, now);
        if !dirty && s.menu.reveal {
            dirty = s.menu.shown.as_ref().is_some_and(|v| v.scroll != v.scroll_to(v.selected));
            s.menu.reveal = dirty;
        }
    } else {
        dirty |= mouse::poll(s, pointer::take(), now);
    }
    if s.menu.open {
        if s.menu.pending.as_ref().and_then(|p| p.due).is_some_and(|due| now >= due) {
            change::flush(s);
            dirty = true;
        }
        view::refresh(s, now, dirty);
    }
    true
}

/// How long "Quit game" waits for its second press.
const ASKING: Duration = Duration::from_secs(6);

/// "Quit game" in the pause menu: the next press ends the game, unless it is another button or comes too late.
pub(super) fn ask_to_quit(s: &mut State, now: Instant) {
    s.menu.asking = Some(now + ASKING);
    let [yes, no] = if s.menu.pad_look_ps { ["Cross", "Circle"] } else { ["A", "B"] };
    let hint = |keys: [&str; 2], action: &str| larp_overlay::KeyHint { keys: keys.map(str::to_owned).into(), action: action.into() };
    overlay::ask("Quit the game?", "What is not saved is lost.", vec![hint([yes, "Enter"], "Quit"), hint([no, "Esc"], "Stay")]);
}

fn unasked(s: &mut State) {
    if s.menu.asking.take().is_some() {
        overlay::hide();
    }
}

pub(super) fn repeat(menu: &mut Menu, held: u32, pressed: u32, now: Instant) -> u32 {
    let mut act = pressed;
    match menu.repeat {
        _ if pressed & DIRECTIONS != 0 => {
            let d = pressed & DIRECTIONS;
            menu.repeat = Some((d & d.wrapping_neg(), now + REPEAT_AFTER));
        }
        Some((d, _)) if held & d == 0 => menu.repeat = None,
        Some((d, at)) if now >= at => {
            act |= d;
            menu.repeat = Some((d, now + REPEAT_EVERY));
        }
        _ => {}
    }
    act
}

fn navigation(menu: &Menu, keys: u32) -> Option<Action> {
    if keys & BACK != 0 {
        return Some(Action::Close(BACK_SOURCES));
    }
    if keys & (NEXT_PAGE | PREV_PAGE) != 0 {
        let count = Tab::shown().len();
        let step = if keys & PREV_PAGE != 0 { count - 1 } else { 1 };
        return Some(Action::Tab((menu.page + step) % count));
    }
    if keys & (UP | DOWN) != 0 {
        let rows = &menu.items;
        let at = menu.shown.as_ref()?.selected;
        let count = rows.len();
        let step = if keys & UP != 0 { count.saturating_sub(1) } else { 1 };
        return (1..=count).find_map(|i| rows[(at + i * step) % count]).map(Action::Select);
    }
    if keys & (LEFT | RIGHT) != 0 {
        return Some(Action::Step(if keys & LEFT != 0 { -1 } else { 1 }));
    }
    if keys & RESET != 0 {
        return Some(Action::Reset);
    }
    (keys & CONFIRM != 0).then_some(Action::Press)
}

fn capture(s: &mut State, escape: bool, confirming: bool, raw_vks: &[u8]) -> bool {
    let rb = s.menu.rebind.as_mut().unwrap();
    let mouse = mnk::take_rebind_mouse_vk();
    // A fresh Escape cancels even on the poll that releases Enter/A. Never
    // let the click that started a rebind become the binding itself.
    if rb.wait_release && !escape {
        mnk::set_capturing_rebind(false);
        if !confirming {
            rb.wait_release = false;
            rb.ignored.extend_from_slice(raw_vks);
            mnk::set_capturing_rebind(true);
        }
        return false;
    }
    let key = if escape { Some(0x1b) } else { mouse.or_else(|| rb.next_key(raw_vks)) };
    let Some(vk) = key else { return false };
    mnk::set_capturing_rebind(false);
    let index = rb.control_idx;
    s.menu.rebind = None;
    s.menu.repeat = None;
    if vk == 0x1b {
        s.menu.report(Ok(()), "Rebind cancelled.");
    } else if vk != 0x2e && crate::modules::gameinput::shortcut(vk) {
        s.menu.report(
            Err(format!("{} is used by a shortcut.", mnk::vk_name(vk))),
            "",
        );
    } else {
        let binding = (vk != 0x2e).then_some(vk);
        let message = if binding.is_some() { "Key bound." } else { "Binding cleared." };
        s.menu.report(controls::bind(index, binding), message);
    }
    true
}

/// The first controller button pressed after the one that started listening
/// is what the row's action is done with, Circle too. Escape (`cancel`), or
/// nothing pressed by the deadline, leaves it as it was.
fn capture_button(s: &mut State, cancel: bool, confirming: bool, now: Instant) -> bool {
    let buttons = s.menu.pad_buttons;
    let Some(listen) = s.menu.pad_rebind.as_mut() else { return false };
    let late = now >= listen.deadline;
    if cancel || late {
        s.menu.pad_rebind = None;
        s.menu.repeat = None;
        let said = if cancel { "Rebind cancelled." } else { "No button pressed in 5 seconds. Rebind cancelled." };
        s.menu.report(Ok(()), said);
        return true;
    }
    if listen.wait_release {
        if !confirming {
            listen.wait_release = false;
            listen.ignored = buttons;
        }
        return false;
    }
    listen.ignored &= buttons;
    let fresh = buttons & !listen.ignored;
    if fresh == 0 {
        return false;
    }
    let row = listen.at;
    s.menu.pad_rebind = None;
    s.menu.repeat = None;
    change::bind_button(s, row, fresh.trailing_zeros() as usize);
    true
}

pub(super) fn close(s: &mut State, sources: u32, now: Instant) {
    mnk::set_capturing_rebind(false);
    pointer::set_open(false);
    let menu = &mut s.menu;
    menu.open = false;
    menu.armed = false;
    menu.drag = None;
    menu.hover = None;
    menu.shown = None;
    menu.sampled = None;
    menu.rebind = None;
    menu.pad_rebind = None;
    menu.repeat = None;
    // Keep a failed save visible on reopening, including a flush on F10.
    menu.status = menu.status.take().filter(|s| s.problem);
    menu.swallow = Some(CloseHold {
        sources: menu.held & sources,
        deadline: now + SWALLOW_MAX,
    });
    overlay::hide();
}
