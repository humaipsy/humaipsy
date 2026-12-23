use crate::app_model::HumaiPsy;
use humaipsy_core::sync_ext::MutexExt;
use humaipsy_core::vault::MasterVault;
use eframe::egui;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;

mod panel_render;
mod settings_panel;
mod overview_chat;
mod shell;
mod vault_panel;

pub(crate) struct OllamaUiState {
	pub(crate) models: Arc<Mutex<Vec<String>>>,
	pub(crate) models_loading: Arc<Mutex<bool>>,
	pub(crate) model_selection_draft: String,
	pub(crate) model_set_status: String,
	pub(crate) test_status: Arc<Mutex<String>>,
	pub(crate) test_running: Arc<AtomicBool>,
}

impl Default for OllamaUiState {
	fn default() -> Self {
		Self {
			models: Arc::new(Mutex::new(Vec::new())),
			models_loading: Arc::new(Mutex::new(false)),
			model_selection_draft: String::new(),
			model_set_status: String::new(),
			test_status: Arc::new(Mutex::new(String::new())),
			test_running: Arc::new(AtomicBool::new(false)),
		}
	}
}

#[derive(Default)]
pub(crate) struct HumaiPsyUiState {
	pub(crate) ollama: OllamaUiState,
	/// Experiment/chat orchestration state for the Overview and Design tabs
	/// (current trial, chat rooms, participant ID, modal state). Owned here
	/// instead of process-global statics — see `overview_chat::panel::OverviewChatUiState`.
	pub(crate) overview_chat: overview_chat::panel::OverviewChatUiState,
}

/// Bundled so emoji in Ollama responses render identically on Windows and Linux,
/// instead of depending on OS-specific font files that may not be installed.
/// egui's text renderer only supports single-color glyph outlines (no COLR/CBDT
/// color tables), so this is the monochrome "Noto Emoji" family, not "Noto Color
/// Emoji" — glyphs are tinted with the surrounding text color rather than shown
/// in full color, but every standard emoji renders as its actual pictograph
/// instead of a missing-glyph box. License: SIL OFL 1.1, see assets/NotoEmoji-OFL.txt.
const EMOJI_FONT_BYTES: &[u8] = include_bytes!("../../assets/NotoEmoji-Regular.ttf");

fn prepare_shell(
	ctx: &egui::Context,
	theme_installed: &mut bool,
	emoji_fallback_installed: &mut bool,
) {
	if !*theme_installed {
		// Install the vn-ui typefaces and the HumaiPsy brand. The palette is applied
		// below from the Settings theme preference.
		vn_ui::fonts::install(ctx);
		vn_ui::theme::install(ctx, shell::BRAND);
		*theme_installed = true;
		return;
	}
	if !*emoji_fallback_installed {
		// The vn-ui fonts take effect on the pass after `set_fonts`. On this later
		// pass the active definitions are the vn-ui ones; add Noto Emoji behind each
		// family so an emoji in an Ollama reply still renders as its pictograph.
		let mut fonts = ctx.fonts(|f| f.definitions().clone());

		let emoji_font_name = "emoji-fallback".to_string();
		fonts.font_data.insert(
			emoji_font_name.clone(),
			egui::FontData::from_static(EMOJI_FONT_BYTES).into(),
		);
		for family in [
			egui::FontFamily::Proportional,
			egui::FontFamily::Monospace,
			vn_ui::fonts::semibold(),
		] {
			if let Some(family) = fonts.families.get_mut(&family) {
				family.push(emoji_font_name.clone());
			}
		}
		ctx.set_fonts(fonts);
		*emoji_fallback_installed = true;
	}
}

fn refresh_ollama_models_on_startup(
	humaipsy: &HumaiPsy,
	ui_state: &mut HumaiPsyUiState,
	ctx: &egui::Context,
) {
	if ui_state.ollama.models.lock_recover().is_empty()
		&& !*ui_state.ollama.models_loading.lock_recover()
	{
		*ui_state.ollama.models_loading.lock_recover() = true;
		let models_arc = ui_state.ollama.models.clone();
		let loading_arc = ui_state.ollama.models_loading.clone();
		let ctx = ctx.clone();
		let handle = humaipsy.rt_handle.clone();
		let ollama_host = humaipsy.ollama_host.clone();
		handle.spawn(async move {
			let models = humaipsy_core::ollama::fetch_ollama_models(&ollama_host)
				.await
				.unwrap_or_default();
			*models_arc.lock_recover() = models;
			*loading_arc.lock_recover() = false;
			ctx.request_repaint();
		});
	}
}

pub struct HumaiPsyApp {
	vault: MasterVault,
	humaipsy: HumaiPsy,
	ui_state: HumaiPsyUiState,
	theme_installed: bool,
	emoji_fallback_installed: bool,
	last_applied_dark: Option<bool>,
	rail_visible: bool,
	logo_texture: Option<egui::TextureHandle>,
}

impl HumaiPsyApp {
	pub fn new(rt_handle: Handle) -> Self {
		Self {
			vault: MasterVault::new(),
			humaipsy: HumaiPsy::new(rt_handle),
			ui_state: HumaiPsyUiState::default(),
			theme_installed: false,
			emoji_fallback_installed: false,
			last_applied_dark: None,
			rail_visible: true,
			logo_texture: None,
		}
	}
}

