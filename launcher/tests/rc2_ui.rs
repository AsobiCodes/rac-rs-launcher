//! R&C 2 in the launcher, without a window: an R&C 2 install (its own exe) opens on its own page (Play, Settings, Mods, Achievements), the Settings
//! page shows R&C 2's rows (none of R&C 1's lock-on / wrench rows, no preset selector), a click is written to its pc_options.txt, and
//! PNGs of the pages go to RAC_LAUNCHER_SHOTS (default `..\shots_rc2`).
use egui::vec2;
#[allow(unused_imports)]
use rac_rs_launcher::ui::state_lib::AddDialog;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use rac_rs_launcher::ui::state::{App, Sel, Tab};
use rac_rs_launcher::ui::{theme, LauncherApp};
use std::path::PathBuf;

/// wgpu instances created at the same moment on several test threads crash the Vulkan loader (same lock as tests/ui_shots.rs): one test at a time.
static GPU: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn rc2_install(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("racl_rc2_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (f, t) in [
        ("build/release/rac2-play.exe", "x"),
        ("Play.cmd", "x"),
        ("setup.ps1", "x"),
        ("rc.iso", "disc"),
        ("VERSION", "0.1.0\n"),
        ("generated/built_version.txt", "0.1.0\n"),
        ("player/pc_options.txt", "version=1\nlighting=enhanced\nkbm=x:y\n"),
    ] {
        let p = root.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    std::fs::write(root.join("generated/play.cfg"), format!("iso={}\n", root.join("rc.iso").display())).unwrap();
    root
}

fn harness(root: &PathBuf, tab: Tab, h: f32) -> Harness<'static, LauncherApp> {
    let mut app = App::new(root.clone(), Some(root.join("_no_remote").to_string_lossy().to_string()));
    app.covers.dir = Some(root.join("_no_covers"));
    app.sel = Sel::Game("rac2");
    app.tab = tab;
    Harness::builder().with_size(vec2(1100.0, h)).with_context_setup(|ctx| theme::apply(ctx)).build_ui_state(|ui, la: &mut LauncherApp| la.draw(ui), LauncherApp::new(app))
}

fn shot(h: &mut Harness<'static, LauncherApp>, name: &str) {
    let d = std::env::var_os("RAC_LAUNCHER_SHOTS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../shots_rc2")));
    let _ = std::fs::create_dir_all(&d);
    h.run();
    h.render().expect("offscreen render").save(d.join(name)).unwrap();
}

