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
		// `vn_shell::launch::install` installs the vn-core brand and its fonts and
		// applies the suite palette. The shell applies the palette again every frame
		// its light/dark preference changes.
		vn_shell::launch::install(ctx, &shell::META, true);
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
	chrome: vn_shell::Chrome,
	theme_installed: bool,
	emoji_fallback_installed: bool,
}

impl HumaiPsyApp {
	pub fn new(rt_handle: Handle) -> Self {
		Self {
			vault: MasterVault::new(),
			humaipsy: HumaiPsy::new(rt_handle),
			ui_state: HumaiPsyUiState::default(),
			chrome: vn_shell::Chrome::new(
				shell::META,
				shell::Page::Overview,
				&vn_shell::prefs::WindowPrefs::default(),
			),
			theme_installed: false,
			emoji_fallback_installed: false,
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

		// The shared chrome's top bar carries the two things the old tab row did:
		// the air-gap policy notice and the Lock button. `Cell` lets the `Fn`
		// status closure report a click without borrowing the whole app.
		let lock_clicked = std::cell::Cell::new(false);
		let lock_signal = lock_clicked.clone();
		let air_gap_enabled = self.humaipsy.air_gap_enabled;
		let allow_local_ollama = self.humaipsy.allow_local_ollama;
		let busy = self
			.humaipsy
			.conversation_graph_running
			.load(std::sync::atomic::Ordering::Relaxed);
		let status = move |ui: &mut egui::Ui| {
			let palette = vn_ui::theme::palette(ui.ctx());
			if air_gap_enabled {
				let badge = if allow_local_ollama {
					"Air-gap: outbound HTTP disabled"
				} else {
					"Air-gap: outbound HTTP + Ollama disabled"
				};
				ui.label(
					egui::RichText::new(badge)
						.size(vn_ui::theme::CAPTION)
						.color(palette.warn),
				);
				ui.add_space(8.0);
			}
			if vn_ui::widgets::chip(ui, false, "Lock").clicked() {
				lock_signal.set(true);
			}
		};
		let view: vn_shell::View<'_, shell::Page> = vn_shell::View {
			status: Some(&status),
			busy,
			..Default::default()
		};

		let output = self.chrome.show(ui, &view, &mut |ui, page| {
			self.humaipsy.active_tab = page.into();
			self.humaipsy.render_main_panel(ui, &mut self.ui_state);
			Vec::<()>::new()
		});
		for event in output.events {
			match event {
				vn_shell::ShellEvent::SetScreen(page) => {
					self.humaipsy.active_tab = page.into();
				}
				vn_shell::ShellEvent::SetDark(_) | vn_shell::ShellEvent::DismissNotice => {}
			}
		}
		if lock_clicked.get() {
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
