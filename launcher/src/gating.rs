//! Version gating: which game version first knows an option or a feature. The launcher greys out what the install's version does not know.
//! One small table: add a line when a game version brings a new option.
use crate::update::compare_version;
use std::cmp::Ordering;

/// Feature name of the texture packs in `mods\` (the game side ships in a later game version).
pub const TEXTURE_PACKS: &str = "texture-packs";
/// Feature name of the script and native mods (OmniLoader) in `mods\`; they come in the same game version as the texture packs.
pub const SCRIPT_MODS: &str = "script-mods";

/// (option key or feature name, first game version that knows it).
pub const FIRST_VERSION: &[(&str, &str)] = &[
    // pc_options.txt: the graphics system (Vulkan / DirectX 12)
    ("renderer", "0.4.0"),
    // pc_options.txt: the mouse speed of the Modern camera (before 0.4.0 the mouse followed camspeed)
    ("mousespeed", "0.4.0"),
    // pc_options.txt keys that 0.2.1 / 0.2.2 do not read (they keep unknown lines and ignore them): all came with 0.3.0.
    // The 0.2.x file knows: lang camera strafe buyall lighting ao shadows display water particles sunrays (water / particles only classic|enhanced).
    ("camfeel", "0.3.0"),
    ("camspeed", "0.3.0"),
    ("culling", "0.3.0"),
    ("debug", "0.3.0"),
    ("draw", "0.3.0"),
    ("gi", "0.3.0"),
    ("hud", "0.3.0"),
    ("lockon", "0.3.0"),
    ("smoothing", "0.3.0"),
    ("vegetation", "0.3.0"),
    ("waves", "0.3.0"),
    // pc_options.txt: the volumetric fog (Graphics -> Effects -> Fog) came with 0.4.0
    ("fog", "0.4.0"),
    ("clouds", "0.4.0"),
    ("texfilter", "0.4.0"),
    // pc_options.txt: Fur (Ratchet's fur shader), Fur style, Metal (shiny metal), Fire (realistic flames, burning buildings) and Smoke (volumetric smoke) came with 0.5.0
    ("fur", "0.5.0"),
    ("furstyle", "0.5.0"),
    ("metal", "0.5.0"),
    ("fire", "0.5.0"),
    ("smoke", "0.5.0"),
    // pc_options.txt: Skip intro (intro=play|skip)
    ("intro", "0.4.0"),
    // pc_options.txt: Start skips cutscenes and the Display rows HUD position, HUD scale, FPS limit, Render scale came with 0.4.1
    ("skipcut", "0.4.1"),
    ("hudpos", "0.4.1"),
    ("hudscale", "0.4.1"),
    ("fps", "0.4.1"),
    ("renderscale", "0.4.1"),
    // pc_options.txt: the Controller rows Stick dead zone, Quick Select mouse and Button glyphs came with 0.4.2
    ("stickdz", "0.4.2"),
    ("wheelmouse", "0.4.2"),
    ("glyphs", "0.4.2"),
    // pc_options.txt: the other rows of the 0.5.0 menu (checked against the public 0.4.3 sources: none of these keys is read there)
    ("lockon_strength", "0.5.0"),
    ("metal_reflect", "0.5.0"),
    ("aspect", "0.5.0"),
    ("upscaler", "0.5.0"),
    ("upscale_q", "0.5.0"),
    ("underwater", "0.5.0"),
    ("supporters", "0.5.0"),
    ("wrenchthrow", "0.5.0"),
    ("qspause", "0.5.0"),
    ("autogadget", "0.5.0"),
    ("menustyle", "0.5.0"),
    // build 100: the Weapon grid (menugrid=cards) came with 0.6.0 (R&C 1) / 0.3.0 (R&C 2, never gated: its gate version is 99.0.0)
    ("menugrid", "0.6.0"),
    // pc_options.txt: Snow & sand (snow=, its fine knobs and the Craters-are-real-ground row; build 88) came with 0.6.0
    ("snow", "0.6.0"),
    ("snowdepth", "0.6.0"),
    ("snowrefill", "0.6.0"),
    ("snowmelt", "0.6.0"),
    ("meltrefill", "0.6.0"),
    ("craters", "0.6.0"),
    ("cratersize", "0.6.0"),
    ("cratersettle", "0.6.0"),
    ("sandsettle", "0.6.0"),
    ("groundwalkers", "0.6.0"),
    ("groundpuffs", "0.6.0"),
    ("snowrange", "0.6.0"),
    ("cratercoll", "0.6.0"),
    // build 89: the blast particles (engine ground_tune.rs) came with 0.6.0 too
    ("groundbursts", "0.6.0"),
    ("burstamount", "0.6.0"),
    ("burstcloud", "0.6.0"),
    // build 104: Surface detail (surfdetail=off|detail|bump, engine detail_option.rs) came with 0.6.0 (R&C 2: 0.3.0, never gated)
    ("surfdetail", "0.6.0"),
    // build 126: Weapon effects (weaponfx=original|enhanced, engine wfx_option.rs) comes with R&C 1 0.7.0 (R&C 2: 0.4.0, never gated; R&C 1 has looks for Tesla / Blaster / explosives)
    ("weaponfx", "0.7.0"),
    // build 133: Lava (lavalook=original|enhanced, engine lava_option.rs) comes with R&C 1 0.7.0 (R&C 2: 0.4.0, never gated)
    ("lavalook", "0.7.0"),
    // build 133: Achievement pop-ups (achpopup=on|off, engine achievements/popup.rs) comes with R&C 1 0.7.0 (R&C 2: 0.4.0, never gated)
    ("achpopup", "0.7.0"),
    // pc_options.txt: the DLSS preset (dlss_preset=m|l|k|j, no line = Auto) came with 0.5.1; the game's menu has no row for it (launcher only)
    ("dlss_preset", "0.5.1"),
    // pc_options.txt: the scene MSAA mode (scene_msaa=4x|upscaler_off, no line = the game's default) came with 0.5.1; launcher only
    ("scene_msaa", "0.5.1"),
    // texture packs (and the Mods page master ticks, graphics presets) need this game version: the next public release is 0.4.0 (0.3.2 and 0.3.5 were never released)
    (TEXTURE_PACKS, "0.4.0"),
    (SCRIPT_MODS, "0.4.0"),
];

