//! The games table (one entry per game the launcher knows) and the install state of a game folder.
//! R&C 1 and R&C 2 (v0.1) are playable, each in its own install folder; R&C 3 is present but hidden (not announced).
use std::path::{Path, PathBuf};

/// A supported disc image (one version per region), values as in setup.ps1 `$Discs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscDef {
    pub serial: &'static str,
    pub region: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha1: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct GameDef {
    pub id: &'static str,
    pub title: &'static str,
    pub short: &'static str,
    pub discs: &'static [DiscDef],
    /// Relative to the install root.
    pub exe: &'static str,
    pub options: &'static str,
    pub mods: &'static str,
    pub visible: bool,
    /// false = "Coming soon" (nothing to install yet).
    pub supported: bool,
    pub tagline: &'static str,
    /// The GitHub repo whose releases hold the game zip ("" = none).
    pub repo: (&'static str, &'static str),
    /// The zip is `<zip_prefix>-<VER>.zip` with the top folder `<zip_prefix>-<VER>/`.
    pub zip_prefix: &'static str,
    /// The oldest version of this game the launcher installs (R&C 1 has its own, per system, in `game_dl`).
    pub min_version: &'static str,
}

/// Each disc table is ordered by the game version that added the disc (`disc_since`), so the discs an older install knows are a prefix.
/// R&C 1: PAL v1.00 and USA v1.00 (every version), Japan v1.02 (since `RAC1_JP_SINCE`).
pub const RAC1_DISCS: [DiscDef; 3] = [
    DiscDef { serial: "SCES-50916", region: "PAL / Europe", name: "PAL / Europe v1.00 (SCES-50916)", size: 4_213_997_568, sha1: "B0DFBD8EAC0D84F173B6FC25D8A02A5FF22C652F" },
    DiscDef { serial: "SCUS-97199", region: "USA", name: "USA v1.00 (SCUS-97199)", size: 4_214_095_872, sha1: "AEE9275384F739C9B24CD5DE6F7E200292DB7B01" },
    DiscDef { serial: "SCPS-15037", region: "Japan", name: "Japan v1.02 (SCPS-15037)", size: 1_807_187_968, sha1: "70485D9E9617CFB9C21F999C176F45144AA97289" },
];

/// R&C 2: PAL v1.00 (since v0.1), USA v2.00 "Going Commando" (since v0.2.0; the only USA version known) and Japan v1.00
/// "Gagaga! Ginga no Commando-ssu" (since `RAC2_JP_SINCE`).
pub const RAC2_DISCS: [DiscDef; 3] = [
    DiscDef { serial: "SCES-51607", region: "PAL / Europe", name: "PAL / Europe v1.00 (SCES-51607)", size: 3_548_545_024, sha1: "5A64211823E62FAF33C0E86F1AD4DF962A028ED0" },
    DiscDef { serial: "SCUS-97268", region: "USA", name: "USA v2.00 (SCUS-97268)", size: 3_824_615_424, sha1: "EEBA0FFF2118B14CBF838E6638EF7AF3E72C0C31" },
    DiscDef { serial: "SCPS-15056", region: "Japan", name: "Japan v1.00 (SCPS-15056)", size: 3_683_680_256, sha1: "84608B7EE5F6AB57EF0598984CEE674487F4AC7E" },
];

pub const GAMES: &[GameDef] = &[
    GameDef {
        id: "rac1",
        title: "Ratchet & Clank",
        short: "R&C 1",
        discs: &RAC1_DISCS,
        exe: "build/release/rac-rs.exe",
        options: "player/pc_options.txt",
        mods: "mods",
        visible: true,
        supported: true,
        tagline: "The 2002 original, running the retail game code from your own disc.",
        repo: crate::releases::GAME_REPO,
        zip_prefix: "rac-rs",
        min_version: crate::game_dl::MIN_INSTALLABLE,
    },
    GameDef {
        id: "rac2",
        title: "Ratchet & Clank 2",
        short: "R&C 2",
        discs: &RAC2_DISCS,
        exe: "build/release/rac2-play.exe",
        options: "player/pc_options.txt",
        mods: "mods",
        visible: true,
        supported: true,
        tagline: "The 2003 sequel, running the retail game code from your own disc.",
        repo: crate::releases::RAC2_REPO,
        zip_prefix: "rac-rs2",
        min_version: "0.1.0",
    },
    GameDef {
        id: "rac3",
        title: "Ratchet & Clank 3",
        short: "R&C 3",
        discs: &[],
        exe: "rac3/build/release/rac-rs-3.exe",
        options: "rac3/player/pc_options.txt",
        mods: "rac3/mods",
        visible: false,
        supported: false,
        tagline: "",
        repo: ("", ""),
        zip_prefix: "rac-rs3",
        min_version: "0.1.0",
    },
];

