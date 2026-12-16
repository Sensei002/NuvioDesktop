//! Settings screen with appearance, addons and about pages, ported from
//! `AppearanceSettingsPage.kt`, `AddonsSettingsScreen.kt` and related pages.

use crate::core::palette::{AppTheme, ResolvedTheme, ThemeColors};
use crate::core::tokens::radius;
use crate::features::addons::ManagedAddon;
use crate::features::settings::{DesktopNavigationLayout, NavBarStyle, UserSettings};
use crate::ui::nav::pill_button;
use crate::ui::widgets::{list_row, modal_frame};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Sense, Ui, pos2, vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsPage {
    #[default]
    Appearance,
    Addons,
    Playback,
    Navigation,
    About,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 5] = [
        SettingsPage::Appearance,
        SettingsPage::Navigation,
        SettingsPage::Playback,
        SettingsPage::Addons,
        SettingsPage::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsPage::Appearance => "Appearance",
            SettingsPage::Navigation => "Navigation",
            SettingsPage::Playback => "Playback",
            SettingsPage::Addons => "Addons",
            SettingsPage::About => "About",
        }
    }
}

pub enum SettingsAction {
    None,
    InstallAddon(String),
    RemoveAddon(String),
    ToggleAddon(String, bool),
    SaveSettings,
    OpenIntegrations,
    LanguageChanged(String),
    CheckForUpdates,
}

#[derive(Default)]
pub struct SettingsScreen {
    pub page: SettingsPage,
    pub addon_input: String,
    pub addon_error: Option<String>,
    pub installing: bool,
    pub checking_update: bool,
    pub update_status: Option<String>,
}