/// (option key, one value of it, first game version where that value does something). Per-value rows: the key itself is older.
/// 0.2.x reads water / particles as classic|enhanced only: low and medium are unknown values there (the game keeps its default look),
/// while high is the same picture as the old "enhanced", so it stays usable.
pub const FIRST_VERSION_VALUE: &[(&str, &str, &str)] = &[
    ("water", "low", "0.3.0"),
    ("water", "medium", "0.3.0"),
    ("particles", "low", "0.3.0"),
    ("particles", "medium", "0.3.0"),
    // Strafe aiming: Raised (= strafe on) and Off work everywhere; Shoulder (aimcam=shoulder) came with 0.4.2
    ("strafe", "shoulder", "0.4.2"),
    // Steady (aimcam=steady) came with 0.5.0; older games read it as Raised
    ("strafe", "steady", "0.5.0"),
    // Menu style Original (menustyle=original) came with 0.6.0; older games read it as Modern
    ("menustyle", "original", "0.6.0"),
    ("menustyle", "modern1", "0.6.0"),
];

/// The first game version that knows `key`; None = every version knows it.
pub fn first_version(key: &str) -> Option<&'static str> {
    FIRST_VERSION.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// True when the install at `version` knows `key` (keys that are not in the table are known everywhere).
pub fn available(version: &str, key: &str) -> bool {
    match first_version(key) {
        Some(first) => compare_version(version, first) != Ordering::Less,
        None => true,
    }
}

/// True when the install at `version` does something with `value` of `key` (the key must be known, too).
pub fn value_available(version: &str, key: &str, value: &str) -> bool {
    if !available(version, key) {
        return false;
    }
    match FIRST_VERSION_VALUE.iter().find(|(k, v, _)| *k == key && *v == value) {
        Some((_, _, first)) => compare_version(version, first) != Ordering::Less,
        None => true,
    }
}