#[test]
fn an_rc2_folder_opens_as_rc2_with_play_settings_mods_and_achievements() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let root = rc2_install("play");
    let mut h = harness(&root, Tab::Play, 760.0);
    h.run();
    {
        let app = &h.state().app;
        assert!(app.info.installed && app.is_rac2());
        assert_eq!(app.tab, Tab::Play);
        assert!(app.info.local_version == "0.1.0");
    }
    shot(&mut h, "rc2_play.png");
    // "Report a problem" offers both games' issue pages (user 2026-11-28), not R&C 1's only
    assert!(h.query_by_label("Report a problem:").is_some(), "report label");
    assert!(h.query_by_label("RAC-RS 1").is_some() && h.query_by_label("RAC-RS 2").is_some(), "both report links");
    // the Achievements tab is open; on this 0.1.0 install it shows the "needs game version 0.2.0" card (not a locked tab)
    assert!(h.query_by_label("Page: Mods").is_some() && h.query_by_label("Page: Achievements").is_some());
    h.get_by_label("Page: Achievements").click();
    h.run();
    assert_eq!(h.state().app.tab, Tab::Achievements);
    assert!(h.query_by_label_contains("Needs game version 0.2.0 or newer").is_some());
    shot(&mut h, "rc2_achievements_old.png");
    h.get_by_label("Page: Play").click();
    h.run();
    // the Mods tab opens; on this 0.1.0 install its page says the game needs 0.2.0 for mods (R&C2's own numbers, not R&C1's 0.4.0)
    h.get_by_label("Page: Mods").click();
    h.run();
    assert_eq!(h.state().app.tab, Tab::Mods);
    assert!(h.query_by_label_contains("Needs game version 0.2.0 or newer").is_some());
    assert!(h.query_by_label_contains("0.4.0").is_none());
    shot(&mut h, "rc2_mods_old.png");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn rc2_settings_show_rc2_rows_and_write_pc_options() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let root = rc2_install("settings");
    let mut h = harness(&root, Tab::Settings, 7000.0);
    h.run();
    assert!(h.unnamed_widgets().is_empty(), "{:?}", h.unnamed_widgets());
    for shown in ["Subtitles", "Key names in prompts", "Strafe aiming", "Volumetric fog", "Stick dead zone"] {
        assert!(h.query_by_label(shown).is_some(), "{shown} is missing");
    }
    // "Buy all ammo": R&C 2 ignores the line (its vendor always has the row), so the page has no switch for it
    for hidden in ["Lock-on strength", "Wrench throw", "Supporter drawings", "Auto-equip gadgets", "Graphics quality", "Buy all ammo"] {
        assert!(h.query_by_label(hidden).is_none(), "{hidden} must not be on R&C 2's page");
    }
    // a click is written at once; nothing is greyed by an R&C 1 version
    h.get_by_label("Subtitles").click();
    h.run();
    let text = std::fs::read_to_string(root.join("profiles/default/pc_options.txt")).unwrap_or_default();
    assert!(text.contains("kbm=x:y"), "bindings stay: {text}");
    shot(&mut h, "rc2_settings.png");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn rc2_install_page_and_new_install_form_shots() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    // an unpacked R&C 2 tree that is not set up yet: the pick-your-disc page names R&C 2 and its PAL disc
    let root = std::env::temp_dir().join(format!("racl_rc2_inst_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("VERSION"), "0.1.0\n").unwrap();
    std::fs::write(root.join("setup.ps1"), "param([string]$Game = 'rac2')").unwrap();
    let mut h = harness(&root, Tab::Play, 760.0);
    h.run();
    assert!(h.state().app.is_rac2() && !h.state().app.info.installed);
    shot(&mut h, "rc2_install.png");
    // Library > New install with the game choice on R&C 2 (no network: a missing test folder = "not released yet")
    h.state_mut().app.net.game_src = rac_rs_launcher::releases::ReleaseSource::Folder(root.join("_none"));
    h.state_mut().app.set_new_game("rac2");
    h.state_mut().app.sel = Sel::Library;
    h.state_mut().app.lib_ui.dialog = Some(rac_rs_launcher::ui::state_lib::AddDialog::New { text: "D:/Games/Ratchet & Clank 2".into() });
    h.run();
    std::thread::sleep(std::time::Duration::from_millis(500));
    shot(&mut h, "rc2_new_install.png");
    let _ = std::fs::remove_dir_all(&root);
}

/// A game without an install, clicked in the sidebar: the Library shows that game only (no card of the other game, no game choice in
/// "New install"); the Library entry of the sidebar shows everything again.
#[test]
fn library_of_a_game_without_install_shows_only_that_game() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let root = rc2_install("only");
    let mut h = harness(&root, Tab::Play, 760.0);
    h.run();
    assert!(h.state().app.library.entries.iter().all(|e| e.game == "rac2"), "the test install is R&C 2");
    // the other game (R&C 1) has no install here: its sidebar line opens the Library for R&C 1 only
    h.state_mut().app.net.game_src = rac_rs_launcher::releases::ReleaseSource::Folder(root.join("_none"));
    h.state_mut().app.open_library_for("rac1");
    h.run();
    {
        let a = &h.state().app;
        assert_eq!(a.sel, Sel::Library);
        assert_eq!(a.lib_ui.only_game, Some("rac1"));
        assert_eq!(a.net.new_game, "rac1");
        assert!(matches!(a.lib_ui.dialog, Some(AddDialog::New { .. })), "the New install form is open");
    }
    assert!(h.query_by_label("Remove from list").is_none(), "no install card of the other game");
    assert!(h.query_by_label("Game").is_none(), "no game choice");
    assert!(h.query_by_label("Download the game").is_some() || h.query_by_label("Use this folder").is_some());
    shot(&mut h, "rc2_library_one_game.png");
    // the whole Library again
    h.state_mut().app.goto_library();
    h.run();
    assert_eq!(h.state().app.lib_ui.only_game, None);
    assert!(h.query_by_label("Remove from list").is_some(), "the R&C 2 install card is back");
    assert!(h.query_by_label("Game").is_some(), "the game choice is back");
    let _ = std::fs::remove_dir_all(&root);
}

