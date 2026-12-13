//! Presentation-only localisation. IDs, profile files and setup protocol stay in English.
#[path = "ja.rs"]
mod ja;
use super::{state::App, theme};
use egui::{Color32, FontId, RichText, Sense, Ui, Vec2};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::LazyLock;

thread_local! { static JAPANESE: Cell<bool> = const { Cell::new(false) }; }
pub fn select(japanese: bool) {
    JAPANESE.set(japanese);
}

pub fn japanese() -> bool {
    JAPANESE.get()
}

static LABELS: LazyLock<HashMap<&str, &str>> =
    LazyLock::new(|| ja::LABELS.iter().copied().collect());

pub fn rich(text: impl Into<String>) -> RichText {
    RichText::new(tr(text))
}

pub fn tr(text: impl Into<String>) -> String {
    let source = text.into();
    if !JAPANESE.get() || source.is_empty() {
        return source;
    }
    if let Some(t) = translate(&source) {
        return t;
    }
    if source.contains('\n') {
        return source
            .split('\n')
            .map(|s| {
                translate(s)
                    .or_else(|| translate(&format!("\n\n{s}")))
                    .unwrap_or_else(|| s.into())
            })
            .collect::<Vec<_>>()
            .join("\n");
    }
    source
}

fn translate(source: &str) -> Option<String> {
    translate_nested(source, 0)
}

fn translate_nested(source: &str, level: usize) -> Option<String> {
    if let Some(t) = LABELS.get(source) {
        return Some(t.to_string());
    }
    if level >= 3 || source.is_empty() {
        return None;
    }
    if source.contains(" or ")
        && (source.starts_with("PAL / Europe v") || source.chars().next()?.is_numeric())
    {
        return Some(
            source
                .split(" or ")
                .map(|s| LABELS.get(s).copied().unwrap_or(s))
                .collect::<Vec<_>>()
                .join(" または "),
        );
    }
    for &(parts, template) in ja::MESSAGES {
        if let Some(out) = render(source, parts, template, level) {
            return Some(out);
        }
    }
    None
}

// Capture substitutions between fixed literal parts of a formatted launcher message.
// Expand only the Japanese template. A path containing "{1}" must survive unchanged.
fn render(source: &str, parts: &[&str], template: &str, level: usize) -> Option<String> {
    let mut body = source.strip_prefix(parts[0])?.strip_suffix(parts.last()?)?;
    let mut args = Vec::with_capacity(parts.len() - 1);
    for sep in &parts[1..parts.len() - 1] {
        let (value, rest) = body.split_once(sep)?;
        args.push(value);
        body = rest;
    }
    args.push(body);
    let mut output = String::new();
    let mut tail = template;
    while let Some((literal, rest)) = tail.split_once('{') {
        let (index, after) = rest.split_once('}')?;
        let value = *args.get(index.parse::<usize>().ok()?)?;
        output.push_str(literal);
        // Some launcher messages embed another message. Keep arbitrary paths and names opaque.
        let nested = matches!(
            parts[0],
            "Update check: "
                | "The mod list could not be saved: "
                | "A backup is not possible: "
                | "Needs about "
                | "This mod cannot be switched on: "
                | "Not added: "
                | "The launcher update was not installed: "
                | "The step '"
                | "The settings of \""
                | "Unreadable: "
                | "The package\'s "
                | "Loader "
                | "The sound library ALSA is missing"
                | "The device library libudev is missing"
        ) || value.starts_with("PAL / Europe v")
            || value.starts_with("This takes about ")
            || value.starts_with("The game cannot start yet: ")
            || parts
                .last()
                .is_some_and(|s| *s == " The update runs without a backup.");
        if let Some(t) = nested.then(|| translate_nested(value, level + 1)).flatten() {
            output.push_str(&t);
        } else {
            output.push_str(LABELS.get(value).copied().unwrap_or(value));
        }
        tail = after;
    }
    output.push_str(tail);
    Some(output)
}