/// Joins labels the way a person says them: "Low", "Low and Medium", "Low, Medium and High".
fn join_labels(labels: &[&str]) -> String {
    match labels {
        [] => String::new(),
        [one] => (*one).to_string(),
        [init @ .., last] => format!("{} and {}", init.join(", "), last),
    }
}

/// The plain-English line under a row whose key is known but some of its values are not. `values` = (file value, label) of every choice.
/// None when every value works on this version.
pub fn value_needs_text(version: &str, key: &str, values: &[(&str, &str)]) -> Option<String> {
    if !available(version, key) {
        return None;
    }
    let locked: Vec<&str> = values.iter().filter(|(v, _)| !value_available(version, key, v)).map(|(_, l)| *l).collect();
    if locked.is_empty() {
        return None;
    }
    let first = values
        .iter()
        .filter(|(v, _)| !value_available(version, key, v))
        .filter_map(|(v, _)| FIRST_VERSION_VALUE.iter().find(|(k, vv, _)| *k == key && vv == v).map(|(_, _, f)| *f))
        .max_by(|a, b| compare_version(a, b))?;
    let verb = if locked.len() == 1 { "needs" } else { "need" };
    Some(format!("{} {verb} game version {first} or newer (this install is {version}). Update the game to use {}.", join_labels(&locked), if locked.len() == 1 { "it" } else { "them" }))
}

/// The plain-English line for a greyed option.
pub fn needs_text(version: &str, key: &str) -> Option<String> {
    let first = first_version(key).filter(|_| !available(version, key))?;
    Some(format!("Needs game version {first} or newer (this install is {version}). Update the game to use it."))
}

/// R&C2's first game version that reads texture packs and script mods from `mods\` (v0.1.x had neither switched on). R&C2 has its own
/// version numbers, so the R&C1 table above never applies to it.
pub const RAC2_MODS_FROM: &str = "0.2.0";

/// The release part of a version for the R&C 2 gates: "0.2.0-rc1" counts as 0.2.0 (a pre-release already writes what its release does).
fn release_of(version: &str) -> &str {
    version.trim().split(['-', '+']).next().unwrap_or("")
}

/// First game version with Menu style Modern 2.0 / Modern 1.0 and the Weapon grid row (build 100): R&C 1 0.6.0, R&C 2 0.3.0.
pub const MODERN2_FROM_RAC1: &str = "0.6.0";
pub const MODERN2_FROM_RAC2: &str = "0.3.0";

/// True when the install of `game_id` at `version` has Modern 2.0 (the "Modern 2.0" / "Modern 1.0" labels and the Weapon grid row).
/// Older installs have the build 99 "Modern" menu only. An unknown version (not installed yet) counts as new.
pub fn modern2_available(game_id: &str, version: &str) -> bool {
    let v = release_of(version);
    if v.is_empty() {
        return true;
    }
    let from = if game_id == "rac2" { MODERN2_FROM_RAC2 } else { MODERN2_FROM_RAC1 };
    compare_version(v, from) != Ordering::Less
}

/// The version as shown in a "this install is ..." text ("unknown" when the install has none yet).
fn shown(version: &str) -> &str {
    if version.trim().is_empty() { "unknown" } else { version }
}

/// `needs_text` for a mods feature (`TEXTURE_PACKS`, `SCRIPT_MODS`) of the game `game_id`.
pub fn mods_needs_text(game_id: &str, version: &str, feature: &str) -> Option<String> {
    if game_id == "rac2" {
        return (compare_version(release_of(version), RAC2_MODS_FROM) == Ordering::Less).then(|| format!("Needs game version {RAC2_MODS_FROM} or newer (this install is {}). Update the game to use it.", shown(version)));
    }
    needs_text(version, feature)
}

/// R&C2's first game version that writes `achievements.json` (the v0.1.x releases had no achievements).
pub const RAC2_ACHIEVEMENTS_FROM: &str = "0.2.0";

