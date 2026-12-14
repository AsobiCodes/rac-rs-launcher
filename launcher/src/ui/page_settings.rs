//! The Settings tab: the options file of the game as plain rows (graphics, the enhanced picture, gameplay, language) and the Advanced box.
//! Every click is saved at once (atomic write of player\pc_options.txt); the game reads it at its next start.
use super::rows::{self, Group, Kind, Row};
use super::state::{App, View};
use super::theme;
use crate::gating;
use crate::pcopts::Options;
use crate::platform;
use egui::{ScrollArea, Ui, Vec2};

/// Why the rows are greyed while the game runs (the game reads the options at start and writes its own back at exit).
const LOCKED_NOTE: &str = "The game is running. Close the game to change settings.";

/// The line under the intro while the game runs; none when the profile header (`profile_header`) already says it.
fn lock_note(running: bool, header_shown: bool) -> Option<&'static str> {
    (running && !header_shown).then_some(LOCKED_NOTE)
}

impl App {
    /// The options file the page edits: the selected profile's (the game's own file when the install has no profiles yet).
    fn options_path(&self) -> std::path::PathBuf {
        if self.profile_id.is_empty() {
            self.rac1().options_path(&self.root)
        } else {
            self.profiles.options_file(&self.profile_id)
        }
    }

    pub fn save_options(&mut self) {
        // never while the game runs: it writes its own options back at exit (copy_back), which would drop this change
        if self.read_only() {
            self.toast(LOCKED_NOTE, true);
            // the refused click already changed the rows in memory: back to what the file holds, or a later save would write it
            self.options = Options::load(&self.options_path());
            return;
        }
        let p = self.options_path();
        if let Err(e) = self.options.store(&p) {
            self.toast(format!("Your settings could not be saved: {e}"), true);
            self.options = Options::load(&p);
        }
    }

