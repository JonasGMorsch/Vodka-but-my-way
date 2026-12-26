//! The options whose rows say something else here than in the table of `larp-game`, which other programs share: what makes the picture as large as it
//! is shown is the engine's own upscaler or AMD's, and nothing else.
use larp_game::settings::{Choice, Page, SETTINGS, Setting, Target, When};

const fn c(text: &'static str, value: f64) -> Choice {
    Choice { text, value }
}

const ONCE: When = When::Start("the engine makes its pictures for it once, before it runs");

const MODES: [Choice; 6] = [
    c("native", 1.0),
    c("ultra quality", 0.77),
    c("quality", 2.0 / 3.0),
    c("balanced", 0.58),
    c("performance", 0.5),
    c("ultra performance", 1.0 / 3.0),
];

/// How much is drawn. (`crate::scale` can have the engine make its pictures anew for it.)
const fn mode(when: When) -> Setting {
    Setting {
        key: "upscaler_mode",
        page: Page::Picture,
        label: "Upscaler mode",
        about: "How much of the width and height is drawn: native all of it, ultra quality 77%, quality 67%. Less is faster and softer.",
        target: Target::UpscalerScale,
        choices: &MODES,
        when,
        env: Some("LARP_UPSCALER_SCALE"),
    }
}

static LIVE: Setting = mode(When::Reset);

static OURS: [Setting; 5] = [
    Setting {
        key: "upscaler",
        page: Page::Picture,
        label: "Upscaler",
        about: "What makes the picture as large as the screen and its edges smooth: the game's own, or AMD FSR (4.1 where the card can, else 3.1).",
        target: Target::Upscaler,
        choices: &[c("game", 0.0), c("fsr", 2.0)],
        when: ONCE,
        env: Some("LARP_UPSCALER"),
    },
    mode(ONCE),
    Setting {
        key: "upscaler_sharpening",
        page: Page::Picture,
        label: "FSR sharpening",
        about: "How much AMD FSR sharpens its picture. Nothing with the game's own upscaler.",
        target: Target::Sharpening,
        choices: &[
            c("off", 0.0),
            c("0.1", 0.1),
            c("0.2", 0.2),
            c("0.3", 0.3),
            c("0.4", 0.4),
            c("0.5", 0.5),
            c("0.6", 0.6),
            c("0.7", 0.7),
            c("0.8", 0.8),
            c("0.9", 0.9),
            c("1", 1.0),
        ],
        when: When::Now,
        env: Some("LARP_SHARPENING"),
    },
    Setting {
        key: "frame_generation",
        page: Page::Picture,
        label: "Frame generation",
        about: "A picture is made between each two of the game's: twice as many on the screen, but what the pad does shows a little later. Works with the upscaler fsr only.",
        target: Target::FrameGeneration,
        choices: &[c("off", 0.0), c("2x", 1.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATION"),
    },
    Setting {
        key: "frame_generator",
        page: Page::Picture,
        label: "Frame generator",
        about: "Who makes the pictures between the game's: AMD FSR, or Intel XeSS (libxess_fg.dll and libxell.dll in the folder xess beside the program; without them FSR stands in).",
        target: Target::FrameGenerator,
        choices: &[c("fsr", 2.0), c("xess", 3.0)],
        when: When::Now,
        env: Some("LARP_FRAME_GENERATOR"),
    },
];

/// Every option as it is here, in the table's order.
pub(super) fn all() -> impl Iterator<Item = &'static Setting> {
    rows(crate::scale::live())
}

fn rows(live: bool) -> impl Iterator<Item = &'static Setting> {
    let ours = move |of: &Setting| OURS.iter().find(|o| o.key == of.key).map(|o| if live && o.key == LIVE.key { &LIVE } else { o });
    SETTINGS.iter().map(move |of| ours(of).unwrap_or(of))
}

/// What an option of ours is if nothing is chosen.
pub(super) fn usual(of: &Setting) -> Option<&'static str> {
    match of.target {
        Target::Upscaler => Some("game"),
        Target::UpscalerScale => Some("quality"),
        Target::Sharpening | Target::FrameGeneration => Some("off"),
        Target::FrameGenerator => Some("fsr"),
        other => other.layer_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_much_is_drawn_counts_at_once_if_the_title_can_be_asked() {
        let when = |live| rows(live).find(|o| o.key == "upscaler_mode").unwrap().when;
        assert_eq!((when(true), when(false)), (When::Reset, ONCE));
        assert_eq!(rows(true).count(), rows(false).count());
        assert_eq!(rows(true).find(|o| o.key == "upscaler").unwrap().when, ONCE);
    }

    #[test]
    fn a_row_of_ours_stands_for_one_of_the_table() {
        assert_eq!(all().count(), SETTINGS.len());
        for o in &OURS {
            let there: Vec<_> = SETTINGS.iter().filter(|s| s.key == o.key).collect();
            assert!(matches!(there[..], [s] if s.target == o.target && s.env == o.env && s.page == o.page), "{}", o.key);
            // (A value means the same to both.)
            assert!(o.choices.iter().all(|c| there[0].choices.iter().any(|t| t.value == c.value)), "{}", o.key);
            assert!(usual(o).is_some_and(|text| o.choices.iter().any(|c| c.text == text)), "{}", o.key);
        }
    }
}
