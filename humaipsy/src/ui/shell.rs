//! The application's own chrome, drawn with the shared `vn-ui` design kit.
//!
//! `vn-ui` supplies the palette, type, icons and widgets. The top bar and the
//! collapsible left rail are HumaiPsy's own (modelled on `vn-shell`'s chrome,
//! but with HumaiPsy's logo, its Lock button, a rail toggle, and no theme chip
//! in the bar — the theme picker lives on the Settings page). The page bodies
//! keep rendering through the existing `overview_chat` and `settings_panel`
//! code; this module only changes where they sit.

use eframe::egui::{self, Align, Align2, Layout, RichText, Sense, Ui, Vec2};
use vn_ui::Screen;
use vn_ui::icons::{self, Icon};
use vn_ui::theme::{self, Accent, Brand, Geometry, Mark};

use crate::app_model::{MainPanelTab, ThemePreference};

/// HumaiPsy's identity inside the vn-ui theme.
///
/// Only the accent and geometry are used now: the crystal `Mark` is a vn-core
/// brand mark and the top bar draws the HumaiPsy application logo instead.
pub(crate) const BRAND: Brand = Brand {
    name: "HumaiPsy",
    tagline: "Human–AI interaction experiments",
    accent: Accent::AZURE,
    mark: Mark::AZURE,
    geometry: Geometry::SPACIOUS,
};

pub(crate) const TOP_BAR_HEIGHT: f32 = 58.0;
pub(crate) const RAIL_WIDTH: f32 = 264.0;
pub(crate) const CONTENT_MARGIN: f32 = 20.0;

const TOP_BAR_LOGO_PNG: &[u8] = include_bytes!("../../assets/icon_window_bar.png");

/// Decode the bundled HumaiPsy application tile once, into an egui texture.
pub(crate) fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let decoded = image::load_from_memory(TOP_BAR_LOGO_PNG)
        .expect("the bundled HumaiPsy top-bar logo must decode");
    let rgba = decoded.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let colour_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(
        "humaipsy-top-bar-logo",
        colour_image,
        egui::TextureOptions::LINEAR,
    )
}

/// The three pages of the rail, in the order shown (and `Ctrl/Cmd+1..3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Overview,
    Design,
    Settings,
}

impl Screen for Page {
    const ALL: &'static [Self] = &[Self::Overview, Self::Design, Self::Settings];

    fn slug(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Design => "design",
            Self::Settings => "settings",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Design => "Design",
            Self::Settings => "Settings",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::Overview => "Run the chat and follow the current trial.",
            Self::Design => "Configure the conditions, agents and trial sequence.",
            Self::Settings => "Connect Ollama and choose where the experiment is recorded.",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Overview => Icon::Dashboard,
            Self::Design => Icon::Checklist,
            Self::Settings => Icon::Sliders,
        }
    }

    /// The pages draw their own headings and own the full window height (the
    /// chat transcript is its own scroll area), as they did under vn-shell.
    fn shows_header(self) -> bool {
        false
    }

    fn fills_width(self) -> bool {
        true
    }
}

impl From<Page> for MainPanelTab {
    fn from(page: Page) -> Self {
        match page {
            Page::Overview => Self::Overview,
            Page::Design => Self::Design,
            Page::Settings => Self::Settings,
        }
    }
}

impl From<MainPanelTab> for Page {
    fn from(tab: MainPanelTab) -> Self {
        match tab {
            MainPanelTab::Overview => Self::Overview,
            MainPanelTab::Design => Self::Design,
            MainPanelTab::Settings => Self::Settings,
        }
    }
}

/// Resolve Light / Dark / System to the `vn-ui` dark flag for this frame.
pub(crate) fn effective_dark(preference: ThemePreference, ctx: &egui::Context) -> bool {
    match preference {
        ThemePreference::Light => false,
        ThemePreference::Dark => true,
        ThemePreference::System => ctx
            .system_theme()
            .is_none_or(|system| system == egui::Theme::Dark),
    }
}

