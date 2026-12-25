//! Views of buffers the title placed itself, of a kind the thread made
//! before (`LARP_KNOWN_SRV=0`: each worked out anew).
//!
//! The title makes tens of thousands of these a frame, for the data of
//! single draws: a resource description, a view description and an address,
//! of which only the address and for some the size differ from the last one
//! made at the same place in its code. The record needs the number of the
//! kind ([`super::Shape`]) and the address. The number is found here by the
//! fields that tell kinds apart, from a few kept by the thread.
//!
//! The title has put the descriptions together field by field right before
//! the call. A load wider than the stores it takes its bytes from waits
//! until those have left the processor's store buffer, so the fields are
//! read here one by one, 32 bits each, not 16 or 32 bytes at once.

use super::{PLACED_ADDRESS_BITS, ShapeFound, host, normalize_placed_desc, placed_words, shape_lookup, shape_of, stage};

/// `D3D12_RESOURCE_DIMENSION_BUFFER` and `D3D12_SRV_DIMENSION_BUFFER`.
const BUFFER: u32 = 1;
/// The words of a resource description that count
/// (`crate::resource::placed_desc_key`), but for the dimension.
const R: [usize; 11] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
/// Those of a buffer view's description ([`normalize_placed_desc`]), but
/// for its dimension and the address.
const D: [usize; 7] = [0, 2, 4, 5, 6, 7, 8];
const KEPT: usize = 256;

#[derive(Clone, Copy)]
#[repr(align(32))]
struct Known {
    r: [u32; R.len()],
    d: [u32; D.len()],
    /// The number of the shape plus one (0: nothing kept).
    number: u32,
    /// Where the bytes read lie from the address on, for a view of bytes
    /// ([`host::bytes_read`]; no bytes: not such a view).
    read: (u64, u64),
}

thread_local! {
    static KNOWN: std::cell::UnsafeCell<[Known; KEPT]> = const {
        std::cell::UnsafeCell::new([Known { r: [0; R.len()], d: [0; D.len()], number: 0, read: (0, 0) }; KEPT])
    };
}

pub(super) fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_KNOWN_SRV").is_ok_and(|v| v.trim() == "0"))
}

/// What a record of the view needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Found {
    pub words: [u32; 2],
    pub address: u64,
    width: u64,
    read: (u64, u64),
}

impl Found {
    /// The words the record carries where the view reads bytes of the fed
    /// heap, as most do; `None`: as [`stage::carry`] finds.
    #[inline]
    pub fn carried(&self) -> Option<[u32; 5]> {
        (self.read.1 != 0).then(|| stage::carry_fed(self.address, self.width, self.read, self.words)).flatten()
    }
}

/// The view, if it is of a buffer and its kind has a number for good.
///
/// # Safety
///
/// Both descriptions are readable, 56 and 64 bytes.
#[inline]
pub(super) unsafe fn find(resource: *const [u32; 14], desc: *const [u32; 16]) -> Option<Found> {
    if !(resource as usize | desc as usize).is_multiple_of(4) {
        return None;
    }
    let (r, d) = (resource.cast::<u32>(), desc.cast::<u32>());
    // (Volatile: else the compiler may put loads together into wide ones
    // that wait.)
    macro_rules! word {
        // SAFETY: the caller's; a word of the description, aligned.
        ($of:ident, $i:expr) => {
            unsafe { $of.add($i).read_volatile() }
        };
    }
    if word!(r, 0) != BUFFER || word!(d, 1) != BUFFER {
        return None;
    }
    let address = u64::from(word!(d, 10)) | u64::from(word!(d, 11)) << 32;
    if address >> PLACED_ADDRESS_BITS != 0 || crate::mips::is_handle(address) {
        return None;
    }
    let (size, format, first, count, stride) = (word!(r, 4), word!(d, 0), word!(d, 4), word!(d, 6), word!(d, 7));
    let width = u64::from(size) | u64::from(word!(r, 5)) << 32;
    // (Side by side, not one after the other.)
    let tell = (size ^ format.rotate_left(16)).wrapping_mul(0x9E37_79B1)
        ^ (first ^ count.rotate_left(16)).wrapping_mul(0x85EB_CA77)
        ^ stride.wrapping_mul(0xC2B2_AE3D);
    // SAFETY: the thread's own, and no other reference to it is made while
    // this one is used: nothing called below comes here.
    let k = unsafe { &mut (&mut *KNOWN.with(|known| known.get()))[(tell >> 24) as usize & (KEPT - 1)] };
    macro_rules! differ {
        ($kept:expr, $of:ident, $at:ident, $($n:literal)*) => {
            0 $(| ($kept[$n] ^ word!($of, $at[$n])))*
        };
    }
    let other = u32::from(k.number == 0)
        | differ!(k.r, r, R, 0 1 2 3 4 5)
        | differ!(k.r, r, R, 6 7 8 9 10)
        | differ!(k.d, d, D, 0 1 2 3 4 5 6);
    if other != 0 {
        // SAFETY: the caller's.
        let (whole, desc) = unsafe { (resource.read(), desc.read()) };
        if !keep(k, &whole, &desc) {
            return None;
        }
    }
    Some(Found { words: placed_words(k.number - 1, address), address, width, read: k.read })
}

