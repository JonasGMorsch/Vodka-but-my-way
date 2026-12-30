//! The three profiles: what the options are that the player left at their default. A row the player chose something for keeps that; an environment
//! variable wins over both.
//!
//! `LARP_PROFILE=<quality|balanced|performance>` is the profile until the game ends, whatever the file says; the menu can still change it.
//! Without a choice it is quality. `LARP_PROFILE=none`: as long as none is chosen there is no profile, and all is as the engine has it.
use larp_game::settings::{Setting, Target};

use super::{Opt, choice};

/// Quality, balanced, performance. What is not here is as the engine has it.
const PROFILES: &[(&str, [&str; 3])] = &[
    // (The engine's own is 3840x2160, whatever the screen is; a RX 7900 XT is lost when the world is drawn at that size, with any pack.)
    ("resolution", ["2560x1440", "2560x1440", "2560x1440"]),
    // (The engine's own cap is the console's.)
    ("frame_rate", ["120", "120", "120"]),
    ("upscaler", ["fsr", "fsr", "fsr"]),
    ("upscaler_mode", ["native", "ultra quality", "quality"]),
    ("motion_blur", ["off", "off", "off"]),
    ("dark_edges", ["off", "off", "off"]),
    ("heat_haze", ["off", "off", "off"]),
    ("road_mirage", ["off", "off", "off"]),
    ("global_illumination_quality", ["high", "high", "medium"]),
    ("reflection_quality", ["ultra", "ultra", "medium"]),
    ("full_reflections", ["on", "on", "off"]),
    ("sun_shadow_sharpness", ["400%", "400%", "400%"]),
    ("lod_scale", ["1", "1", "0.75"]),
];

/// What one of an option's choices stands for.
fn value(of: &Setting, text: &str) -> Option<f64> {
    choice(of, text).flatten().map(|i| of.choices[i].value)
}

/// The one that counts if none is chosen: quality.
const USUAL: usize = 0;

/// Whether an environment variable wants none.
fn none_wanted() -> bool {
    std::env::var("LARP_PROFILE").is_ok_and(|v| v.trim().eq_ignore_ascii_case("none"))
}

/// The profile an environment variable asks for.
pub(super) fn asked_for(opts: &mut [Opt]) {
    let Ok(name) = std::env::var("LARP_PROFILE") else { return };
    let Some(o) = opts.iter_mut().find(|o| o.def.target == Target::Profile) else { return };
    match o.def.choices.iter().position(|c| c.text.eq_ignore_ascii_case(name.trim())) {
        Some(pick) => o.pick = Some(pick),
        None if none_wanted() => o.pick = None,
        None => tracing::warn!("settings: LARP_PROFILE={name} is no profile"),
    }
}

/// The profile has this choice for the option.
pub(super) fn has(of: &Opt, choice: usize) -> bool {
    of.profile == Some(of.def.choices[choice].value)
}

