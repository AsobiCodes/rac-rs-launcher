//! Disc image check (background thread): size picks the disc, then the SHA-1 proves the copy, with progress.
//! Messages are the ones of the old setup window.
use crate::games::{DiscDef, GameDef};
use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub enum DiscResult {
    Running,
    Ok(&'static DiscDef),
    Bad(String),
    Cancelled,
}

/// Shared with the thread: progress counters and the result.
pub struct DiscCheck {
    pub path: PathBuf,
    pub pos: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
    pub result: Mutex<DiscResult>,
}

impl DiscCheck {
    pub fn percent(&self) -> u32 {
        let t = self.total.load(Ordering::Relaxed);
        if t == 0 {
            0
        } else {
            (100 * self.pos.load(Ordering::Relaxed) / t).min(100) as u32
        }
    }

    pub fn result(&self) -> DiscResult {
        self.result.lock().map(|r| r.clone()).unwrap_or(DiscResult::Running)
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub fn format_size(len: u64) -> String {
    const GB: u64 = 1 << 30;
    const MB: u64 = 1 << 20;
    if len >= GB {
        format!("{:.1} GB", len as f64 / GB as f64)
    } else if len >= MB {
        format!("{:.0} MB", len as f64 / MB as f64)
    } else {
        format!("{} KB", len.div_ceil(1024))
    }
}

/// What `game` wants as a disc, in words: "Ratchet & Clank PAL / Europe v1.00 or USA v1.00".
pub fn wanted_text(game: &GameDef) -> String {
    format!("{} {}", game.title, disc_versions(game))
}

/// "PAL / Europe v1.00 or USA v2.00": the discs of `game`, from its disc table (no hard-coded version).
pub fn disc_versions(game: &GameDef) -> String {
    let v: Vec<String> = game.discs.iter().map(|d| d.name.split(" (").next().unwrap_or(d.region).to_string()).collect();
    v.join(" or ")
}

/// "3.3 GB" or "3.3 GB or 3.6 GB": the distinct disc sizes of `game`, for the size hint.
pub fn size_hint(game: &GameDef) -> String {
    let mut v: Vec<String> = Vec::new();
    for d in game.discs.iter() {
        let s = format_size(d.size);
        if !v.contains(&s) {
            v.push(s);
        }
    }
    v.join(" or ")
}

fn wrong_size_message(game: &GameDef, len: u64) -> String {
    // the disc of the OTHER game: say which game it is and which one this install needs
    if let Some(o) = crate::games::GAMES.iter().filter(|g| g.id != game.id && g.supported).find(|g| g.disc_by_size(len).is_some()) {
        return format!(
            "This is the disc image of {}, but this install is {}. Pick the {} disc image instead ({}, one .iso file of about {}).",
            o.title,
            game.title,
            game.title,
            wanted_text(game),
            size_hint(game)
        );
    }
    // a disc of this game that only a newer version of the game accepts (R&C 2 USA for an install older than 0.2.0, the Japanese
    // discs for an install older than RAC1_JP_SINCE / RAC2_JP_SINCE)
    if let Some(d) = crate::games::game_by_id(game.id).and_then(|full| full.disc_by_size(len)).filter(|_| game.disc_by_size(len).is_none()) {
        return format!(
            "This is a {} disc image that this install does not know yet: it knows the {} disc{} only. Install or update the game to {} or newer to use this disc, or pick the {} disc image (one .iso file of about {}).",
            game.title,
            disc_versions(game),
            if game.discs.len() > 1 { "s" } else { "" },
            crate::games::disc_since(game.id, d.serial),
            disc_versions(game),
            size_hint(game)
        );
    }
    format!(
        "This is not the right disc image. It must be {}, one .iso file of about {}. This file is {}. Other regions, other versions and Platinum / Greatest Hits re-releases do not work.",
        wanted_text(game),
        size_hint(game),
        format_size(len)
    )
}

/// Size only (fast): which disc this file looks like, or the message why not.
pub fn quick_check(game: &GameDef, path: &Path) -> Result<&'static DiscDef, String> {
    let meta = std::fs::metadata(path).ok().filter(|m| m.is_file()).ok_or_else(|| "That file could not be found.".to_string())?;
    game.disc_by_size(meta.len()).ok_or_else(|| wrong_size_message(game, meta.len()))
}

fn run(game: &GameDef, c: &DiscCheck, verify_sha1: bool) -> DiscResult {
    let disc = match quick_check(game, &c.path) {
        Ok(d) => d,
        Err(m) => return DiscResult::Bad(m),
    };
    if !verify_sha1 {
        return DiscResult::Ok(disc);
    }
    c.total.store(disc.size, Ordering::Relaxed);
    let mut f = match std::fs::File::open(&c.path) {
        Ok(f) => f,
        Err(e) => return DiscResult::Bad(format!("The file could not be read: {e}")),
    };
    let mut h = Sha1::new();
    let mut buf = vec![0u8; 4 << 20];
    loop {
        if c.cancel.load(Ordering::Relaxed) {
            return DiscResult::Cancelled;
        }
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                h.update(&buf[..n]);
                c.pos.fetch_add(n as u64, Ordering::Relaxed);
            }
            Err(e) => return DiscResult::Bad(format!("The file could not be read: {e}")),
        }
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02X}")).collect();
    if hex != disc.sha1 {
        return DiscResult::Bad(format!("This file has the right size but it is not the {} disc (its checksum is different). Try making the .iso again from your disc, or use another copy.", disc.name));
    }
    DiscResult::Ok(disc)
}