/// R&C 2 0.2.0: the Mods tab is open and lists a texture pack that sits in the install's mods folder (a launcher pack with a mod.json,
/// kind textures, game rac2); no "needs game version" notice.
#[test]
fn rc2_0_2_mods_page_lists_a_texture_pack() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let root = rc2_install("texpack");
    for f in ["VERSION", "generated/built_version.txt"] {
        std::fs::write(root.join(f), "0.2.0\n").unwrap();
    }
    let pack = root.join("mods/rc2hdtest");
    std::fs::create_dir_all(pack.join("textures")).unwrap();
    std::fs::write(pack.join("textures/0123456789abcdef-00000007.png"), [0x89u8, b'P', b'N', b'G']).unwrap();
    std::fs::write(
        pack.join("mod.json"),
        r#"{"format":1,"id":"rc2hdtest","name":"RC2 HD Test Pack","game":"rac2","kind":"textures","serials":["SCUS-97268"],"source":"pcsx2"}"#,
    )
    .unwrap();
    let mut h = harness(&root, Tab::Mods, 800.0);
    h.run();
    assert!(h.state().app.is_rac2() && h.state().app.info.local_version == "0.2.0");
    assert_eq!(h.state().app.tab, Tab::Mods);
    assert!(h.query_by_label_contains("Needs game version").is_none(), "0.2.0 opens the Mods page");
    assert!(h.query_all_by_label_contains("RC2 HD Test Pack").next().is_some(), "the pack is listed");
    shot(&mut h, "rc2_mods_texture_pack.png");
    let _ = std::fs::remove_dir_all(&root);
}

/// An R&C 2 0.2.0 install with an `achievements.json` of the game in its player folder (ids from the game's list, `src/rac2/ach.rs` DEFS):
/// the tab is open, totals and entries show, and a picture goes to `rc2_achievements.png`.
#[test]
fn rc2_0_2_achievements_tab_lists_the_game_file() {
    let _gpu = GPU.lock().unwrap_or_else(|e| e.into_inner());
    let root = rc2_install("ach");
    for f in ["VERSION", "generated/built_version.txt"] {
        std::fs::write(root.join(f), "0.2.0\n").unwrap();
    }
    std::fs::write(
        root.join("player/achievements.json"),
        r#"{"version":1,"game":"rac2","updated":"2026-11-27T12:00:00Z","achievements":[
        {"id":"he_went_commando","name":"He Went Commando","description":"Obtain all the other achievements","grade":"platinum","hidden":false,"unlocked":false},
        {"id":"platinum_power","name":"Platinum Power","description":"Collect all 40 Platinum Bolts","grade":"gold","hidden":false,"unlocked":false,"progress":12,"progress_max":40},
        {"id":"nano_max","name":"Nano Max","description":"Max out your nanotech","grade":"silver","hidden":false,"unlocked":true,"unlocked_at":"2026-11-27T11:30:00Z"},
        {"id":"snow_dan","name":"Snow Dan","description":"A trophy of the game","grade":"bronze","hidden":false,"unlocked":true,"unlocked_at":"2026-11-27T11:45:00Z"},
        {"id":"a_future_trophy","name":"A Future Trophy","description":"Has no picture yet","grade":"bronze","hidden":false,"unlocked":false}]}"#,
    )
    .unwrap();
    let mut h = harness(&root, Tab::Achievements, 800.0);
    h.run();
    assert!(h.state().app.is_rac2() && h.state().app.info.local_version == "0.2.0");
    assert_eq!(h.state().app.tab, Tab::Achievements, "the tab is open for 0.2.0");
    assert!(h.query_by_label_contains("Needs game version").is_none());
    assert!(h.query_by_label_contains("2 of 5 unlocked").is_some(), "totals");
    for shown in ["Platinum Power", "Nano Max", "A Future Trophy"] {
        assert!(h.query_all_by_label_contains(shown).next().is_some(), "{shown} is listed");
    }
    shot(&mut h, "rc2_achievements.png");
    // the file the page watches is the game's player folder one
    let want = root.join("player").join("achievements.json");
    assert_eq!(rac_rs_launcher::achievements::file_path(&root, rac_rs_launcher::games::game_by_id("rac2").unwrap()), want);
    // no file yet: the empty page speaks for R&C 2 (no "this game version has none")
    std::fs::remove_file(&want).unwrap();
    let mut h2 = harness(&root, Tab::Achievements, 800.0);
    h2.run();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    h2.run();
    assert!(h2.query_by_label_contains("or the game has not written its achievements.json yet").is_some());
    assert!(h2.query_by_label_contains("this game version has none").is_none());
    let _ = std::fs::remove_dir_all(&root);
}
