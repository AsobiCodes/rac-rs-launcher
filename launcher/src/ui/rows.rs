//! The rows of the Settings page: which option key, how it reads for a player, its choices and the game's default.
//! Same options as the game's own Options menu (they are the same file), in the game's groups: every row of the in-game menu that is
//! kept in pc_options.txt. Not here: the key and button binding (Options > Controls, `keys=` / `pad=` lines the launcher keeps as they are)
//! and the camera's Left / Right and Up / Down reversing (kept in the game's memory card, not in the options file).
use crate::pcopts::{self, Options};
use crate::pcopts_extra as extra;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Graphics,
    /// Screen and HUD: window, aspect ratio, render scale, upscaler, FPS limit, frame smoothing, HUD.
    Display,
    Enhanced,
    /// Camera and aiming.
    Camera,
    Gameplay,
    /// Controls: stick dead zone, Quick Select mouse, button glyphs.
    Controls,
    Language,
}

/// A percent slider's range and step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pct {
    pub min: u32,
    pub max: u32,
    pub step: u32,
}

pub const PCT_CAMSPEED: Pct = Pct { min: pcopts::CAMSPEED_MIN, max: pcopts::CAMSPEED_MAX, step: 10 };

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    /// (file value, label) pairs.
    Choice(&'static [(&'static str, &'static str)]),
    /// The Camera row: Classic / Static / Smooth, stored as camera= and camfeel=.
    Camera,
    /// The Strafe aiming row: Raised / Shoulder / Steady / Off, stored as `strafe=` plus `aimcam=` (`Options::strafe_byte`).
    Strafe,
    /// R&C 2's Strafe aiming row: Raised / Shoulder / Off (`STRAFE3_VALUES`), the same two keys as `Strafe`; the file's Steady reads as Raised.
    Strafe3,
    /// A percent slider: Camera speed (no key = the game's own Slow / Medium / Fast row), Mouse speed, Lock-on strength, Metal reflections
    /// and HUD scale (no key = the row's `default`).
    Percent(Pct),
    /// Culling: On / Off. Off is `culling=off` plus the game's marker line `culling_off=kept` (games from 0.4.1 read an Off without it as On).
    Culling,
}

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    /// The file value the game uses when the key is missing ("" = no default: the game decides at the title screen).
    pub default: &'static str,
    pub group: Group,
}

const ON_OFF: &[(&str, &str)] = &[("on", "On"), ("off", "Off")];
const OFF_ON: &[(&str, &str)] = &[("off", "Off"), ("on", "On")];
const LEVELS: &[(&str, &str)] = &[("off", "Off"), ("low", "Low"), ("medium", "Medium"), ("high", "High")];
const LEVELS_CLASSIC: &[(&str, &str)] = &[("classic", "Classic"), ("low", "Low"), ("medium", "Medium"), ("high", "High")];

