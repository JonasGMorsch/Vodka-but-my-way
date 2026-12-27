// VODKA Continued, 2026-12-27 (pull request 646). Adapted from Darner aa6a3bd0 by TrustNo1 (GPL-3.0-or-later).
//! When a setting changes that its pictures depend on, the engine makes what it draws with anew. One of its shaders (the pointer at +0x84dca20) it frees
//! at once and makes another. But every frame takes that pointer along when it is put together (+0x7b50da), and other threads record it later: a frame on
//! its way at that moment draws with memory that belongs to somebody else by then, a crash at +0x5387667. So the old one stays: some kilobytes for every
//! such change, and nothing in play.

/// The call that empties it, and the one that gives its 64 bytes back.
const FREED: usize = 0x0328_F9A1;
const HAS: [u8; 21] = [
    0x48, 0x89, 0xF1, // mov rcx, rsi
    0xE8, 0x87, 0x06, 0xD2, 0x01, // call +0x4fb0030
    0xBA, 0x40, 0, 0, 0, // mov edx, 40h
    0x48, 0x89, 0xF1, // mov rcx, rsi
    0xE8, 0x7A, 0xC7, 0xB0, 0x01, // call +0x4d9c130
];
/// Past both calls, to where the pointer is set to nothing.
const GETS: [u8; 21] = {
    let mut to = HAS;
    (to[0], to[1], to[2]) = (0xEB, HAS.len() as u8 - 2, 0x90);
    to
};

/// # Safety
/// The program of this build is mapped at `base` and nothing of it runs yet.
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    // SAFETY: by contract; the bytes are compared.
    unsafe { super::change(base, FREED, &HAS, &GETS, "a shader that is drawn with") }
}

#[cfg(test)]
mod tests {
    use super::{GETS, HAS};

    #[test]
    fn a_shader_frames_still_draw_with_is_not_freed() {
        assert_eq!((GETS[0], 2 + usize::from(GETS[1])), (0xEB, HAS.len()), "the jump ends behind both calls");
        assert_eq!(GETS[3..], HAS[3..]);
    }
}
