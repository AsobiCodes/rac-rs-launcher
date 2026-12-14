//! Starting the game (Start-Game / Get-GamePsi of setup.ps1): the game exe with no arguments, working folder = the install root,
//! RAC_NO_UPDATE_CHECK=1 (the launcher does the update check), and the save-card safety copies of Play.cmd.
use crate::games::{installed_iso, GameDef};
use crate::platform;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

/// card.bin -> card.start1.bin -> card.start2.bin (the newest two starts), as Play.cmd does. Errors are ignored.
pub fn safety_copies(player: &Path) {
    let (c0, c1, c2) = (player.join("card.bin"), player.join("card.start1.bin"), player.join("card.start2.bin"));
    if c1.is_file() {
        let _ = std::fs::copy(&c1, &c2);
    }
    if c0.is_file() {
        let _ = std::fs::copy(&c0, &c1);
    }
}

/// The messages of Get-GamePsi when the game cannot start.
pub fn check_ready(root: &Path, game: &GameDef) -> Result<(), String> {
    if !game.exe_path(root).is_file() {
        return Err("The game is not built yet. Install it first.".to_string());
    }
    let Some(iso) = installed_iso(root) else {
        return Err("The setup information was not found. Use Repair / rebuild in the game's Advanced settings.".to_string());
    };
    if !iso.is_file() {
        return Err(format!("Your disc image was not found at:\n{}\n\nIf you moved it, use Repair / rebuild (Settings, Advanced) to pick it again.", iso.display()));
    }
    Ok(())
}

/// Starts the game. `avx2` = Settings > "AVX2 skinning (experimental)": the one place that spawns the game, so every launch follows the same rule.
pub fn start(root: &Path, game: &GameDef, avx2: bool) -> Result<Child, String> {
    check_ready(root, game)?;
    let player = root.join("player");
    let _ = std::fs::create_dir_all(&player);
    safety_copies(&player);
    let mut cmd = game_command(root, game, avx2);
    cmd.spawn().map_err(|e| format!("The game could not be started.\n\n{e}"))
}

/// The SKINFF_AVX2 value for the game process: "1" when the setting is on, "0" when off (explicit, so game versions that default to on,
/// R&C 1 v0.7.0 / R&C 2 v0.4.0, also run without it). R&C 1 and R&C 2 only. A value the player set in their own environment is kept.
fn avx2_env(game: &GameDef, avx2: bool, user_set: bool) -> Option<&'static str> {
    if user_set || !matches!(game.id, "rac1" | "rac2") {
        return None;
    }
    Some(if avx2 { "1" } else { "0" })
}

/// The game's command line and environment. Linux: `RAC_RUN_LOG=1` makes the game write `player/log.txt` (it does so by itself only when its
/// stderr goes nowhere, and the launcher's stderr may be a terminal or a file), so "Open log folder" always has the log; a value the player
/// set in the environment is kept.
fn game_command(root: &Path, game: &GameDef, avx2: bool) -> Command {
    let mut cmd = Command::new(game.exe_path(root));
    cmd.current_dir(root).env("RAC_NO_UPDATE_CHECK", "1");
    if let Some(v) = avx2_env(game, avx2, std::env::var_os("SKINFF_AVX2").is_some()) {
        cmd.env("SKINFF_AVX2", v);
    }
    if cfg!(not(windows)) && std::env::var_os("RAC_RUN_LOG").is_none() {
        cmd.env("RAC_RUN_LOG", "1");
    }
    platform::hidden(&mut cmd);
    cmd
}

/// Where an install keeps its saves: the folder Play.cmd gives the game as RAC_PLAYER_DIR. Every release from 0.2.1 to 0.3.1 has
/// `set "RAC_PLAYER_DIR=%~dp0player"`, i.e. `<install>\player` (memory card `card.bin`, safety copies `card.start1.bin` / `card.start2.bin`).
/// Reads the line from the install's own Play.cmd when there is one, so a later version that moves it is followed; else `player`.
pub fn saves_dir(root: &Path) -> PathBuf {
    root.join(saves_rel_of(root))
}

/// The saves folder of an install, relative to it. Windows: from its Play.cmd. Linux: play.sh sets no folder, the game uses `player`.
pub fn saves_rel_of(root: &Path) -> String {
    if cfg!(windows) {
        saves_rel(&std::fs::read_to_string(root.join("Play.cmd")).unwrap_or_default())
    } else {
        saves_rel("")
    }
}

