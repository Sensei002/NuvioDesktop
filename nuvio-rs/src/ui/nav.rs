//! Navigation chrome: the Windows custom title bar, the desktop sidebar and
//! the floating jelly top bar. Ported from `DesktopNavigationBar.kt`,
//! `MainTabsDestination.kt` and `DesktopHoverSidebarHost`.

use crate::core::palette::ResolvedTheme;
use crate::core::tokens::{desktop_nav, radius, space};
use crate::features::settings::{DesktopNavigationLayout, NavBarStyle};
use crate::ui::icons::{Icon, paint};
use crate::ui::jelly::{JellyItem, JellyNavBar};
use crate::ui::{lighten, with_alpha};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Response, Sense, Stroke, Ui,
    Vec2, pos2, vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Search,
    Library,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Home, Tab::Search, Tab::Library, Tab::Settings];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Home => "Home",
            Tab::Search => "Search",
            Tab::Library => "Library",
            Tab::Settings => "Settings",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Tab::Home => Icon::Home,
            Tab::Search => Icon::Search,
            Tab::Library => Icon::Library,
            Tab::Settings => Icon::Settings,
        }
    }
}

/// State that must persist across frames for the sidebar hover animation.
#[derive(Debug, Clone, Default)]
pub struct SidebarState {
    pub expansion: f32,
    pub hovered: bool,
}

impl SidebarState {
    pub fn width(&self) -> f32 {
        desktop_nav::SIDEBAR_COLLAPSED_WIDTH
            + (desktop_nav::SIDEBAR_EXPANDED_WIDTH - desktop_nav::SIDEBAR_COLLAPSED_WIDTH)
                * self.expansion
    }

    pub fn advance(&mut self, dt: f32, expanded: bool) -> bool {
        let target = if expanded { 1.0 } else { 0.0 };
        let next = crate::core::motion::smooth_toward(self.expansion, target, dt, 0.06);
        let changed = (next - self.expansion).abs() > 0.001;
        self.expansion = next;
        changed
    }
}

/// Draw the custom Windows title bar, returning true when the close button
/// was pressed. Drag and double-click-to-maximize are handled via viewport
/// commands, matching `DesktopWindowChrome.kt`.
pub fn title_bar(ui: &mut Ui, rect: Rect, theme: &ResolvedTheme, title: &str) -> bool {
    let mut close = false;
    ui.painter().rect_filled(rect, 0.0, theme.background());

    let drag = ui.interact(
        Rect::from_min_max(rect.min, pos2(rect.max.x - 138.0, rect.max.y)),
        ui.scope_id().with("title_drag"),
        Sense::click_and_drag(),
    );
    if drag.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }

    // App wordmark and window title.
    ui.painter().text(
        pos2(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Nuvio",
        FontId::proportional(13.0),
        theme.text_muted(),
    );
    ui.painter().text(
        pos2(rect.left() + 58.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.0),
        with_alpha(theme.text_muted(), 140),
    );

    // Window controls.
    let button_width = 46.0;
    let mut x = rect.right() - button_width * 3.0;
    for action in [
        WindowAction::Minimize,
        WindowAction::Maximize,
        WindowAction::Close,
    ] {
        let button_rect =
            Rect::from_min_size(pos2(x, rect.top()), vec2(button_width, rect.height()));
        let response = ui.interact(
            button_rect,
            ui.scope_id().with(("wc", action as u8)),
            Sense::click(),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            let color = if action == WindowAction::Close {
                Color32::from_rgb(0xC4, 0x2B, 0x1C)
            } else {
                with_alpha(theme.text_primary(), 22)
            };
            ui.painter().rect_filled(button_rect, 0.0, color);
        }
        let color = theme.text_primary();
        let c = button_rect.center();
        match action {
            WindowAction::Minimize => {
                ui.painter().line_segment(
                    [c - vec2(5.0, 0.0), c + vec2(5.0, 0.0)],
                    Stroke::new(1.2, color),
                );
            }
            WindowAction::Maximize => {
                ui.painter().rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(10.0)),
                    1.0,
                    Stroke::new(1.2, color),
                    egui::StrokeKind::Inside,
                );
            }
            WindowAction::Close => {
                ui.painter().line_segment(
                    [c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)],
                    Stroke::new(1.2, color),
                );
                ui.painter().line_segment(
                    [c + vec2(5.0, -5.0), c + vec2(-5.0, 5.0)],
                    Stroke::new(1.2, color),
                );
            }
        }
        if response.clicked() {
            match action {
                WindowAction::Minimize => ui
                    .ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                WindowAction::Maximize => {
                    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
                WindowAction::Close => close = true,
            }
        }
        x += button_width;
    }

    close
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowAction {
    Minimize = 0,
    Maximize = 1,
    Close = 2,
}

