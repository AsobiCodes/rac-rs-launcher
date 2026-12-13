//! The option lines the game reads outside its main table (rac-rs `PcOptions::extra_get`): the Screen and HUD rows (game 0.4.1), the
//! Controller rows (0.4.2) and most of the 0.5.0 rows. The launcher keeps them as extra lines (`Options::extra`); this table says how
//! the game reads and writes each one, so a Settings row shows the value the game uses and writes the line the game itself would.
//! Sources (rac-rs v0.5): viewer/aspect_box.rs, viewer/upscale/choice.rs, viewer/under_choice.rs, retail/pcdisp.rs, retail/pcinput.rs,
//! retail/glyphs.rs, retail/pcsupp.rs, retail/wrench_throw.rs, retail/qs_pause.rs, retail/auto_gadget.rs, modern_menu/style.rs;
//! (rac-rs v0.5.1) viewer/upscale/dlss_preset.rs and viewer/scene_msaa.rs (launcher-only rows: the game's menu has none).
use crate::pcopts::Options;

/// One extra line of a choice row.
pub struct ExtraKey {
    pub key: &'static str,
    /// The file values in the row's order.
    pub values: &'static [&'static str],
    /// The value a missing or unreadable line reads as.
    pub default: &'static str,
    /// Some(v): the game writes no line for `v` (it removes the line); None: the game always writes the value.
    pub unwritten: Option<&'static str>,
}

const ON_OFF: &[&str] = &["on", "off"];
const OFF_ON: &[&str] = &["off", "on"];
const PICTURE_STEPS: &[&str] = &["0", "5", "10", "15", "20", "25", "30", "35", "40", "45", "50", "55", "60", "65", "70", "75", "80", "85", "90", "95", "100"];

/// Brightness / contrast sliders (game picture_adjust.rs): 0..=100 in steps of 5, no line = 50, the game removes the line at 50.
pub const PICTURE_MAX: u32 = 100;
pub const PICTURE_STEP: u32 = 5;
pub const PICTURE_NEUTRAL: u32 = 50;

pub fn is_picture(key: &str) -> bool {
    matches!(key, "brightness" | "contrast")
}

/// The game's snap (picture_adjust.rs `snap`): clamped to 0..=100, nearest step of 5 (half up).
pub fn snap_picture(v: u32) -> u32 {
    ((v.min(PICTURE_MAX) + PICTURE_STEP / 2) / PICTURE_STEP * PICTURE_STEP).min(PICTURE_MAX)
}

/// The slider value the player set (None = no line: 50); a line the game cannot parse reads 50, like the game.
pub fn picture(o: &Options, key: &str) -> Option<u32> {
    o.extra(key).map(|v| v.trim().trim_end_matches('%').trim().parse::<i64>().map_or(PICTURE_NEUTRAL, |n| snap_picture(n.max(0) as u32)))
}

pub fn set_picture(o: &mut Options, key: &str, pct: Option<u32>) {
    let v = pct.map(snap_picture).filter(|&p| p != PICTURE_NEUTRAL);
    o.set_extra(key, v.map(|p| p.to_string()).as_deref());
}