pub fn saves_rel(play_cmd: &str) -> String {
    for line in play_cmd.lines() {
        let l = line.trim().trim_start_matches("set ").trim_matches('"');
        if let Some(v) = l.strip_prefix("RAC_PLAYER_DIR=%~dp0") {
            let v = v.trim_matches('"').trim_end_matches(|c| c == '\\' || c == '/');
            if !v.is_empty() && !v.contains("..") && !v.contains(':') {
                return v.to_string();
            }
        }
    }
    "player".to_string()
}

/// Opens the saves folder in the file manager (made first when it does not exist yet).
pub fn open_saves(root: &Path) -> std::io::Result<PathBuf> {
    let d = saves_dir(root);
    std::fs::create_dir_all(&d)?;
    crate::platform::open_path(&d);
    Ok(d)
}

pub const SAVES_HINT: &str = "Copy card.bin (your memory card) between installs to move your saves. Close the game first.";

/// The saves hint of a game: R&C 2 keeps its memory card as `card.mcd` (rac2/boot.rs), R&C 1 as `card.bin`.
pub fn saves_hint(game_id: &str) -> &'static str {
    if game_id == "rac2" {
        "Copy card.mcd (your memory card) between installs to move your saves. Close the game first."
    } else {
        SAVES_HINT
    }
}

/// The game's run log: `log.txt` in the saves folder (the run before it is `log.prev.txt` there).
pub fn log_file(root: &Path) -> PathBuf {
    saves_dir(root).join("log.txt")
}

/// Opens the log folder in the file manager with `log.txt` selected (just the folder before the first run).
pub fn open_logs(root: &Path) -> std::io::Result<PathBuf> {
    let log = log_file(root);
    let d = saves_dir(root);
    std::fs::create_dir_all(&d)?;
    if log.is_file() {
        crate::platform::reveal(&log);
    } else {
        crate::platform::open_path(&d);
    }
    Ok(d)
}