/// Draw the hover-expanding desktop sidebar. Returns the tab the user clicked.
#[allow(clippy::too_many_arguments)]
pub fn sidebar(
    ui: &mut Ui,
    rect: Rect,
    theme: &ResolvedTheme,
    state: &mut SidebarState,
    selected: Tab,
    style: NavBarStyle,
    show_background: bool,
) -> SidebarClick {
    let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.0, 0.064);
    let hover_rect = Rect::from_min_size(
        rect.min,
        vec2(
            state.width().max(desktop_nav::SIDEBAR_COLLAPSED_WIDTH),
            rect.height(),
        ),
    );
    let hovered = ui.rect_contains_pointer(hover_rect);
    state.hovered = hovered;
    let expanded = match style {
        NavBarStyle::Expanded => true,
        NavBarStyle::Compact => false,
        _ => hovered || state.expansion > 0.01,
    };
    if state.advance(dt, expanded) {
        ui.ctx().request_repaint();
    }
    let width = state.width();

    if show_background || state.expansion > 0.01 {
        let bg = with_alpha(
            theme.background(),
            (255.0 * (0.92 * state.expansion).clamp(0.0, 1.0)) as u8,
        );
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(width, rect.height())),
            0.0,
            bg,
        );
    }

    let mut clicked = None;
    let item_height = 46.0;
    let mut y = rect.top() + 24.0;
    let icon_box = 26.0;

    for tab in Tab::ALL {
        let is_selected = tab == selected;
        let item_rect = Rect::from_min_size(
            pos2(
                rect.left() + (width - desktop_nav::SIDEBAR_COLLAPSED_WIDTH) * 0.0 + 15.0,
                y,
            ),
            vec2(desktop_nav::SIDEBAR_COLLAPSED_WIDTH - 30.0, item_height),
        );
        let response = ui.interact(
            item_rect,
            ui.scope_id().with(("side", tab as u8)),
            Sense::click(),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        if is_selected {
            ui.painter().rect_filled(
                item_rect,
                CornerRadius::same(radius::XL as u8),
                with_alpha(
                    theme.accent(),
                    (crate::core::tokens::opacity::SELECTED * 255.0) as u8,
                ),
            );
        } else if response.hovered() {
            ui.painter().rect_filled(
                item_rect,
                CornerRadius::same(radius::XL as u8),
                with_alpha(Color32::WHITE, 10),
            );
        }

        let icon_rect = Rect::from_center_size(
            pos2(item_rect.left() + 23.0, item_rect.center().y),
            Vec2::splat(icon_box * 0.72),
        );
        let color = if is_selected {
            theme.accent()
        } else {
            theme.text_muted()
        };
        paint(ui.painter(), icon_rect, tab.icon(), color, 1.6);

        if state.expansion > 0.02 {
            let alpha = (255.0 * state.expansion) as u8;
            ui.painter().text(
                pos2(item_rect.left() + 46.0, item_rect.center().y),
                Align2::LEFT_CENTER,
                tab.label(),
                FontId::proportional(13.5),
                with_alpha(
                    if is_selected {
                        theme.text_primary()
                    } else {
                        theme.text_secondary()
                    },
                    alpha,
                ),
            );
        }

        if response.clicked() {
            clicked = Some(tab);
        }
        y += item_height + 4.0;
    }

    // Secondary destinations (Downloads / Collections / Calendar /
    // Integrations). They share the sidebar styling but live outside the
    // primary tab bar.
    let mut secondary_clicked = None;
    y += 10.0;
    if state.expansion > 0.02 {
        ui.painter().text(
            pos2(rect.left() + 24.0, y),
            Align2::LEFT_CENTER,
            "More",
            FontId::proportional(10.0),
            with_alpha(theme.text_muted(), (200.0 * state.expansion) as u8),
        );
    }
    y += 16.0;
    for (index, item) in SecondaryNav::ALL.iter().enumerate() {
        let item_rect = Rect::from_min_size(
            pos2(rect.left() + 15.0, y),
            vec2(desktop_nav::SIDEBAR_COLLAPSED_WIDTH - 30.0, item_height),
        );
        let response = ui.interact(
            item_rect,
            ui.scope_id().with(("side_secondary", index)),
            Sense::click(),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                item_rect,
                CornerRadius::same(radius::XL as u8),
                with_alpha(Color32::WHITE, 10),
            );
        }
        let icon_rect = Rect::from_center_size(
            pos2(item_rect.left() + 23.0, item_rect.center().y),
            Vec2::splat(icon_box * 0.72),
        );
        paint(
            ui.painter(),
            icon_rect,
            item.icon(),
            theme.text_muted(),
            1.6,
        );
        if state.expansion > 0.02 {
            let alpha = (255.0 * state.expansion) as u8;
            ui.painter().text(
                pos2(item_rect.left() + 46.0, item_rect.center().y),
                Align2::LEFT_CENTER,
                item.label(),
                FontId::proportional(13.5),
                with_alpha(theme.text_secondary(), alpha),
            );
        }
        if response.clicked() {
            secondary_clicked = Some(item.route());
        }
        y += item_height + 4.0;
    }

    // Settings entry pinned at the bottom is the same Tab::Settings above;
    // the sidebar also shows the app version at the very bottom.
    ui.painter().text(
        pos2(rect.left() + 24.0, rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        if state.expansion > 0.5 {
            "v1.0.0 · Rust"
        } else {
            "·"
        },
        FontId::proportional(10.5),
        with_alpha(theme.text_muted(), (180.0 * state.expansion.max(0.3)) as u8),
    );

    SidebarClick {
        tab: clicked,
        secondary: secondary_clicked,
    }
}

