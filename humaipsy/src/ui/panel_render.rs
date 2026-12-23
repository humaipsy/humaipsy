use eframe::egui;

use crate::app_model::{HumaiPsy, MainPanelTab};
use crate::ui::HumaiPsyUiState;

impl HumaiPsy {
    /// Draw the page selected by the shell rail.
    ///
    /// The navigation chrome (the left rail, the top bar, the theme switch and
    /// the Lock button) now belongs to `vn-shell`; this function only draws the
    /// page itself, so each tab's existing controls and behaviour are unchanged.
    pub(crate) fn render_main_panel(&mut self, ui: &mut egui::Ui, ui_state: &mut HumaiPsyUiState) {
        match self.active_tab {
            MainPanelTab::Overview => {
                crate::ui::overview_chat::render_overview_panel(self, ui, ui_state);
            }
            MainPanelTab::Design => {
                crate::ui::overview_chat::render_design_panel(self, ui, ui_state);
            }
            MainPanelTab::Settings => {
                let ctx = ui.ctx().clone();
                self.render_settings_widgets(ui, &ctx, ui_state);
            }
        }
        crate::ui::overview_chat::render_experiment_modals(ui.ctx(), &mut ui_state.overview_chat);
    }
}