/// Why the Achievements tab of this install shows nothing yet (None = the game has achievements; R&C1 always does, its own table
/// never gated the tab).
pub fn achievements_needs_text(game_id: &str, version: &str) -> Option<String> {
    (game_id == "rac2" && compare_version(release_of(version), RAC2_ACHIEVEMENTS_FROM) == Ordering::Less)
        .then(|| format!("Needs game version {RAC2_ACHIEVEMENTS_FROM} or newer (this install is {}). Update the game to use it.", shown(version)))
}

/// True when the install of `game_id` at `version` uses the mods feature.
pub fn mods_available(game_id: &str, version: &str, feature: &str) -> bool {
    mods_needs_text(game_id, version, feature).is_none()
}

/// [b134 F2] Options of R&C 2 that its public v0.3.0 does not know (R&C 2 has its own version numbers; the R&C 1 table above never applies to it).
pub const RAC2_FIRST_VERSION: &[(&str, &str)] = &[("weaponfx", "0.4.0"), ("lavalook", "0.4.0"), ("achpopup", "0.4.0")];

/// The plain-English line for an R&C 2 option the install at `version` does not know yet; None = known (or the version is not known yet:
/// no VERSION file counts as new, as `App::gate_version`).
pub fn rac2_needs_text(version: &str, key: &str) -> Option<String> {
    let first = RAC2_FIRST_VERSION.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)?;
    let v = release_of(version);
    if v.is_empty() || compare_version(v, first) != Ordering::Less {
        return None;
    }
    Some(format!("Needs game version {first} or newer (this install is {v}). Update the game to use it."))
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn rac2_effect_rows_need_040() {
        assert!(rac2_needs_text("0.3.0", "weaponfx").is_some() && rac2_needs_text("0.3.0", "lavalook").is_some() && rac2_needs_text("0.3.0", "achpopup").is_some());
        assert!(rac2_needs_text("0.4.0", "weaponfx").is_none() && rac2_needs_text("0.4.0-rc1", "lavalook").is_none());
        assert!(rac2_needs_text("", "weaponfx").is_none(), "unknown version = new");
        assert!(rac2_needs_text("0.3.0", "snow").is_none(), "other keys are not gated here");
    }
    #[test]
    fn modern2_needs_new_game_version() {
        assert!(!modern2_available("rac1", "0.5.1") && modern2_available("rac1", "0.6.0") && modern2_available("rac1", "0.10.0"));
        assert!(!modern2_available("rac2", "0.2.0") && modern2_available("rac2", "0.3.0") && modern2_available("rac2", "0.3.0-rc1"));
        assert!(modern2_available("rac2", "") && modern2_available("rac1", ""));
    }

    #[test]
    fn renderer_needs_040() {
        assert!(!available("0.3.1", "renderer"));
        assert!(!available("0.2.9", "renderer"));
        assert!(available("0.4.0", "renderer"));
        assert!(available("0.10.0", "renderer"), "numeric compare: 10 > 4");
        assert!(!available("0.3.10", "renderer"), "0.3.x is older than 0.4.0");
        assert!(available("1.0.0", "renderer"));
    }

    #[test]
    fn unknown_keys_are_available_and_texts_read_well() {
        assert!(available("0.1.0", "lighting"));
        assert!(needs_text("0.1.0", "lighting").is_none());
        assert!(needs_text("0.4.0", "renderer").is_none());
        let t = needs_text("0.3.1", "renderer").unwrap();
        assert!(t.contains("0.4.0") && t.contains("0.3.1"));
        assert!(!available("0.3.1", TEXTURE_PACKS) && available("0.4.0", TEXTURE_PACKS));
    }

    #[test]
    fn fur_fire_smoke_and_metal_need_050() {
        for k in ["fur", "furstyle", "metal", "fire", "smoke"] {
            assert!(!available("0.4.3", k) && available("0.5.0", k), "{k}");
            assert!(needs_text("0.4.3", k).unwrap().contains("0.5.0"));
        }
    }

    #[test]
    fn dlss_preset_needs_051() {
        assert!(!available("0.5.0", "dlss_preset") && available("0.5.1", "dlss_preset") && available("0.6.0", "dlss_preset"));
        assert!(needs_text("0.5.0", "dlss_preset").unwrap().contains("0.5.1"));
        assert!(!available("0.5.0", "scene_msaa") && available("0.5.1", "scene_msaa"));
    }

    #[test]
    fn single_values_are_gated_by_their_own_rows() {
        // 0.2.x: water / particles know classic and the old enhanced (= high) only
        for k in ["water", "particles"] {
            assert!(value_available("0.2.2", k, "classic"));
            assert!(value_available("0.2.2", k, "high"));
            assert!(!value_available("0.2.2", k, "low"));
            assert!(!value_available("0.2.2", k, "medium"));
            assert!(value_available("0.3.0", k, "low") && value_available("0.3.0", k, "medium"));
        }
        // a key that the table does not know, and a value that has no row, are available everywhere
        assert!(value_available("0.1.0", "ao", "low"));
        // a key that is itself too new makes every one of its values unavailable
        assert!(!value_available("0.3.1", "renderer", "vulkan"));
        assert!(!value_available("0.2.2", "waves", "on"));
    }

    #[test]
    fn value_lines_name_the_locked_values() {
        let levels = [("classic", "Classic"), ("low", "Low"), ("medium", "Medium"), ("high", "High")];
        let t = value_needs_text("0.2.2", "water", &levels).unwrap();
        assert!(t.starts_with("Low and Medium need game version 0.3.0 or newer"), "{t}");
        assert!(t.contains("0.2.2"));
        assert!(value_needs_text("0.3.0", "water", &levels).is_none());
        assert!(value_needs_text("0.2.2", "ao", &levels).is_none(), "no rows for ao");
        assert!(value_needs_text("0.2.2", "waves", &[("on", "On"), ("off", "Off")]).is_none(), "whole-key gating has its own line");
        let strafe = [("raised", "Raised"), ("shoulder", "Shoulder"), ("off", "Off")];
        let t = value_needs_text("0.4.1", "strafe", &strafe).unwrap();
        assert!(t.starts_with("Shoulder needs game version 0.4.2 or newer (this install is 0.4.1)"), "{t}");
        assert!(value_needs_text("0.4.2", "strafe", &strafe).is_none() && value_available("0.2.2", "strafe", "off"));
        assert_eq!(join_labels(&["A", "B", "C"]), "A, B and C");
        assert_eq!(join_labels(&["A"]), "A");
    }

    #[test]
    fn mods_are_gated_per_game() {
        // R&C1: the table (0.4.0); R&C2: its own 0.2.0, never R&C1's numbers
        assert!(mods_needs_text("rac1", "0.3.1", TEXTURE_PACKS).is_some() && mods_available("rac1", "0.4.0", TEXTURE_PACKS));
        assert!(mods_needs_text("rac2", "0.1.1", TEXTURE_PACKS).unwrap().contains("0.2.0"));
        assert!(mods_available("rac2", "0.2.0", TEXTURE_PACKS) && mods_available("rac2", "0.2.0", SCRIPT_MODS));
        assert!(!mods_available("rac2", "0.1.9", SCRIPT_MODS));
        assert!(achievements_needs_text("rac2", "0.1.1").unwrap().contains("0.2.0"));
        assert!(achievements_needs_text("rac2", "0.2.0").is_none() && achievements_needs_text("rac2", "0.10.0").is_none());
        assert!(achievements_needs_text("rac1", "0.1.0").is_none(), "R&C 1 is never gated here");
        // REVIEW_B64 nits: a pre-release counts as its release, an empty version reads "unknown"
        assert!(achievements_needs_text("rac2", "0.2.0-rc1").is_none() && mods_available("rac2", "0.2.0-rc1", TEXTURE_PACKS));
        assert!(achievements_needs_text("rac2", "0.1.1-rc1").is_some());
        let t = achievements_needs_text("rac2", "").unwrap();
        assert!(t.contains("this install is unknown") && !t.contains("is )"), "{t}");
    }
}
