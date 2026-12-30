//! Loops made two.
//!
//! The program that shades light samples has one loop over its passes, of nearly all its code. From the first pass that finds a lane without samples
//! on, a pass clears the entries of its slot and does nothing else, for the whole wave (the pass only counts up, and how many samples a lane has changes
//! in a pass that has them all only). Yet it goes back to the top of the loop, so to the host's compiler all that the clearing needs lives through the
//! whole loop, and what the loop needs through the clearing: more registers than a wave has, and memory in their place. Here the way to the clearing
//! leads to a loop of its own behind the program's end, of copies of the title's instructions, which does the remaining passes. The same stores, in the
//! same order, with the same values.
//!
//! (That these are two loops is RYUKI's find, GPL-3.0-or-later: `make_split2.py`, there done to the text of the recompiled program.)

use super::s_branch;

/// Such a loop: byte offsets into the code as stored.
#[derive(Debug, Clone, Copy)]
pub(super) struct TwoLoops {
    pub len: usize,
    pub fnv: u64,
    /// The literal of the far jump's `s_add_u32` that leads to the clearing. (What it counts from is the instruction that holds it.)
    pub way: usize,
    /// The clearing, to the end of the comparison that says whether this was the last pass.
    pub pass: (usize, usize),
    /// What the top of the loop works out for a pass before it asks whether there are samples.
    pub top: (usize, usize),
    /// Where the code goes on after the last pass, if that comparison holds.
    pub after: usize,
}

const LOOPS: &[TwoLoops] = &[TwoLoops {
    // CS 39f0e9aeb156a61c
    len: 333_760,
    fnv: 0x8631_d364_a1b0_2e46,
    way: 0x1000,
    pass: (0x50ce8, 0x50d6c),
    top: (0xfec, 0xff4),
    after: 0x50d84,
}];

pub(super) fn of(len: usize, fnv: u64) -> Option<&'static TwoLoops> {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = || *ON.get_or_init(|| !std::env::var("LARP_LOOP_IN_TWO").is_ok_and(|v| v.trim() == "0"));
    LOOPS.iter().find(|l| l.len == len && l.fnv == fnv && on())
}

impl TwoLoops {
    pub(super) fn split(&self, code: &mut Vec<u8>) {
        let own = code.len();
        code.extend_from_within(self.pass.0..self.pass.1);
        // s_cbranch_scc1
        let left = 0xBF85_0000 | s_branch(code.len(), self.after) & 0xFFFF;
        code.extend(left.to_le_bytes());
        code.extend_from_within(self.top.0..self.top.1);
        code.extend(s_branch(code.len(), own).to_le_bytes());
        let far = (own + 4 - self.way) as u32;
        code[self.way..self.way + 4].copy_from_slice(&far.to_le_bytes());
    }
}