/// The first R&C 2 game version that runs the USA disc (an older install's setup refuses it).
pub const RAC2_USA_SINCE: &str = "0.2.0";

/// The first R&C 1 game version that runs the Japanese disc SCPS-15037 (an older install's setup refuses it).
pub const RAC1_JP_SINCE: &str = "0.7.0";

/// The first R&C 2 game version that runs the Japanese disc SCPS-15056 (an older install's setup refuses it).
pub const RAC2_JP_SINCE: &str = "0.4.0";

/// The first version of game `id` whose setup accepts the disc `serial`; "" = every version.
pub fn disc_since(id: &str, serial: &str) -> &'static str {
    match (id, serial) {
        ("rac2", "SCUS-97268") => RAC2_USA_SINCE,
        ("rac1", "SCPS-15037") => RAC1_JP_SINCE,
        ("rac2", "SCPS-15056") => RAC2_JP_SINCE,
        _ => "",
    }
}

pub fn edition(g: &'static GameDef, ja: bool) -> &'static GameDef {
    static JP: [GameDef; 2] = [
        GameDef { repo: ("AsobiCodes", "rac-rs-jp"), min_version: RAC1_JP_SINCE, ..GAMES[0] },
        GameDef { repo: ("AsobiCodes", "rac-rs2-jp"), min_version: RAC2_JP_SINCE, ..GAMES[1] },
    ];
    if ja { JP.iter().find(|j| j.id == g.id).unwrap_or(g) } else { g }
}

impl GameDef {
    /// This game as an INSTALL of game version `version` can use it: the discs its setup knows (an R&C 2 install older than 0.2.0:
    /// PAL only; an install older than the Japanese release: no Japan row). Unknown versions ("") are returned unchanged.
    pub fn for_version(&self, version: &str) -> GameDef {
        if version.is_empty() {
            return *self;
        }
        let all: &'static [DiscDef] = self.discs;
        // the table is ordered by `disc_since`, so the known discs are a prefix (test `disc_tables_are_ordered_by_since`)
        let n = all
            .iter()
            .take_while(|d| {
                let s = disc_since(self.id, d.serial);
                s.is_empty() || crate::update::compare_version(version, s) != std::cmp::Ordering::Less
            })
            .count();
        GameDef { discs: &all[..n], ..*self }
    }

    pub fn disc_by_size(&self, len: u64) -> Option<&'static DiscDef> {
        self.discs.iter().find(|d| d.size == len)
    }

    /// The serials of this game's releases whose PCSX2 texture-pack folders the Mods page looks for (`textures\<serial>`): the
    /// supported discs plus the other regions' (packs are named by texture content, so another region's pack matches most world textures).
    pub fn pack_serials(&self) -> &'static [&'static str] {
        match self.id {
            "rac1" => &["SCES-50916", "SCUS-97199", "SCPS-15037", "SCAJ-20001", "SCPS-19211", "SCPS-19310", "SCPS-19316"],
            "rac2" => &["SCES-51607", "SCUS-97268", "SCPS-15056", "SCAJ-20052", "SCPS-19302", "SCPS-19317", "SCUS-97513"],
            _ => &[],
        }
    }

    pub fn disc_by_serial(&self, serial: &str) -> Option<&'static DiscDef> {
        self.discs.iter().find(|d| d.serial.eq_ignore_ascii_case(serial))
    }

    /// The game exe: `.exe` on Windows, without the extension elsewhere.
    pub fn exe_path(&self, root: &Path) -> PathBuf {
        root.join(native(&exe_name_for(cfg!(windows), self.exe)))
    }

    pub fn options_path(&self, root: &Path) -> PathBuf {
        root.join(native(self.options))
    }

    pub fn mods_dir(&self, root: &Path) -> PathBuf {
        root.join(self.mods_rel())
    }

    /// The mods folder relative to the install, with this system's separators.
    pub fn mods_rel(&self) -> PathBuf {
        native(self.mods)
    }
}

/// A table path written with `/` as a path with this system's separators.
fn native(s: &str) -> PathBuf {
    s.split('/').collect()
}

