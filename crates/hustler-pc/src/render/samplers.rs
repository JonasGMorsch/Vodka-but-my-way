//! The engine's samplers (`docs/PC_RENDER.md`, "The device").
//!
//! It describes one in the console's words, which name the fields of the card there, and has 16 bytes for it, into which a description of the PC's
//! does not fit. So what is written there is a number: which one of those made so far it is.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;

use super::records::Numbers;

const TAG: u32 = u32::from_le_bytes(*b"smPC");
/// Room for as many as differ. (The engine has 128 at a time.)
const ROOM: usize = 4096;

/// A sampler's record.
pub(super) type Record = [u32; 4];
/// `D3D12_SAMPLER_DESC` as words.
pub(super) type Desc = [u32; 13];

pub(super) struct Samplers {
    /// What the engine described, and behind it what it wants added to the level a second time.
    numbers: Numbers<[u32; 14]>,
    /// The [`How`] they are made with now.
    how: AtomicU64,
}

/// What the player says of the game's textures. It can change while the game runs: the numbers stay, and what they stand for is made anew.
#[derive(Clone, Copy, Debug, PartialEq)]
struct How {
    /// Texels an anisotropic sampler takes at least, and whether those that only mix two levels become such ones.
    finer: (u32, bool),
    /// [`second_bias`].
    second: Option<f32>,
}

impl How {
    fn asked() -> How {
        How { finer: finer(), second: second_bias() }
    }

    /// (No bias is a number that is none.)
    fn bits(self) -> u64 {
        u64::from(self.second.unwrap_or(f32::NAN).to_bits()) | u64::from(self.finer.0) << 32 | u64::from(self.finer.1) << 40
    }

    fn of(bits: u64) -> How {
        let second = f32::from_bits(bits as u32);
        How { finer: ((bits >> 32) as u32 & 0xFF, bits >> 40 & 1 != 0), second: (!second.is_nan()).then_some(second) }
    }
}

impl Samplers {
    pub(super) fn new() -> Samplers {
        let how = How::asked();
        tracing::info!(?how, "the game's textures are read so");
        Samplers { numbers: Numbers::new(ROOM), how: how.bits().into() }
    }

    /// What the engine keeps for the sampler it describes. `None`: there is no room for another one.
    pub(super) fn record(&self, described: &[u32; 27]) -> Option<Record> {
        let d = plain(described);
        let mut words = [0; 14];
        // SAFETY: 52 bytes of numbers.
        words[..13].copy_from_slice(&unsafe { (&raw const d).cast::<Desc>().read() });
        words[13] = described[12];
        Some([TAG, self.numbers.number(&words)?.into(), 0, 0])
    }

    /// The number a record says.
    pub(super) fn number(&self, r: &Record) -> Option<u32> {
        (r[0] == TAG && self.numbers.at(r[1] as usize).is_some()).then_some(r[1])
    }

    /// The sampler of a number, as the player wants it now.
    pub(super) fn made(&self, number: u32) -> Option<Desc> {
        let words = self.numbers.at(number as usize)?;
        let how = How::of(self.how.load(Relaxed));
        let mut d = sharpened(super::textures::as_desc::<D3D12_SAMPLER_DESC, 13>(words[..13].try_into().ok()?), how.finer);
        d.MipLODBias = level_bias(d.MipLODBias, f32::from_bits(words[13]), how.second);
        // SAFETY: as in [`Self::record`].
        Some(unsafe { (&raw const d).cast::<Desc>().read() })
    }

    /// Whether the player wants them otherwise than they are.
    pub(super) fn waits(&self) -> bool {
        How::asked().bits() != self.how.load(Relaxed)
    }

    /// From here on as the player wants them: whoever holds some makes them anew.
    pub(super) fn turn(&self) {
        let how = How::asked();
        tracing::info!(?how, "the game's textures are read so from here on");
        self.how.store(how.bits(), Relaxed);
    }
}

