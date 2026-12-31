//! Ultra GI reflection ranges, adapted from aqu1nex (VODKA #533),
//! Nerr/larp-nerr f73e22b and sov87's larp-rt-ultra.
//! Each frame reset computes reciprocals of the three range lengths.
//! The unused Ultra preset ships with three zero denominators.
//!
//! The same table says at which levels reflections are traced on half the grid. Full-detail
//! reflections (`full_reflections`) take that one choice of Ultra's for the levels below it:
//! no other cost of Ultra's, no code of the title's and no shader changed. The switches were
//! found by Beer and came by way of larp-more-better and @freyandere (VODKA #5090).

use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::Relaxed};

use hustler_pc::render::live::Live;
use hustler_pc::scale::{Remade, at_remaking};

pub(super) const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
pub(super) const TABLE: u32 = 0x06b4_d760;
const ROW: usize = 0x100;
pub(super) const SIZE: usize = ROW * 4;
const RANGES: [usize; 3] = [0x80, 0x90, 0xa0];
const SHIPPED: [[f32; 4]; 4] = [
    [0.5, 1.0, 0.5, 0.5],
    [0.75, 1.0, 0.75, 0.75],
    [0.0, 0.25, 0.0, 0.0],
    [1.0; 4],
];

/// Validate all twelve entries before changing the prepared copy. Use the
/// console's Medium ranges without touching Ultra's resolution or ray count.
pub(super) fn repair(table: &mut [u8]) -> bool {
    if table.len() != SIZE {
        return false;
    }
    for (row, expected) in SHIPPED.iter().enumerate() {
        for range in RANGES {
            for (word, value) in expected.iter().enumerate() {
                let at = row * ROW + range + word * 4;
                if table[at..at + 4] != value.to_le_bytes() {
                    return false;
                }
            }
        }
    }
    for range in RANGES {
        let start = ROW + range;
        table.copy_within(start..start + 16, 3 * ROW + range);
    }
    true
}

/// A level's three switches for the half grid: ordinary surfaces, glass, water.
const HALF_GRID: usize = 0x20;
type Grids = [u8; 12];
const HALF: Grids = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
const FULL: Grids = [0; 12];
/// The full grid for all but the water. The title's own full grid leaves water without any reflection: its tiles
/// (`CS_Tiling_Generate_Water`, 5e7cd6d3) are listed for the last pass (`CS_TemporalResolve2_Water`, 9a33a94e) on the
/// half grid only, and that pass is the one that writes them. On the full grid it is sent for no tiles, the rays
/// before it are traced for nothing, and by night a swamp is black (12/30/2026, seen in two frames of an RX 6800).
/// Consoles do not trace at Ultra.
const WATER_WORKS: Grids = [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0];

fn at(row: usize) -> usize {
    row * ROW + HALF_GRID
}

/// Whether the four levels' switches are as shipped.
fn shipped(table: &[u8]) -> bool {
    let is = |row: usize, grids: Grids| table.get(at(row)..at(row) + grids.len()) == Some(&grids[..]);
    (0..3).all(|row| is(row, HALF)) && is(3, FULL)
}

/// `LARP_PC_WATER_FULL=1`: the title's own full grid for water too, to see the fault again.
static WATER_FULL: Live = Live::new("LARP_PC_WATER_FULL");

/// What is wanted: bit 0 full detail at every level, bit 1 the water as the title has it.
fn wanted() -> u8 {
    u8::from(larp_hle::settings::full_reflections()) | u8::from(WATER_FULL.get() == Some(1)) << 1
}

/// The switches of a level for that.
fn of(row: usize, wanted: u8) -> Grids {
    match (row == 3 || wanted & 1 != 0, wanted & 2 != 0) {
        (false, _) => HALF,
        (true, false) => WATER_WORKS,
        (true, true) => FULL,
    }
}

/// Where the table is mapped (0: left as it is), and what its switches stand for now.
static START: AtomicUsize = AtomicUsize::new(0);
static NOW: AtomicU8 = AtomicU8::new(0);

