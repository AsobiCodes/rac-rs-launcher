//! `launcher.cfg` in the install root: window size, last page, the "minimize while playing" setting. Plain `key=value` lines.
use std::path::{Path, PathBuf};

/// One-launch tests are deliberately absent from the saved preferences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkinningChoice {
    #[default]
    Ask,
    Dismissed,
    Enabled,
}

impl SkinningChoice {
    fn parse(value: &str) -> Self {
        match value {
            "on" => Self::Enabled,
            "dismissed" => Self::Dismissed,
            _ => Self::Ask,
        }
    }

    fn write(self, text: &mut String, key: &str) {
        let value = match self {
            Self::Ask => return,
            Self::Dismissed => "dismissed",
            Self::Enabled => "on",
        };
        text.push_str(&format!("{key}={value}\n"));
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LauncherCfg {
    pub japanese: bool,
    pub rac1_070_skinning: SkinningChoice,
    pub rac2_040_skinning: SkinningChoice,
    /// Settings > "AVX2 skinning (experimental)" (R&C 1 / R&C 2): the game gets SKINFF_AVX2=1 (on) or =0 (off, the default). Written only when on.
    pub avx2_skinning: bool,
    pub width: f32,
    pub height: f32,
    /// Id of the last game page ("rac1").
    pub game: String,
    /// Library id of the install that was open last.
    pub install: String,
    /// Last tab of the game page: play, settings, mods, achievements.
    pub tab: String,
    pub minimize_while_playing: bool,
    /// Where the disc picker started last time.
    pub last_iso_dir: String,
    /// The "Back up your current version first" tick of an update (default on).
    pub backup_before_update: bool,
    /// Linux "Use my system's Rust and Python" (Settings > Advanced): setup.sh runs with `--system-toolchain`. Written to the file only when on.
    pub use_system_toolchain: bool,
}

impl Default for LauncherCfg {
    fn default() -> Self {
        LauncherCfg {
            japanese: false,
            rac1_070_skinning: SkinningChoice::Ask,
            rac2_040_skinning: SkinningChoice::Ask,
            avx2_skinning: false,
            width: 1000.0, height: 640.0, game: "rac1".into(), install: String::new(), tab: "play".into(),
            minimize_while_playing: false, last_iso_dir: String::new(), backup_before_update: true, use_system_toolchain: false,
        }
    }
}

pub fn path(root: &Path) -> PathBuf {
    root.join("launcher.cfg")
}

impl LauncherCfg {
    pub fn parse(text: &str) -> LauncherCfg {
        let mut c = LauncherCfg::default();
        for l in text.lines() {
            let Some((k, v)) = l.trim_start_matches('\u{feff}').split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "language" => c.japanese = v == "ja",
                "rac1_070_skinning" => c.rac1_070_skinning = SkinningChoice::parse(v),
                "rac2_040_skinning" => c.rac2_040_skinning = SkinningChoice::parse(v),
                "avx2_skinning" => c.avx2_skinning = matches!(v, "1" | "on" | "true" | "yes"),
                "width" => c.width = v.parse().ok().filter(|w: &f32| (600.0..=8000.0).contains(w)).unwrap_or(c.width),
                "height" => c.height = v.parse().ok().filter(|h: &f32| (400.0..=6000.0).contains(h)).unwrap_or(c.height),
                "game" if !v.is_empty() => c.game = v.to_string(),
                "install" => c.install = v.to_string(),
                "tab" if matches!(v, "play" | "settings" | "mods" | "achievements") => c.tab = v.to_string(),
                "minimize_while_playing" => c.minimize_while_playing = matches!(v, "1" | "on" | "true" | "yes"),
                "last_iso_dir" => c.last_iso_dir = v.to_string(),
                "backup_before_update" => c.backup_before_update = !matches!(v, "0" | "off" | "false" | "no"),
                "use_system_toolchain" => c.use_system_toolchain = matches!(v, "1" | "on" | "true" | "yes"),
                _ => {}
            }
        }
        c
    }

    pub fn to_text(&self) -> String {
        let mut t = format!(
            "width={}\nheight={}\ngame={}\ninstall={}\ntab={}\nminimize_while_playing={}\nlast_iso_dir={}\nbackup_before_update={}\n",
            self.width.round(),
            self.height.round(),
            self.game,
            self.install,
            self.tab,
            if self.minimize_while_playing { "on" } else { "off" },
            self.last_iso_dir,
            if self.backup_before_update { "on" } else { "off" }
        );
        // only when on: a Windows launcher.cfg stays byte-identical to the old launcher's
        if self.japanese { t.push_str("language=ja\n"); }
        self.rac1_070_skinning.write(&mut t, "rac1_070_skinning");
        self.rac2_040_skinning.write(&mut t, "rac2_040_skinning");
        if self.avx2_skinning {
            t.push_str("avx2_skinning=on\n");
        }
        if self.use_system_toolchain {
            t.push_str("use_system_toolchain=on\n");
        }
        t
    }

    pub fn load(root: &Path) -> LauncherCfg {
        std::fs::read(path(root)).map(|b| LauncherCfg::parse(&String::from_utf8_lossy(&b))).unwrap_or_default()
    }

    pub fn store(&self, root: &Path) {
        let _ = self.try_store(root);
    }

    pub(crate) fn try_store(&self, root: &Path) -> std::io::Result<()> {
        std::fs::write(path(root), self.to_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let c = LauncherCfg {
            japanese: true,
            rac1_070_skinning: SkinningChoice::Enabled,
            rac2_040_skinning: SkinningChoice::Dismissed,
            avx2_skinning: true,
            width: 1111.0,
            height: 700.0,
            game: "rac2".into(),
            install: "rac1-2".into(),
            tab: "mods".into(),
            minimize_while_playing: true,
            last_iso_dir: "D:\\isos".into(),
            backup_before_update: false,
            use_system_toolchain: true,
        };
        assert_eq!(LauncherCfg::parse(&c.to_text()), c);
        assert_eq!(LauncherCfg::parse(""), LauncherCfg::default());
    }

    #[test]
    fn avx2_skinning_is_off_unless_chosen() {
        assert!(!LauncherCfg::default().avx2_skinning);
        let bad = LauncherCfg::parse("avx2_skinning=maybe\n");
        assert_eq!(bad, LauncherCfg::default());
        let one = LauncherCfg::parse("avx2_skinning=on\n");
        assert!(one.avx2_skinning);
        assert_eq!(LauncherCfg::parse(&one.to_text()), one);
        assert!(LauncherCfg::default().to_text().find("avx2").is_none());
    }

    #[test]
    fn compatibility_is_opt_in_for_each_game_version() {
        let old = LauncherCfg::parse("language=ja\n");
        assert!(!old.to_text().contains("skinning"));
        let bad = LauncherCfg::parse("rac1_070_skinning=yes\nrac2_040_skinning=0\n");
        assert_eq!(bad, LauncherCfg::default());
        let one = LauncherCfg::parse("rac2_040_skinning=on\n");
        assert_eq!(one.rac1_070_skinning, SkinningChoice::Ask);
        assert_eq!(one.rac2_040_skinning, SkinningChoice::Enabled);
        assert_eq!(LauncherCfg::parse(&one.to_text()), one);
        // a v0.1.12 choice and the new checkbox live side by side
        let both = LauncherCfg::parse("rac1_070_skinning=dismissed\navx2_skinning=on\n");
        assert_eq!(both.rac1_070_skinning, SkinningChoice::Dismissed);
        assert!(both.avx2_skinning);
        assert_eq!(LauncherCfg::parse(&both.to_text()), both);
    }

    #[test]
    fn the_backup_tick_defaults_on_and_is_remembered() {
        assert!(LauncherCfg::default().backup_before_update);
        assert!(LauncherCfg::parse("width=900\n").backup_before_update, "an old launcher.cfg keeps the default");
        let off = LauncherCfg { backup_before_update: false, ..LauncherCfg::default() };
        assert!(off.to_text().contains("backup_before_update=off"));
        assert!(!LauncherCfg::parse(&off.to_text()).backup_before_update);
    }

    #[test]
    fn the_system_toolchain_tick_is_written_only_when_on() {
        let d = LauncherCfg::default();
        assert!(!d.use_system_toolchain && !d.to_text().contains("use_system_toolchain"), "a Windows launcher.cfg stays as it was");
        assert!(!LauncherCfg::parse("width=900\n").use_system_toolchain, "an old launcher.cfg keeps the default");
        let on = LauncherCfg { use_system_toolchain: true, ..d };
        assert!(on.to_text().ends_with("use_system_toolchain=on\n"));
        assert!(LauncherCfg::parse(&on.to_text()).use_system_toolchain);
        assert!(!LauncherCfg::parse("use_system_toolchain=off\n").use_system_toolchain);
    }

    #[test]
    fn nonsense_is_ignored() {
        let c = LauncherCfg::parse("width=5\nheight=abc\ntab=zzz\nunknown=1\ngame=\n");
        assert_eq!(c, LauncherCfg::default());
    }
}