/// Gives every option what the profile has for it. The keys of those that are another value now.
pub(super) fn fill(opts: &mut [Opt]) -> Vec<&'static str> {
    let which = opts.iter().find(|o| o.def.target == Target::Profile).and_then(Opt::value).map(|v| v as usize - 1);
    let which = which.or_else(|| (!none_wanted()).then_some(USUAL));
    let mut changed = Vec::new();
    for o in opts {
        let now = PROFILES.iter().find(|(key, _)| *key == o.def.key).zip(which).and_then(|((_, values), which)| value(o.def, values.get(which)?));
        let was = o.value();
        // (What was only the profile's own goes with it.)
        if std::mem::take(&mut o.as_profile) {
            o.pick = None;
        }
        o.profile = now;
        if o.value() != was {
            changed.push(o.def.key);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::super::{file, options};
    use super::*;

    fn of(text: &str) -> Vec<Opt> {
        let mut opts = options(std::path::Path::new("settings.ini"), &file::File::parse(text));
        fill(&mut opts);
        opts
    }

    fn text(opts: &[Opt], key: &str) -> Option<String> {
        let o = opts.iter().find(|o| o.def.key == key).unwrap();
        o.value().map(|v| o.text(v))
    }

    #[test]
    fn a_profile_names_options_and_values_there_are() {
        let opts = of("");
        for (key, values) in PROFILES {
            let o = opts.iter().find(|o| o.def.key == *key).unwrap_or_else(|| panic!("{key}"));
            values.iter().for_each(|v| assert!(value(o.def, v).is_some(), "{key} = {v}"));
        }
        assert!(PROFILES.iter().enumerate().all(|(n, (key, _))| PROFILES[n + 1..].iter().all(|(other, _)| other != key)));
        // Without one it is quality.
        let quality = of("profile = quality\n");
        assert!(PROFILES.iter().all(|(key, _)| text(&opts, key).is_some() && text(&opts, key) == text(&quality, key)));
    }

    #[test]
    fn every_profile_aims_for_120_frames_without_motion_blur() {
        for profile in ["", "profile = quality\n", "profile = balanced\n", "profile = performance\n"] {
            let opts = of(profile);
            assert_eq!((text(&opts, "frame_rate"), text(&opts, "motion_blur")), (Some("120".into()), Some("off".into())), "{profile}");
        }
        // The player's own choice stays.
        let opts = of("profile = quality\nframe_rate = 60\nmotion_blur = on\n");
        assert_eq!((text(&opts, "frame_rate"), text(&opts, "motion_blur")), (Some("60".into()), Some("on".into())));
    }

    /// (Its cheaper light and reflections gave half a frame a second and took the shine off the cars; the smaller picture gives seven.)
    #[test]
    fn balanced_is_quality_drawn_smaller() {
        let [quality, balanced, performance] = ["quality", "balanced", "performance"].map(|name| of(&format!("profile = {name}\n")));
        let size = |opts: &[Opt]| opts.iter().find(|o| o.def.key == "upscaler_mode").and_then(Opt::value).unwrap();
        assert!(size(&quality) > size(&balanced) && size(&balanced) > size(&performance));
        for (key, _) in PROFILES.iter().filter(|(key, _)| *key != "upscaler_mode") {
            assert_eq!(text(&balanced, key), text(&quality, key), "{key}");
        }
    }

    #[test]
    fn what_a_profile_has_is_no_choice_against_it() {
        let opts = of("profile = performance\n");
        let o = opts.iter().find(|o| o.def.key == "upscaler_mode").unwrap();
        let at = |text: &str| choice(o.def, text).flatten().unwrap();
        assert!(has(o, at("quality")) && !has(o, at("native")));
        let usual = of("");
        let o = usual.iter().find(|o| o.def.key == "upscaler_mode").unwrap();
        assert!(has(o, at("native")) && !has(o, at("quality")));
    }

    #[test]
    fn a_pick_the_profile_has_goes_with_it_and_not_to_the_file() {
        let mut opts = of("profile = performance\n");
        let o = opts.iter_mut().find(|o| o.def.key == "upscaler_mode").unwrap();
        o.pick = choice(o.def, "quality").flatten();
        o.as_profile = true;
        assert!(o.pick.is_some() && o.to_keep().is_none());
        opts.iter_mut().find(|o| o.def.key == "profile").unwrap().pick = Some(0);
        assert!(fill(&mut opts).contains(&"upscaler_mode"));
        assert_eq!(text(&opts, "upscaler_mode").as_deref(), Some("native"));
    }

    #[test]
    fn what_the_player_chose_stays_under_a_profile() {
        let mut opts = of("profile = quality\ndark_edges = on\n");
        assert_eq!((text(&opts, "dark_edges"), text(&opts, "heat_haze")), (Some("on".into()), Some("off".into())));
        assert_eq!(text(&opts, "full_reflections").as_deref(), Some("on"));
        opts.iter_mut().find(|o| o.def.key == "profile").unwrap().pick = Some(2);
        let changed = fill(&mut opts);
        assert!(changed.contains(&"full_reflections") && !changed.contains(&"dark_edges"), "{changed:?}");
        opts.iter_mut().find(|o| o.def.key == "profile").unwrap().pick = None;
        fill(&mut opts);
        assert_eq!((text(&opts, "heat_haze"), text(&opts, "full_reflections")), (Some("off".into()), Some("on".into())));
    }
}