impl SettingsScreen {
    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        theme: &ResolvedTheme,
        settings: &mut UserSettings,
        addons: &[ManagedAddon],
        addon_busy: bool,
    ) -> SettingsAction {
        let screen = ui.max_rect();
        let mut action = SettingsAction::None;

        // Page selector (left column).
        let mut x = screen.left();
        for page in SettingsPage::ALL {
            let galley = ui.painter().layout_no_wrap(
                page.label().to_string(),
                FontId::proportional(12.5),
                theme.text_secondary(),
            );
            let size = vec2(galley.size().x + 26.0, 30.0);
            let (_, response) = ui.allocate_exact_size(size, Sense::click());
            let rect = Rect::from_min_size(pos2(x, screen.top() + 12.0), size);
            let active = page == self.page;
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(radius::XL as u8),
                if active {
                    theme.accent()
                } else {
                    theme.surface_card()
                },
            );
            ui.painter().galley(
                rect.center() - galley.size() * 0.5,
                galley,
                if active {
                    theme.palette().on_secondary
                } else {
                    theme.text_secondary()
                },
            );
            if response.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked() {
                self.page = page;
            }
            x = rect.right() + 8.0;
        }

        let content = Rect::from_min_max(pos2(screen.left(), screen.top() + 60.0), screen.max);
        let mut content_ui = ui.new_child(egui::UiBuilder::new().max_rect(content));

        match self.page {
            SettingsPage::Appearance => {
                content_ui.add_space(8.0);
                text(&mut content_ui, theme, "Theme", 15.0, theme.text_primary());
                let mut x = content.left();
                let mut y = content_ui.cursor().top() + 6.0;
                let swatch = 44.0;
                for app_theme in AppTheme::ALL {
                    if app_theme == AppTheme::Custom {
                        continue;
                    }
                    let rect = Rect::from_min_size(pos2(x, y), vec2(swatch, swatch));
                    let palette = ThemeColors::palette(app_theme, &settings.custom_colors);
                    ui.painter().rect_filled(
                        Rect::from_center_size(rect.center(), vec2(swatch, swatch * 0.6)),
                        CornerRadius::same(radius::LG as u8),
                        palette.accent_gradient[0],
                    );
                    let button = ui.interact(
                        rect,
                        ui.scope_id().with(("theme", app_theme.key())),
                        Sense::click(),
                    );
                    if button.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if settings.theme == app_theme {
                        ui.painter().rect_stroke(
                            rect.expand(2.0),
                            CornerRadius::same(radius::LG as u8),
                            egui::Stroke::new(2.0, Color32::WHITE),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if button.clicked() {
                        settings.theme = app_theme;
                        action = SettingsAction::SaveSettings;
                    }
                    x += swatch + 10.0;
                    if x + swatch > content.right() {
                        x = content.left();
                        y += swatch + 10.0;
                    }
                }
                content_ui.advance_cursor_after_rect(Rect::from_min_size(
                    pos2(content.left(), y),
                    vec2(content.width(), swatch + 24.0),
                ));

                if toggle_row(&mut content_ui, ui, theme, "AMOLED black", settings.amoled) {
                    settings.amoled = !settings.amoled;
                    action = SettingsAction::SaveSettings;
                }
                if toggle_row(
                    &mut content_ui,
                    ui,
                    theme,
                    "Navigation bar glow",
                    settings.nav_bar_glow,
                ) {
                    settings.nav_bar_glow = !settings.nav_bar_glow;
                    action = SettingsAction::SaveSettings;
                }

                content_ui.add_space(18.0);
                text(
                    &mut content_ui,
                    theme,
                    "Language",
                    15.0,
                    theme.text_primary(),
                );
                let options = crate::features::i18n::language_options();
                let current = crate::features::i18n::resolve_locale(&settings.app_language);
                let current_label = options
                    .iter()
                    .find(|(code, _)| *code == current)
                    .map(|(_, name)| *name)
                    .unwrap_or("English");
                let width = content_ui.available_width().min(320.0);
                content_ui.add_space(4.0);
                egui::ComboBox::from_id_salt("language_picker")
                    .selected_text(current_label)
                    .width(width)
                    .show_ui(&mut content_ui, |ui| {
                        for (code, name) in &options {
                            let selected = *code == current;
                            if ui.selectable_label(selected, *name).clicked() && !selected {
                                settings.app_language = (*code).to_string();
                                action = SettingsAction::LanguageChanged((*code).to_string());
                            }
                        }
                    });
                content_ui.add_space(18.0);
                if pill_button(&mut content_ui, theme, "Integrations…", false).clicked() {
                    action = SettingsAction::OpenIntegrations;
                }
            }
            SettingsPage::Navigation => {
                content_ui.add_space(8.0);
                text(
                    &mut content_ui,
                    theme,
                    "Navigation layout",
                    15.0,
                    theme.text_primary(),
                );
                for layout in DesktopNavigationLayout::ALL {
                    if choice_row(
                        &mut content_ui,
                        ui,
                        theme,
                        layout.label(),
                        settings.desktop_navigation_layout == layout,
                    ) {
                        settings.desktop_navigation_layout = layout;
                        action = SettingsAction::SaveSettings;
                    }
                }
                content_ui.add_space(16.0);
                text(
                    &mut content_ui,
                    theme,
                    "Navigation bar style",
                    15.0,
                    theme.text_primary(),
                );
                for style in NavBarStyle::ALL {
                    if choice_row(
                        &mut content_ui,
                        ui,
                        theme,
                        style.label(),
                        settings.nav_bar_style == style,
                    ) {
                        settings.nav_bar_style = style;
                        action = SettingsAction::SaveSettings;
                    }
                }
            }
            SettingsPage::Playback => {
                content_ui.add_space(8.0);
                text(
                    &mut content_ui,
                    theme,
                    "Playback",
                    15.0,
                    theme.text_primary(),
                );
                if toggle_row(
                    &mut content_ui,
                    ui,
                    theme,
                    "Hardware video decoding",
                    settings.hardware_decoding,
                ) {
                    settings.hardware_decoding = !settings.hardware_decoding;
                    action = SettingsAction::SaveSettings;
                }
                if toggle_row(
                    &mut content_ui,
                    ui,
                    theme,
                    "Autoplay next episode",
                    settings.autoplay_next_episode,
                ) {
                    settings.autoplay_next_episode = !settings.autoplay_next_episode;
                    action = SettingsAction::SaveSettings;
                }
                if toggle_row(
                    &mut content_ui,
                    ui,
                    theme,
                    "Start in fullscreen",
                    settings.start_fullscreen,
                ) {
                    settings.start_fullscreen = !settings.start_fullscreen;
                    action = SettingsAction::SaveSettings;
                }
            }
            SettingsPage::Addons => {
                content_ui.add_space(8.0);
                text(
                    &mut content_ui,
                    theme,
                    "Installed addons",
                    15.0,
                    theme.text_primary(),
                );
                content_ui.add_space(6.0);
                for addon in addons {
                    let row = list_row(
                        &mut content_ui,
                        theme,
                        &addon.display_title(),
                        &addon.manifest_url,
                        addon.enabled,
                        true,
                        true,
                        52.0,
                    );
                    if row.toggled {
                        action =
                            SettingsAction::ToggleAddon(addon.manifest_url.clone(), !addon.enabled);
                    }
                    if row.removed {
                        action = SettingsAction::RemoveAddon(addon.manifest_url.clone());
                    }
                }
                if addons.is_empty() {
                    text(
                        &mut content_ui,
                        theme,
                        "No addons installed yet.",
                        12.5,
                        theme.text_muted(),
                    );
                }
                content_ui.add_space(16.0);
                text(
                    &mut content_ui,
                    theme,
                    "Add addon",
                    15.0,
                    theme.text_primary(),
                );
                content_ui.add_space(6.0);
                let width = (content.width() - 120.0).max(200.0);
                let edit = content_ui.add(
                    egui::TextEdit::singleline(&mut self.addon_input)
                        .hint_text("https://addon.example.com/manifest.json")
                        .desired_width(width),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(url) = self.pending_install() {
                        action = SettingsAction::InstallAddon(url);
                    }
                }
                let label = if addon_busy || self.installing {
                    "Installing…"
                } else {
                    "Install"
                };
                if pill_button(&mut content_ui, theme, label, true).clicked() {
                    if let Some(url) = self.pending_install() {
                        action = SettingsAction::InstallAddon(url);
                    }
                }
                if let Some(error) = &self.addon_error {
                    text(&mut content_ui, theme, error, 12.0, theme.danger());
                }
            }
            SettingsPage::About => {
                content_ui.add_space(8.0);
                text(
                    &mut content_ui,
                    theme,
                    "Nuvio Desktop (Rust)",
                    17.0,
                    theme.text_primary(),
                );
                text(
                    &mut content_ui,
                    theme,
                    &format!("Version {} · native egui build", crate::APP_VERSION),
                    12.5,
                    theme.text_muted(),
                );
                content_ui.add_space(10.0);
                text(
                    &mut content_ui,
                    theme,
                    "No WebView2, Electron or Tauri. Rendering by egui, video by libmpv.",
                    12.5,
                    theme.text_secondary(),
                );
                content_ui.add_space(6.0);
                text(
                    &mut content_ui,
                    theme,
                    "GPL-3.0 · github.com/NuvioMedia/NuvioDesktop",
                    12.0,
                    theme.text_muted(),
                );
                content_ui.add_space(16.0);
                let update_label = if self.checking_update {
                    "Checking…"
                } else {
                    "Check for updates"
                };
                if pill_button(&mut content_ui, theme, update_label, false).clicked()
                    && !self.checking_update
                {
                    action = SettingsAction::CheckForUpdates;
                }
                if let Some(message) = &self.update_status {
                    content_ui.add_space(6.0);
                    text(
                        &mut content_ui,
                        theme,
                        message,
                        12.0,
                        theme.text_secondary(),
                    );
                }
            }
        }

        action
    }

    fn pending_install(&mut self) -> Option<String> {
        let url = self.addon_input.trim().to_string();
        if url.is_empty() {
            return None;
        }
        match crate::features::addons::transport::normalize_manifest_url(&url) {
            Ok(normalized) => {
                self.addon_error = None;
                self.addon_input.clear();
                Some(normalized)
            }
            Err(err) => {
                self.addon_error = Some(err.to_string());
                None
            }
        }
    }
}