pub const EXTRA_KEYS: &[ExtraKey] = &[
    ExtraKey { key: "aspect", values: &["auto", "4:3", "16:9", "16:10", "21:9", "32:9"], default: "auto", unwritten: None },
    ExtraKey { key: "renderscale", values: &["50", "75", "100", "125", "150", "200"], default: "100", unwritten: Some("100") },
    ExtraKey { key: "upscaler", values: &["off", "fsr", "dlss"], default: "off", unwritten: None },
    ExtraKey { key: "upscale_q", values: &["native", "quality", "balanced", "performance", "ultra"], default: "quality", unwritten: None },
    // game 0.5.1 viewer/upscale/dlss_preset.rs: Auto is never written (the game removes the line); case and spaces ignored, an unknown
    // value (a removed preset letter, "auto") reads as Auto
    ExtraKey { key: "dlss_preset", values: &["auto", "m", "l", "k", "j"], default: "auto", unwritten: Some("auto") },
    // game 0.5.1 viewer/scene_msaa.rs: no line = the game's own default (R&C1: Off with DLSS/FSR), so that value writes no line;
    // case and spaces ignored, an unknown value = the default
    ExtraKey { key: "scene_msaa", values: &["upscaler_off", "4x"], default: "upscaler_off", unwritten: Some("upscaler_off") },
    ExtraKey { key: "fps", values: &["display", "30", "60", "120", "144", "off"], default: "display", unwritten: Some("display") },
    // "4:3" is never written: only `corners` is
    ExtraKey { key: "hudpos", values: &["4:3", "corners"], default: "4:3", unwritten: Some("4:3") },
    ExtraKey { key: "underwater", values: ON_OFF, default: "on", unwritten: None },
    ExtraKey { key: "supporters", values: OFF_ON, default: "off", unwritten: None },
    ExtraKey { key: "wrenchthrow", values: &["classic", "moving"], default: "classic", unwritten: None },
    ExtraKey { key: "qspause", values: OFF_ON, default: "off", unwritten: None },
    ExtraKey { key: "autogadget", values: OFF_ON, default: "off", unwritten: None },
    // build 100: `modern` (or no line) = Modern 2.0, `modern1` = Modern 1.0 (launcher only); `menugrid=cards` = the card weapon grid of Modern 2.0
    ExtraKey { key: "menustyle", values: &["modern", "modern1", "original", "classic"], default: "modern", unwritten: Some("modern") },
    ExtraKey { key: "menugrid", values: &["honeycomb", "cards"], default: "honeycomb", unwritten: Some("honeycomb") },
    ExtraKey { key: "stickdz", values: &["retail", "small", "minimal"], default: "retail", unwritten: Some("retail") },
    ExtraKey { key: "wheelmouse", values: OFF_ON, default: "off", unwritten: Some("off") },
    ExtraKey { key: "glyphs", values: &["playstation", "letters", "switch"], default: "playstation", unwritten: Some("playstation") },
    // R&C 2 only (rac2 options.rs / pc_prompts.rs / modern_rows_video.rs): key names in prompts (default on), movie subtitles (default off)
    ExtraKey { key: "keyprompts", values: ON_OFF, default: "on", unwritten: None },
    // R&C 2 build 48 (rac2 modern_rows_display.rs, modern_rows_metal.rs, modcam_mouseinv.rs; engine fgen/choice.rs, picture_adjust.rs,
    // metal_detail.rs). framegen: the game writes every choice, Off too; no line = off.
    ExtraKey { key: "framegen", values: &["off", "fsr", "dlss2", "dlss3", "dlss4"], default: "off", unwritten: None },
    // metal_detail: the game writes high/medium/low; no line = High (R&C 2's default); Full is the engine default only, no row offers it
    ExtraKey { key: "metal_detail", values: &["low", "medium", "high"], default: "high", unwritten: None },
    // mouse_ud / mouse_lr: no line = Like camera (the mouse follows the game's own Reversed option); the game removes the line for it
    ExtraKey { key: "mouse_ud", values: &["like", "normal", "inverted"], default: "like", unwritten: Some("like") },
    ExtraKey { key: "mouse_lr", values: &["like", "normal", "inverted"], default: "like", unwritten: Some("like") },
    // brightness / contrast: the game snaps to steps of 5 (0..100) and writes no line at 50; the Settings row is a slider (see `picture`)
    ExtraKey { key: "brightness", values: PICTURE_STEPS, default: "50", unwritten: Some("50") },
    ExtraKey { key: "contrast", values: PICTURE_STEPS, default: "50", unwritten: Some("50") },
    ExtraKey { key: "subtitles", values: OFF_ON, default: "off", unwritten: None },
    // build 88 (engine ground_tune.rs / snow_option.rs, R&C 1 v0.6, R&C 2 v0.3): Snow & sand. The game removes no line of these; the
    // launcher writes the default as no line. The numeric ones are read as the nearest listed step (the game clamps any number).
    ExtraKey { key: "snow", values: &["off", "low", "medium", "high"], default: "high", unwritten: None },
    ExtraKey { key: "snowdepth", values: &["0", "10", "20", "30", "40", "50", "60"], default: "30", unwritten: Some("30") },
    ExtraKey { key: "snowrefill", values: &["20", "45", "90", "180", "300", "600"], default: "90", unwritten: Some("90") },
    ExtraKey { key: "snowmelt", values: ON_OFF, default: "on", unwritten: Some("on") },
    ExtraKey { key: "meltrefill", values: &["30", "90", "180", "300", "600", "900"], default: "180", unwritten: Some("180") },
    ExtraKey { key: "craters", values: ON_OFF, default: "on", unwritten: Some("on") },
    ExtraKey { key: "cratersize", values: &["50", "75", "100", "125", "150", "200"], default: "100", unwritten: Some("100") },
    ExtraKey { key: "cratersettle", values: &["30", "60", "120", "300", "600", "900"], default: "120", unwritten: Some("120") },
    ExtraKey { key: "sandsettle", values: &["3", "6", "12", "20", "30", "60"], default: "12", unwritten: Some("12") },
    ExtraKey { key: "groundwalkers", values: ON_OFF, default: "on", unwritten: Some("on") },
    ExtraKey { key: "groundpuffs", values: ON_OFF, default: "on", unwritten: Some("on") },
    ExtraKey { key: "snowrange", values: &["auto", "16", "24", "36", "48", "64"], default: "auto", unwritten: Some("auto") },
    ExtraKey { key: "cratercoll", values: ON_OFF, default: "on", unwritten: Some("on") },
    // build 89: the snow / sand a blast throws (engine ground_tune.rs; the game clamps burstamount to 25..200, burstcloud to 50..200)
    ExtraKey { key: "groundbursts", values: ON_OFF, default: "on", unwritten: Some("on") },
    ExtraKey { key: "burstamount", values: &["25", "50", "75", "100", "125", "150", "175", "200"], default: "100", unwritten: Some("100") },
    ExtraKey { key: "burstcloud", values: &["50", "75", "100", "125", "150", "175", "200"], default: "100", unwritten: Some("100") },
    // R&C 2 v0.2 (rac2 hud_layout.rs, build 62): HUD shape, no line = Square (the game removes the line for it)
    ExtraKey { key: "hudshape", values: &["square", "ps2"], default: "square", unwritten: Some("square") },
    // R&C 2 v0.2 (rac2 modern_rows_aim.rs, build 60): Reticle aiming, no line = On (the game writes only `reticle=off`)
    ExtraKey { key: "reticle", values: ON_OFF, default: "on", unwritten: Some("on") },
    // R&C 2 v0.3 (rac2 planet_clouds.rs, build 88): Cloud look, no line = Per planet
    ExtraKey { key: "cloudlook", values: &["planet", "fair"], default: "planet", unwritten: Some("planet") },
    // R&C 2 v0.3 (rac2 planet_sun.rs, build 103 W): world shadows. No line = objects / 0 / 75 / on.
    ExtraKey { key: "worldshadows", values: &["objects", "painted", "all", "off"], default: "objects", unwritten: Some("objects") },
    // b139 SB (RV138 A-m1): `auto` = no line (the game's own per-level cap, Siberius 15 m); `0` is written = no cap anywhere
    ExtraKey { key: "worldshadowsize", values: &["auto", "0", "4", "8", "16", "32", "64"], default: "auto", unwritten: Some("auto") },
    ExtraKey { key: "worldshadowrise", values: &["35", "45", "55", "65", "75", "85"], default: "75", unwritten: Some("75") },
    ExtraKey { key: "worldshadowface", values: ON_OFF, default: "on", unwritten: Some("on") },
    // build 103_2 W6: a tie whose bottom is more than this many m above the eased camera height casts nothing; off = no overhead rule
    ExtraKey { key: "worldshadowroof", values: &["off", "1", "2.5", "4", "8", "16"], default: "2.5", unwritten: Some("2.5") },
    // build 104 (engine detail_option.rs, R&C 1 v0.6, R&C 2 v0.3): Surface detail, no line = Detail + Bump. The game writes every value
    // (its row's `set_from_ui`), so the launcher's default is no line too (unwritten None, as `snow`).
    ExtraKey { key: "surfdetail", values: &["off", "detail", "bump"], default: "bump", unwritten: None },
    // build 126 / 133 (engine wfx_option.rs, R&C 1 v0.7, R&C 2 v0.4): Weapon effects, no line = Enhanced (build 133); the game writes every value, so no line is the default.
    ExtraKey { key: "weaponfx", values: &["original", "enhanced"], default: "enhanced", unwritten: None },
    // build 133 (engine lava_option.rs, R&C 1 v0.7, R&C 2 v0.4): Lava, no line = Enhanced; the game writes every value, so no line is the default.
    ExtraKey { key: "lavalook", values: &["original", "enhanced"], default: "enhanced", unwritten: None },
    // build 133 (engine achievements/popup.rs, R&C 1 v0.7, R&C 2 v0.4): Achievement pop-ups, no line = on
    ExtraKey { key: "achpopup", values: ON_OFF, default: "on", unwritten: Some("on") },
];