/// Puts the kind of a view into `k`, if it has a number for good.
#[cold]
#[inline(never)]
fn keep(k: &mut Known, resource: &[u32; 14], desc: &[u32; 16]) -> bool {
    let desc = normalize_placed_desc(false, desc);
    let (shape, _) = shape_of(false, &crate::resource::placed_desc_key(resource), &desc);
    // (A kind without a number: the name of the view may be one of a ring,
    // `super::setnames`, which the caller's way finds out.)
    let ShapeFound::Number(n) = shape_lookup(&shape) else { return false };
    *k = Known {
        r: R.map(|i| resource[i]),
        d: D.map(|i| desc[i]),
        number: n + 1,
        read: host::bytes_read(&desc).unwrap_or((0, 0)),
    };
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{View, words_for_placed_normalized};

    fn described(size: u32, first: u32, stride: u32, format: u32, address: u64) -> ([u32; 14], [u32; 16]) {
        let mut r = [0; 14];
        (r[0], r[4], r[6], r[7], r[9], r[11]) = (1, size, 1, 0x1_0001, 1, 1);
        let mut d = [0; 16];
        (d[0], d[1], d[2], d[4], d[6], d[7]) = (format, 1, 0x1688, first, size / stride.max(4), stride);
        (d[10], d[11]) = (address as u32, (address >> 32) as u32);
        (r, d)
    }

    fn whole_way(r: &[u32; 14], d: &[u32; 16]) -> [u32; 2] {
        words_for_placed_normalized(&View::Placed(false, *r, normalize_placed_desc(false, d)))
    }

    #[test]
    fn known_views_have_the_words_of_the_whole_way() {
        let mut s = 0x1234_5678_9abc_def1u64;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 20) as u32
        };
        let mut found = 0;
        for round in 0..200_000 {
            let stride = [0, 4, 16, 64, 128][next() as usize % 5];
            let format = [0, 39, 42][next() as usize % 3];
            let address = 0x1_0000_0000 + u64::from(next()) * 16;
            let (mut r, mut d) = described(16 << (next() % 12), next() % 3, stride, format, address);
            // What does not count, and now and then what does.
            (r[1], r[13], d[3], d[9], d[12], d[15]) = (next(), next(), next(), next(), next(), next());
            match next() % 16 {
                0 => r[next() as usize % 14] = next() % 4,
                1 => d[next() as usize % 10] = next() % 4,
                2 => d[11] = next(),
                _ => {}
            }
            // SAFETY: both are arrays.
            let got = unsafe { find(&r, &d) };
            let want = whole_way(&r, &d);
            if let Some(got) = got {
                found += 1;
                assert_eq!(got.words, want, "round {round}: {r:?} {d:?}");
                let normal = normalize_placed_desc(false, &d);
                assert_eq!((got.read.1 != 0).then_some(got.read), host::bytes_read(&normal).filter(|r| r.1 != 0), "round {round}");
                // (Kept now: the same again.)
                assert_eq!(unsafe { find(&r, &d) }, Some(got));
            }
        }
        assert!(found > 100_000, "{found}");
    }

    /// `cargo test ... known_views_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn known_views_cost() {
        const N: usize = 4096;
        #[inline(never)]
        fn put(at: &mut ([u32; 14], [u32; 16]), from: &([u32; 14], [u32; 16]), address: u64) {
            // As the title's code at 4d9f1f0 does: by fields of 4 and 8 bytes.
            // SAFETY: inside both arrays.
            unsafe {
                let (r, d) = (at.0.as_mut_ptr(), at.1.as_mut_ptr());
                r.write_volatile(1);
                for i in [2, 4, 6, 8, 10] {
                    let w = u64::from(from.0[i]) | u64::from(from.0[i + 1]) << 32;
                    r.add(i).cast::<u64>().write_volatile(w);
                }
                r.add(12).write_volatile(0);
                for i in [0, 4, 7, 10, 13] {
                    let w = u64::from(from.1[i]) | u64::from(from.1[i + 1]) << 32;
                    d.add(i).cast::<u64>().write_volatile(if i == 10 { address } else { w });
                }
                for i in [2, 6, 12] {
                    d.add(i).write_volatile(from.1[i]);
                }
            }
        }
        let kinds: Vec<_> = [(128, 128), (64, 64), (256, 16), (4096, 64), (32, 32), (1024, 128)]
            .map(|(size, stride)| described(size, 0, stride, 0, 0))
            .to_vec();
        let mut best = [f64::MAX; 3];
        let mut at = ([0u32; 14], [0u32; 16]);
        for _ in 0..200 {
            for (way, best) in best.iter_mut().enumerate() {
                let t = std::time::Instant::now();
                for i in 0..N {
                    put(&mut at, &kinds[(i / 3) % kinds.len()], 0x1_0000_0000 + i as u64 * 128);
                    match way {
                        0 => {}
                        1 => {
                            let (r, d) = std::hint::black_box(&at);
                            std::hint::black_box(whole_way(r, d));
                        }
                        // SAFETY: both are arrays.
                        _ => {
                            let (r, d) = std::hint::black_box(&at);
                            std::hint::black_box(unsafe { find(r, d) });
                        }
                    }
                }
                *best = best.min(t.elapsed().as_nanos() as f64 / N as f64);
            }
        }
        println!("a view: the descriptions alone {:.1} ns, as it was +{:.1}, known +{:.1}", best[0], best[1] - best[0], best[2] - best[0]);
    }
}