/// `LARP_ANISO`: so many texels (0: as the engine wants it, which is one); without it 16, or none more with V7's setting "16x anisotropic filtering"
/// off. `LARP_ANISO_ALL=1`: the others, too.
fn finer() -> (u32, bool) {
    static SAID: OnceLock<(Option<u32>, bool)> = OnceLock::new();
    let (texels, all) = *SAID.get_or_init(|| {
        let var = |name| std::env::var(name).ok();
        let texels = var("LARP_ANISO").and_then(|v| v.trim().parse::<u32>().ok()).map(|n| n.min(16));
        (texels, var("LARP_ANISO_ALL").is_some_and(|v| v.trim() == "1"))
    });
    (texels.unwrap_or(if crate::settings::textures().slanted { 16 } else { 0 }), all)
}

/// What is added to a texture's level a second time: the engine says it for whoever makes the picture larger (the logarithm of the part that is drawn,
/// less one, which is what AMD asks for its own, too), and the console adds it to the first one. `LARP_TEXTURE_BIAS`: `raw` as the console, `off` not
/// at all, or how much closer to nothing it is to be, for less of a glitter. None: not at all.
/// (Found by larp-more-better; RYUKI, GPL-3.0.)
fn second_bias() -> Option<f32> {
    static SAID: OnceLock<Option<Option<f32>>> = OnceLock::new();
    // (V7's setting, "Texture sharpness", unless the variable says otherwise.)
    let said = *SAID.get_or_init(|| std::env::var("LARP_TEXTURE_BIAS").ok().map(|said| second_said(Some(&said))));
    said.unwrap_or_else(|| crate::settings::textures().bias_less)
}

fn second_said(said: Option<&str>) -> Option<f32> {
    match said.map(str::trim) {
        Some("raw") => Some(0.0),
        Some(n) => n.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 2.0)),
        None => None,
    }
}

/// Both together. (The second one has six bits on the console, four of them behind the point.)
fn level_bias(first: f32, second: f32, less: Option<f32>) -> f32 {
    let Some(less) = less.filter(|_| second.is_finite()) else {
        return first;
    };
    let second = second.clamp(-2.0, 31.0 / 16.0);
    let second = if second < 0.0 { (second + less).min(0.0) } else { second };
    (first + second).clamp(-16.0, 15.99)
}

/// The engine's description as the PC has it. Its words: flags; how it mixes texels when it magnifies and when it shrinks (0 not, 1 four of them,
/// 2 and 3 the same with several samples), levels (0: there is only the first, 1 not, 2 two of them) and depth; what it makes of the texels (0 their mix,
/// 1 the least, 2 the greatest); how it goes on past the edges, three words; the least and the greatest level and what is added to it (decimals);
/// another such; samples; two words on those; the comparison; the colour past the edges, four words; the rest is the console's.
fn plain(w: &[u32; 27]) -> D3D12_SAMPLER_DESC {
    const COMPARES: std::ops::RangeInclusive<u32> = 2..=7;
    let number = |i: usize| f32::from_bits(w[i]);
    let mixes = |f: u32| u32::from(f == 1 || f == 3);
    let several = w[1] >= 2 || w[2] >= 2;
    // (There the instruction says that it compares, and the sampler only how. Here a sampler that compares is another one.)
    let makes = match w[5] {
        1 => 2,
        2 => 3,
        _ => u32::from(COMPARES.contains(&w[16])),
    };
    let filter = if several { 0x55 } else { mixes(w[2]) << 4 | mixes(w[1]) << 2 | u32::from(w[3] == 2) };
    let past = |i: usize| D3D12_TEXTURE_ADDRESS_MODE(w[i] as i32);
    D3D12_SAMPLER_DESC {
        Filter: D3D12_FILTER((makes << 7 | filter) as i32),
        AddressU: past(6),
        AddressV: past(7),
        AddressW: past(8),
        MipLODBias: number(11),
        MaxAnisotropy: if several { w[13].clamp(1, 16) } else { 1 },
        ComparisonFunc: D3D12_COMPARISON_FUNC(w[16].max(1) as i32),
        BorderColor: [17, 18, 19, 20].map(number),
        MinLOD: number(9),
        MaxLOD: number(if w[3] == 0 { 9 } else { 10 }),
    }
}