pub fn flags(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (jp, title) in [(false, "English"), (true, "日本語")] {
            let (r, resp) = ui.allocate_exact_size(Vec2::new(98., 32.), Sense::click());
            let selected = jp == app.cfg.japanese;
            resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, title)
            });
            let p = ui.painter();
            p.rect_filled(
                r,
                7.,
                if selected || resp.hovered() {
                    theme::CARD_HI
                } else {
                    theme::CARD
                },
            );
            if selected || resp.has_focus() {
                p.rect_stroke(
                    r,
                    7.,
                    egui::Stroke::new(1.5, theme::ORANGE),
                    egui::StrokeKind::Inside,
                );
            }
            let flag = egui::Rect::from_min_size(r.min + Vec2::new(8., 8.), Vec2::new(24., 16.));
            let p = p.with_clip_rect(flag.intersect(p.clip_rect()));
            let red = Color32::from_rgb(196, 16, 48);
            if jp {
                p.rect_filled(flag, 0., Color32::WHITE);
                p.circle_filled(flag.center(), 4.8, red);
            } else {
                p.rect_filled(flag, 0., Color32::from_rgb(1, 33, 105));
                for (width, col) in [(3.2, Color32::WHITE), (1.4, red)] {
                    p.line_segment([flag.left_top(), flag.right_bottom()], (width, col));
                    p.line_segment([flag.right_top(), flag.left_bottom()], (width, col));
                }
                for (width, col) in [(5., Color32::WHITE), (3., red)] {
                    p.line_segment([flag.left_center(), flag.right_center()], (width, col));
                    p.line_segment([flag.center_top(), flag.center_bottom()], (width, col));
                }
            }
            ui.painter().text(
                r.left_center() + Vec2::new(38., 0.),
                egui::Align2::LEFT_CENTER,
                title,
                FontId::proportional(14.),
                theme::TEXT,
            );
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if !selected && resp.clicked() {
                app.cfg.japanese = jp;
                select(jp);
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Title(tr("RAC-RS Launcher")));
                app.net.pick = None;
                app.net.show_test = false;
                app.net.versions = Default::default();
                app.save_cfg();
                ui.ctx().request_repaint();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_and_preserve_parameters() {
        select(true);
        assert_eq!(tr("Settings"), "設定");
        assert_eq!(tr("Version 0.7.0"), "バージョン 0.7.0");
        assert_eq!(tr("Folder: C:/新規/{1}"), "フォルダー：C:/新規/{1}");
        assert_eq!(tr("3 of 10 unlocked"), "3 / 10 解除");
        for &(parts, template) in ja::MESSAGES {
            assert!(
                render(&parts.join("X"), parts, template, 0).is_some(),
                "{template}"
            );
        }
        select(false);
        assert_eq!(tr("Settings"), "Settings");
    }

    #[test]
    fn japanese_glyphs_include_every_local_label() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        ctx.run_ui(Default::default(), |ui| {
            let font = FontId::proportional(14.);
            ui.fonts_mut(|f| {
                for s in ja::LABELS
                    .iter()
                    .map(|x| x.1)
                    .chain(ja::MESSAGES.iter().map(|x| x.1))
                {
                    assert!(s.lines().all(|line| f.has_glyphs(&font, line)), "{s}");
                }
            });
        })
        .drop_without_applying_deltas();
    }
    #[test]
    fn startup_drop_and_nested_errors_are_localized() {
        select(true);
        assert_eq!(tr("Drop it here"), "ここにドロップ");
        assert_eq!(
            tr("The launcher could not start: GPU"),
            "ランチャーを起動できません：GPU"
        );
        assert!(
            tr("The launcher is already open. Look for its window in the taskbar.")
                .contains("起動中")
        );
        assert_eq!(tr("The step 'Build game' did not finish.\n\nClick Try again. If it keeps failing, click Copy details and share them when you ask for help."), "「ゲームをビルド」が完了しませんでした。\n\n再試行し、解決しない場合は詳細をコピーしてください。");
        let text = tr("The flags select the package for a new download (AsobiCodes/rac-rs2-jp). Both editions support PAL, USA and Japan discs in current releases. Existing installs keep their update source.");
        assert!(text.contains("AsobiCodes/rac-rs2-jp") && text.contains("欧州・北米・日本"));
        assert!(
            tr("Update check: the latest release \"v7\" is a draft or pre-release.")
                .contains("下書き")
        );
        assert!(tr("PAL / Europe v1.00 or USA v2.00 or Japan v1.00")
            .contains("北米版 v2.00 または 日本版"));
        select(false);
    }
    #[test]
    fn repositories_and_versions() {
        for (i, slug, min) in [(0, "rac-rs-jp", "0.7.0"), (1, "rac-rs2-jp", "0.4.0")] {
            let original = &crate::games::GAMES[i];
            let game = crate::games::edition(original, true);
            assert_eq!(game.repo, ("AsobiCodes", slug));
            assert_ne!(game.repo, crate::games::edition(original, false).repo);
            assert_eq!(game.zip_prefix, original.zip_prefix);
            assert_eq!(game.for_version(min).discs.len(), 3);
            for windows in [false, true] {
                assert_eq!(crate::game_dl::min_for(windows, game), min);
            }
        }
    }
}
#[cfg(test)]
mod interaction {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};
    #[test]
    fn language_click_persists_and_resets_release_picker() {
        let home =
            std::env::temp_dir().join(format!("launcher-localisation-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let mut app = App::new(home.clone(), Some(home.display().to_string()));
        app.net.pick = Some("0.3.0".to_string());
        let mut h = Harness::builder()
            .with_size(egui::vec2(236., 640.))
            .with_context_setup(theme::apply)
            .build_ui_state(|ui, a: &mut App| a.show_sidebar(ui), app);
        h.get_by_label("日本語").click();
        h.run();
        assert!(crate::cfg::LauncherCfg::load(&home).japanese);
        assert!(h.state().net.pick.is_none());
        assert_eq!(h.state().new_game_def().repo.1, "rac-rs-jp");
        h.get_by_label("English").click();
        h.run();
        assert!(!crate::cfg::LauncherCfg::load(&home).japanese);
        assert_eq!(h.state().new_game_def().repo.1, "rac-rs");
        let _ = std::fs::remove_dir_all(&home);
    }
}
