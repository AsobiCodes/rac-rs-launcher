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
            std::env::temp_dir().join(format!("launcher-compat-{name}-{}", std::process::id()));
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

#[test]
fn both_releases_all_regions_and_no_other_builds() {
    let f = Fixture::new("regions");
    for (id, version, older, newer) in [
        ("rac1", "0.7.0", "0.6.0", "0.7.1"),
        ("rac2", "0.4.0", "0.3.0", "0.4.1"),
    ] {
        let mut app = f.app(id, version);
        assert_eq!(app.rac1().discs.len(), 3);
        for disc in app.rac1().discs {
            app.info.disc = Some(disc);
            assert_eq!(app.launch_skinning(Launch::Play), Skinning::Default);
            assert_eq!(
                app.launch_skinning(Launch::TryOnce),
                Skinning::Compatibility
            );
            assert_eq!(app.launch_skinning(Launch::Play), Skinning::Default);
        }
        app.save_compatibility(SkinningChoice::Enabled);
        assert_eq!(
            f.app(id, version).launch_skinning(Launch::Play),
            Skinning::Compatibility
        );
        for (files, built) in [
            (version, older),
            (newer, version),
            (version, ""),
            (older, older),
            (newer, newer),
        ] {
            app.info.local_version = files.into();
            app.info.built_version = built.into();
            assert!(app.skinning_preference().is_none());
            assert_eq!(app.launch_skinning(Launch::Play), Skinning::Default);
            assert_eq!(app.launch_skinning(Launch::TryOnce), Skinning::Default);
        }
        app.refresh_info();
        app.info.installed = false;
        assert_eq!(app.launch_skinning(Launch::Play), Skinning::Default);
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
fn notice_and_settings_share_a_reversible_preference() {
    let f = Fixture::new("actions");
    let mut h = harness(f.app("rac1", "0.7.0"), vec2(1000., 640.), false);
    h.run();
    h.get_by_label("Dismiss").click();
    h.run();
    assert!(h.query_by_label("Try once").is_none());
    assert_eq!(
        LauncherCfg::load(&f.0).rac1_070_skinning,
        SkinningChoice::Dismissed
    );
    h.get_by_label("Page: Settings").click();
    h.run();
    h.get_by_label("Compatibility mode").click();
    h.run();
    assert_eq!(
        LauncherCfg::load(&f.0).rac1_070_skinning,
        SkinningChoice::Enabled
    );
    h.get_by_label("Page: Play").click();
    h.run();
    h.get_by_label("Turn off").click();
    h.run();
    assert_eq!(
        h.state_mut().app.launch_skinning(Launch::Play),
        Skinning::Default
    );
    assert_eq!(
        LauncherCfg::load(&f.0).rac1_070_skinning,
        SkinningChoice::Dismissed
    );
    let mut second = harness(f.app("rac2", "0.4.0"), vec2(860., 580.), false);
    second.run();
    second.get_by_label("Enable mode").click();
    second.run();
    assert!(!second.state().app.game_running());
    assert_eq!(
        second.state_mut().app.launch_skinning(Launch::Play),
        Skinning::Compatibility
    );
    let cfg = LauncherCfg::load(&f.0);
    assert_eq!(cfg.rac2_040_skinning, SkinningChoice::Enabled);
    assert_eq!(cfg.rac1_070_skinning, SkinningChoice::Dismissed);
}

#[test]
fn trial_uses_play_guards_without_leaving_a_preference() {
    let f = Fixture::new("trial");
    let mut app = f.app("rac1", "0.7.0");
    app.view = View::Done;
    app.game_external = true;
    let mut h = harness(app, vec2(860., 580.), false);
    h.run();
    h.get_by_label("Try once").click();
    h.run();
    assert_eq!(h.state().app.view, View::Done);
    h.state_mut().app.game_external = false;
    fs::remove_file(h.state().app.root.join("disc.iso")).unwrap();
    h.run();
    h.get_by_label("Try once").click();
    h.run();
    assert_eq!(h.state().app.view, View::Home);
    assert!(h
        .state()
        .app
        .play_error
        .as_deref()
        .unwrap()
        .contains("disc image"));
    assert_eq!(
        h.state_mut().app.launch_skinning(Launch::Play),
        Skinning::Default
    );
    assert_eq!(
        LauncherCfg::load(&f.0).rac1_070_skinning,
        SkinningChoice::Ask
    );
}

#[test]
fn failed_config_write_leaves_compatibility_off() {
    let f = Fixture::new("save-failure");
    let mut app = f.app("rac2", "0.4.0");
    app.data_dir = app.root.join("disc.iso");
    app.save_compatibility(SkinningChoice::Enabled);
    assert!(app.toast.as_ref().is_some_and(|t| t.error));
    assert_eq!(app.launch_skinning(Launch::Play), Skinning::Default);
    assert_eq!(LauncherCfg::load(&f.0), LauncherCfg::default());
}

#[test]
fn localized_actions_fit_the_play_page() {
    let f = Fixture::new("layouts");
    let shots = std::env::var_os("RAC_LAUNCHER_SHOTS").map(PathBuf::from);
    for (id, v, ja, size) in [
        ("rac1", "0.7.0", false, vec2(1000., 640.)),
        ("rac1", "0.7.0", false, vec2(860., 580.)),
        ("rac1", "0.7.0", true, vec2(860., 580.)),
        ("rac2", "0.4.0", false, vec2(860., 580.)),
        ("rac2", "0.4.0", false, vec2(1000., 640.)),
        ("rac2", "0.4.0", true, vec2(860., 580.)),
        ("rac2", "0.4.0", true, vec2(1000., 640.)),
    ] {
        let mut app = f.app(id, v);
        app.cfg.japanese = ja;
        app.info.disc = Some(&app.rac1().discs[if ja { 2 } else { 1 }]);
        let mut h = harness(app, size, shots.is_some());
        for (name, view, tab) in [
            ("play", View::Home, Tab::Play),
            ("done", View::Done, Tab::Play),
            ("settings", View::Home, Tab::Settings),
        ] {
            h.state_mut().app.view = view;
            h.state_mut().app.tab = tab;
            h.run();
            let heading = match (id, ja) {
                ("rac1", false) => "Low FPS or slow motion after v0.7?",
                ("rac1", true) => "v0.7更新後のFPS低下やスローモーション",
                ("rac2", false) => "Low FPS or slow motion after v0.4?",
                ("rac2", true) => "v0.4更新後のFPS低下やスローモーション",
                _ => unreachable!(),
            };
            h.get_by_label(heading);
            if tab == Tab::Play {
                h.get_by_label(if ja {
                    "問題なく動く場合はオフのまま「プレイ」を押してください。"
                } else {
                    "If the game runs normally, use Play and leave this off."
                });
                let mut baseline = None;
                for label in if ja {
                    ["今回だけ試す", "有効にする", "閉じる"]
                } else {
                    ["Try once", "Enable mode", "Dismiss"]
                } {
                    let rect = h.get_by_label(label).rect();
                    let y = *baseline.get_or_insert(rect.center().y);
                    assert!(
                        (rect.center().y - y).abs() < 3. && rect.height() < 40.,
                        "{label} wrapped at {size:?}"
                    );
                    assert!(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, size)
                            .shrink(32.)
                            .contains_rect(rect),
                        "{name} {label} {rect:?}"
                    );
                }
            }
            if let Some(dir) = &shots {
                fs::create_dir_all(dir).unwrap();
                let locale = if ja { "ja" } else { "en" };
                h.render()
                    .unwrap()
                    .save(dir.join(format!("{id}-{locale}-{}-{name}.png", size.x)))
                    .unwrap();
            }
        }
    }
    lang::select(false);
}

#[test]
fn prompt_choices_turn_avx2_off_for_their_launch() {
    let f = Fixture::new("avx2");
    let mut app = f.app("rac1", "0.7.0");
    app.cfg.avx2_skinning = true;
    assert!(app.launch_avx2(Launch::Play));
    assert!(!app.launch_avx2(Launch::TryOnce));
    app.save_compatibility(SkinningChoice::Enabled);
    assert!(!app.launch_avx2(Launch::Play));
    app.cfg.avx2_skinning = false;
    assert!(!app.launch_avx2(Launch::Play));
    // v0.7.1: no prompt, the checkbox alone decides
    let mut new = f.app("rac1", "0.7.1");
    new.cfg.avx2_skinning = true;
    assert!(new.launch_avx2(Launch::TryOnce));
    assert!(new.launch_avx2(Launch::Play));
}