/// The picture setting of every game on the PC: surfaces seen at a slant are read with up to `texels` samples. (Not where a sampler compares, or takes
/// the least or greatest, or reads one level alone: those are for calculations.)
fn sharpened(mut d: D3D12_SAMPLER_DESC, (texels, all): (u32, bool)) -> D3D12_SAMPLER_DESC {
    let filter = d.Filter.0;
    let looks = filter >> 7 == 0 && d.ComparisonFunc.0 <= 1 && d.MinLOD < d.MaxLOD;
    let (several, two_levels) = (filter & 0x40 != 0, filter & 0x15 == 0x15);
    if texels >= 2 && looks && (several || two_levels && all) {
        d.Filter = D3D12_FILTER_ANISOTROPIC;
        d.MaxAnisotropy = d.MaxAnisotropy.max(texels).min(16);
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::textures::as_desc;

    fn described(filters: [u32; 3], makes: u32, compares: u32) -> [u32; 27] {
        let mut w = [0; 27];
        w[1..4].copy_from_slice(&filters);
        (w[5], w[16]) = (makes, compares);
        w[6..9].copy_from_slice(&[1, 2, 3]);
        (w[9], w[10], w[11], w[13]) = (0, 8f32.to_bits(), (-0.5f32).to_bits(), 1);
        w[17..21].copy_from_slice(&[1f32, 0.5, 0.25, 1.0].map(f32::to_bits));
        w
    }

    #[test]
    fn a_sampler_is_the_same_on_the_pc() {
        let filter = |filters, makes, compares| plain(&described(filters, makes, compares)).Filter;
        assert_eq!(filter([0, 0, 1], 0, 0), D3D12_FILTER_MIN_MAG_MIP_POINT);
        assert_eq!(filter([1, 1, 2], 0, 0), D3D12_FILTER_MIN_MAG_MIP_LINEAR);
        assert_eq!(filter([1, 0, 1], 0, 0), D3D12_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT);
        assert_eq!(filter([1, 1, 1], 0, 4), D3D12_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT);
        assert_eq!(filter([1, 1, 1], 0, 8), D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT, "always is no comparison");
        assert_eq!(filter([1, 1, 2], 1, 0), D3D12_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR);
        assert_eq!(filter([0, 0, 1], 2, 0), D3D12_FILTER_MAXIMUM_MIN_MAG_MIP_POINT);
        assert_eq!(filter([3, 3, 2], 0, 0), D3D12_FILTER_ANISOTROPIC);
        let d = plain(&described([3, 3, 2], 0, 0));
        assert_eq!((d.AddressU.0, d.AddressV.0, d.AddressW.0, d.MaxAnisotropy, d.ComparisonFunc.0), (1, 2, 3, 1, 1));
        assert_eq!((d.MipLODBias, d.MinLOD, d.MaxLOD, d.BorderColor), (-0.5, 0.0, 8.0, [1.0, 0.5, 0.25, 1.0]));
        assert_eq!(plain(&described([1, 1, 0], 0, 0)).MaxLOD, 0.0, "only the first level");
    }

    #[test]
    fn slanted_surfaces_are_read_with_more_texels() {
        let of = |filters, makes, compares, finer| {
            let d = sharpened(plain(&described(filters, makes, compares)), finer);
            (d.Filter, d.MaxAnisotropy)
        };
        assert_eq!(of([3, 3, 2], 0, 0, (16, false)), (D3D12_FILTER_ANISOTROPIC, 16));
        assert_eq!(of([3, 3, 2], 0, 0, (0, false)), (D3D12_FILTER_ANISOTROPIC, 1));
        assert_eq!(of([1, 1, 2], 0, 0, (16, false)), (D3D12_FILTER_MIN_MAG_MIP_LINEAR, 1));
        assert_eq!(of([1, 1, 2], 0, 0, (8, true)), (D3D12_FILTER_ANISOTROPIC, 8));
        assert_eq!(of([1, 1, 2], 0, 4, (8, true)), (D3D12_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR, 1));
        assert_eq!(of([3, 3, 2], 2, 0, (8, true)), (D3D12_FILTER_MAXIMUM_ANISOTROPIC, 1));
        assert_eq!(of([3, 3, 0], 0, 0, (8, true)), (D3D12_FILTER_ANISOTROPIC, 1), "one level");
    }

    #[test]
    fn what_the_engine_asks_for_its_upscaler_is_added_if_that_is_wanted() {
        assert_eq!([None, Some("off"), Some("raw"), Some(" 0.5 "), Some("9"), Some("NaN")].map(second_said), [None, None, Some(0.0), Some(0.5), Some(2.0), None]);
        assert_eq!(level_bias(-0.5, -1.0, None), -0.5);
        assert_eq!(level_bias(-0.5, -1.0, Some(0.0)), -1.5);
        assert_eq!(level_bias(0.0, -1.0, Some(0.25)), -0.75);
        assert_eq!(level_bias(0.0, -0.5, Some(2.0)), 0.0, "never coarser than without it");
        assert_eq!(level_bias(0.0, 1.0, Some(0.5)), 1.0);
        assert_eq!(level_bias(0.0, -9.0, Some(0.0)), -2.0);
        assert_eq!(level_bias(0.25, f32::NAN, Some(0.0)), 0.25);
    }

    #[test]
    fn a_record_says_which_sampler_it_is() {
        let all = Samplers { numbers: Numbers::new(2), how: How { finer: (16, false), second: None }.bits().into() };
        let (a, b) = (described([1, 1, 2], 0, 0), described([0, 0, 1], 0, 0));
        let (first, second) = (all.record(&a).unwrap(), all.record(&b).unwrap());
        assert_ne!(first, second);
        assert_eq!(all.record(&a), Some(first));
        let d: D3D12_SAMPLER_DESC = as_desc(&all.made(all.number(&second).unwrap()).unwrap());
        assert_eq!((d.Filter, d.MaxLOD), (D3D12_FILTER_MIN_MAG_MIP_POINT, 8.0));
        assert!(all.record(&described([3, 3, 2], 0, 0)).is_none(), "there is no room");
        assert!(all.number(&[0; 4]).is_none() && all.number(&[TAG, 7, 0, 0]).is_none());
    }

    #[test]
    fn a_number_stands_for_what_the_player_wants_now() {
        for how in [How { finer: (16, false), second: Some(1.0) }, How { finer: (0, true), second: None }, How { finer: (8, true), second: Some(0.0) }] {
            assert_eq!(How::of(how.bits()), how);
        }
        let all = Samplers { numbers: Numbers::new(2), how: How { finer: (16, false), second: Some(0.0) }.bits().into() };
        let mut slanted = described([3, 3, 2], 0, 0);
        slanted[12] = (-2f32).to_bits();
        let number = all.number(&all.record(&slanted).unwrap()).unwrap();
        let now = || {
            let d: D3D12_SAMPLER_DESC = as_desc(&all.made(number).unwrap());
            (d.MaxAnisotropy, d.MipLODBias)
        };
        assert_eq!(now(), (16, -2.5));
        all.how.store(How { finer: (0, false), second: Some(1.0) }.bits(), Relaxed);
        assert_eq!(now(), (1, -1.5));
        all.how.store(How { finer: (16, false), second: None }.bits(), Relaxed);
        assert_eq!(now(), (16, -0.5));
    }
}
