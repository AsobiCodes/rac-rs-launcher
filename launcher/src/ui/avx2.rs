//! Settings > "AVX2 skinning (experimental)": an opt-in checkbox for R&C 1 and R&C 2 (not R&C 3). Off by default; the game gets
//! SKINFF_AVX2=0 or =1 from the one launch path (`play::start`). The setting is the launcher's own, for every profile and install.
use super::{lang, state::App, theme};
use egui::Ui;

#[cfg(test)]
mod tests;

pub(super) const WARNING: &str = "Uses newer AVX2 CPU instructions for character animation. WARNING: on some CPUs this causes extreme slowdown (very low FPS or slow motion). Leave it off unless you have tested it on your PC.";

/// R&C 1 and R&C 2 only.
pub(super) fn applies_to(game_id: &str) -> bool {
    matches!(game_id, "rac1" | "rac2")
}

impl App {
    fn avx2_applies(&self) -> bool {
        applies_to(self.rac1().id)
    }

    fn save_avx2(&mut self, on: bool) {
        let previous = std::mem::replace(&mut self.cfg.avx2_skinning, on);
        if self.cfg.try_store(&self.data_dir).is_err() {
            self.cfg.avx2_skinning = previous;
            self.toast("Could not save the AVX2 skinning setting. Check that launcher.cfg is writable.", true);
        }
    }

    pub(super) fn avx2_setting(&mut self, ui: &mut Ui) {
        if !self.avx2_applies() {
            return;
        }
        let mut on = self.cfg.avx2_skinning;
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let check = egui::Checkbox::new(&mut on, theme::bold("AVX2 skinning (experimental)", 15.0));
            if ui.add_enabled(!self.read_only() && !self.game_running(), check).changed() {
                self.save_avx2(on);
            }
            ui.label(lang::rich(WARNING).size(14.0).color(theme::ORANGE));
        });
        ui.add_space(6.0);
    }
}