pub const ROWS: &[Row] = &[
    Row {
        key: "renderer",
        label: "Graphics system",
        help: "What the game draws with. Vulkan is best for most PCs. If the game does not start or the picture is broken, try DirectX 12.",
        kind: Kind::Choice(&[("vulkan", "Vulkan"), ("dx12", "DirectX 12")]),
        default: "vulkan",
        group: Group::Graphics,
    },
    Row {
        key: "display",
        label: "Window",
        help: "Play in a window or fill the screen (without borders).",
        kind: Kind::Choice(&[("windowed", "Windowed"), ("fullscreen", "Fullscreen")]),
        default: "windowed",
        group: Group::Display,
    },
    Row { key: "aspect", label: "Aspect ratio", help: "Auto fills the window. Another shape draws the game in the largest box of that shape, with black bars around it. 4:3 is the shape of the original PS2 picture.", kind: Kind::Choice(&[("auto", "Auto"), ("4:3", "4:3"), ("16:9", "16:9"), ("16:10", "16:10"), ("21:9", "21:9"), ("32:9", "32:9")]), default: "auto", group: Group::Display },
    Row { key: "renderscale", label: "Render scale", help: "Draws the picture at this size of the window, then fits it to the window. Below 100% runs faster, above 100% looks sharper.", kind: Kind::Choice(&[("50", "50%"), ("75", "75%"), ("100", "100%"), ("125", "125%"), ("150", "150%"), ("200", "200%")]), default: "100", group: Group::Display },
    Row { key: "upscaler", label: "Upscaler", help: "Draws the game smaller, then AMD FSR or NVIDIA DLSS scales it up to the window: faster and nearly as sharp. DLSS needs an NVIDIA RTX graphics card. If your PC cannot run the one you pick, the game uses Off.", kind: Kind::Choice(&[("off", "Off"), ("fsr", "FSR"), ("dlss", "DLSS")]), default: "off", group: Group::Display },
    Row { key: "upscale_q", label: "Upscale quality", help: "The size the game is drawn at before the upscaler, in percent of the window. Lower is faster and softer.", kind: Kind::Choice(&[("native", "Native AA (100%)"), ("quality", "Quality (67%)"), ("balanced", "Balanced (59%)"), ("performance", "Performance (50%)"), ("ultra", "Ultra performance (33%)")]), default: "quality", group: Group::Display },
    Row { key: "dlss_preset", label: "DLSS preset", help: "Which NVIDIA DLSS model sharpens the picture (Upscaler DLSS only). Auto uses K (L at Ultra performance): the fastest. M is a little sharper with less smearing but slower, L is the sharpest and slowest, J is like K with a bit less smearing but more flicker. M and L run best on RTX 40 cards and newer. Set only here: the game's menu has no row for it.", kind: Kind::Choice(&[("auto", "Auto"), ("m", "M"), ("l", "L"), ("k", "K"), ("j", "J")]), default: "auto", group: Group::Display },
    Row { key: "scene_msaa", label: "Edge smoothing (MSAA)", help: "Smooths jagged edges by drawing each edge 4 times (4x MSAA). Auto turns it off while DLSS or FSR is on: they smooth edges themselves, and the game runs faster. Always 4x keeps it on with them too: slower, a little smoother on the HUD's 3D items. Without an upscaler the game always uses 4x. Set only here: the game's menu has no row for it.", kind: Kind::Choice(&[("upscaler_off", "Auto"), ("4x", "Always 4x")]), default: "upscaler_off", group: Group::Display },
    Row { key: "fps", label: "FPS limit", help: "The most pictures a second the game draws. Display matches your monitor, Off removes the limit.", kind: Kind::Choice(&[("display", "Display"), ("30", "30"), ("60", "60"), ("120", "120"), ("144", "144"), ("off", "Off")]), default: "display", group: Group::Display },
    Row {
        key: "lighting",
        label: "Lighting",
        help: "Classic is the picture of the PlayStation 2 game. Enhanced adds modern lighting; the effects below need it.",
        kind: Kind::Choice(&[("classic", "Classic"), ("enhanced", "Enhanced")]),
        default: "classic",
        group: Group::Graphics,
    },
    Row {
        key: "draw",
        label: "Draw distance",
        help: "How far away you can see. Low is the original distance.",
        kind: Kind::Choice(&[("low", "Low"), ("medium", "Medium"), ("high", "High")]),
        default: "medium",
        group: Group::Graphics,
    },
    Row {
        key: "smoothing",
        label: "Frame smoothing",
        help: "Adds in-between pictures so movement looks smooth on a fast screen. The game itself still runs at its original speed.",
        kind: Kind::Choice(ON_OFF),
        default: "on",
        group: Group::Display,
    },
    Row {
        key: "hud",
        label: "Menus and HUD",
        help: "Sharp draws the menus and the on-screen display again at your screen's resolution. Original keeps the old low-resolution look.",
        kind: Kind::Choice(&[("sharp", "Sharp"), ("original", "Original")]),
        default: "sharp",
        group: Group::Display,
    },
    Row { key: "hudpos", label: "HUD position", help: "4:3 keeps the HUD where the original game has it. Corners moves the top boxes (nanotech, bolts and ammo) to the screen corners on wide screens.", kind: Kind::Choice(&[("4:3", "4:3"), ("corners", "Corners")]), default: "4:3", group: Group::Display },
    Row { key: "hudscale", label: "HUD scale", help: "Size of the top HUD boxes. 100% is the original size.", kind: Kind::Percent(Pct { min: extra::HUDSCALE_MIN, max: extra::HUDSCALE_MAX, step: extra::HUDSCALE_STEP }), default: "100", group: Group::Display },
    Row {
        key: "texfilter",
        label: "Texture filtering",
        help: "Smooth blends texture detail as you move. Classic keeps the original detail steps. Requires Lighting Enhanced.",
        kind: Kind::Choice(&[("classic", "Classic"), ("smooth", "Smooth")]),
        default: "smooth",
        group: Group::Enhanced,
    },
    Row {
        key: "ao",
        label: "Ambient occlusion",
        help: "Soft shading in corners and creases.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "shadows",
        label: "Dynamic shadows",
        help: "Shadows that move with the characters and objects.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "water",
        label: "Water",
        help: "Reflections and movement of water. Classic is the original look.",
        kind: Kind::Choice(LEVELS_CLASSIC),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "waves",
        label: "Waves",
        help: "Real moving waves on the sea (with Water on Medium or High). From game version 0.5.1 the game's own Water row sets this for you (On at Medium and High); here you can set it on its own, for example Water High without waves.",
        kind: Kind::Choice(ON_OFF),
        default: "on",
        group: Group::Enhanced,
    },
    Row { key: "underwater", label: "Underwater look", help: "Fog while the camera is under water, light patterns from Water Medium, light shafts at High. Off is the original look under water; the water surface stays improved. From game version 0.5.1 it is set only here: the game's menu has no row for it.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Enhanced },
    Row {
        key: "fog",
        label: "Volumetric fog",
        help: "Volumetric fog that drifts and catches the sun, in each planet's own fog colour. Classic is the original look.",
        kind: Kind::Choice(LEVELS_CLASSIC),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "clouds",
        label: "Volumetric clouds",
        help: "Real 3D clouds that drift and change shape, lit by the sun. Classic is the original sky.",
        kind: Kind::Choice(LEVELS_CLASSIC),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "fur",
        label: "Fur",
        help: "Ratchet's fur: a shader that gives his furry parts a soft, fluffy edge. Off keeps the flat original look.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "furstyle",
        label: "Fur style",
        help: "Soft is a short, smooth coat. Fluffy is a longer, shaggier one (needs Fur on).",
        kind: Kind::Choice(&[("soft", "Soft"), ("fluffy", "Fluffy")]),
        default: "soft",
        group: Group::Enhanced,
    },
    Row {
        key: "metal",
        label: "Metal",
        help: "Shiny metal: reflections of the sky and bright highlights on metal surfaces. Off keeps the original look.",
        kind: Kind::Choice(ON_OFF),
        default: "off",
        group: Group::Enhanced,
    },
    Row { key: "metal_reflect", label: "Metal reflections", help: "How strongly metal mirrors the sky and the scene. 100% is the full shiny look, lower is more matte, 0% has no reflections (highlights from lights stay).", kind: Kind::Percent(Pct { min: 0, max: 100, step: 5 }), default: "75", group: Group::Enhanced },
    Row {
        key: "fire",
        label: "Fire",
        help: "Realistic flames from weapons and effects, and on burning buildings.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "smoke",
        label: "Smoke",
        help: "Volumetric smoke that rises and drifts, lit by the fire. Off keeps the original smoke.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "particles",
        label: "Particles",
        help: "Smoke, sparks, fire and other effects. Classic is the original look.",
        kind: Kind::Choice(LEVELS_CLASSIC),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "sunrays",
        label: "Sun rays",
        help: "Beams of light through the air.",
        kind: Kind::Choice(LEVELS),
        default: "high",
        group: Group::Enhanced,
    },
    Row {
        key: "vegetation",
        label: "Vegetation",
        help: "How many plants and how lush the greenery is.",
        kind: Kind::Choice(&[("off", "Off"), ("moderate", "Moderate"), ("lush", "Lush")]),
        default: "moderate",
        group: Group::Enhanced,
    },
    Row {
        key: "gi",
        label: "Global illumination",
        help: "Light that bounces off surfaces. Looks great but needs a strong graphics card.",
        kind: Kind::Choice(LEVELS),
        default: "off",
        group: Group::Enhanced,
    },
    Row { key: "culling", label: "Culling", help: "Skips drawing what the camera cannot see. On is faster and looks the same. Off gains nothing and puts a heavy load on the PC.", kind: Kind::Culling, default: "on", group: Group::Graphics },
    // build 88: Snow & sand (R&C 1 v0.6, R&C 2 v0.3; engine snow_option.rs / ground_tune.rs). The game's Graphics row sets `snow`, its Game row
    // "Craters" (game Game page) sets `cratercoll`; the fine knobs below are set only here.
    Row { key: "snow", label: "Snow & sand", help: "Footprints, deep knee-high snow, melting and craters in snow and sand. Off is the original ground. Needs game version 0.6 (R&C 2: RAC-RS 2 version 0.3).", kind: Kind::Choice(LEVELS), default: "high", group: Group::Graphics },
    // build 104: Surface detail (R&C 1 v0.6, R&C 2 v0.3; engine detail_option.rs); the game's Graphics row sets it too
    // build 126: Weapon effects (R&C 2 v0.4, R&C 1 v0.7; engine wfx_option.rs); the game's Graphics row sets it too (R&C 1 shows it greyed until it has looks)
    Row { key: "achpopup", label: "Achievement pop-ups", help: "Off hides the pop-up that appears when you unlock an achievement. Unlocks are still recorded and listed on the Achievements page. Needs game version 0.7 (R&C 2: RAC-RS 2 version 0.4).", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Gameplay },
    Row { key: "weaponfx", label: "Weapon effects", help: "New looks for weapon shots, flames and impacts. Original is the game's own look. Needs RAC-RS 2 version 0.4 / RAC-RS 1 version 0.7.", kind: Kind::Choice(&[("original", "Original"), ("enhanced", "Enhanced")]), default: "enhanced", group: Group::Enhanced },
    Row { key: "lavalook", label: "Lava", help: "New look for lava: glow, flowing surface and heat. Original is the game's own look. Needs RAC-RS 2 version 0.4 / RAC-RS 1 version 0.7.", kind: Kind::Choice(&[("original", "Original"), ("enhanced", "Enhanced")]), default: "enhanced", group: Group::Enhanced },
    Row { key: "surfdetail", label: "Surface detail", help: "Fine grain and relief on walls and floors. Detail adds the grain only; Detail + Bump adds the relief too. Off is the original look. Needs game version 0.6 (R&C 2: RAC-RS 2 version 0.3).", kind: Kind::Choice(&[("off", "Off"), ("detail", "Detail"), ("bump", "Detail + Bump")]), default: "bump", group: Group::Graphics },
    Row { key: "snowdepth", label: "Snow depth", help: "How deep the snow layer is on the snow planets. 0 leaves footprints only, no raised snow. Needs Snow & sand on.", kind: Kind::Choice(&[("0", "Prints only"), ("10", "10 cm"), ("20", "20 cm"), ("30", "30 cm"), ("40", "40 cm"), ("50", "50 cm"), ("60", "60 cm")]), default: "30", group: Group::Graphics },
    Row { key: "snowrefill", label: "Snow refill time", help: "How long a trench or footprint in snow takes to fill up again.", kind: Kind::Choice(&[("20", "20 s"), ("45", "45 s"), ("90", "90 s"), ("180", "3 min"), ("300", "5 min"), ("600", "10 min")]), default: "90", group: Group::Graphics },
    Row { key: "snowmelt", label: "Fire melts snow", help: "Flames melt the snow they touch. Off: fire leaves snow as it is.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Graphics },
    Row { key: "meltrefill", label: "Melted snow returns", help: "How long melted ground takes to be covered in snow again.", kind: Kind::Choice(&[("30", "30 s"), ("90", "90 s"), ("180", "3 min"), ("300", "5 min"), ("600", "10 min"), ("900", "15 min")]), default: "180", group: Group::Graphics },
    Row { key: "craters", label: "Craters", help: "Explosions dig craters in sand and blast pits in snow. Off: explosions leave the ground alone.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Graphics },
    Row { key: "cratersize", label: "Crater size", help: "How wide explosion craters are, in percent of the normal size (the depth follows).", kind: Kind::Choice(&[("50", "50%"), ("75", "75%"), ("100", "100%"), ("125", "125%"), ("150", "150%"), ("200", "200%")]), default: "100", group: Group::Graphics },
    Row { key: "cratersettle", label: "Crater settle time", help: "How long a sand crater stays before it slowly flattens out.", kind: Kind::Choice(&[("30", "30 s"), ("60", "1 min"), ("120", "2 min"), ("300", "5 min"), ("600", "10 min"), ("900", "15 min")]), default: "120", group: Group::Graphics },
    Row { key: "sandsettle", label: "Sand footprint time", help: "How fast footprints in sand slide back.", kind: Kind::Choice(&[("3", "3 s"), ("6", "6 s"), ("12", "12 s"), ("20", "20 s"), ("30", "30 s"), ("60", "1 min")]), default: "12", group: Group::Graphics },
    Row { key: "groundwalkers", label: "Enemy footprints", help: "Enemies leave footprints and trenches in snow and sand too.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Graphics },
    Row { key: "groundpuffs", label: "Snow and sand puffs", help: "Kicked-up powder and sand when you run through snow or sand.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Graphics },
    // build 89: the snow / sand a blast throws (engine viewer/groundfx/burst.rs)
    Row { key: "groundbursts", label: "Blasts throw snow and sand", help: "Explosions on snow throw clumps and a powder cloud; on sand they throw grains and a dust cloud. Off: no thrown snow or sand.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Graphics },
    Row { key: "burstamount", label: "Thrown snow and sand", help: "How much snow or sand an explosion throws, in percent. Less is faster. The Snow & sand level also sets how much.", kind: Kind::Choice(&[("25", "25%"), ("50", "50%"), ("75", "75%"), ("100", "100%"), ("125", "125%"), ("150", "150%"), ("175", "175%"), ("200", "200%")]), default: "100", group: Group::Graphics },
    Row { key: "burstcloud", label: "Powder and dust clouds", help: "How long the powder or dust cloud of an explosion hangs in the air, in percent.", kind: Kind::Choice(&[("50", "50%"), ("75", "75%"), ("100", "100%"), ("125", "125%"), ("150", "150%"), ("175", "175%"), ("200", "200%")]), default: "100", group: Group::Graphics },
    Row { key: "snowrange", label: "Snow layer distance", help: "How far away the deep snow is drawn, in metres. Auto picks it per planet; less is faster.", kind: Kind::Choice(&[("auto", "Auto"), ("16", "16 m"), ("24", "24 m"), ("36", "36 m"), ("48", "48 m"), ("64", "64 m")]), default: "auto", group: Group::Graphics },
    Row { key: "cratercoll", label: "Craters are real ground", help: "A crater an explosion digs (in sand, and in dirt) is real ground: you and the enemies step down into it. Off keeps craters a picture. Also the game's Game > Craters row. Needs Snow & sand and Craters on.", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Gameplay },
    Row { key: "supporters", label: "Supporter drawings", help: "The children's drawings made for the Ko-fi supporters, on the walls of Ratchet's garage on Veldin. Works with any Lighting.", kind: Kind::Choice(OFF_ON), default: "off", group: Group::Graphics },
    Row { key: "camera", label: "Camera", help: "Classic is the original camera. Static is a plain modern camera. Smooth is the modern camera that follows Ratchet smoothly.", kind: Kind::Camera, default: "smooth", group: Group::Camera },
    Row { key: "camspeed", label: "Camera speed", help: "How fast the right stick turns the camera, in percent. Default uses the game's own setting.", kind: Kind::Percent(PCT_CAMSPEED), default: "", group: Group::Camera },
    Row { key: "mousespeed", label: "Mouse speed", help: "How fast the mouse turns the camera (Static and Smooth camera), in percent.", kind: Kind::Percent(PCT_CAMSPEED), default: "50", group: Group::Camera },
    Row {
        key: "strafe",
        label: "Strafe aiming",
        help: "Hold the aim button to move sideways while aiming. Raised lifts the camera over Ratchet and shows the aim circle, Shoulder aims over his shoulder, Steady keeps the camera as it is (like Ratchet & Clank 2), Off turns strafing off.",
        kind: Kind::Strafe,
        default: "on",
        group: Group::Camera,
    },
    Row {
        key: "lockon",
        label: "Lock-on circle",
        help: "The red circle that locks onto a target while strafing. Auto shows it with a controller (and with Steady aiming) and hides it with keyboard and mouse.",
        kind: Kind::Choice(&[("auto", "Auto"), ("on", "On"), ("off", "Off")]),
        default: "auto",
        group: Group::Camera,
    },
    Row { key: "lockon_strength", label: "Lock-on strength", help: "How strongly the aim snaps to enemies while strafing. 100% is full lock-on; lower means you must aim closer to an enemy before it locks; 0% is no lock-on.", kind: Kind::Percent(Pct { min: 0, max: 100, step: 10 }), default: "100", group: Group::Camera },
    Row {
        key: "buyall",
        label: "Buy all ammo",
        help: "A shortcut at the Gadgetron vendor that fills up your ammo in one press.",
        kind: Kind::Choice(ON_OFF),
        default: "on",
        group: Group::Gameplay,
    },
    Row { key: "wrenchthrow", label: "Wrench throw", help: "Classic: Ratchet stands still until the wrench is back. Moving: he can move once it leaves his hand, and it flies where he aims.", kind: Kind::Choice(&[("classic", "Classic"), ("moving", "Moving")]), default: "classic", group: Group::Gameplay },
    Row { key: "qspause", label: "Quick Select pauses the game", help: "While the Quick Select ring is open, enemies, shots and the world stand still. Off: the world keeps moving, as in the original.", kind: Kind::Choice(OFF_ON), default: "off", group: Group::Gameplay },
    Row { key: "autogadget", label: "Auto-equip gadgets", help: "Fire at a Versa-Target, a Hydrodisplacer pad or a Trespasser lock to use that gadget; then your weapon comes back. Off: as in the original.", kind: Kind::Choice(OFF_ON), default: "off", group: Group::Gameplay },
    Row {
        key: "intro",
        label: "Skip intro (go straight to the title screen)",
        help: "Starts the game without the opening logos and movie. Off plays them as on the console.",
        kind: Kind::Choice(&[("skip", "On"), ("play", "Off")]),
        default: "play",
        group: Group::Gameplay,
    },
    Row { key: "skipcut", label: "Start skips cutscenes", help: "Pressing Start during a cutscene skips it. Off plays every cutscene to the end (the original rule).", kind: Kind::Choice(ON_OFF), default: "on", group: Group::Gameplay },
    Row { key: "menustyle", label: "Menu style", help: "Modern 2.0 is the game's new look for every menu: the Arsenal Mastery 2016 style with hex weapon plates and gold selection. Modern 1.0 is the plainer look of the menus from version 0.5 on (this launcher is the only place to pick it). Original brings back the game's own pause, title and shop screens and keeps the new options menu for the PC settings. Classic also brings back the original-style option pages.", kind: Kind::Choice(&[("modern", "Modern 2.0"), ("modern1", "Modern 1.0"), ("original", "Original"), ("classic", "Classic")]), default: "modern", group: Group::Gameplay },
    Row { key: "menugrid", label: "Weapon grid", help: "How the Weapons page lays out your weapons in Modern 2.0. Honeycomb is a field of hex plates; Cards is a grid of cut-corner cards. Needs Menu style Modern 2.0.", kind: Kind::Choice(&[("honeycomb", "Honeycomb"), ("cards", "Cards")]), default: "honeycomb", group: Group::Gameplay },
    Row { key: "stickdz", label: "Stick dead zone", help: "How far a stick must move before the game notices it. High (the original) ignores small drifts of a worn stick.", kind: Kind::Choice(&[("retail", "High"), ("small", "Medium"), ("minimal", "Low")]), default: "retail", group: Group::Controls },
    Row { key: "wheelmouse", label: "Quick Select with the mouse", help: "Opens the Quick Select ring with the mouse and picks a weapon by moving the mouse.", kind: Kind::Choice(OFF_ON), default: "off", group: Group::Controls },
    Row { key: "glyphs", label: "Button glyphs", help: "The button pictures in prompts and menus. Letters shows A B X Y; the Switch set swaps the letters like a Switch controller.", kind: Kind::Choice(&[("playstation", "PlayStation"), ("letters", "Letters"), ("switch", "Letters (Switch)")]), default: "playstation", group: Group::Controls },
    Row {
        key: "lang",
        label: "Language",
        help: "Leave it unmarked and the game asks at the title screen, as on the console.",
        kind: Kind::Choice(&[("en", "English"), ("fr", "Français"), ("de", "Deutsch"), ("es", "Español"), ("it", "Italiano")]),
        default: "",
        group: Group::Language,
    },
];

pub fn rows_of(group: Group) -> impl Iterator<Item = &'static Row> {
    ROWS.iter().filter(move |r| r.group == group)
}

pub const CAMERA_LABELS: [&str; 3] = ["Classic", "Static", "Smooth"];
/// The Strafe aiming row's choices in order (`Options::strafe_byte`): (name for the gating table, label).
pub const STRAFE_VALUES: [(&str, &str); 4] = [("raised", "Raised"), ("shoulder", "Shoulder"), ("steady", "Steady"), ("off", "Off")];
/// R&C 2's Strafe aiming choices (the game's menu: `modern_rows_input.rs`): Raised, Shoulder, Off.
pub const STRAFE3_VALUES: [(&str, &str); 3] = [("raised", "Raised"), ("shoulder", "Shoulder"), ("off", "Off")];
/// `Options::strafe_byte` -> index of `STRAFE3_VALUES` (Steady reads as Raised) and back.
pub fn strafe3_index(o: &Options) -> usize {
    match o.strafe_byte() {
        crate::pcopts::STRAFE_SHOULDER => 1,
        crate::pcopts::STRAFE_OFF => 2,
        _ => 0,
    }
}
/// The Culling row's choices: (file value, label).
pub const CULLING_VALUES: [(&str, &str); 2] = [("on", "On"), ("off", "Off")];

/// Index of the current choice (the value the game uses: the one the player set, else the game's default); None = nothing to mark.
/// Culling reads as a game from 0.4.1 on does; the Settings page passes its install's version (`culling_index`).
pub fn current_index(o: &Options, row: &Row) -> Option<usize> {
    match row.kind {
        Kind::Choice(list) => {
            let v = match extra::extra_key(row.key) {
                Some(e) => extra::value(o, e),
                None => super::presets::value_of(o, row.key).unwrap_or(row.default),
            };
            list.iter().position(|(val, _)| *val == v)
        }
        Kind::Camera => Some(o.camera_byte() as usize),
        Kind::Strafe => Some(o.strafe_byte() as usize),
        Kind::Strafe3 => Some(strafe3_index(o)),
        Kind::Percent(_) => None,
        Kind::Culling => Some(culling_index(o, super::presets::CULLING_RESET_VERSION)),
    }
}

/// The player picked choice `idx` of a row: written into the options (the caller stores the file).
pub fn choose(o: &mut Options, row: &Row, idx: usize) {
    match row.kind {
        Kind::Choice(list) => {
            if let Some((v, _)) = list.get(idx) {
                match extra::extra_key(row.key) {
                    Some(e) => extra::write(o, e, v),
                    None => o.set(row.key, Some(v)),
                }
            }
        }
        Kind::Camera => o.set_camera_byte(idx.min(2) as u8),
        Kind::Strafe => o.set_strafe_byte(idx.min(STRAFE_VALUES.len() - 1) as u8),
        Kind::Strafe3 => o.set_strafe_byte([crate::pcopts::STRAFE_RAISED, crate::pcopts::STRAFE_SHOULDER, crate::pcopts::STRAFE_OFF][idx.min(2)]),
        Kind::Percent(_) => {}
        Kind::Culling => choose_culling(o, idx),
    }
}

/// The Culling row on a game at `version`: 0 On, 1 Off (`presets::culling_off`: from 0.4.1 an Off needs the marker line).
pub fn culling_index(o: &Options, version: &str) -> usize {
    super::presets::culling_off(o, version) as usize
}

/// As the game's menu does: Off writes `culling=off` and the marker `culling_off=kept` (a game before 0.4.1 ignores the marker line);
/// On removes both lines, as a preset does (no key = On).
pub fn choose_culling(o: &mut Options, idx: usize) {
    if idx == 1 {
        o.set("culling", Some("off"));
        o.set_extra(super::presets::CULLING_MARKER_KEY, Some("kept"));
    } else {
        o.set("culling", None);
        o.set_extra(super::presets::CULLING_MARKER_KEY, None);
    }
}

/// The percent the player set in a `Kind::Percent` row (`camspeed`, `mousespeed`, `lockon_strength`, `metal_reflect`, `hudscale`);
/// None = the row's default.
pub fn percent(o: &Options, key: &str) -> Option<u32> {
    if key == extra::HUDSCALE {
        return extra::hudscale(o);
    }
    if extra::is_picture(key) {
        return extra::picture(o, key);
    }
    o.get(key).and_then(|v| v.parse().ok())
}

/// Sets a percent row (snapped as the game snaps it); None = back to the default (no key).
pub fn set_percent(o: &mut Options, key: &str, pct: Option<u32>) {
    if key == extra::HUDSCALE {
        return extra::set_hudscale(o, pct);
    }
    if extra::is_picture(key) {
        return extra::set_picture(o, key, pct);
    }
    o.set(key, pct.map(|p| p.to_string()).as_deref());
}

/// Why a row does nothing with the other options as they are now (the in-game menu dims it the same way); None = it applies.
pub fn inactive_note(o: &Options, key: &str) -> Option<&'static str> {
    let ex = |k: &str| extra::extra_key(k).map(|e| extra::value(o, e));
    let val = |k: &str| super::presets::value_of(o, k);
    match key {
        "upscale_q" => (ex("upscaler") == Some("off")).then_some("Applies when the Upscaler is FSR or DLSS."),
        "dlss_preset" => (ex("upscaler") != Some("dlss")).then_some("Applies when the Upscaler is DLSS."),
        "scene_msaa" => (ex("upscaler") == Some("off")).then_some("Applies when the Upscaler is FSR or DLSS (without one the game always uses 4x)."),
        "renderscale" => (ex("upscaler") != Some("off")).then_some("Applies while the Upscaler is Off (FSR and DLSS pick their own size)."),
        "lockon_strength" => (val("lockon") == Some("off")).then_some("Applies while Lock-on circle is Auto or On."),
        "metal_reflect" => (val("metal") != Some("on")).then_some("Applies while Metal is On."),
        "menugrid" => (ex("menustyle") != Some("modern")).then_some("Applies while Menu style is Modern 2.0."),
        "underwater" => (val("water") == Some("classic")).then_some("Applies with Water on Low, Medium or High."),
        "snowdepth" | "snowrefill" | "snowmelt" | "meltrefill" | "craters" | "cratersize" | "cratersettle" | "sandsettle" | "groundwalkers" | "groundpuffs" | "snowrange" | "cratercoll" | "groundbursts" | "burstamount" | "burstcloud" if ex("snow") == Some("off") => Some("Applies while Snow & sand is not Off."),
        "worldshadows" | "worldshadowsize" | "worldshadowrise" | "worldshadowface" | "worldshadowroof" if val("shadows") == Some("off") => Some("Applies while Dynamic shadows is not Off."),
        "worldshadowsize" | "worldshadowrise" | "worldshadowface" | "worldshadowroof" if ex("worldshadows") == Some("off") => Some("Applies while World shadows is not Off."),
        "worldshadowsize" if ex("worldshadows") != Some("objects") => Some("Applies while World shadows is Objects."),
        "worldshadowrise" | "worldshadowface" | "worldshadowroof" if ex("worldshadows") == Some("painted") => Some("Applies while World shadows is Objects or All."),
        "burstamount" | "burstcloud" if ex("groundbursts") == Some("off") => Some("Applies while Blasts throw snow and sand is On."),
        "cratersize" | "cratersettle" | "cratercoll" if ex("craters") == Some("off") => Some("Applies while Craters is On."),
        _ => None,
    }
}

/// True when the row is a graphics effect that only works with Lighting = Enhanced.
pub fn needs_enhanced(row: &Row) -> bool {
    row.group == Group::Enhanced
}

pub fn lighting_enhanced(o: &Options) -> bool {
    o.get("lighting").unwrap_or("classic") == "enhanced"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_value_is_accepted_by_the_options_file() {
        for r in ROWS {
            if let Kind::Choice(list) = r.kind {
                match extra::extra_key(r.key) {
                    // an extra line: the row offers exactly the game's values, in the game's order, each read back as itself
                    Some(e) => {
                        assert_eq!(list.iter().map(|(v, _)| *v).collect::<Vec<_>>(), e.values, "{}", r.key);
                        for (v, _) in list {
                            assert_eq!(extra::read(e, Some(v)), *v, "{} = {v}", r.key);
                        }
                        assert_eq!(r.default, e.default, "default of {}", r.key);
                    }
                    None => {
                        for (v, _) in list {
                            assert!(pcopts::canon(r.key, v).as_deref() == Some(*v), "{} = {v}", r.key);
                        }
                    }
                }
                if !r.default.is_empty() {
                    assert!(list.iter().any(|(v, _)| *v == r.default), "default of {}", r.key);
                }
            }
        }
    }

    /// Every row of the game's own Options menu (rac-rs v0.5 modern_menu/rows_*.rs, by its row id) is a row here, except the ones that are
    /// not kept in pc_options.txt. Add the row here and in ROWS when the game gets a new one.
    #[test]
    fn every_in_game_options_row_is_here() {
        // (in-game row id, launcher key): the ids that name their key differently
        let renamed = [("refill", "buyall"), ("displaymode", "display"), ("rscale", "renderscale"), ("wheel", "wheelmouse")];
        let in_game = [
            "camera", "camspeed", "mousespeed", "strafe", "lockon", "lockon_strength", "refill", "menustyle", "displaymode", "aspect", "rscale", "fps", "smoothing", "hud", "hudpos", "hudscale", "particles",
            "metal", "metal_reflect", "fire", "smoke", "fur", "furstyle", "supporters", "wrenchthrow", "qspause", "autogadget", "lighting", "ao", "shadows", "gi", "sunrays", "draw", "culling", "vegetation",
            "water", "waves", "underwater", "fog", "clouds", "renderer", "stickdz", "wheel", "glyphs", "intro", "skipcut", "upscaler", "upscale_q",
            "snow", "surfdetail", "weaponfx",
        ];
        // the Preset row is the Settings page's preset selector; Left / Right and Up / Down live in the game's memory card
        let elsewhere = ["preset", "leftright", "updown"];
        for id in in_game {
            let key = renamed.iter().find(|(i, _)| *i == id).map_or(id, |(_, k)| k);
            assert!(ROWS.iter().any(|r| r.key == key), "the game's {id} row has no launcher row");
        }
        assert!(elsewhere.iter().all(|id| !in_game.contains(id)));
        // rac-rs v0.5.1 took rows out of its menu (user 2026-11-08, "too many options"): Waves (the Water row sets it), Underwater look
        // and the MSAA mode and DLSS preset (both new in 0.5.1, never in-game rows) are kept in pc_options.txt and set only here
        // (user 2026-11-08: the game has the basic options, the launcher is the config with more control)
        for key in ["waves", "underwater", "dlss_preset", "scene_msaa"] {
            assert!(ROWS.iter().any(|r| r.key == key), "launcher-only key {key} has no row");
        }
    }

    /// A row the 0.2.x games do not read must name its first game version (the page greys it for older installs).
    #[test]
    fn every_newer_row_is_in_the_gating_table() {
        let known_by_0_2 = ["lang", "camera", "strafe", "buyall", "lighting", "ao", "shadows", "display", "water", "particles", "sunrays"];
        for r in ROWS {
            if !known_by_0_2.contains(&r.key) {
                assert!(crate::gating::first_version(r.key).is_some(), "{} has no first version", r.key);
            }
        }
        assert!(!crate::gating::available("0.4.3", "upscaler") && crate::gating::available("0.5.0", "upscaler"));
        assert!(!crate::gating::available("0.4.0", "hudscale") && crate::gating::available("0.4.1", "hudscale"));
        assert!(!crate::gating::value_available("0.4.3", "strafe", "steady") && crate::gating::value_available("0.4.3", "strafe", "shoulder"));
    }

    fn row(key: &str) -> &'static Row {
        ROWS.iter().find(|r| r.key == key).unwrap()
    }

    #[test]
    fn defaults_are_marked_and_choices_write_through() {
        let mut o = Options::new();
        let water = row("water");
        assert_eq!(current_index(&o, water), Some(3));
        choose(&mut o, water, 1);
        assert_eq!(o.get("water"), Some("low"));
        let cam = row("camera");
        assert_eq!(current_index(&o, cam), Some(2));
        choose(&mut o, cam, 1);
        assert_eq!((o.get("camera"), o.get("camfeel")), (Some("modern"), Some("static")));
        assert_eq!(o.camera_byte(), 1);
        choose(&mut o, cam, 0);
        assert_eq!(o.camera_byte(), 0);
        let strafe = row("strafe");
        assert_eq!(current_index(&o, strafe), Some(0), "default = Raised");
        choose(&mut o, strafe, 1);
        assert_eq!((o.get("strafe"), o.extra("aimcam"), current_index(&o, strafe)), (Some("on"), Some("shoulder"), Some(1)));
        choose(&mut o, strafe, 2);
        assert_eq!((o.get("strafe"), o.extra("aimcam"), current_index(&o, strafe)), (Some("on"), Some("steady"), Some(2)));
        choose(&mut o, strafe, 3);
        assert_eq!((o.get("strafe"), current_index(&o, strafe)), (Some("off"), Some(3)));
        choose(&mut o, strafe, 0);
        assert_eq!((o.get("strafe"), o.extra("aimcam"), current_index(&o, strafe)), (Some("on"), None, Some(0)));
        let lang = row("lang");
        assert_eq!(current_index(&o, lang), None);
        choose(&mut o, lang, 2);
        assert_eq!(o.get("lang"), Some("de"));
        set_percent(&mut o, "camspeed", Some(73));
        assert_eq!(percent(&o, "camspeed"), Some(70));
        set_percent(&mut o, "mousespeed", Some(140));
        assert_eq!((percent(&o, "camspeed"), percent(&o, "mousespeed")), (Some(70), Some(140)), "two keys");
        set_percent(&mut o, "camspeed", None);
        assert_eq!(percent(&o, "camspeed"), None);
        assert_eq!(o.get("mousespeed"), Some("140"));
    }

    /// The rows kept as extra lines show what the game reads and write what the game writes (no line for the values it never writes).
    #[test]
    fn extra_line_rows_read_and_write_like_the_game() {
        let mut o = Options::parse("version=1\naspect=21x9\nfps=75\nupscaler=fsr1\nkeys=r2:Period\n");
        assert_eq!([current_index(&o, row("aspect")), current_index(&o, row("fps")), current_index(&o, row("upscaler"))], [Some(4), Some(2), Some(1)]);
        assert_eq!([current_index(&o, row("renderscale")), current_index(&o, row("glyphs")), current_index(&o, row("underwater"))], [Some(2), Some(0), Some(0)], "no line = the game's default");
        choose(&mut o, row("glyphs"), 1);
        choose(&mut o, row("stickdz"), 2);
        choose(&mut o, row("wheelmouse"), 1);
        choose(&mut o, row("upscaler"), 2);
        choose(&mut o, row("upscale_q"), 3);
        choose(&mut o, row("supporters"), 1);
        assert_eq!(o.to_text(), "version=1\naspect=21x9\nfps=75\nupscaler=dlss\nkeys=r2:Period\nglyphs=letters\nstickdz=minimal\nwheelmouse=on\nupscale_q=performance\nsupporters=on\n");
        choose(&mut o, row("glyphs"), 0);
        choose(&mut o, row("wheelmouse"), 0);
        choose(&mut o, row("fps"), 0);
        choose(&mut o, row("aspect"), 0);
        assert_eq!(o.to_text(), "version=1\naspect=auto\nupscaler=dlss\nkeys=r2:Period\nstickdz=minimal\nupscale_q=performance\nsupporters=on\n");
        // the 0.5.0 percent rows and HUD scale
        set_percent(&mut o, "lockon_strength", Some(44));
        set_percent(&mut o, "metal_reflect", Some(63));
        set_percent(&mut o, "hudscale", Some(122));
        assert_eq!([percent(&o, "lockon_strength"), percent(&o, "metal_reflect"), percent(&o, "hudscale")], [Some(40), Some(65), Some(120)]);
        set_percent(&mut o, "hudscale", None);
        set_percent(&mut o, "lockon_strength", None);
        assert_eq!([percent(&o, "lockon_strength"), percent(&o, "hudscale")], [None, None]);
        o.reset_all();
        assert_eq!(o.to_text(), "version=1\nkeys=r2:Period\n", "Reset to defaults clears every row, the controls stay");
    }

    #[test]
    fn culling_row_writes_the_marker_like_the_game_menu() {
        let mut o = Options::parse("version=1\nculling=off\n");
        assert_eq!((culling_index(&o, "0.4.0"), culling_index(&o, "0.5.0")), (1, 0), "a v0.4.0 leftover Off reads On from 0.4.1");
        choose_culling(&mut o, 1);
        assert_eq!(o.to_text(), "version=1\nculling=off\nculling_off=kept\n");
        assert_eq!((culling_index(&o, "0.4.0"), culling_index(&o, "0.5.0")), (1, 1));
        assert!(!super::super::presets::matches(&o, "0.5.0", super::super::presets::Preset::High), "Culling Off is Custom");
        choose_culling(&mut o, 0);
        assert_eq!(o.to_text(), "version=1\n");
    }

    #[test]
    fn rows_that_other_rows_switch_off_say_why() {
        let o = Options::new();
        assert!(inactive_note(&o, "upscale_q").is_some() && inactive_note(&o, "renderscale").is_none(), "Upscaler Off: quality has no use");
        assert!(inactive_note(&o, "metal_reflect").is_some(), "Metal is Off by default");
        assert!(inactive_note(&o, "lockon_strength").is_none() && inactive_note(&o, "underwater").is_none());
        let o = Options::parse("upscaler=dlss\nmetal=on\nlockon=off\nwater=classic\n");
        assert!(inactive_note(&o, "upscale_q").is_none() && inactive_note(&o, "renderscale").is_some());
        assert!(inactive_note(&o, "metal_reflect").is_none() && inactive_note(&o, "lockon_strength").is_some() && inactive_note(&o, "underwater").is_some());
        // the DLSS preset does something only with the Upscaler on DLSS (also an old `fsr1` line reads FSR)
        assert!(inactive_note(&o, "dlss_preset").is_none() && inactive_note(&o, "scene_msaa").is_none());
        assert!(inactive_note(&Options::parse("upscaler=fsr\n"), "scene_msaa").is_none());
        assert!(inactive_note(&Options::new(), "scene_msaa").is_some(), "no upscaler: always 4x");
        for up in ["", "upscaler=off\n", "upscaler=fsr\n", "upscaler=fsr1\n", "upscaler=xess\n"] {
            assert!(inactive_note(&Options::parse(up), "dlss_preset").is_some(), "{up:?}");
        }
    }

    /// The DLSS preset row: Auto marked when there is no line, a letter writes `dlss_preset=<letter>`, Auto removes the line.
    #[test]
    fn dlss_preset_row_writes_the_game_key() {
        let r = row("dlss_preset");
        assert_eq!(r.group, Group::Display);
        let mut o = Options::parse("version=1\nupscaler=dlss\n");
        assert_eq!(current_index(&o, r), Some(0), "no line = Auto");
        for (i, letter) in [(1, "m"), (2, "l"), (3, "k"), (4, "j")] {
            choose(&mut o, r, i);
            assert_eq!((o.extra("dlss_preset"), current_index(&o, r)), (Some(letter), Some(i)));
        }
        choose(&mut o, r, 0);
        assert_eq!(o.to_text(), "version=1\nupscaler=dlss\n");
        assert_eq!(current_index(&Options::parse("dlss_preset=Q\n"), r), Some(0), "an unknown letter = Auto, as the game reads it");
    }
}
