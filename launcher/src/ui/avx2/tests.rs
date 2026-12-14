use super::*;
use crate::{
    cfg::LauncherCfg,
    games,
    library::Library,
    ui::{state::Tab, LauncherApp},
};
use egui::vec2;
use egui_kittest::{kittest::Queryable, Harness};
use std::{fs, path::PathBuf};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("launcher-avx2-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn app(&self, id: &str, version: &str) -> App {
        let root = self.0.join(id);
        let game = games::game_by_id(id).unwrap();
        for dir in ["build/release", "generated", "player", "feed"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(game.exe_path(&root), b"fixture").unwrap();
        fs::write(root.join(games::PLAY_SCRIPT), b"fixture").unwrap();
        fs::write(root.join("generated/play.cfg"), "iso=disc.iso\n").unwrap();
        fs::write(root.join("disc.iso"), b"fixture").unwrap();
        for path in ["VERSION", "generated/built_version.txt", "feed/VERSION"] {
            fs::write(root.join(path), version).unwrap();
        }
        let mut library = Library::load(&self.0);
        let entry = library.add(game, &root);
        let feed = root.join("feed").to_string_lossy().into_owned();
        let mut app = App::with_library(self.0.clone(), library, Some(entry.id), Some(feed));
        app.covers.dir = Some(root.join("no-covers"));
        assert!(app.info.installed && app.info.iso_exists);
        assert_eq!(app.rac1().id, id);
        app
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn harness(app: App, size: egui::Vec2, render: bool) -> Harness<'static, LauncherApp> {
    let builder = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.0)
        .with_context_setup(theme::apply);
    let builder = if render { builder.wgpu() } else { builder };
    builder.build_ui_state(|ui, a: &mut LauncherApp| a.draw(ui), LauncherApp::new(app))
}

#[test]
fn only_r1_and_r2_get_the_setting() {
    assert!(applies_to("rac1") && applies_to("rac2"));
    assert!(!applies_to("rac3") && !applies_to(""));
}

#[test]
fn checkbox_is_off_by_default_and_saves() {
    let f = Fixture::new("toggle");
    let mut h = harness(f.app("rac1", "0.7.1"), vec2(1000., 640.), false);
    h.run();
    // the low-FPS prompt shows only on v0.7.0 / v0.4.0 installs
    assert!(h.query_by_label("Try once").is_none());
    assert!(h.query_by_label("Low FPS or slow motion after v0.7?").is_none());
    assert!(!h.state().app.cfg.avx2_skinning);
    h.get_by_label("Page: Settings").click();
    h.run();
    h.get_by_label(WARNING);
    h.get_by_label("AVX2 skinning (experimental)").click();
    h.run();
    assert!(LauncherCfg::load(&f.0).avx2_skinning);
    assert!(h.state().app.cfg.avx2_skinning);
    h.get_by_label("AVX2 skinning (experimental)").click();
    h.run();
    assert!(!LauncherCfg::load(&f.0).avx2_skinning);
    // R&C 2 shows the same row
    let mut second = harness(f.app("rac2", "0.4.1"), vec2(860., 580.), false);
    second.get_by_label("Page: Settings").click();
    second.run();
    second.get_by_label("AVX2 skinning (experimental)");
    second.get_by_label(WARNING);
}

#[test]
fn a_v0112_config_loads_with_the_setting_off() {
    let f = Fixture::new("oldcfg");
    fs::write(crate::cfg::path(&f.0), "language=ja\nrac1_070_skinning=on\nrac2_040_skinning=dismissed\n").unwrap();
    let app = f.app("rac1", "0.7.0");
    assert!(!app.cfg.avx2_skinning && app.cfg.japanese);
    // the v0.1.12 compatibility choices are kept
    assert_eq!(app.cfg.rac1_070_skinning, crate::cfg::SkinningChoice::Enabled);
    assert_eq!(app.cfg.rac2_040_skinning, crate::cfg::SkinningChoice::Dismissed);
    lang::select(false);
}

#[test]
fn failed_config_write_leaves_the_setting_off() {
    let f = Fixture::new("save-failure");
    let mut app = f.app("rac2", "0.4.1");
    app.data_dir = app.root.join("disc.iso");
    app.save_avx2(true);
    assert!(app.toast.as_ref().is_some_and(|t| t.error));
    assert!(!app.cfg.avx2_skinning);
}

#[test]
fn setting_fits_the_settings_page_in_both_languages() {
    let f = Fixture::new("layouts");
    let shots = std::env::var_os("RAC_LAUNCHER_SHOTS").map(PathBuf::from);
    for (id, v, ja, size) in [
        ("rac1", "0.7.1", false, vec2(1000., 640.)),
        ("rac1", "0.7.1", true, vec2(860., 580.)),
        ("rac2", "0.4.1", false, vec2(860., 580.)),
        ("rac2", "0.4.1", true, vec2(1000., 640.)),
    ] {
        let mut app = f.app(id, v);
        app.cfg.japanese = ja;
        app.tab = Tab::Settings;
        let mut h = harness(app, size, shots.is_some());
        h.run();
        let (label, warn) = if ja {
            let jp = lang::tr("AVX2 skinning (experimental)");
            let jw = lang::tr(WARNING);
            assert_ne!(jw, WARNING, "Japanese text missing");
            (jp, jw)
        } else {
            ("AVX2 skinning (experimental)".to_string(), WARNING.to_string())
        };
        let rect = h.get_by_label(&label).rect();
        let wrect = h.get_by_label(&warn).rect();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        assert!(screen.contains_rect(rect) && screen.contains_rect(wrect), "{id} {ja} {size:?}");
        assert!(wrect.min.y >= rect.max.y - 1., "the warning sits under the checkbox");
        if let Some(dir) = &shots {
            fs::create_dir_all(dir).unwrap();
            let locale = if ja { "ja" } else { "en" };
            h.render().unwrap().save(dir.join(format!("{id}-{locale}-{}-settings.png", size.x))).unwrap();
        }
    }
    lang::select(false);
}
