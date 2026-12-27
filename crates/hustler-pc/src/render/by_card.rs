//! How much is made in advance and kept for later, by the size of the card (`V7-GPU-PLAN.md`, step 7).
//!
//! What a frame needs has to be there on every card. What only saves work, a texture nobody shows now or a heap before anybody asks, is worth its
//! room on a card of 24 GB and pushes out what is needed on one of 8: Windows puts that away in the processor's memory then, and frames take seconds.
//! (AMD advises to stay under some 80% of the card.) Before, each of these was one number for all, chosen on 16 GB, or an eighth of the card.
//! `LARP_PC_BY_CARD=0`: that again.
use std::sync::LazyLock;

const MIB: u64 = 1 << 20;

/// What has room by the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// Textures of the files that nobody shows.
    Kept,
    /// Heaps behind the pool of streamed memory before it is taken.
    Pool,
    /// Textures that are drawn into, ready before one is wanted.
    Ready,
    /// With less than this left nothing is made in advance.
    Tight,
}

/// The cards the numbers are for, in MiB. Between them they follow a straight line; beyond them they stay.
const CARDS: [u64; 4] = [8 << 10, 12 << 10, 16 << 10, 24 << 10];

impl What {
    /// MiB on each of [`CARDS`].
    const fn on(self) -> [u64; 4] {
        match self {
            What::Kept => [256, 512, 1536, 5120],
            What::Pool => [128, 256, 512, 1024],
            What::Ready => [48, 96, 160, 256],
            What::Tight => [768, 1280, 1792, 2560],
        }
    }

    /// As it was for all.
    fn before(self, card: u64) -> u64 {
        match self {
            What::Kept => card / 8,
            What::Pool => 512 * MIB,
            What::Ready => 160 * MIB,
            What::Tight => 1792 * MIB,
        }
    }

    /// Bytes on a card of so many.
    pub(crate) fn of(self, card: u64) -> u64 {
        static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("LARP_PC_BY_CARD").map_or(true, |v| v.trim() != "0"));
        if !*ON {
            return self.before(card);
        }
        let (card, all) = (card / MIB, self.on());
        let Some(n) = CARDS.iter().position(|&c| card < c) else { return all[3] * MIB };
        if n == 0 {
            return all[0] * MIB;
        }
        let (from, to) = (CARDS[n - 1], CARDS[n]);
        (all[n - 1] + (all[n] - all[n - 1]) * (card - from) / (to - from)) * MIB
    }

    /// Bytes on this PC's card. (One that is not known yet is taken for one of 16 GB.)
    pub(crate) fn here(self) -> u64 {
        self.of(super::card::get().map_or(16 << 30, |c| c.memory))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_grows_with_the_card() {
        for what in [What::Kept, What::Pool, What::Ready, What::Tight] {
            let all: Vec<u64> = (4..=40).map(|gb| what.of(gb << 30)).collect();
            assert!(all.windows(2).all(|w| w[0] <= w[1]), "{what:?} {all:?}");
            assert_eq!(CARDS.map(|c| what.of(c * MIB) / MIB), what.on());
        }
        // Between two cards it lies between theirs, and cards say a little less than their name.
        assert_eq!(What::Kept.of(10 << 30), 384 * MIB);
        assert_eq!(What::Pool.of(16368 * MIB), 511 * MIB);
        assert_eq!((What::Kept.of(6 << 30), What::Kept.of(32 << 30)), (256 * MIB, 5120 * MIB));
    }

    #[test]
    fn a_small_card_keeps_little_beside_what_it_needs() {
        // All that is only for later, of the card: a twentieth on 8 GB, not a fifth more than a quarter on 24.
        let part = |gb: u64| [What::Kept, What::Pool, What::Ready].map(|w| w.of(gb << 30)).iter().sum::<u64>() as f64 / (gb << 30) as f64;
        assert!(part(8) < 0.06 && part(12) < 0.08 && part(16) < 0.15 && part(24) < 0.27, "{} {} {} {}", part(8), part(12), part(16), part(24));
    }
}
