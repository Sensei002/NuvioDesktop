//! Addons overview screen: catalog of installed addons with status.
//! Mirrors the addon list section of `AddonsSettingsScreen.kt`.

use crate::core::palette::ResolvedTheme;
use crate::features::addons::ManagedAddon;
use crate::ui::widgets::{empty_state, list_row};
use eframe::egui::{Align2, FontId, Ui, pos2};

#[derive(Default)]
pub struct AddonsScreen;

pub struct AddonsAction {
    pub toggled: Option<(String, bool)>,
    pub removed: Option<String>,
}

impl AddonsScreen {
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        theme: &ResolvedTheme,
        addons: &[ManagedAddon],
    ) -> AddonsAction {
        let mut action = AddonsAction {
            toggled: None,
            removed: None,
        };

        ui.painter().text(
            pos2(ui.max_rect().left(), ui.max_rect().top() + 8.0),
            Align2::LEFT_TOP,
            format!("{} addons installed", addons.len()),
            FontId::proportional(13.0),
            theme.text_muted(),
        );
        ui.add_space(28.0);

        if addons.is_empty() {
            empty_state(
                ui,
                theme,
                "No addons installed",
                "Go to Settings → Addons to install your first addon.",
            );
            return action;
        }

        for addon in addons {
            let subtitle = addon
                .manifest
                .as_ref()
                .map(|m| format!("{} · v{}", m.description, m.version))
                .unwrap_or_else(|| addon.manifest_url.clone());
            let row = list_row(
                ui,
                theme,
                &addon.display_title(),
                &subtitle,
                addon.enabled,
                true,
                true,
                56.0,
            );
            if row.toggled {
                action.toggled = Some((addon.manifest_url.clone(), !addon.enabled));
            }
            if row.removed {
                action.removed = Some(addon.manifest_url.clone());
            }
        }
        action
    }
}