/// The HUD scale slider (`hudscale=75..150` in steps of 5, no line = 100, the game removes the line at 100).
pub const HUDSCALE: &str = "hudscale";
pub const HUDSCALE_MIN: u32 = 75;
pub const HUDSCALE_MAX: u32 = 150;
pub const HUDSCALE_STEP: u32 = 5;
pub const HUDSCALE_DEFAULT: u32 = 100;

pub fn extra_key(key: &str) -> Option<&'static ExtraKey> {
    EXTRA_KEYS.iter().find(|e| e.key == key)
}

/// Every extra line a Settings row shows (Reset to defaults removes them).
pub fn row_keys() -> impl Iterator<Item = &'static str> {
    EXTRA_KEYS.iter().map(|e| e.key).chain(std::iter::once(HUDSCALE))
}

/// The game's HUD scale snap (pcdisp.rs `snap_hud`): clamped to 75..150, nearest step of 5.
pub fn snap_hudscale(v: u32) -> u32 {
    let v = v.clamp(HUDSCALE_MIN, HUDSCALE_MAX);
    ((v + HUDSCALE_STEP / 2) / HUDSCALE_STEP * HUDSCALE_STEP).clamp(HUDSCALE_MIN, HUDSCALE_MAX)
}

/// The nearest of `list` (numbers as text) to `n`.
fn nearest(list: &[&'static str], n: u32) -> Option<&'static str> {
    list.iter().copied().filter_map(|s| s.parse::<u32>().ok().map(|l| (s, l))).min_by_key(|&(_, l)| l.abs_diff(n)).map(|(s, _)| s)
}

/// The value the game reads for the line `raw` of `e` (None = no line), as one of `e.values`.
pub fn read(e: &ExtraKey, raw: Option<&str>) -> &'static str {
    let Some(raw) = raw else { return e.default };
    let v = raw.trim().to_ascii_lowercase();
    let found = |v: &str| e.values.iter().copied().find(|n| *n == v);
    let got = match e.key {
        // `4:3`, `21x9`, ` 16/9 `
        "aspect" => found(&v.replace(['x', '/'], ":")),
        // the old FSR 1 value loads as FSR
        "upscaler" if v == "fsr1" => Some("fsr"),
        // the nearest listed value, 100 when it is not a number (pcdisp.rs `parse_rscale`)
        "renderscale" => v.trim_end_matches('%').parse::<u32>().ok().and_then(|n| nearest(e.values, n)),
        // `off`, else a number > 0 = the nearest listed limit (30..144), anything else = the display's rate (pcdisp.rs `parse_fps`)
        "fps" if v == "off" => Some("off"),
        "fps" => v.parse::<u32>().ok().filter(|&n| n > 0).and_then(|n| nearest(&e.values[1..5], n)),
        // the game reads `70%` and ` 70 `, snaps to 5; snapped to the nearest step of 5; not a number = 50
        "brightness" | "contrast" => v.trim_end_matches('%').trim().parse::<u32>().ok().and_then(|n| nearest(e.values, n.min(100))),
        // Snow & sand numbers (engine ground_tune.rs): the nearest listed step; `snowrange=auto` or a number below 16 = by level
        "snowdepth" | "snowrefill" | "meltrefill" | "cratersize" | "cratersettle" | "sandsettle" | "burstamount" | "burstcloud" => v.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%').trim().parse::<f64>().ok().filter(|n| n.is_finite()).and_then(|n| nearest(e.values, n.round().max(0.0) as u32)),
        // rac2 planet_sun.rs: size = the nearest cap above 0 (0 or not a number = no cap); rise clamps to 35..85 (not a number = 75); face is off only for 0 / off
        // a written line wins over the game's per-level cap: a number 0.. below 500 = the nearest cap (0 = no cap), else no cap
        "worldshadowsize" if v == "auto" => Some("auto"),
        "worldshadowsize" => match v.parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0 && *n < 500.0) {
            Some(n) => nearest(&e.values[2..], n.round().max(1.0) as u32),
            None => Some("0"),
        },
        "worldshadowrise" => v.parse::<f64>().ok().filter(|n| n.is_finite()).and_then(|n| nearest(e.values, n.clamp(35.0, 85.0).round() as u32)),
        "worldshadowface" if matches!(v.as_str(), "0" | "off") => Some("off"),
        // planet_sun.rs `roof_of`: off / none / no / false = no rule, a number clamps to 0..200 m (the nearest listed step), anything else = 2.5
        "worldshadowroof" if matches!(v.as_str(), "off" | "none" | "no" | "false") => Some("off"),
        "worldshadowroof" => v.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 200.0)).and_then(|n| e.values[1..].iter().copied().min_by(|a, b| (a.parse::<f64>().unwrap_or(0.0) - n).abs().total_cmp(&(b.parse::<f64>().unwrap_or(0.0) - n).abs()))),
        "snowrange" if v == "auto" || v == "0" => Some("auto"),
        "snowrange" => v.trim_end_matches(|c: char| c.is_ascii_alphabetic()).trim().parse::<u32>().ok().and_then(|n| nearest(&e.values[1..], n)),
        // the game reads these on / off switches as engine ground_tune.rs `parse_bool` (1 true yes = on, 0 false no = off)
        "snowmelt" | "craters" | "groundwalkers" | "groundpuffs" | "cratercoll" | "groundbursts" if matches!(v.as_str(), "1" | "true" | "yes") => Some("on"),
        "snowmelt" | "craters" | "groundwalkers" | "groundpuffs" | "cratercoll" | "groundbursts" if matches!(v.as_str(), "0" | "false" | "no") => Some("off"),
        "wheelmouse" if v == "1" || v == "true" => Some("on"),
        // engine detail_option.rs `parse`: 0 / 1 / 2 and `on` (= bump) too; anything else = bump
        "surfdetail" => match v.as_str() {
            "0" => Some("off"),
            "1" => Some("detail"),
            "2" | "on" => Some("bump"),
            _ => found(&v),
        },
        // engine wfx_option.rs `parse` / lava_option.rs: original / 0 / off and enhanced / 1 / on; anything else = enhanced (the engines' default since build 133)
        "weaponfx" | "lavalook" if matches!(v.as_str(), "0" | "off") => Some("original"),
        "weaponfx" | "lavalook" if matches!(v.as_str(), "1" | "on") => Some("enhanced"),
        // rac2 modern_rows_aim.rs `option_on`: Off only for off / 0 / false, everything else On (hudshape needs no arm: the game reads only `ps2` as off-square, as `found` does)
        "reticle" | "achpopup" if matches!(v.as_str(), "0" | "false") => Some("off"),
        "achpopup" if matches!(v.as_str(), "1" | "true") => Some("on"),
        // these read On only for `on` (supporters, qspause, autogadget, wheelmouse) or Off only for `off` (underwater): the default covers the rest
        _ => found(&v),
    };
    got.unwrap_or(e.default)
}