/// Align the stock egui widgets' fills with the vn-ui surfaces.
///
/// The pages broadly use `ui.button` / `Button::new` and `TextEdit`. vn-ui's
/// `theme::apply` maps the palette's `bg_fill` (used by frames and the
/// timestamp rows we set explicitly) but leaves `weak_bg_fill` — which is what
/// egui paints a button with — at the stock dark/light greys. Set those to the
/// palette's own accent tint, so every button in the app (the rail chips,
/// room buttons, chat transport controls, settings actions, modals) reads as
/// part of the vn-ui theme instead of a grey control from another design.
pub(crate) fn align_widget_fills(ctx: &egui::Context) {
    let palette = theme::palette(ctx);
    ctx.all_styles_mut(|style| {
        let widgets = &mut style.visuals.widgets;
        widgets.inactive.weak_bg_fill = palette.accent_bg;
        widgets.hovered.weak_bg_fill = palette.accent.gamma_multiply(0.35);
        widgets.active.weak_bg_fill = palette.accent.gamma_multiply(0.5);
        widgets.open.weak_bg_fill = palette.surface_3;
        widgets.inactive.bg_fill = palette.accent_bg;
        widgets.hovered.bg_fill = palette.accent.gamma_multiply(0.35);
        widgets.active.bg_fill = palette.accent.gamma_multiply(0.5);
        widgets.open.bg_fill = palette.surface_2;
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.accent_border);
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0, palette.accent);
        widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.accent);
    });
}

/// `Ctrl/Cmd+1..3` selects the same pages the rail shows, as vn-shell did.
pub(crate) fn keyboard_page(ctx: &egui::Context) -> Option<Page> {
    let index = ctx.input(|input| {
        if !input.modifiers.command {
            return None;
        }
        [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3]
            .iter()
            .position(|key| input.key_pressed(*key))
    });
    index.and_then(|index| Page::ALL.get(index).copied())
}

/// The top bar: HumaiPsy logo, the Lock chip and the rail toggle on the right.
///
/// The toggle is a plain chip next to Lock: `<<` hides the rail and `>>` brings
/// it back. The top bar always stays, and the theme switch is not here — it is
/// on the Settings page.
pub(crate) fn top_bar(
    ui: &mut Ui,
    logo: &egui::TextureHandle,
    rail_visible: &mut bool,
    lock_clicked: &mut bool,
    air_gap_enabled: bool,
    allow_local_ollama: bool,
    busy: bool,
) {
    let palette = theme::palette(ui.ctx());
    egui::Panel::top("humaipsy-top-bar")
        .exact_size(TOP_BAR_HEIGHT)
        .frame(
            egui::Frame::new()
                .fill(palette.surface)
                .inner_margin(egui::Margin::symmetric(18, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let logo_size = Vec2::splat(32.0);
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(logo.id(), logo_size))
                        .fit_to_exact_size(logo_size),
                );
                ui.add_space(9.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        RichText::new(BRAND.name)
                            .size(15.0)
                            .family(vn_ui::fonts::semibold())
                            .color(palette.text),
                    );
                    ui.label(
                        RichText::new(BRAND.tagline)
                            .size(10.5)
                            .color(palette.text_3),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if vn_ui::widgets::chip(ui, false, "Lock").clicked() {
                        *lock_clicked = true;
                    }
                    ui.add_space(8.0);
                    let label = if *rail_visible { "<<" } else { ">>" };
                    let toggle = vn_ui::widgets::chip(ui, false, label);
                    if toggle.clicked() {
                        *rail_visible = !*rail_visible;
                    }
                    toggle.on_hover_text(if *rail_visible {
                        "Hide the navigation rail"
                    } else {
                        "Show the navigation rail"
                    });

                    if busy {
                        ui.add_space(8.0);
                        ui.spinner();
                    }
                    if air_gap_enabled {
                        ui.add_space(8.0);
                        let badge = if allow_local_ollama {
                            "Air-gap: outbound HTTP disabled"
                        } else {
                            "Air-gap: outbound HTTP + Ollama disabled"
                        };
                        ui.label(
                            RichText::new(badge)
                                .size(theme::CAPTION)
                                .color(palette.warn),
                        );
                    }
                });
            });
        });
}