/// The table's exe name for a system: Windows keeps `.exe`, other systems drop it.
pub fn exe_name_for(windows: bool, exe: &str) -> String {
    if windows {
        exe.to_string()
    } else {
        exe.strip_suffix(".exe").unwrap_or(exe).to_string()
    }
}

/// The script that starts the game from the install root (the "installed" test looks for it): `Play.cmd` / `play.sh`.
pub const PLAY_SCRIPT: &str = if cfg!(windows) { "Play.cmd" } else { "play.sh" };

pub fn visible_games() -> impl Iterator<Item = &'static GameDef> {
    GAMES.iter().filter(|g| g.visible)
}

pub fn game_by_id(id: &str) -> Option<&'static GameDef> {
    GAMES.iter().find(|g| g.id == id)
}

/// The game whose release (or texture-pack folder, `pack_serials`) carries this PS2 serial; None = a serial of no game we know.
pub fn game_of_serial(serial: &str) -> Option<&'static GameDef> {
    GAMES.iter().find(|g| g.pack_serials().iter().any(|s| s.eq_ignore_ascii_case(serial)) || g.disc_by_serial(serial).is_some())
}

/// The name of a game id for a text shown to a player ("Ratchet & Clank 2"); the id itself when unknown.
pub fn game_label(id: &str) -> String {
    game_by_id(id).map(|g| g.title.to_string()).unwrap_or_else(|| id.to_string())
}

/// What the install root holds for one game (a snapshot; `detect` reads the disk).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstallInfo {
    pub installed: bool,
    pub local_version: String,
    /// The version the game exe was built from (generated\built_version.txt; "0.1.0" when installed before versions existed; "" = not built).
    pub built_version: String,
    /// The disc image path setup wrote into generated\play.cfg (Play.cmd as a fallback).
    pub iso: Option<PathBuf>,
    pub iso_exists: bool,
    pub disc: Option<&'static DiscDef>,
    /// The folder holds a VERSION file (read with the rest, so the draw loop never touches the disk for it).
    pub has_version: bool,
}

impl InstallInfo {
    /// "Finish the update": the files are newer than the build.
    pub fn finish_pending(&self) -> bool {
        self.installed && !self.built_version.is_empty() && self.built_version != self.local_version
    }
}

fn read_trim(p: &Path) -> Option<String> {
    std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).trim().trim_start_matches('\u{feff}').to_string())
}

pub fn is_version(s: &str) -> bool {
    let p: Vec<&str> = s.split('.').collect();
    p.len() == 3 && p.iter().all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
}

/// VERSION of the install (missing = 0.1.0, the first public release).
pub fn local_version(root: &Path) -> String {
    read_trim(&root.join("VERSION")).filter(|v| is_version(v)).unwrap_or_else(|| "0.1.0".to_string())
}

/// Setup's own test (Test-Installed): the game exe, the play script (Play.cmd / play.sh) and generated\play.cfg exist.
pub fn is_installed(root: &Path, game: &GameDef) -> bool {
    game.exe_path(root).is_file() && root.join(PLAY_SCRIPT).is_file() && root.join("generated").join("play.cfg").is_file()
}

/// Get-InstalledIso: `iso=` of generated\play.cfg, else `set "ORACLE_ISO=..."` of Play.cmd. A relative path (setup.sh writes `rom/x.iso`
/// for a disc inside the game folder) belongs to the install root, never to the launcher's working directory.
pub fn installed_iso(root: &Path) -> Option<PathBuf> {
    let from_root = |v: &str| {
        let p = PathBuf::from(v);
        if v.is_empty() {
            p
        } else if p.is_relative() {
            root.join(p)
        } else {
            p
        }
    };
    if let Some(t) = read_trim(&root.join("generated").join("play.cfg")) {
        for l in t.lines() {
            if let Some(v) = l.strip_prefix("iso=") {
                return Some(from_root(v.trim()));
            }
        }
    }
    let t = read_trim(&root.join("Play.cmd"))?;
    for l in t.lines() {
        if let Some(v) = l.trim().strip_prefix("set \"ORACLE_ISO=") {
            return Some(from_root(v.trim_end_matches('"')));
        }
    }
    None
}