fn text(ui: &mut Ui, _theme: &ResolvedTheme, label: &str, size: f32, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(size), color);
    let height = galley.size().y + 8.0;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter()
        .galley(pos2(rect.left(), rect.top() + 4.0), galley, color);
}

fn toggle_row(ui: &mut Ui, _parent: &Ui, theme: &ResolvedTheme, label: &str, value: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 42.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(radius::LG as u8),
            Color32::from_white_alpha(8),
        );
    }
    ui.painter().text(
        pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        theme.text_primary(),
    );
    let track =
        Rect::from_center_size(pos2(rect.right() - 34.0, rect.center().y), vec2(38.0, 22.0));
    ui.painter().rect_filled(
        track,
        11.0,
        if value {
            theme.accent()
        } else {
            theme.surface_card()
        },
    );
    let knob_x = if value {
        track.right() - 11.0
    } else {
        track.left() + 11.0
    };
    ui.painter().circle_filled(
        pos2(knob_x, track.center().y),
        8.0,
        if value {
            theme.palette().on_secondary
        } else {
            theme.text_muted()
        },
    );
    response.clicked()
}

fn choice_row(
    ui: &mut Ui,
    _parent: &Ui,
    theme: &ResolvedTheme,
    label: &str,
    selected: bool,
) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
    if response.hovered() || selected {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(radius::LG as u8),
            if selected {
                Color32::from_white_alpha(14)
            } else {
                Color32::from_white_alpha(8)
            },
        );
    }
    ui.painter().text(
        pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        theme.text_primary(),
    );
    if selected {
        crate::ui::icons::paint(
            ui.painter(),
            Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(16.0, 16.0)),
            crate::ui::icons::Icon::Check,
            theme.accent(),
            1.6,
        );
    }
    response.clicked()
}

/// Modal used to confirm addon deletion.
pub fn confirm_dialog(ui: &mut Ui, theme: &ResolvedTheme, message: &str) -> Option<bool> {
    let mut choice = None;
    modal_frame(ui, theme, 420.0, |ui| {
        ui.painter().text(
            pos2(ui.max_rect().left(), ui.max_rect().top() + 8.0),
            Align2::LEFT_TOP,
            "Are you sure?",
            FontId::proportional(17.0),
            theme.text_primary(),
        );
        ui.painter().text(
            pos2(ui.max_rect().left(), ui.max_rect().top() + 36.0),
            Align2::LEFT_TOP,
            message,
            FontId::proportional(12.5),
            theme.text_muted(),
        );
        let cancel = pill_button(ui, theme, "Cancel", false);
        let remove = pill_button(ui, theme, "Remove", true);
        if cancel.clicked() {
            choice = Some(false);
        }
        if remove.clicked() {
            choice = Some(true);
        }
    });
    choice
}