/// The left rail: the three pages on top and the pinned privacy foot.
///
/// It is only drawn while `rail_visible` is true; hiding it leaves the top bar
/// and gives the page the full window width.
pub(crate) fn rail(ui: &mut Ui, active: &mut MainPanelTab) {
    let palette = theme::palette(ui.ctx());
    egui::Panel::left("humaipsy-rail")
        .resizable(false)
        .exact_size(RAIL_WIDTH)
        .frame(
            egui::Frame::new()
                .fill(palette.surface)
                .inner_margin(egui::Margin::ZERO),
        )
        .show(ui, |ui| {
            egui::Panel::bottom("humaipsy-rail-foot")
                .exact_size(64.0)
                .frame(
                    egui::Frame::new()
                        .fill(palette.surface)
                        .inner_margin(egui::Margin::symmetric(18, 12)),
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        icons::inline(ui, Icon::Lock, 13.0, palette.ok);
                        ui.label(
                            RichText::new("Data stays on this computer")
                                .size(theme::CAPTION)
                                .color(palette.text_3),
                        );
                    });
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(format!(
                            "v{} \u{00B7} local only, no telemetry",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .size(theme::CAPTION)
                        .color(palette.text_4),
                    );
                });

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(4.0);
                    for &page in Page::ALL {
                        let selected = MainPanelTab::from(page) == *active;
                        if nav_row(ui, page, selected) {
                            *active = page.into();
                        }
                    }
                });
        });
}

/// One rail row, with the same painted/accessible treatment as vn-shell's rail.
fn nav_row(ui: &mut Ui, page: Page, selected: bool) -> bool {
    let palette = theme::palette(ui.ctx());
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, selected, page.label())
    });
    let activated = response.clicked()
        || (response.has_focus()
            && ui.input(|input| {
                input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
            }));
    if selected {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, palette.accent_bg);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            egui::CornerRadius::ZERO,
            palette.accent,
        );
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, palette.surface_2);
    }
    let colour = if selected {
        palette.accent
    } else {
        palette.text_2
    };
    icons::draw(
        ui.painter(),
        egui::Rect::from_min_size(
            egui::pos2(rect.left() + 18.0, rect.center().y - 7.5),
            Vec2::splat(15.0),
        ),
        if selected {
            palette.accent
        } else {
            palette.text_4
        },
        page.icon(),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 43.0, rect.center().y),
        Align2::LEFT_CENTER,
        page.label(),
        egui::FontId::proportional(13.0),
        colour,
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(2.0, palette.accent),
            egui::StrokeKind::Inside,
        );
    }
    let _ = response.on_hover_text(page.subtitle());
    activated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rail_has_the_three_existing_pages() {
        let labels: Vec<&str> = Page::ALL.iter().map(|page| page.label()).collect();
        assert_eq!(labels, vec!["Overview", "Design", "Settings"]);
    }

    #[test]
    fn every_page_round_trips_through_its_slug() {
        for page in Page::ALL {
            assert_eq!(Page::from_slug(page.slug()), Some(*page));
        }
    }

    #[test]
    fn every_page_maps_to_the_existing_tab_state() {
        assert_eq!(MainPanelTab::from(Page::ALL[0]), MainPanelTab::Overview);
        assert_eq!(MainPanelTab::from(Page::Design), MainPanelTab::Design);
        assert_eq!(MainPanelTab::from(Page::Settings), MainPanelTab::Settings);
        assert_eq!(Page::from(MainPanelTab::Overview), Page::Overview);
        assert_eq!(Page::from(MainPanelTab::Design), Page::Design);
        assert_eq!(Page::from(MainPanelTab::Settings), Page::Settings);
    }
}