/// Linux: the folder's setup.sh must speak the launcher's protocol (`--apply-update`, `--pinned-toolchain`: setup.sh of 0.4.1 and newer).
/// An older tree would treat the switches as a disc path and fail, or ignore `--apply-update`, rebuild the old version and report success.
/// None = fine (also on Windows, and when there is no setup.sh at all: the engine says so).
pub fn contract_problem(windows: bool, root: &Path) -> Option<String> {
    if windows {
        return None;
    }
    let t = std::fs::read(root.join(crate::library::SETUP_SCRIPT)).ok()?;
    let t = String::from_utf8_lossy(&t);
    (!(t.contains("--apply-update") && t.contains("--pinned-toolchain"))).then(|| {
        format!(
            "This copy of the game is from before the Linux setup that the launcher needs (RAC-RS {} or newer), so the launcher cannot install, update or repair it.\n\nInstall the newest version in a new folder instead (Library > make a new install > Download the game).",
            crate::game_dl::MIN_INSTALLABLE_LINUX
        )
    })
}

pub fn detect(root: &Path, game: &GameDef) -> InstallInfo {
    let installed = is_installed(root, game);
    let built = read_trim(&root.join("generated").join("built_version.txt"))
        .filter(|v| is_version(v))
        .unwrap_or_else(|| if installed { "0.1.0".to_string() } else { String::new() });
    let iso = installed_iso(root);
    let meta = iso.as_ref().and_then(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file());
    InstallInfo {
        installed,
        local_version: local_version(root),
        has_version: root.join("VERSION").is_file(),
        built_version: built,
        iso_exists: meta.is_some(),
        disc: meta.and_then(|m| game.disc_by_size(m.len())),
        iso,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("racl_games_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn table_has_r1_r2_visible_and_r3_hidden() {
        let v: Vec<_> = visible_games().map(|g| g.id).collect();
        assert_eq!(v, vec!["rac1", "rac2"]);
        assert!(game_by_id("rac3").is_some());
        assert!(game_by_id("rac2").unwrap().supported && !game_by_id("rac3").unwrap().supported);
        let d = game_by_id("rac2").unwrap().disc_by_size(3_548_545_024).unwrap();
        assert_eq!((d.serial, d.sha1.len()), ("SCES-51607", 40));
        assert_eq!(RAC1_DISCS[0].sha1.len(), 40);
        assert_eq!(game_by_id("rac1").unwrap().disc_by_size(4_214_095_872).unwrap().serial, "SCUS-97199");
    }

    #[test]
    fn japanese_discs_are_known_by_size_and_serial() {
        let (r1, r2) = (game_by_id("rac1").unwrap(), game_by_id("rac2").unwrap());
        let d = r1.disc_by_size(1_807_187_968).unwrap();
        assert_eq!((d.serial, d.region, d.name, d.sha1.len()), ("SCPS-15037", "Japan", "Japan v1.02 (SCPS-15037)", 40));
        let d = r2.disc_by_size(3_683_680_256).unwrap();
        assert_eq!((d.serial, d.region, d.name, d.sha1.len()), ("SCPS-15056", "Japan", "Japan v1.00 (SCPS-15056)", 40));
        assert_eq!(r1.disc_by_serial("scps-15037").unwrap().size, 1_807_187_968);
        assert!(r2.disc_by_size(1_807_187_968).is_none() && r1.disc_by_size(3_683_680_256).is_none(), "each game takes only its own JP disc");
        assert_eq!(game_of_serial("SCPS-15037").unwrap().id, "rac1");
        assert_eq!(game_of_serial("SCPS-15056").unwrap().id, "rac2");
        // every size and SHA-1 differs from every other disc of both games (size picks the disc)
        let all: Vec<&DiscDef> = RAC1_DISCS.iter().chain(RAC2_DISCS.iter()).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(a.sha1.len() == 40 && a.sha1.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_lowercase()), "{}", a.serial);
            for b in &all[i + 1..] {
                assert!(a.size != b.size && a.sha1 != b.sha1, "{} / {}", a.serial, b.serial);
            }
        }
    }

    #[test]
    fn disc_tables_are_ordered_by_since() {
        for g in GAMES {
            let since: Vec<&str> = g.discs.iter().map(|d| disc_since(g.id, d.serial)).collect();
            for w in since.windows(2) {
                let older = w[0].is_empty() || (!w[1].is_empty() && crate::update::compare_version(w[0], w[1]) != std::cmp::Ordering::Greater);
                assert!(older, "{}: {:?}", g.id, since);
            }
        }
    }

    #[test]
    fn an_install_knows_the_discs_of_its_version() {
        let (r1, r2) = (game_by_id("rac1").unwrap(), game_by_id("rac2").unwrap());
        let serials = |g: GameDef| g.discs.iter().map(|d| d.serial).collect::<Vec<_>>();
        assert_eq!(serials(r1.for_version("0.6.0")), ["SCES-50916", "SCUS-97199"]);
        assert_eq!(serials(r1.for_version(RAC1_JP_SINCE)), ["SCES-50916", "SCUS-97199", "SCPS-15037"]);
        assert_eq!(serials(r1.for_version("")), ["SCES-50916", "SCUS-97199", "SCPS-15037"], "unknown version: all");
        assert_eq!(serials(r2.for_version("0.1.1")), ["SCES-51607"]);
        assert_eq!(serials(r2.for_version("0.3.0")), ["SCES-51607", "SCUS-97268"]);
        assert_eq!(serials(r2.for_version(RAC2_JP_SINCE)), ["SCES-51607", "SCUS-97268", "SCPS-15056"]);
        assert_eq!(serials(r2.for_version("9.0.0")), ["SCES-51607", "SCUS-97268", "SCPS-15056"]);
        assert_eq!(disc_since("rac1", "SCUS-97199"), "");
    }

    #[test]
    fn nothing_installed_in_an_empty_folder() {
        let d = scratch("empty");
        let i = detect(&d, game_by_id("rac1").unwrap());
        assert!(!i.installed && !i.finish_pending());
        assert_eq!(i.local_version, "0.1.0");
        assert_eq!(i.built_version, "");
    }

    #[test]
    fn installed_install_with_play_cfg_and_versions() {
        let d = scratch("inst");
        let g = game_by_id("rac1").unwrap();
        std::fs::create_dir_all(d.join("build/release")).unwrap();
        std::fs::create_dir_all(d.join("generated")).unwrap();
        std::fs::write(d.join("build/release").join(exe_name_for(cfg!(windows), "rac-rs.exe")), b"x").unwrap();
        std::fs::write(d.join(PLAY_SCRIPT), b"x").unwrap();
        let abs_iso = if cfg!(windows) { "C:\\games\\rc.iso" } else { "/games/rc.iso" };
        std::fs::write(d.join("generated/play.cfg"), format!("iso={abs_iso}\n")).unwrap();
        std::fs::write(d.join("VERSION"), "0.4.0\n").unwrap();
        let i = detect(&d, g);
        assert!(i.installed);
        assert_eq!(i.built_version, "0.1.0", "no built_version.txt: built before versions existed");
        assert!(i.finish_pending());
        assert_eq!(i.iso.as_deref(), Some(Path::new(abs_iso)));
        assert!(!i.iso_exists);
        std::fs::write(d.join("generated/built_version.txt"), "0.4.0\n").unwrap();
        assert!(!detect(&d, g).finish_pending());
    }

    #[test]
    fn iso_falls_back_to_play_cmd() {
        let d = scratch("playcmd");
        let abs_iso = if cfg!(windows) { "D:\\x y\\rc.iso" } else { "/x y/rc.iso" };
        std::fs::write(d.join("Play.cmd"), format!("@echo off\r\nset \"ORACLE_ISO={abs_iso}\"\r\n")).unwrap();
        assert_eq!(installed_iso(&d).as_deref(), Some(Path::new(abs_iso)));
    }

    #[test]
    fn linux_setup_scripts_must_speak_the_launchers_protocol() {
        let d = scratch("contract");
        // no setup.sh: not this check's business (the engine reports a missing script)
        assert_eq!(contract_problem(false, &d), None);
        std::fs::write(d.join(crate::library::SETUP_SCRIPT), "#!/bin/sh\n# old: setup.sh --iso X\n").unwrap();
        let m = contract_problem(false, &d).unwrap();
        assert!(m.contains("0.4.1") && m.contains("new folder"), "{m}");
        assert_eq!(contract_problem(true, &d), None, "Windows is never asked");
        std::fs::write(d.join(crate::library::SETUP_SCRIPT), "case $1 in --apply-update) ;; --pinned-toolchain) ;; esac\n").unwrap();
        assert_eq!(contract_problem(false, &d), None);
    }

    #[test]
    fn a_relative_iso_belongs_to_the_install_root() {
        // setup.sh writes `iso=rom/x.iso` for a disc inside the game folder (review B2): the launcher's own working directory never counts
        let d = scratch("reliso");
        let g = game_by_id("rac1").unwrap();
        std::fs::create_dir_all(d.join("build/release")).unwrap();
        std::fs::create_dir_all(d.join("generated")).unwrap();
        std::fs::create_dir_all(d.join("rom")).unwrap();
        std::fs::write(g.exe_path(&d), b"x").unwrap();
        std::fs::write(d.join(PLAY_SCRIPT), b"x").unwrap();
        std::fs::write(d.join("rom").join("x.iso"), b"disc").unwrap();
        std::fs::write(d.join("generated/play.cfg"), "iso=rom/x.iso\n").unwrap();
        assert_eq!(installed_iso(&d), Some(d.join("rom/x.iso")));
        let i = detect(&d, g);
        assert!(i.iso_exists, "the disc inside the folder is found: {:?}", i.iso);
        assert_eq!(i.iso, Some(d.join("rom/x.iso")));
        // an absolute path stays as it is
        let abs = d.join("elsewhere.iso");
        std::fs::write(d.join("generated/play.cfg"), format!("iso={}\n", abs.display())).unwrap();
        assert_eq!(installed_iso(&d), Some(abs));
        // an empty value stays empty (nothing to find)
        std::fs::write(d.join("generated/play.cfg"), "iso=\n").unwrap();
        assert_eq!(installed_iso(&d), Some(PathBuf::new()));
    }

    #[test]
    fn paths_use_this_systems_separators_and_exe_name() {
        let g = game_by_id("rac1").unwrap();
        let r = Path::new("root");
        let exe = g.exe_path(r);
        assert_eq!(exe, r.join("build").join("release").join(if cfg!(windows) { "rac-rs.exe" } else { "rac-rs" }));
        assert_eq!(g.options_path(r), r.join("player").join("pc_options.txt"));
        assert_eq!(g.mods_dir(r), r.join("mods"));
        let g2 = game_by_id("rac2").unwrap();
        // R&C 2 is its own install folder, laid out like R&C 1's, with its own exe
        assert_eq!(g2.exe_path(r), r.join("build").join("release").join(if cfg!(windows) { "rac2-play.exe" } else { "rac2-play" }));
        assert_eq!(g2.options_path(r), r.join("player").join("pc_options.txt"));
        assert_eq!(g2.mods_dir(r), r.join("mods"));
        // the table never holds a backslash
        for g in GAMES {
            assert!(!g.exe.contains('\\') && !g.options.contains('\\') && !g.mods.contains('\\'), "{}", g.id);
        }
        assert_eq!(exe_name_for(true, "build/release/rac2-play.exe"), "build/release/rac2-play.exe");
        assert_eq!(exe_name_for(false, "build/release/rac2-play.exe"), "build/release/rac2-play");
    }

    #[test]
    fn installed_needs_the_play_script_of_this_system() {
        let d = scratch("playscript");
        let g = game_by_id("rac1").unwrap();
        std::fs::create_dir_all(d.join("build/release")).unwrap();
        std::fs::create_dir_all(d.join("generated")).unwrap();
        std::fs::write(g.exe_path(&d), b"x").unwrap();
        std::fs::write(d.join("generated/play.cfg"), "iso=x\n").unwrap();
        // the other system's script does not count
        std::fs::write(d.join(if cfg!(windows) { "play.sh" } else { "Play.cmd" }), b"x").unwrap();
        assert!(!is_installed(&d, g));
        std::fs::write(d.join(PLAY_SCRIPT), b"x").unwrap();
        assert!(is_installed(&d, g));
    }

    #[test]
    fn an_rac2_folder_is_installed_by_its_own_exe() {
        let d = scratch("rac2inst");
        let (g1, g2) = (game_by_id("rac1").unwrap(), game_by_id("rac2").unwrap());
        std::fs::create_dir_all(d.join("build/release")).unwrap();
        std::fs::create_dir_all(d.join("generated")).unwrap();
        std::fs::write(g2.exe_path(&d), b"x").unwrap();
        std::fs::write(d.join(PLAY_SCRIPT), b"x").unwrap();
        std::fs::write(d.join("generated/play.cfg"), "iso=x
").unwrap();
        assert!(is_installed(&d, g2) && !is_installed(&d, g1), "each game finds only its own exe");
        std::fs::write(d.join("VERSION"), "0.1.0
").unwrap();
        std::fs::write(d.join(crate::library::SETUP_SCRIPT), b"x").unwrap();
        assert_eq!(crate::library::check_folder(&d).unwrap().game, "rac2");
    }

    #[test]
    fn version_shape() {
        assert!(is_version("0.3.1") && !is_version("0.3") && !is_version("v0.3.1") && !is_version("1..2"));
    }
}