/// Destinations that live below the primary tabs in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondaryNav {
    Downloads,
    Collections,
    Calendar,
    Integrations,
}

impl SecondaryNav {
    pub const ALL: [SecondaryNav; 4] = [
        SecondaryNav::Downloads,
        SecondaryNav::Collections,
        SecondaryNav::Calendar,
        SecondaryNav::Integrations,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SecondaryNav::Downloads => "Downloads",
            SecondaryNav::Collections => "Collections",
            SecondaryNav::Calendar => "Calendar",
            SecondaryNav::Integrations => "Integrations",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            SecondaryNav::Downloads => Icon::Download,
            SecondaryNav::Collections => Icon::Folder,
            SecondaryNav::Calendar => Icon::Calendar,
            SecondaryNav::Integrations => Icon::Link,
        }
    }

    /// Route key consumed by the app router.
    pub fn route(self) -> &'static str {
        match self {
            SecondaryNav::Downloads => "downloads",
            SecondaryNav::Collections => "collections",
            SecondaryNav::Calendar => "calendar",
            SecondaryNav::Integrations => "integrations",
        }
    }
}

/// What a sidebar interaction produced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SidebarClick {
    pub tab: Option<Tab>,
    pub secondary: Option<&'static str>,
}

/// The floating jelly top bar (`DesktopNavigationBar`).
pub struct TopBar {
    bar: JellyNavBar,
    pub label_fraction: f32,
}

impl TopBar {
    pub fn new(selected: Tab) -> Self {
        let index = Tab::ALL.iter().position(|t| *t == selected).unwrap_or(0);
        Self {
            bar: JellyNavBar::new(index, Tab::ALL.len()),
            label_fraction: 1.0,
        }
    }

    pub fn set_selected(&mut self, tab: Tab) {
        if let Some(index) = Tab::ALL.iter().position(|t| *t == tab) {
            self.bar.set_selected(index);
        }
    }