impl eframe::App for HumaiPsyApp {
	fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
		let ctx = ui.ctx().clone();
		prepare_shell(
			&ctx,
			&mut self.theme_installed,
			&mut self.emoji_fallback_installed,
		);

		let dark = shell::effective_dark(self.humaipsy.theme, &ctx);
		if self.last_applied_dark != Some(dark) {
			vn_ui::theme::apply(&ctx, dark);
			shell::align_widget_fills(&ctx);
			self.last_applied_dark = Some(dark);
		}
		vn_ui::theme::refresh_window_theme(&ctx);
		if self.logo_texture.is_none() {
			self.logo_texture = Some(shell::logo_texture(&ctx));
		}

		// The web dashboard (humaipsy-web) mirrors this flag on every request and
		// withholds content while locked — the vault itself lives here on
		// HumaiPsyApp, not on HumaiPsy, so this per-frame sync is what lets the
		// dashboard find out the lock state changed at all.
		self.humaipsy
			.vault_unlocked
			.store(self.vault.is_unlocked(), std::sync::atomic::Ordering::Relaxed);

		if !self.vault.is_unlocked() {
			egui::CentralPanel::default().show(ui, |ui| {
				ui.vertical_centered(|ui| {
					ui.add_space(40.0);
					vault_panel::show_unlock_ui(&mut self.vault, ui);
				});
			});
			return;
		}

		refresh_ollama_models_on_startup(&self.humaipsy, &mut self.ui_state, &ctx);

		if let Some(page) = shell::keyboard_page(&ctx) {
			self.humaipsy.active_tab = page.into();
		}

		// The top bar carries the air-gap notice, the Lock button and the rail
		// toggle. The theme switch is on Settings, not here.
		let mut lock_clicked = false;
		let air_gap_enabled = self.humaipsy.air_gap_enabled;
		let allow_local_ollama = self.humaipsy.allow_local_ollama;
		let busy = self
			.humaipsy
			.conversation_graph_running
			.load(std::sync::atomic::Ordering::Relaxed);
		if let Some(logo) = self.logo_texture.as_ref() {
			shell::top_bar(
				ui,
				logo,
				&mut self.rail_visible,
				&mut lock_clicked,
				air_gap_enabled,
				allow_local_ollama,
				busy,
			);
		}
		if self.rail_visible {
			shell::rail(ui, &mut self.humaipsy.active_tab);
		}
		let palette = vn_ui::theme::palette(&ctx);
		egui::CentralPanel::default()
			.frame(
				egui::Frame::new()
					.fill(palette.bg)
					.inner_margin(egui::Margin::symmetric(shell::CONTENT_MARGIN as i8, 16)),
			)
			.show(ui, |ui| {
				self.humaipsy.render_main_panel(ui, &mut self.ui_state);
			});
		if lock_clicked {
			self.vault.lock();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE_EMOJI: &str = "😀🚀❤👍🎉🤔";

	#[test]
	fn default_egui_fonts_are_missing_emoji_glyphs() {
		// Establishes the baseline this fix addresses: egui's stock fonts (used
		// before `prepare_shell` runs) don't cover Unicode emoji at all, so
		// without our bundled fallback these would render as missing-glyph boxes.
		let ctx = egui::Context::default();
		let mut has_emoji = false;
		let mut output = ctx.run_ui(Default::default(), |ui| {
			has_emoji = ui.ctx().fonts_mut(|f| f.has_glyphs(&egui::FontId::default(), SAMPLE_EMOJI));
		});
		output.textures_delta.clear();
		assert!(!has_emoji, "test fixture assumption changed: stock egui fonts now cover emoji");
	}

	#[test]
	fn bundled_emoji_font_covers_common_emoji_after_prepare_shell() {
		let ctx = egui::Context::default();
		let mut theme_installed = false;
		let mut emoji_fallback_installed = false;

		// `Context::set_fonts` only queues the new definitions until the next pass,
		// so the vn-ui fonts need one pass to land and the emoji fallback (added on
		// top of the active definitions) needs one more to be observable.
		let mut output = ctx.run_ui(Default::default(), |ui| {
			prepare_shell(
				ui.ctx(),
				&mut theme_installed,
				&mut emoji_fallback_installed,
			);
		});
		output.textures_delta.clear();
		assert!(theme_installed);
		assert!(!emoji_fallback_installed);

		let mut output = ctx.run_ui(Default::default(), |ui| {
			prepare_shell(
				ui.ctx(),
				&mut theme_installed,
				&mut emoji_fallback_installed,
			);
		});
		output.textures_delta.clear();
		assert!(emoji_fallback_installed);

		let mut has_emoji = false;
		let mut output = ctx.run_ui(Default::default(), |ui| {
			has_emoji = ui.ctx().fonts_mut(|f| f.has_glyphs(&egui::FontId::default(), SAMPLE_EMOJI));
		});
		output.textures_delta.clear();
		assert!(
			has_emoji,
			"bundled NotoEmoji fallback should cover common emoji on every platform"
		);
	}
}