pub const LOG_HINT: &str = "Reporting a problem? Attach log.txt from the log folder (log.prev.txt if you already restarted the game).";
/// Where players can support the project (a link in the sidebar and on the Launcher page; opened only on a click).
pub const SUPPORT_URL: &str = "https://ko-fi.com/asobicodes";
/// "Report a problem" offers both games' issue pages (each game has its own repo, `GameDef.repo`), whichever game page it is on.
pub const ISSUES_RAC1: &str = "https://github.com/AsobiCodes/rac-rs/issues";
pub const ISSUES_RAC2: &str = "https://github.com/AsobiCodes/rac-rs2/issues";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::game_by_id;

    #[test]
    fn report_links_name_each_games_own_repo() {
        for (id, url) in [("rac1", ISSUES_RAC1), ("rac2", ISSUES_RAC2)] {
            let (owner, repo) = game_by_id(id).unwrap().repo;
            assert_eq!(url, format!("https://github.com/{owner}/{repo}/issues"), "{id}");
        }
    }

    #[test]
    fn card_copies_rotate() {
        let d = std::env::temp_dir().join(format!("racl_card_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("card.bin"), b"A").unwrap();
        safety_copies(&d);
        assert_eq!(std::fs::read(d.join("card.start1.bin")).unwrap(), b"A");
        assert!(!d.join("card.start2.bin").exists());
        std::fs::write(d.join("card.bin"), b"B").unwrap();
        safety_copies(&d);
        assert_eq!(std::fs::read(d.join("card.start1.bin")).unwrap(), b"B");
        assert_eq!(std::fs::read(d.join("card.start2.bin")).unwrap(), b"A");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_game_gets_the_run_log_switch_on_linux_only() {
        let g = game_by_id("rac1").unwrap();
        let cmd = game_command(Path::new("X:/none"), g, false);
        let env = |k: &str| cmd.get_envs().find(|(n, _)| *n == k).map(|(_, v)| v.map(|v| v.to_string_lossy().to_string()));
        assert_eq!(env("RAC_NO_UPDATE_CHECK"), Some(Some("1".to_string())));
        if cfg!(windows) {
            assert_eq!(env("RAC_RUN_LOG"), None, "Windows: unchanged");
        } else if std::env::var_os("RAC_RUN_LOG").is_none() {
            assert_eq!(env("RAC_RUN_LOG"), Some(Some("1".to_string())));
        }
    }

    #[test]
    fn avx2_env_rule() {
        let (r1, r2, r3) = (game_by_id("rac1").unwrap(), game_by_id("rac2").unwrap(), game_by_id("rac3").unwrap());
        for g in [r1, r2] {
            assert_eq!(avx2_env(g, false, false), Some("0"), "off is explicit");
            assert_eq!(avx2_env(g, true, false), Some("1"));
            assert_eq!(avx2_env(g, false, true), None, "the player's own SKINFF_AVX2 wins");
            assert_eq!(avx2_env(g, true, true), None);
        }
        assert_eq!(avx2_env(r3, true, false), None);
        assert_eq!(avx2_env(r3, false, false), None);
    }

    #[test]
    fn the_child_gets_the_avx2_value_and_the_launcher_environment_is_untouched() {
        let before = std::env::var_os("SKINFF_AVX2");
        let root = Path::new("X:/none");
        for id in ["rac1", "rac2"] {
            let g = game_by_id(id).unwrap();
            for on in [false, true, false] {
                let cmd = game_command(root, g, on);
                assert_eq!(cmd.get_program(), g.exe_path(root));
                assert_eq!(cmd.get_current_dir(), Some(root));
                assert_eq!(cmd.get_args().count(), 0);
                let overrides: Vec<_> = cmd.get_envs().filter(|(k, _)| k.to_string_lossy().starts_with("SKINFF")).collect();
                if before.is_none() {
                    use std::ffi::OsStr;
                    assert_eq!(overrides, vec![(OsStr::new("SKINFF_AVX2"), Some(OsStr::new(if on { "1" } else { "0" })))]);
                } else {
                    assert!(overrides.is_empty());
                }
                assert_eq!(std::env::var_os("SKINFF_AVX2"), before);
            }
        }
    }

    #[test]
    fn not_ready_messages() {
        let d = std::env::temp_dir().join(format!("racl_ready_{}", std::process::id()));
        std::fs::create_dir_all(d.join("build/release")).unwrap();
        let g = game_by_id("rac1").unwrap();
        assert!(check_ready(&d, g).unwrap_err().contains("not built yet"));
        std::fs::write(g.exe_path(&d), b"x").unwrap();
        assert!(check_ready(&d, g).unwrap_err().contains("setup information"));
        std::fs::create_dir_all(d.join("generated")).unwrap();
        std::fs::write(d.join("generated/play.cfg"), "iso=Z:\\gone.iso\n").unwrap();
        assert!(check_ready(&d, g).unwrap_err().contains("was not found at"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn saves_folder_is_player_in_every_version() {
        // the line as found in Play.cmd of 0.2.1, 0.2.2, 0.3.0 and 0.3.1 (checked in those four public releases)
        let line = "set \"RAC_PLAYER_DIR=%~dp0player\"
if not exist \"%RAC_PLAYER_DIR%\" mkdir \"%RAC_PLAYER_DIR%\"
";
        for v in ["0.2.1", "0.2.2", "0.3.0", "0.3.1"] {
            let d = std::env::temp_dir().join(format!("racl_saves_{v}_{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("Play.cmd"), format!("@echo off
rem {v}
{line}")).unwrap();
            assert_eq!(saves_dir(&d), d.join("player"), "{v}");
            let _ = std::fs::remove_dir_all(&d);
        }
        assert_eq!(saves_dir(Path::new("X:/none")), Path::new("X:/none").join("player"));
        assert_eq!(saves_rel("set \"RAC_PLAYER_DIR=%~dp0../x\""), "player");
        assert_eq!(saves_rel("set \"RAC_PLAYER_DIR=%~dp0saves/\""), "saves");
    }

    #[cfg(not(windows))]
    #[test]
    fn linux_saves_are_always_player() {
        // play.sh sets no save folder; even a Play.cmd left from a copied Windows folder is ignored
        let d = std::env::temp_dir().join(format!("racl_saves_linux_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("Play.cmd"), "set \"RAC_PLAYER_DIR=%~dp0saves\"\r\n").unwrap();
        assert_eq!(saves_dir(&d), d.join("player"));
        assert_eq!(saves_rel_of(&d), "player");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn log_lives_in_the_saves_folder() {
        let d = std::env::temp_dir().join(format!("racl_log_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(log_file(&d), d.join("player").join("log.txt"));
        std::fs::write(d.join("Play.cmd"), "set \"RAC_PLAYER_DIR=%~dp0saves\"\r\n").unwrap();
        assert_eq!(log_file(&d), d.join(if cfg!(windows) { "saves" } else { "player" }).join("log.txt"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