    pub fn show_settings(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(theme::bold("Settings", 22.0));
            self.compatibility_setting(ui);
            self.avx2_setting(ui);
            ui.label(theme::muted(if self.is_rac2() {
                "The options of the game's own Options menu, plus a few extra settings that only the launcher has. Resolution, the Graphics Preset and the key bindings are set in the game. Your choice is saved at once in the profile and used the next time the game starts."
            } else {
                "Every option of the game's own Options menu, plus extra settings for more control that only the launcher has. Your choice is saved at once in the profile and used the next time the game starts."
            }));
            ui.add_space(4.0);
            let header = !self.profile_id.is_empty();
            if header {
                self.profile_header(ui);
            }
            if let Some(n) = lock_note(self.read_only(), header) {
                ui.label(super::lang::rich(n).color(theme::ORANGE).size(13.5));
            }
            ui.add_space(6.0);
            if !self.is_rac2() {
                self.settings_presets(ui);
            }
            self.settings_group(ui, "Graphics", Group::Graphics, None);
            self.settings_group(ui, "Screen and HUD", Group::Display, None);
            let enhanced = rows::lighting_enhanced(&self.options);
            let note = if enhanced { None } else { Some("These effects are part of the Enhanced picture. Set Lighting to Enhanced above to use them.") };
            self.settings_group(ui, "Enhanced picture", Group::Enhanced, note);
            self.settings_group(ui, "Camera and aiming", Group::Camera, None);
            self.settings_group(ui, "Gameplay", Group::Gameplay, None);
            let controls = Some(if self.is_rac2() {
                "Key and mouse binding is set in the game (Options > Controls). This file keeps your bindings as they are."
            } else {
                "Key and button binding is set in the game: Options > Controls. Reversing the camera (Left / Right, Up / Down) is set there too: the game keeps it in its save, not in this options file."
            });
            self.settings_group(ui, "Controls", Group::Controls, controls);
            self.settings_group(ui, "Language", Group::Language, None);
            self.settings_advanced(ui);
            ui.add_space(12.0);
        });
    }

    fn settings_group(&mut self, ui: &mut Ui, title: &str, group: Group, note: Option<&str>) {
        ui.add_space(8.0);
        ui.label(theme::bold(title, 17.0).color(theme::ORANGE));
        if let Some(n) = note {
            ui.label(super::lang::rich(n).color(theme::MUTED).size(13.0));
        }
        let dim = group == Group::Enhanced && note.is_some();
        let ro = self.read_only();
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            if dim {
                ui.set_opacity(0.55);
            }
            let list: Vec<&'static Row> = super::rows_rc2::rows_for(self.rac1().id, &self.info.local_version, group);
            let n = list.len();
            for (i, row) in list.into_iter().enumerate() {
                ui.add_enabled_ui(!ro, |ui| self.settings_row(ui, row));
                if i + 1 < n {
                    ui.add_space(2.0);
                    ui.separator();
                    ui.add_space(2.0);
                }
            }
        });
    }

    /// (file value, label) of every choice of a row, in display order (rows without a fixed list give none).
    fn row_values(row: &Row) -> Vec<(&'static str, &'static str)> {
        match row.kind {
            Kind::Choice(list) => list.to_vec(),
            Kind::Strafe => rows::STRAFE_VALUES.to_vec(),
            Kind::Strafe3 => rows::STRAFE3_VALUES.to_vec(),
            Kind::Culling => rows::CULLING_VALUES.to_vec(),
            Kind::Camera | Kind::Percent(_) => Vec::new(),
        }
    }

    fn row_labels(row: &Row) -> Vec<&'static str> {
        match row.kind {
            Kind::Choice(list) => list.iter().map(|(_, l)| *l).collect(),
            Kind::Camera => rows::CAMERA_LABELS.to_vec(),
            Kind::Strafe => rows::STRAFE_VALUES.iter().map(|(_, l)| *l).collect(),
            Kind::Strafe3 => rows::STRAFE3_VALUES.iter().map(|(_, l)| *l).collect(),
            Kind::Culling => rows::CULLING_VALUES.iter().map(|(_, l)| *l).collect(),
            Kind::Percent(_) => Vec::new(),
        }
    }

    fn settings_row(&mut self, ui: &mut Ui, row: &'static Row) {
        let total = ui.available_width();
        let labels = Self::row_labels(row);
        let need = match row.kind {
            Kind::Percent(_) => f32::MAX,
            _ => theme::segmented_width(ui, &labels),
        };
        let stack = need > total * 0.5;
        let label_w = if stack { total } else { total - need - 20.0 };
        let mut picked: Option<usize> = None;
        let mut speed: Option<Option<u32>> = None;
        // values of this row that the game version ignores (per-value rows of the gating table): greyed segments, with the reason
        let values = Self::row_values(row);
        let version = self.gate_version();
        let locked: Vec<bool> = values.iter().map(|(v, _)| !gating::value_available(&version, row.key, v)).collect();
        let value_note = gating::value_needs_text(&version, row.key, &values);
        let mut control = |ui: &mut Ui, this: &App| match row.kind {
            Kind::Percent(range) => speed = Self::percent_control(ui, this, row, range),
            Kind::Culling => picked = theme::segmented_gated(ui, row.key, row.label, &labels, Some(rows::culling_index(&this.options, &version)), &locked),
            _ => {
                let cur = if this.is_rac2() { super::rows_rc2::current_index(&this.options, row) } else { rows::current_index(&this.options, row) };
                picked = theme::segmented_gated(ui, row.key, row.label, &labels, cur, &locked)
            }
        };
        // an option this game version does not know yet: greyed, with the reason
        let needs = gating::needs_text(&version, row.key).or_else(|| if self.is_rac2() && self.info.installed { gating::rac2_needs_text(&self.info.local_version, row.key) } else { None }); // [b134 F2] R&C 2 v0.3.0 knows no Weapon effects / Lava / Pop-ups row
        let known = needs.is_none();
        // a row the other options switch off for now (Upscale quality while the Upscaler is Off, ...): dimmed, still usable, with the reason
        let inactive = rows::inactive_note(&self.options, row.key).filter(|_| known);
        let label = |ui: &mut Ui| {
            ui.label(theme::bold(row.label, 15.5));
            ui.label(theme::muted(row.help));
            if let Some(n) = needs.as_ref().or(value_note.as_ref()) {
                ui.label(super::lang::rich(n.clone()).color(theme::ORANGE).size(13.0));
            } else if let Some(n) = inactive {
                ui.label(super::lang::rich(n).color(theme::ORANGE).size(13.0));
            }
        };
        if !known || inactive.is_some() {
            ui.set_opacity(0.55);
        }
        if stack {
            ui.vertical(|ui| {
                label(ui);
                ui.add_enabled_ui(known, |ui| control(ui, self));
            });
        } else {
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(label_w, 10.0), egui::Layout::top_down(egui::Align::Min), label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add_enabled_ui(known, |ui| control(ui, self)));
            });
        }
        if let Some(i) = picked {
            // R&C 1 only: R&C 2 reads a missing Fur / Fire / Smoke line as High whatever the other rows say, so there is nothing to pin
            if !self.is_rac2() {
                super::presets::pin_before_change(&mut self.options, &version, row.key);
            }
            match row.kind {
                Kind::Culling => rows::choose_culling(&mut self.options, i),
                _ => rows::choose(&mut self.options, row, i),
            }
            self.save_options();
        }
        if let Some(s) = speed {
            rows::set_percent(&mut self.options, row.key, s);
            self.save_options();
        }
    }

    /// A percent row's slider (Camera speed, Mouse speed, Lock-on strength, Metal reflections, HUD scale) and its "Use default" button.
    /// Returns the new value when the player changed it (Some(None) = back to default). Camera speed's default is the game's own
    /// Slow / Medium / Fast row, the others' the row's `default`.
    fn percent_control(ui: &mut Ui, this: &App, row: &Row, range: rows::Pct) -> Option<Option<u32>> {
        let cur = rows::percent(&this.options, row.key);
        let mut out = None;
        ui.horizontal(|ui| {
            let mut pct = cur.unwrap_or(row.default.parse().unwrap_or(50)) as f32;
            ui.style_mut().visuals.selection.bg_fill = theme::ORANGE;
            ui.style_mut().spacing.slider_width = 220.0;
            let r = ui.add(egui::Slider::new(&mut pct, range.min as f32..=range.max as f32).step_by(range.step as f64).show_value(false));
            r.widget_info(|| egui::WidgetInfo::slider(true, pct as f64, row.label));
            if r.changed() {
                out = Some(Some(pct.round() as u32));
            }
            let (txt, col) = match cur {
                Some(p) => (format!("{p}%"), theme::TEXT),
                None if row.default.is_empty() => ("Game's own setting".to_string(), theme::MUTED),
                None => (format!("Default ({}%)", row.default), theme::MUTED),
            };
            ui.label(super::lang::rich(txt).color(col).size(14.0));
            if cur.is_some() && theme::button(ui, "Use default") {
                out = Some(None);
            }
        });
        out
    }

    fn settings_advanced(&mut self, ui: &mut Ui) {
        ui.add_space(8.0);
        ui.label(theme::bold("Advanced", 17.0).color(theme::ORANGE));
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if theme::button(ui, "Open game folder") {
                    platform::open_path(&self.root);
                }
                if theme::button(ui, "Open game log") {
                    let log = crate::play::log_file(&self.root);
                    if log.is_file() {
                        platform::open_path(&log);
                    } else {
                        self.toast("There is no log yet. It is made the first time you play.", false);
                    }
                }
                if theme::button(ui, "Open log folder") {
                    if let Err(e) = crate::play::open_logs(&self.root) {
                        self.toast(format!("The log folder could not be opened: {e}"), true);
                    }
                }
                if theme::button(ui, if cfg!(windows) { "Create desktop shortcut" } else { "Add to applications menu" }) {
                    match self.create_shortcut() {
                        Ok(p) => self.toast(format!("Shortcut created: {}", p.display()), false),
                        Err(e) => self.toast(format!("The shortcut could not be made: {e}"), true),
                    }
                }
            });
            self.steam_card(ui);
            if !self.is_backup() {
                ui.separator();
                ui.label(theme::bold("Repair / rebuild", 15.5));
                ui.label(theme::muted("Makes the game code again from your disc and builds the game again (about 15 minutes). Use it if the game does not start after something went wrong. Your saves and settings are kept."));
                if theme::button_enabled(ui, "Repair / rebuild...", !self.game_running()) {
                    self.tab = super::state::Tab::Play;
                    self.goto_repair();
                }
            }
            if self.show_toolchain_option && !self.is_backup() {
                ui.separator();
                ui.label(theme::bold("Tools for building the game", 15.5));
                let mut on = self.cfg.use_system_toolchain;
                let label = "Use my system's Rust and Python (advanced; needs gcc, pkg-config and the libasound and libudev development packages)";
                if ui.checkbox(&mut on, super::lang::tr(label)).changed() {
                    self.cfg.use_system_toolchain = on;
                    self.save_cfg();
                }
                ui.label(theme::muted("Off (the default): the launcher downloads the tools it needs and nothing is installed on your system. It applies the next time you install, update or repair."));
            }
            ui.separator();
            ui.label(theme::bold("Reset settings", 15.5));
            ui.label(theme::muted("Puts every option above back to the game's own default. Your saves are not touched."));
            // (a confirm box left open before Play stays shut while the game runs)
            if self.confirm_reset && !self.read_only() {
                ui.horizontal(|ui| {
                    if theme::button(ui, "Yes, reset everything") {
                        self.options.reset_all();
                        self.save_options();
                        self.confirm_reset = false;
                        self.toast("Settings are back to the defaults.", false);
                    }
                    if theme::button(ui, "Cancel") {
                        self.confirm_reset = false;
                    }
                });
            } else if theme::button_enabled(ui, "Reset to defaults...", !self.read_only()) {
                self.confirm_reset = true;
            }
        });
        let _ = View::Home;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_lock_line_only_while_the_game_runs_and_once() {
        assert_eq!(lock_note(false, false), None);
        assert_eq!(lock_note(false, true), None);
        // the profile header already says it: no second line
        assert_eq!(lock_note(true, true), None);
        assert_eq!(lock_note(true, false), Some(LOCKED_NOTE));
        assert!(LOCKED_NOTE.contains("Close the game to change settings"));
    }
}