    /// Draw the bar centred at the top of `rect`. Returns a newly clicked tab.
    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        theme: &ResolvedTheme,
        style: NavBarStyle,
        hero_enabled: bool,
        scrolled_from_top: bool,
        glow_enabled: bool,
    ) -> Option<Tab> {
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.0, 0.064);
        let hovered = ui.rect_contains_pointer(rect);
        let selected_home = self.bar.selected == 0;
        let target = match style {
            NavBarStyle::Expanded => 1.0,
            NavBarStyle::Compact => 0.0,
            _ => {
                if hovered {
                    1.0
                } else if selected_home && (hero_enabled || scrolled_from_top) {
                    0.0
                } else {
                    1.0
                }
            }
        };
        let next = crate::core::motion::smooth_toward(self.label_fraction, target, dt, 0.09);
        if (next - self.label_fraction).abs() > 0.001 {
            ui.ctx().request_repaint();
        }
        self.label_fraction = next;

        let icon_size = 28.0;
        let item_width = icon_size + 20.0 + desktop_nav::NAV_LABEL_EXPANSION * self.label_fraction;
        let total_width = (item_width * Tab::ALL.len() as f32 + 8.0).min(rect.width() - 32.0);
        let bar_height = icon_size + 20.0;
        let bar_rect = Rect::from_center_size(
            pos2(rect.center().x, rect.top() + 10.0 + bar_height * 0.5),
            vec2(total_width, bar_height),
        );

        // Frosted background pill behind the jelly bar.
        let frosted = hovered && matches!(style, NavBarStyle::Adaptive);
        let fill = if frosted {
            with_alpha(Color32::from_rgb(0x1C, 0x1C, 0x1E), 77)
        } else {
            with_alpha(Color32::from_rgb(0x0F, 0x0F, 0x11), 51)
        };
        ui.painter().rect_filled(bar_rect, bar_height * 0.5, fill);
        if frosted {
            let sheen = Rect::from_min_max(
                bar_rect.min,
                pos2(bar_rect.max.x, bar_rect.top() + bar_height * 0.5),
            );
            ui.painter().rect_filled(
                sheen,
                CornerRadius::same((bar_height * 0.5) as u8),
                with_alpha(Color32::WHITE, 8),
            );
        }

        let items: Vec<JellyItem> = Tab::ALL
            .iter()
            .map(|t| JellyItem {
                label: t.label().to_string(),
                icon: t.icon(),
            })
            .collect();
        let response = self.bar.ui(
            ui,
            bar_rect,
            &items,
            theme,
            glow_enabled,
            self.label_fraction > 0.5,
        );
        response
            .clicked
            .and_then(|index| Tab::ALL.get(index).copied())
    }
}

/// Reserve the top chrome height (`48 + 64` from `MainTabsDestination`).
pub fn top_chrome_height() -> f32 {
    space::S48 + space::S64
}

/// Small helper used by screens for section headers.
pub fn section_header(
    ui: &mut Ui,
    theme: &ResolvedTheme,
    title: &str,
    subtitle: Option<&str>,
) -> Response {
    let mut rect = ui.available_rect_before_wrap();
    rect.set_height(if subtitle.is_some() { 44.0 } else { 30.0 });
    ui.painter().text(
        pos2(rect.left(), rect.top() + 6.0),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(17.0),
        theme.text_primary(),
    );
    if let Some(subtitle) = subtitle {
        ui.painter().text(
            pos2(rect.left(), rect.top() + 27.0),
            Align2::LEFT_TOP,
            subtitle,
            FontId::proportional(11.5),
            theme.text_muted(),
        );
    }
    ui.allocate_rect(rect, Sense::hover())
}

/// Draw a subtle horizontal divider.
pub fn divider(ui: &mut Ui, theme: &ResolvedTheme) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.top() + 1.0;
    ui.painter().line_segment(
        [pos2(rect.left(), y), pos2(rect.right(), y)],
        Stroke::new(1.0, with_alpha(theme.border_default(), 120)),
    );
    ui.allocate_space(vec2(rect.width(), 2.0));
}

/// Draw a text button styled like Nuvio's pill buttons.
pub fn pill_button(ui: &mut Ui, theme: &ResolvedTheme, label: &str, primary: bool) -> Response {
    let font = FontId::proportional(13.0);
    let text = ui.painter().layout_no_wrap(
        label.to_string(),
        font,
        if primary {
            theme.palette().on_secondary
        } else {
            theme.text_primary()
        },
    );
    let size = vec2(text.size().x + 28.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let alpha = if response.is_pointer_button_down_on() {
        200
    } else {
        255
    };
    let fill = if primary {
        with_alpha(theme.accent(), alpha)
    } else if response.hovered() {
        lighten(theme.surface_card(), 16)
    } else {
        theme.surface_card()
    };
    ui.painter().rect_filled(rect, radius::XL, fill);
    ui.painter().galley(
        rect.center() - text.size() * 0.5,
        text,
        if primary {
            theme.palette().on_secondary
        } else {
            theme.text_primary()
        },
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Layout decision helper, mirrors `MainTabsDestination`'s desktop branching.
pub fn uses_sidebar(layout: DesktopNavigationLayout) -> bool {
    matches!(layout, DesktopNavigationLayout::Sidebar)
}
