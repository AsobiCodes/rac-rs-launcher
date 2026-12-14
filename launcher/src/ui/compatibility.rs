//! Optional workaround for low FPS or slow motion. The player chooses per game
//! version, across disc regions, profiles and installed copies in this library.
use super::{
    lang,
    state::{App, View},
    theme,
};
use crate::cfg::SkinningChoice;
use egui::Ui;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Launch {
    Play,
    TryOnce,
}

/// What the prompt asks of one launch. `Compatibility` (Try once, Enable mode) starts the game without AVX2 skinning even when
/// Settings > "AVX2 skinning (experimental)" is on; `Default` leaves it to that checkbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Skinning {
    Default,
    Compatibility,
}

impl App {
    // Both the files and the executable must belong to this exact release.
    // Use this same check when drawing the controls and starting the game.
    fn skinning_preference(&mut self) -> Option<&mut SkinningChoice> {
        if !self.info.installed || self.info.local_version != self.info.built_version {
            return None;
        }
        match (self.rac1().id, self.info.local_version.as_str()) {
            ("rac1", "0.7.0") => Some(&mut self.cfg.rac1_070_skinning),
            ("rac2", "0.4.0") => Some(&mut self.cfg.rac2_040_skinning),
            _ => None,
        }
    }

    pub(super) fn launch_skinning(&mut self, request: Launch) -> Skinning {
        match self.skinning_preference().copied() {
            Some(SkinningChoice::Enabled) => Skinning::Compatibility,
            Some(_) if request == Launch::TryOnce => Skinning::Compatibility,
            _ => Skinning::Default,
        }
    }

    /// The AVX2 value `play::start` gets for this launch: the checkbox, unless the prompt's choice turns it off.
    pub(super) fn launch_avx2(&mut self, request: Launch) -> bool {
        self.cfg.avx2_skinning && self.launch_skinning(request) == Skinning::Default
    }

    fn slowdown_heading(&self) -> &'static str {
        if self.is_rac2() {
            "Low FPS or slow motion after v0.4?"
        } else {
            "Low FPS or slow motion after v0.7?"
        }
    }

    pub(super) fn has_compatibility_prompt(&mut self) -> bool {
        self.info.iso_exists && self.skinning_preference().copied() == Some(SkinningChoice::Ask)
    }

    fn save_compatibility(&mut self, choice: SkinningChoice) {
        let Some(slot) = self.skinning_preference() else {
            return;
        };
        let previous = std::mem::replace(slot, choice);
        if self.cfg.try_store(&self.data_dir).is_err() {
            if let Some(slot) = self.skinning_preference() {
                *slot = previous;
            }
            self.toast(
                "Could not save compatibility mode. Check that launcher.cfg is writable.",
                true,
            );
        }
    }

    pub(super) fn compatibility_notice(&mut self, ui: &mut Ui) {
        let Some(choice) = self.skinning_preference().copied() else {
            return;
        };
        if choice == SkinningChoice::Dismissed || !self.info.iso_exists {
            return;
        }
        let idle = !self.game_running();
        ui.add_space(6.0);
        if choice == SkinningChoice::Enabled {
            ui.horizontal_wrapped(|ui| {
                theme::chip(ui, "Compatibility mode on", theme::BLUE);
                if theme::button_enabled(ui, "Turn off", idle) {
                    self.save_compatibility(SkinningChoice::Dismissed);
                }
            });
            return;
        }
        theme::card_colored(ui, theme::BLUE, |ui| {
            ui.set_width(ui.available_width());
            ui.label(theme::bold(self.slowdown_heading(), 16.0));
            ui.label(
                lang::rich("If the game runs normally, use Play and leave this off.").size(14.0),
            );
            ui.label(theme::muted("“Try once” starts the game without AVX2 skinning. Enable compatibility mode only if it helps."));
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                if theme::button_enabled(ui, "Try once", idle) {
                    self.view = View::Home;
                    self.launch(ui.ctx(), Launch::TryOnce);
                }
                if theme::button_enabled(ui, "Enable mode", idle) {
                    self.save_compatibility(SkinningChoice::Enabled);
                }
                if theme::link(ui, "Dismiss") {
                    self.save_compatibility(SkinningChoice::Dismissed);
                }
            });
        });
    }

    pub(super) fn compatibility_setting(&mut self, ui: &mut Ui) {
        let Some(choice) = self.skinning_preference().copied() else {
            return;
        };
        let mut on = choice == SkinningChoice::Enabled;
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let check = egui::Checkbox::new(&mut on, theme::bold("Compatibility mode", 15.0));
            if ui.add_enabled(!self.read_only(), check).changed() {
                self.save_compatibility(if on {
                    SkinningChoice::Enabled
                } else {
                    SkinningChoice::Dismissed
                });
            }
            ui.label(lang::rich(self.slowdown_heading()).size(14.0));
            ui.label(theme::muted("Leave this off if the game runs normally. When enabled, the launcher turns off AVX2 skinning for all profiles of this version."));
        });
        ui.add_space(6.0);
    }
}