/// Starts the check on a thread. `verify_sha1 = false` only checks the size (tests).
pub fn start(game: GameDef, path: PathBuf, verify_sha1: bool) -> Arc<DiscCheck> {
    let c = Arc::new(DiscCheck { path, pos: AtomicU64::new(0), total: AtomicU64::new(0), cancel: AtomicBool::new(false), result: Mutex::new(DiscResult::Running) });
    let c2 = c.clone();
    std::thread::spawn(move || {
        let r = run(&game, &c2, verify_sha1);
        if let Ok(mut g) = c2.result.lock() {
            *g = r;
        }
    });
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::game_by_id;

    #[test]
    fn sizes_are_formatted_like_the_old_window() {
        assert_eq!(format_size(4096), "4 KB");
        assert_eq!(format_size(5 << 20), "5 MB");
        assert_eq!(format_size(4_213_997_568), "3.9 GB");
    }

    #[test]
    fn missing_and_wrong_size_files_are_refused_with_a_message() {
        let g = game_by_id("rac1").unwrap();
        assert!(quick_check(g, Path::new("Z:\\no\\such.iso")).unwrap_err().contains("could not be found"));
        let p = std::env::temp_dir().join(format!("racl_dummy_{}.iso", std::process::id()));
        std::fs::write(&p, vec![0u8; 4096]).unwrap();
        let e = quick_check(g, &p).unwrap_err();
        assert!(e.contains("not the right disc image") && e.contains("4 KB"), "{e}");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn a_disc_of_the_other_game_names_both_games() {
        // sparse files with the exact sizes of the R&C 1 PAL and the R&C 2 PAL disc: only the size is looked at
        let dir = std::env::temp_dir().join(format!("racl_discs_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mk = |n: &str, len: u64| {
            let p = dir.join(n);
            std::fs::File::create(&p).unwrap().set_len(len).unwrap();
            p
        };
        let (r1, r2) = (game_by_id("rac1").unwrap(), game_by_id("rac2").unwrap());
        let (d1, d2) = (mk("r1.iso", crate::games::RAC1_DISCS[0].size), mk("r2.iso", crate::games::RAC2_DISCS[0].size));
        let e = quick_check(r2, &d1).unwrap_err();
        assert!(e.contains("disc image of Ratchet & Clank, but this install is Ratchet & Clank 2") && e.contains("SCES") == false && e.contains("3.3 GB"), "{e}");
        let e = quick_check(r1, &d2).unwrap_err();
        assert!(e.contains("disc image of Ratchet & Clank 2, but this install is Ratchet & Clank.") && e.contains("PAL / Europe v1.00 or USA v1.00"), "{e}");
        assert_eq!(quick_check(r2, &d2).unwrap().serial, "SCES-51607");
        assert_eq!(quick_check(r1, &d1).unwrap().serial, "SCES-50916");
        // a file of any other size: the generic text of that game
        let e = quick_check(r2, &mk("x.iso", 123456)).unwrap_err();
        assert!(e.contains("It must be Ratchet & Clank 2 PAL / Europe v1.00 or USA v2.00") && e.contains("3.3 GB or 3.6 GB"), "{e}");
        // the R&C 2 USA disc (v2.00) is recognised by its size
        let d3 = mk("r2usa.iso", crate::games::RAC2_DISCS[1].size);
        assert_eq!(quick_check(r2, &d3).unwrap().serial, "SCUS-97268");
        assert_eq!(quick_check(r2, &d3).unwrap().size, 3_824_615_424);
        // R&C 1 must not take it
        assert!(quick_check(r1, &d3).is_err());
        // an R&C 2 install older than 0.2.0 knows the PAL disc only
        let old = r2.for_version("0.1.1");
        assert!(quick_check(&old, &d3).is_err() && quick_check(&old, &d2).is_ok());
        let e = quick_check(&old, &d3).unwrap_err();
        assert!(e.contains("PAL / Europe v1.00") && !e.contains("USA") && e.contains("3.3 GB"), "{e}");
        assert!(quick_check(&r2.for_version("0.2.0"), &d3).is_ok() && quick_check(&r2.for_version(""), &d3).is_ok());
        assert_eq!(r1.for_version("0.1.0").discs.len(), 2);
        assert!(e.contains("Install or update the game to 0.2.0 or newer"), "{e}");
        // [JP] the Japanese discs: known by size, each only by its own game, and only by an install of the JP version or newer
        let (j1, j2) = (mk("r1jp.iso", crate::games::RAC1_DISCS[2].size), mk("r2jp.iso", crate::games::RAC2_DISCS[2].size));
        assert_eq!(quick_check(r1, &j1).unwrap().serial, "SCPS-15037");
        assert_eq!(quick_check(r2, &j2).unwrap().serial, "SCPS-15056");
        let e = quick_check(r2, &j1).unwrap_err();
        assert!(e.contains("disc image of Ratchet & Clank, but this install is Ratchet & Clank 2"), "{e}");
        let e = quick_check(r1, &j2).unwrap_err();
        assert!(e.contains("disc image of Ratchet & Clank 2, but this install is Ratchet & Clank.") && e.contains("Japan v1.02") && e.contains("3.9 GB or 1.7 GB"), "{e}");
        let e = quick_check(&r2.for_version("0.3.0"), &j2).unwrap_err();
        assert!(e.contains("does not know yet") && e.contains("PAL / Europe v1.00 or USA v2.00 discs only") && !e.contains("Japan"), "{e}");
        assert!(e.contains(&format!("Install or update the game to {} or newer", crate::games::RAC2_JP_SINCE)), "{e}");
        let e = quick_check(&r1.for_version("0.6.0"), &j1).unwrap_err();
        assert!(e.contains(&format!("Install or update the game to {} or newer", crate::games::RAC1_JP_SINCE)) && e.contains("3.9 GB"), "{e}");
        assert!(quick_check(&r1.for_version(crate::games::RAC1_JP_SINCE), &j1).is_ok());
        assert_eq!(disc_versions(r2), "PAL / Europe v1.00 or USA v2.00 or Japan v1.00");
        assert_eq!(size_hint(r2), "3.3 GB or 3.6 GB or 3.4 GB");
        // the pick page and the file dialog text of such an install name the PAL disc only
        assert!(wanted_text(&old).contains("PAL") && !wanted_text(&old).contains("USA") && disc_versions(&old) == "PAL / Europe v1.00", "{} / {}", wanted_text(&old), disc_versions(&old));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_real_disc_is_recognised_by_size_and_checksum() {
        // the disc image two folders above the crate (the project layout this was written in), or RAC_TEST_ISO
        let iso = std::env::var_os("RAC_TEST_ISO").map(std::path::PathBuf::from);
        let iso = iso.unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../Ratchet & Clank (Europe) (En,Fr,De,Es,It) (v1.00).iso").into());
        let p = iso.as_path();
        if !p.is_file() {
            return;
        }
        let g = game_by_id("rac1").unwrap();
        assert_eq!(quick_check(g, p).unwrap().serial, "SCES-50916");
        let c = start(*g, p.to_path_buf(), true);
        for _ in 0..600 {
            if c.result() != DiscResult::Running {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert_eq!(c.result(), DiscResult::Ok(&crate::games::RAC1_DISCS[0]));
    }
}