/// # Safety
/// `start` is the mapped table, whose switches stand as `from` gives them; the title does not read it now.
unsafe fn write(start: usize, from: impl Fn(usize) -> Grids, wanted: u8) -> Result<(), String> {
    for row in 0..4 {
        let (old, new) = (from(row), of(row, wanted));
        if old != new {
            // SAFETY: by contract; the bytes are compared. (One level alone may change: each is whole by itself.)
            unsafe { larp_loader::patch_data(start + at(row), &old, &new) }.map_err(|e| format!("{e} ({})", std::io::Error::last_os_error()))?;
        }
    }
    NOW.store(wanted, Relaxed);
    Ok(())
}

/// Has the water keep the grid it works on at Ultra, and reflections traced on the full grid at every level if the
/// option asks (`full_reflections`, `LARP_FULL_REFLECTIONS`), if the title is the one we know. The option can change
/// while the title runs where a renderer makes the title's pictures anew ([`hustler_pc::scale`]).
///
/// # Safety
/// `base` is the title's mapped image with the hash `hash`; none of its threads runs yet.
pub(super) unsafe fn full_reflections(hash: &str, base: usize) {
    // Raw reflections have the full grid at every level already.
    if larp_hle::beer::armed() {
        return;
    }
    let wanted = wanted();
    if hash != BUILD {
        if wanted & 1 != 0 {
            tracing::warn!("reflections: full detail is not known for this game version");
        }
        return;
    }
    let start = base + TABLE as usize;
    // SAFETY: the table is in the image, by contract; nothing writes it.
    if !shipped(unsafe { std::slice::from_raw_parts(start as *const u8, SIZE) }) {
        tracing::warn!("reflections: unrecognized quality table, left as it is");
        return;
    }
    // SAFETY: as above.
    match unsafe { write(start, |row| if row < 3 { HALF } else { FULL }, wanted) } {
        Ok(()) => {
            START.store(start, Relaxed);
            tracing::info!("reflections: water keeps the grid it works on{}", if wanted & 1 != 0 { "; the rest has full detail at every quality level" } else { "" });
        }
        Err(e) => tracing::warn!("reflections: the grids are not set at every level: {e}"),
    }
}

/// The title does not trace every ray of glass and water each frame: one in four or more is left out, another each
/// time, and `CS_RayBudgeting_Fill` (09a73f5bcb3ee2e8) gives its pixel what the nearest neighbour found. While half-size
/// reflections are brought up to the full size (6b4df58) it writes the neighbour's distance and black for its colour,
/// but the pass behind it (`CS_TemporalResolveAlpha`) takes the pixel like any other: dark dots that jump about in a
/// reflecting window (12/30/2026, a yacht's: 5,556 of 5,556 such pixels black, none after this). The program has its
/// own copy of that byte in its constants, which no other program reads: `movzx eax, byte [6b4df58]` ahead of the store.
const FILL: usize = 0x0358_f388;
const FILL_BLACK: [u8; 7] = [0x0f, 0xb6, 0x05, 0xc9, 0xeb, 0x5b, 0x03];
/// `mov eax, 0` (the flags stay) and a `nop`: the colour is copied as well.
const FILL_COLOUR: [u8; 7] = [0xb8, 0, 0, 0, 0, 0x66, 0x90];

/// Has the pixels without a ray of their own take the neighbour's colour. `LARP_PC_FILL_BLACK=1`: as the title has it.
///
/// # Safety
/// As [`full_reflections`].
pub(super) unsafe fn fill_with_colour(hash: &str, base: usize) {
    if hash != BUILD || std::env::var("LARP_PC_FILL_BLACK").is_ok_and(|v| v.trim() == "1") {
        return;
    }
    // SAFETY: in the image's code, by contract; the bytes are compared, and no thread of the title runs yet.
    match unsafe { larp_loader::patch(base + FILL, &FILL_BLACK, &FILL_COLOUR) } {
        Ok(()) => tracing::info!("reflections: pixels of glass and water without a ray of their own take their neighbour's colour"),
        Err(e) => tracing::warn!("reflections: dark dots in glass stay: {e}"),
    }
}

/// The option can be changed while the title runs from here on, if the renderer can.
pub(crate) fn goes_live() {
    if START.load(Relaxed) != 0 && at_remaking(Remade { waits: || wanted() != NOW.load(Relaxed), change }) {
        larp_hle::settings::full_reflections_live();
    }
}

