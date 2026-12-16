//! Integrations screen: Trakt, Simkl and MDBList connections.
//! Ported from `features/settings/IntegrationsSettingsPage.kt`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::radius;
use crate::features::i18n::Translator;
use crate::features::sync::TrackerCredentials;
use crate::ui::nav::pill_button;
use eframe::egui::{self, Align2, FontId, Rect, Sense, Ui, pos2, vec2};

#[derive(Default)]
pub struct IntegrationsScreen {
    pub trakt_client_id: String,
    pub trakt_token: String,
    pub simkl_client_id: String,
    pub simkl_token: String,
    pub mdblist_key: String,
}

pub enum IntegrationsAction {
    None,
    Save(TrackerCredentials),
    ConnectTrakt,
    ConnectSimkl,
    SyncNow,
}

impl IntegrationsScreen {
    pub fn load(&mut self, credentials: &TrackerCredentials) {
        self.trakt_client_id = credentials.trakt_client_id.clone();
        self.trakt_token = credentials.trakt_access_token.clone().unwrap_or_default();
        self.simkl_client_id = credentials.simkl_client_id.clone();
        self.simkl_token = credentials.simkl_access_token.clone().unwrap_or_default();
        self.mdblist_key = credentials.mdblist_api_key.clone().unwrap_or_default();
    }

    fn credentials(&self) -> TrackerCredentials {
        TrackerCredentials {
            trakt_client_id: self.trakt_client_id.trim().to_string(),
            trakt_client_secret: String::new(),
            trakt_access_token: Some(self.trakt_token.trim().to_string()).filter(|t| !t.is_empty()),
            simkl_client_id: self.simkl_client_id.trim().to_string(),
            simkl_access_token: Some(self.simkl_token.trim().to_string()).filter(|t| !t.is_empty()),
            mdblist_api_key: Some(self.mdblist_key.trim().to_string()).filter(|t| !t.is_empty()),
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut Ui,
        theme: &ResolvedTheme,
        tr: &Translator,
    ) -> IntegrationsAction {
        let mut action = IntegrationsAction::None;
        let screen = ui.max_rect();
        let mut y = screen.top() + 8.0;

        ui.painter().text(
            pos2(screen.left(), y),
            Align2::LEFT_TOP,
            tr.t("settings_section_integrations"),
            FontId::proportional(15.0),
            theme.text_primary(),
        );
        y += 30.0;

        let width = (screen.width() - 40.0).min(560.0);

        // Trakt card.
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(screen.left(), y), vec2(width, 148.0)),
            radius::LG,
            theme.surface_card(),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 12.0),
            Align2::LEFT_TOP,
            "Trakt",
            FontId::proportional(13.5),
            theme.text_primary(),
        );
        let field = |ui: &mut Ui, y: f32, label: &str, value: &mut String, password: bool| {
            ui.painter().text(
                pos2(screen.left() + 14.0, y),
                Align2::LEFT_TOP,
                label,
                FontId::proportional(10.5),
                theme.text_muted(),
            );
            let rect = Rect::from_min_size(
                pos2(screen.left() + 14.0, y + 16.0),
                vec2(width - 28.0, 26.0),
            );
            let mut field_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            field_ui.add(
                egui::TextEdit::singleline(value)
                    .password(password)
                    .desired_width(rect.width())
                    .font(FontId::proportional(11.5)),
            );
        };
        field(ui, y + 34.0, "Client ID", &mut self.trakt_client_id, false);
        field(ui, y + 76.0, "Access token", &mut self.trakt_token, true);
        let mut button_ui = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
            pos2(screen.left() + 14.0, y + 112.0),
            vec2(width - 28.0, 30.0),
        )));
        button_ui.horizontal(|ui| {
            if pill_button(ui, theme, "Save", true).clicked() {
                action = IntegrationsAction::Save(self.credentials());
            }
            if pill_button(ui, theme, "Connect", false).clicked() {
                action = IntegrationsAction::ConnectTrakt;
            }
        });
        y += 160.0;

        // Simkl card.
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(screen.left(), y), vec2(width, 148.0)),
            radius::LG,
            theme.surface_card(),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 12.0),
            Align2::LEFT_TOP,
            "Simkl",
            FontId::proportional(13.5),
            theme.text_primary(),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 34.0),
            Align2::LEFT_TOP,
            "Client ID",
            FontId::proportional(10.5),
            theme.text_muted(),
        );
        let simkl_field = Rect::from_min_size(
            pos2(screen.left() + 14.0, y + 50.0),
            vec2(width - 28.0, 26.0),
        );
        let mut simkl_ui = ui.new_child(egui::UiBuilder::new().max_rect(simkl_field));
        simkl_ui.add(
            egui::TextEdit::singleline(&mut self.simkl_client_id)
                .desired_width(simkl_field.width())
                .font(FontId::proportional(11.5)),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 84.0),
            Align2::LEFT_TOP,
            "Access token",
            FontId::proportional(10.5),
            theme.text_muted(),
        );
        let simkl_token = Rect::from_min_size(
            pos2(screen.left() + 14.0, y + 100.0),
            vec2(width - 28.0, 26.0),
        );
        let mut simkl_token_ui = ui.new_child(egui::UiBuilder::new().max_rect(simkl_token));
        simkl_token_ui.add(
            egui::TextEdit::singleline(&mut self.simkl_token)
                .password(true)
                .desired_width(simkl_token.width())
                .font(FontId::proportional(11.5)),
        );
        y += 160.0;

        // MDBList card.
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(screen.left(), y), vec2(width, 96.0)),
            radius::LG,
            theme.surface_card(),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 12.0),
            Align2::LEFT_TOP,
            "MDBList",
            FontId::proportional(13.5),
            theme.text_primary(),
        );
        ui.painter().text(
            pos2(screen.left() + 14.0, y + 34.0),
            Align2::LEFT_TOP,
            "API key",
            FontId::proportional(10.5),
            theme.text_muted(),
        );
        let mdblist_field = Rect::from_min_size(
            pos2(screen.left() + 14.0, y + 50.0),
            vec2(width - 28.0, 26.0),
        );
        let mut mdblist_ui = ui.new_child(egui::UiBuilder::new().max_rect(mdblist_field));
        mdblist_ui.add(
            egui::TextEdit::singleline(&mut self.mdblist_key)
                .password(true)
                .desired_width(mdblist_field.width())
                .font(FontId::proportional(11.5)),
        );
        y += 108.0;

        let mut actions = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(
            pos2(screen.left(), y),
            vec2(width, 32.0),
        )));
        actions.horizontal(|ui| {
            if pill_button(ui, theme, "Save all", true).clicked() {
                action = IntegrationsAction::Save(self.credentials());
            }
            if pill_button(ui, theme, "Sync now", false).clicked() {
                action = IntegrationsAction::SyncNow;
            }
        });
        let _ = Sense::hover();
        action
    }
}