/// The value the game uses for the extra row `key` of `o`.
pub fn value(o: &Options, e: &ExtraKey) -> &'static str {
    read(e, o.extra(e.key))
}

/// Writes `value` the way the game does: no line for the value the game never writes.
pub fn write(o: &mut Options, e: &ExtraKey, value: &str) {
    if !e.values.contains(&value) {
        return;
    }
    if e.unwritten == Some(value) {
        o.set_extra(e.key, None);
    } else {
        o.set_extra(e.key, Some(value));
    }
}

/// The HUD scale the player set (None = no line: 100).
pub fn hudscale(o: &Options) -> Option<u32> {
    o.extra(HUDSCALE).map(|v| v.trim().parse::<u32>().map_or(HUDSCALE_DEFAULT, snap_hudscale))
}

pub fn set_hudscale(o: &mut Options, pct: Option<u32>) {
    let v = pct.map(snap_hudscale).filter(|&p| p != HUDSCALE_DEFAULT);
    o.set_extra(HUDSCALE, v.map(|p| p.to_string()).as_deref());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(key: &str, raw: Option<&str>) -> &'static str {
        read(extra_key(key).unwrap(), raw)
    }

    #[test]
    fn reads_like_the_game() {
        assert_eq!([r("aspect", None), r("aspect", Some("21x9")), r("aspect", Some(" 16/9 ")), r("aspect", Some("5:4"))], ["auto", "21:9", "16:9", "auto"]);
        assert_eq!([r("upscaler", Some("FSR1")), r("upscaler", Some("dlss")), r("upscaler", Some("xess"))], ["fsr", "dlss", "off"]);
        assert_eq!([r("renderscale", Some("140")), r("renderscale", Some("60%")), r("renderscale", Some("big")), r("renderscale", None)], ["150", "50", "100", "100"]);
        assert_eq!([r("fps", Some("Off")), r("fps", Some("75")), r("fps", Some("0")), r("fps", Some("display")), r("fps", Some("999"))], ["off", "60", "display", "display", "144"]);
        assert_eq!([r("hudpos", Some("CORNERS")), r("hudpos", Some("4:3")), r("hudpos", Some("x"))], ["corners", "4:3", "4:3"]);
        assert_eq!([r("underwater", None), r("underwater", Some("0")), r("underwater", Some("off"))], ["on", "on", "off"]);
        assert_eq!([r("supporters", Some("yes")), r("supporters", Some(" On "))], ["off", "on"]);
        assert_eq!([r("wheelmouse", Some("1")), r("wheelmouse", Some("true")), r("wheelmouse", Some("no"))], ["on", "on", "off"]);
        assert_eq!([r("stickdz", Some("Small")), r("glyphs", Some("switch")), r("menustyle", Some("CLASSIC")), r("wrenchthrow", Some("moving"))], ["small", "switch", "classic", "moving"]);
    }

    #[test]
    fn shadow_caster_size_no_cap_is_a_written_line() {
        assert_eq!([r("worldshadowsize", None), r("worldshadowsize", Some("0")), r("worldshadowsize", Some("16")), r("worldshadowsize", Some("20")), r("worldshadowsize", Some("junk")), r("worldshadowsize", Some("9999"))], ["auto", "0", "16", "16", "0", "0"]);
        let e = extra_key("worldshadowsize").unwrap();
        let mut o = Options::new();
        write(&mut o, e, "0");
        assert_eq!(o.extra("worldshadowsize"), Some("0"), "No cap is written, so the game's Siberius cap does not apply");
        write(&mut o, e, "auto");
        assert_eq!(o.extra("worldshadowsize"), None, "Default writes no line");
    }

    #[test]
    fn the_build_48_lines_read_like_the_game() {
        assert_eq!([r("framegen", None), r("framegen", Some("DLSS3")), r("framegen", Some("xess"))], ["off", "dlss3", "off"]);
        assert_eq!([r("metal_detail", None), r("metal_detail", Some(" Low ")), r("metal_detail", Some("full"))], ["high", "low", "high"]);
        assert_eq!([r("mouse_ud", None), r("mouse_ud", Some("Inverted")), r("mouse_lr", Some("normal")), r("mouse_lr", Some("up"))], ["like", "inverted", "normal", "like"]);
        assert_eq!([r("brightness", None), r("brightness", Some("70%")), r("brightness", Some("55")), r("contrast", Some("dark")), r("contrast", Some("400"))], ["50", "70", "55", "50", "100"]);
        let mut p = Options::new();
        set_picture(&mut p, "brightness", Some(63));
        assert_eq!((p.extra("brightness"), picture(&p, "brightness")), (Some("65"), Some(65)));
        set_picture(&mut p, "brightness", Some(50));
        assert_eq!((p.extra("brightness"), picture(&p, "brightness")), (None, None), "50 writes no line");
        assert_eq!(picture(&Options::parse("contrast=120%\n"), "contrast"), Some(100));
        assert_eq!(picture(&Options::parse("contrast=dark\n"), "contrast"), Some(50));
        let mut o = Options::parse("version=1
");
        for (key, v) in [("framegen", "off"), ("metal_detail", "high"), ("mouse_ud", "inverted"), ("brightness", "60"), ("contrast", "50")] {
            write(&mut o, extra_key(key).unwrap(), v);
        }
        assert_eq!(o.to_text(), "version=1
framegen=off
metal_detail=high
mouse_ud=inverted
brightness=60
");
        write(&mut o, extra_key("mouse_ud").unwrap(), "like");
        assert_eq!(o.extra("mouse_ud"), None, "Like camera removes the line");
    }

    #[test]
    fn writes_like_the_game() {
        let mut o = Options::parse("version=1\nzzz=1\n");
        for (key, v) in [("aspect", "auto"), ("renderscale", "150"), ("fps", "60"), ("hudpos", "corners"), ("glyphs", "letters"), ("underwater", "off")] {
            write(&mut o, extra_key(key).unwrap(), v);
        }
        assert_eq!(o.to_text(), "version=1\nzzz=1\naspect=auto\nrenderscale=150\nfps=60\nhudpos=corners\nglyphs=letters\nunderwater=off\n");
        for (key, v) in [("renderscale", "100"), ("fps", "display"), ("hudpos", "4:3"), ("glyphs", "playstation"), ("underwater", "on")] {
            write(&mut o, extra_key(key).unwrap(), v);
        }
        assert_eq!(o.to_text(), "version=1\nzzz=1\naspect=auto\nunderwater=on\n", "the values the game writes no line for remove it");
        write(&mut o, extra_key("aspect").unwrap(), "7:5");
        assert_eq!(o.extra("aspect"), Some("auto"), "a value the row does not offer is ignored");
    }

    /// The game's DLSS preset (0.5.1 dlss_preset.rs `index` / `set`): m l k j in any case; "auto", a missing line or an unknown letter = Auto;
    /// Auto is never written (the line goes), a letter is written in lower case.
    #[test]
    fn dlss_preset_reads_and_writes_like_the_game() {
        let e = extra_key("dlss_preset").unwrap();
        assert_eq!([r("dlss_preset", None), r("dlss_preset", Some(" M ")), r("dlss_preset", Some("l")), r("dlss_preset", Some("K")), r("dlss_preset", Some("j"))], ["auto", "m", "l", "k", "j"]);
        assert_eq!([r("dlss_preset", Some("auto")), r("dlss_preset", Some("e")), r("dlss_preset", Some(""))], ["auto", "auto", "auto"]);
        let mut o = Options::parse("version=1\nupscaler=dlss\n");
        write(&mut o, e, "l");
        assert_eq!(o.to_text(), "version=1\nupscaler=dlss\ndlss_preset=l\n");
        write(&mut o, e, "k");
        assert_eq!(o.to_text(), "version=1\nupscaler=dlss\ndlss_preset=k\n");
        write(&mut o, e, "auto");
        assert_eq!(o.to_text(), "version=1\nupscaler=dlss\n", "Auto removes the line, never dlss_preset=auto");
        write(&mut o, e, "x");
        assert_eq!(o.extra("dlss_preset"), None, "a value the row does not offer is ignored");
        o.set_extra("dlss_preset", Some("J"));
        o.reset_all();
        assert_eq!(o.extra("dlss_preset"), None, "Reset to defaults clears it");
    }

    /// The game's MSAA mode (0.5.1 scene_msaa.rs `index`): `4x` / `upscaler_off` in any case, anything else = the game's default;
    /// the default writes no line (the game then uses its own default), 4x is written.
    #[test]
    fn scene_msaa_reads_and_writes_like_the_game() {
        let e = extra_key("scene_msaa").unwrap();
        assert_eq!([r("scene_msaa", None), r("scene_msaa", Some(" 4X ")), r("scene_msaa", Some("Upscaler_Off")), r("scene_msaa", Some("8x"))], ["upscaler_off", "4x", "upscaler_off", "upscaler_off"]);
        let mut o = Options::parse("version=1\nscene_msaa=upscaler_off\n");
        write(&mut o, e, "4x");
        assert_eq!(o.to_text(), "version=1\nscene_msaa=4x\n");
        write(&mut o, e, "upscaler_off");
        assert_eq!(o.to_text(), "version=1\n", "the default removes the line");
    }

    /// build 133: achpopup reads like the engine (achievements/popup.rs `parse`: on / 1 / true, off / 0 / false; no line or unknown = on).
    #[test]
    fn achpopup_reads_like_the_game() {
        assert_eq!([r("achpopup", None), r("achpopup", Some("off")), r("achpopup", Some("0")), r("achpopup", Some("FALSE")), r("achpopup", Some("1")), r("achpopup", Some("x"))], ["on", "off", "off", "off", "on", "on"]);
    }

    /// N6 (build 62 review): hand-edited spellings read like the game (hud_layout.rs `square`: only `ps2` in any case turns the square
    /// shape off; modern_rows_aim.rs `option_on`: only off / 0 / false in any case turn the reticle off).
    #[test]
    fn hudshape_and_reticle_read_like_the_game() {
        assert_eq!([r("hudshape", None), r("hudshape", Some("PS2")), r("hudshape", Some(" ps2 ")), r("hudshape", Some("square")), r("hudshape", Some("x"))], ["square", "ps2", "ps2", "square", "square"]);
        assert_eq!([r("reticle", None), r("reticle", Some("0")), r("reticle", Some("false")), r("reticle", Some("OFF")), r("reticle", Some(" Off "))], ["on", "off", "off", "off", "off"]);
        assert_eq!([r("reticle", Some("on")), r("reticle", Some("1")), r("reticle", Some("yes")), r("reticle", Some(""))], ["on", "on", "on", "on"]);
        // what the launcher writes is unchanged: `off` is written, On removes the line
        let mut o = Options::parse("version=1
reticle=0
");
        write(&mut o, extra_key("reticle").unwrap(), "off");
        assert_eq!(o.extra("reticle"), Some("off"));
        write(&mut o, extra_key("reticle").unwrap(), "on");
        assert_eq!(o.extra("reticle"), None);
    }

    /// Surface detail (build 104): the game's spellings (engine detail_option.rs `parse`), no line / unknown = Detail + Bump.
    #[test]
    fn surface_detail_reads_like_the_game() {
        let e = extra_key("surfdetail").unwrap();
        let got: Vec<&str> = [None, Some("Off"), Some(" detail "), Some("bump"), Some("0"), Some("1"), Some("2"), Some("on"), Some("x")].into_iter().map(|v| read(e, v)).collect();
        assert_eq!(got, ["bump", "off", "detail", "bump", "off", "detail", "bump", "bump", "bump"]);
    }

    /// Snow & sand keys (build 88): numbers read as the nearest listed step, the default writes no line, the switches take the game's spellings.
    #[test]
    fn snow_and_sand_keys_read_and_write_like_the_game() {
        assert_eq!([r("snowdepth", None), r("snowdepth", Some("45")), r("snowdepth", Some("999")), r("snowdepth", Some("deep")), r("snowdepth", Some("20cm"))], ["30", "40", "60", "30", "20"]);
        assert_eq!([r("snowrange", None), r("snowrange", Some("Auto")), r("snowrange", Some("40")), r("snowrange", Some("3")), r("snowrange", Some("0"))], ["auto", "auto", "36", "16", "auto"]);
        assert_eq!([r("cratersize", Some("150%")), r("sandsettle", Some("1")), r("cratersettle", Some("700"))], ["150", "3", "600"]);
        assert_eq!([r("snowmelt", Some("0")), r("craters", Some("No")), r("cratercoll", Some("false")), r("cratercoll", Some("yes")), r("groundpuffs", Some("x"))], ["off", "off", "off", "on", "on"]);
        assert_eq!([r("snow", None), r("snow", Some("Low")), r("snow", Some("bogus"))], ["high", "low", "high"]);
        let mut o = Options::parse("version=1
");
        write(&mut o, extra_key("snowdepth").unwrap(), "50");
        write(&mut o, extra_key("cratercoll").unwrap(), "off");
        write(&mut o, extra_key("snowrange").unwrap(), "auto");
        assert_eq!(o.to_text(), "version=1
snowdepth=50
cratercoll=off
");
        write(&mut o, extra_key("snowdepth").unwrap(), "30");
        write(&mut o, extra_key("cratercoll").unwrap(), "on");
        assert_eq!(o.to_text(), "version=1
", "the defaults write no line");
    }

    /// Build 100: Menu style Modern 2.0 / Modern 1.0 / Original / Classic and the Weapon grid round trip.
    #[test]
    fn menu_style_and_grid_round_trip() {
        assert_eq!([r("menustyle", None), r("menustyle", Some("modern")), r("menustyle", Some("MODERN1")), r("menustyle", Some("original")), r("menustyle", Some("x"))], ["modern", "modern", "modern1", "original", "modern"]);
        assert_eq!([r("menugrid", None), r("menugrid", Some("Cards")), r("menugrid", Some("hex"))], ["honeycomb", "cards", "honeycomb"]);
        let mut o = Options::parse("version=1\n");
        write(&mut o, extra_key("menustyle").unwrap(), "modern1");
        write(&mut o, extra_key("menugrid").unwrap(), "cards");
        assert_eq!(o.to_text(), "version=1\nmenustyle=modern1\nmenugrid=cards\n");
        write(&mut o, extra_key("menustyle").unwrap(), "modern");
        write(&mut o, extra_key("menugrid").unwrap(), "honeycomb");
        assert_eq!(o.to_text(), "version=1\n", "Modern 2.0 and Honeycomb write no line");
    }

    #[test]
    fn hud_scale_snaps_and_100_has_no_line() {
        let mut o = Options::new();
        assert_eq!(hudscale(&o), None);
        set_hudscale(&mut o, Some(123));
        assert_eq!((o.extra(HUDSCALE), hudscale(&o)), (Some("125"), Some(125)));
        set_hudscale(&mut o, Some(40));
        assert_eq!(o.extra(HUDSCALE), Some("75"));
        set_hudscale(&mut o, Some(100));
        assert_eq!(o.extra(HUDSCALE), None);
        assert_eq!(hudscale(&Options::parse("hudscale=abc\n")), Some(100));
        assert_eq!(hudscale(&Options::parse("hudscale=148\n")), Some(150));
    }
}