/// On the title's thread, before it makes its pictures anew.
fn change() {
    let (now, wanted) = (NOW.load(Relaxed), wanted());
    // SAFETY: the table was as [`write`] left it; the thread that reads it is this one.
    match unsafe { write(START.load(Relaxed), |row| of(row, now), wanted) } {
        Ok(()) => tracing::info!("reflections: full detail {}{}", if wanted & 1 != 0 { "on" } else { "off" }, if wanted & 2 != 0 { ", the water's too" } else { "" }),
        Err(e) => {
            tracing::warn!("reflections: the grids stay: {e}");
            NOW.store(wanted, Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The byte the title's instruction reads is the one that says half-size reflections are brought up, and what takes its
    /// place is as long and sets the same register to 0.
    #[test]
    fn the_fill_s_own_copy_is_what_changes() {
        let reads = i32::from_le_bytes(FILL_BLACK[3..].try_into().unwrap());
        assert_eq!(FILL + FILL_BLACK.len() + reads as usize, 0x06b4_df58);
        assert_eq!((FILL_COLOUR[0], u32::from_le_bytes(FILL_COLOUR[1..5].try_into().unwrap()), &FILL_COLOUR[5..]), (0xb8, 0, &[0x66, 0x90][..]));
        assert_eq!(FILL_BLACK.len(), FILL_COLOUR.len());
    }

    #[test]
    fn full_detail_never_takes_the_water_s_grid() {
        let mut table = fixture();
        assert!(!shipped(&table), "not as shipped");
        for row in 0..4 {
            table[at(row)..at(row) + 12].copy_from_slice(if row < 3 { &HALF } else { &FULL });
        }
        assert!(shipped(&table) && !shipped(&table[..SIZE - ROW]));
        for row in 0..4 {
            let mut other = table;
            other[at(row) + 4] ^= 1;
            assert!(!shipped(&other), "level {row}");
        }
        for (wanted, below, ultra) in [(0, HALF, WATER_WORKS), (1, WATER_WORKS, WATER_WORKS), (2, HALF, FULL), (3, FULL, FULL)] {
            assert_eq!([0, 1, 2, 3].map(|row| of(row, wanted)), [below, below, below, ultra], "{wanted}");
        }
        // Water is the third.
        assert_eq!((WATER_WORKS[..8].iter().sum::<u8>(), WATER_WORKS[8]), (0, 1));
        // The ranges repaired above are elsewhere, in either order.
        assert!(repair(&mut table) && shipped(&table));
    }

    fn fixture() -> [u8; SIZE] {
        let mut table = [0xa5; SIZE];
        for (row, values) in SHIPPED.iter().enumerate() {
            for range in RANGES {
                for (word, value) in values.iter().enumerate() {
                    let at = row * ROW + range + word * 4;
                    table[at..at + 4].copy_from_slice(&value.to_le_bytes());
                }
            }
        }
        table
    }

    #[test]
    fn only_the_three_empty_ultra_ranges_change() {
        let mut table = fixture();
        let old = table;
        assert!(repair(&mut table));
        for offset in 0..SIZE {
            let expected = if (0x380..0x3b0).contains(&offset) {
                old[offset - 2 * ROW]
            } else {
                old[offset]
            };
            assert_eq!(table[offset], expected);
        }
        for range in RANGES {
            let at = 3 * ROW + range;
            let read = |i: usize| f32::from_le_bytes(table[i..i + 4].try_into().unwrap());
            assert_eq!((read(at + 4) - read(at)).recip(), 4.0);
        }
        let repaired = table;
        assert!(!repair(&mut table));
        assert_eq!(table, repaired);
    }

    #[test]
    fn unexpected_or_truncated_tables_remain_intact() {
        let mut table = fixture();
        assert!(!repair(&mut table[..SIZE - 1]));
        assert_eq!(table, fixture());
        for row in 0..4 {
            for range in RANGES {
                let mut table = fixture();
                table[row * ROW + range + 15] ^= 0x80;
                let before = table;
                assert!(!repair(&mut table));
                assert_eq!(table, before);
            }
        }
    }
}
