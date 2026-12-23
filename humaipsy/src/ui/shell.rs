//! The application's side of the shared `vn-shell` chrome.
//!
//! `vn-shell` draws the window chrome: the top bar, the left rail, the page
//! keyboard shortcuts and the palette. All this module supplies is what is
//! genuinely HumaiPsy's: its name and accent, and the three pages that make up
//! the rail. The pages themselves keep rendering through the existing
//! `overview_chat` and `settings_panel` code; this module only changes where
//! they sit.

use vn_shell::meta::AppMeta;
use vn_shell::screen::Screen;
use vn_ui::icons::Icon;
use vn_ui::theme::{Accent, Brand, Geometry, Mark};

use crate::app_model::MainPanelTab;

/// HumaiPsy's identity in the shared shell.
///
/// The accent follows the blue half of the product mark. Everything else (the
/// palette, the type, the spacing, the rail and the top bar) comes from
/// `vn-core`, so an upstream change reaches this window without a diff here.
pub(crate) const BRAND: Brand = Brand {
    name: "HumaiPsy",
    tagline: "Human–AI interaction experiments",
    accent: Accent::AZURE,
    mark: Mark::AZURE,
    geometry: Geometry::SPACIOUS,
};

pub(crate) const META: AppMeta = AppMeta {
    brand: BRAND,
    app_id: "humaipsy",
    version: env!("CARGO_PKG_VERSION"),
};

/// The three pages of the rail, in the order they are shown (and in the order
/// `Ctrl/Cmd+1..3` selects them).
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
    /// chat transcript is its own scroll area), exactly as they did before they
    /// moved under the rail. The shell therefore adds no second heading and no
    /// second scroll area around them.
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
        assert_eq!(
            MainPanelTab::from(*Page::ALL.first().unwrap()),
            MainPanelTab::Overview
        );
        assert_eq!(MainPanelTab::from(Page::Design), MainPanelTab::Design);
        assert_eq!(MainPanelTab::from(Page::Settings), MainPanelTab::Settings);
        assert_eq!(Page::from(MainPanelTab::Overview), Page::Overview);
        assert_eq!(Page::from(MainPanelTab::Design), Page::Design);
        assert_eq!(Page::from(MainPanelTab::Settings), Page::Settings);
    }
}
