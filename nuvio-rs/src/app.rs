//! Application state machine. Owns settings, addon store, library, network
//! worker and the screen stack, and renders the whole window each frame.

use crate::core::motion::smooth_toward;
use crate::core::palette::ResolvedTheme;
use crate::core::tokens::{desktop_nav, radius, space};
use crate::features::addons::{AddonClient, AddonManifest, MetaPreview};
use crate::features::collections::CollectionStore;
use crate::features::downloads::DownloadStore;
use crate::features::i18n::Translator;
use crate::features::images::ImageCache;
use crate::features::library::{LibraryItem, LibrarySection};
use crate::features::notifications::NotificationStore;
use crate::features::persist::{self, WindowState, files};
use crate::features::player::PlayerEngine;
use crate::features::settings::UserSettings;
use crate::features::store::AddonStore;
use crate::features::streams::StreamGroup;
use crate::features::sync::TrackerCredentials;
use crate::features::watchprogress::ProgressStore;
use crate::ui::jelly::compact_bar_height;
use crate::ui::nav::{self, SidebarState, Tab, TopBar};
use crate::ui::screens::browse::{BrowseScreen, BrowseTarget};
use crate::ui::screens::calendar::CalendarScreen;
use crate::ui::screens::collections::CollectionsScreen;
use crate::ui::screens::detail::{DetailAction, DetailScreen};
use crate::ui::screens::downloads::DownloadsScreen;
use crate::ui::screens::home::HomeScreen;
use crate::ui::screens::integrations::{IntegrationsAction, IntegrationsScreen};
use crate::ui::screens::library::LibraryScreen;
use crate::ui::screens::player::{PlayerAction, PlayerScreen};
use crate::ui::screens::search::SearchScreen;
use crate::ui::screens::settings::{SettingsAction, SettingsScreen};
use crate::ui::screens::streams::{StreamsAction, StreamsScreen};
use crate::ui::{apply_text_styles, apply_visuals, install_fonts, with_alpha};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, pos2, vec2};
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

/// Which screen is on top of the tab.
#[derive(Debug, Clone, PartialEq)]
enum Route {
    Tabs,
    Detail(MetaPreview),
    Streams(MetaPreview),
    Player,
    Downloads,
    Collections,
    Calendar,
    Integrations,
    Browse,
}

/// Aggregated home payload, boxed to keep `WorkerMsg` small.
pub struct HomePayload {
    pub sections: Vec<crate::ui::screens::home::HomeSection>,
    pub hero: Option<MetaPreview>,
}

/// Background worker messages.
#[allow(clippy::large_enum_variant)]
enum WorkerMsg {
    Manifests(Vec<AddonManifest>),
    ManifestError(String),
    Home(Box<HomePayload>),
    HomeError(String),
    Search(String, Vec<MetaPreview>),
    Streams(Vec<StreamGroup>),
    StreamsError(String),
    Calendar(Vec<crate::features::calendar::CalendarEntry>),
    Meta(crate::features::meta::MetaDetails),
    TrackerSync(String),
    UpdateStatus(String),
    Browse(Vec<MetaPreview>),
    BrowseError(String),
    DownloadFinished {
        id: String,
        status: crate::features::downloads::DownloadStatus,
        received: u64,
        error: Option<String>,
    },
}

pub struct NuvioApp {
    settings: UserSettings,
    theme: ResolvedTheme,
    addons: AddonStore,
    library: Vec<LibraryItem>,
    images: ImageCache,
    player: PlayerScreen,

    tab: Tab,
    route: Route,
    home: HomeScreen,
    search: SearchScreen,
    library_screen: LibraryScreen,
    settings_screen: SettingsScreen,
    detail: DetailScreen,
    streams: StreamsScreen,
    calendar_screen: CalendarScreen,
    browse_screen: BrowseScreen,
    downloads_screen: DownloadsScreen,
    collections_screen: CollectionsScreen,
    integrations_screen: IntegrationsScreen,

    translations: Translator,
    progress: ProgressStore,
    collections: CollectionStore,
    downloads: DownloadStore,
    notifications: NotificationStore,
    discord: crate::features::discord::DiscordPresence,
    credentials: TrackerCredentials,
    playing_video_id: Option<String>,
    playing_meta: Option<MetaPreview>,
    /// Child window that hosts libmpv's video output.
    embed_host: Option<crate::features::embed::EmbedHost>,
    pending_streams: Option<(MetaPreview, String)>,

    sidebar: SidebarState,
    top_bar: TopBar,
    chrome_expansion: f32,

    worker_tx: Sender<WorkerMsg>,
    worker_rx: Receiver<WorkerMsg>,
    worker_busy: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pending_boot: bool,

    toast: Option<(String, Instant)>,
    started: Instant,
    next_window_save: Instant,
    fullscreen: bool,
}

impl NuvioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: UserSettings) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let theme = ResolvedTheme::new(settings.theme, &settings.custom_colors, settings.amoled);
        let mut addons = AddonStore::load();
        addons.mark_all_refreshing();
        let library: Vec<LibraryItem> =
            persist::load_json::<Vec<LibraryItem>>(files::LIBRARY).unwrap_or_default();

        let translations = Translator::new(&settings.app_language);
        let credentials: TrackerCredentials =
            persist::load_json(files::TRACKERS).unwrap_or_default();

        install_fonts(&cc.egui_ctx);
        apply_text_styles(&cc.egui_ctx, crate::core::tokens::DESKTOP_FONT_SCALE);
        apply_visuals(&cc.egui_ctx, &theme);

        if settings.start_fullscreen {
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }

        let mut app = Self {
            settings,
            theme,
            addons,
            library,
            images: ImageCache::new(),
            player: PlayerScreen::new(PlayerEngine::initialize()),
            embed_host: None,
            pending_streams: None,
            tab: Tab::Home,
            route: Route::Tabs,
            home: HomeScreen::default(),
            search: SearchScreen::default(),
            library_screen: LibraryScreen::default(),
            settings_screen: SettingsScreen::default(),
            detail: DetailScreen::default(),
            streams: StreamsScreen::default(),
            calendar_screen: CalendarScreen::default(),
            browse_screen: BrowseScreen::default(),
            downloads_screen: DownloadsScreen,
            collections_screen: CollectionsScreen::default(),
            integrations_screen: IntegrationsScreen::default(),
            translations,
            progress: ProgressStore::load(),
            collections: CollectionStore::load(),
            downloads: DownloadStore::load(),
            notifications: NotificationStore::load(),
            discord: crate::features::discord::DiscordPresence::default(),
            credentials,
            playing_video_id: None,
            playing_meta: None,
            sidebar: SidebarState::default(),
            top_bar: TopBar::new(Tab::Home),
            chrome_expansion: 0.0,
            worker_tx: tx,
            worker_rx: rx,
            worker_busy: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            pending_boot: true,
            toast: None,
            started: Instant::now(),
            next_window_save: Instant::now(),
            fullscreen: false,
        };
        app.home.set_loading(true);
        app
    }

    /// Persist settings/library and store geometry on exit.
    pub fn persist_all(&mut self) {
        let _ = persist::save_json(files::SETTINGS, &self.settings);
        let _ = persist::save_json(files::LIBRARY, &self.library);
        self.addons.save();
    }

    /// Loaded settings are supplied by `main` before construction so the
    /// window can be sized correctly.
    pub fn load_settings() -> UserSettings {
        persist::load_json(files::SETTINGS).unwrap_or_default()
    }

    pub fn load_window_state() -> WindowState {
        persist::load_json(files::WINDOW_STATE).unwrap_or_default()
    }

    fn spawn_boot_fetch(&mut self, ctx: &egui::Context) {
        if !self.pending_boot {
            return;
        }
        self.pending_boot = false;
        let urls: Vec<String> = self
            .addons
            .all()
            .iter()
            .map(|a| a.manifest_url.clone())
            .collect();
        let tx = self.worker_tx.clone();
        let ctx = ctx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let mut manifests = Vec::new();
            for url in urls {
                match client.fetch_manifest(&url) {
                    Ok(manifest) => manifests.push(manifest),
                    Err(err) => {
                        let _ = tx.send(WorkerMsg::ManifestError(err.to_string()));
                    }
                }
            }
            let _ = tx.send(WorkerMsg::Manifests(manifests));
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    fn spawn_home_fetch(&mut self, ctx: &egui::Context) {
        let catalogs = self.addons.catalogs();
        let addons = self.addons.active().collect::<Vec<_>>();
        if catalogs.is_empty() {
            self.home.set_loading(false);
            return;
        }
        let tx = self.worker_tx.clone();
        let ctx = ctx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);

        let jobs: Vec<(String, String, String, String)> = catalogs
            .iter()
            .take(12)
            .filter_map(|(_manifest_id, catalog)| {
                let addon = addons.iter().find(|a| {
                    a.manifest
                        .as_ref()
                        .map(|m| m.catalogs.iter().any(|c| c.id == catalog.id))
                        .unwrap_or(false)
                })?;
                let manifest = addon.manifest.as_ref()?;
                Some((
                    addon.manifest_url.clone(),
                    manifest.name.clone(),
                    catalog.r#type.clone(),
                    catalog.id.clone(),
                ))
            })
            .collect();

        self.home.set_loading(true);
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let mut sections = Vec::new();
            let mut hero = None;
            for (manifest_url, addon_name, media_type, catalog_id) in jobs {
                match client.fetch_catalog(&manifest_url, &media_type, &catalog_id, "") {
                    Ok(response) if !response.metas.is_empty() => {
                        if hero.is_none() {
                            hero = response
                                .metas
                                .iter()
                                .find(|m| m.hero_image().is_some())
                                .cloned();
                        }
                        sections.push(crate::ui::screens::home::HomeSection {
                            key: format!("{addon_name}::{catalog_id}"),
                            title: catalog_id.replace(['_', '-'], " "),
                            addon_name,
                            items: response.metas.into_iter().take(20).collect(),
                            has_more: true,
                        });
                    }
                    Ok(_) => {}
                    Err(err) => {
                        let _ = tx.send(WorkerMsg::HomeError(err.to_string()));
                    }
                }
            }
            let _ = tx.send(WorkerMsg::Home(Box::new(HomePayload { sections, hero })));
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    fn spawn_search(&mut self, ctx: &egui::Context, query: String) {
        let catalogs = self.addons.searchable_catalogs();
        let tx = self.worker_tx.clone();
        let ctx = ctx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let mut metas: Vec<MetaPreview> = Vec::new();
            for (manifest_url, _name, catalog) in catalogs {
                let extra = crate::features::addons::transport::search_extra(&query);
                if let Ok(response) =
                    client.fetch_catalog(&manifest_url, &catalog.r#type, &catalog.id, &extra)
                {
                    metas.extend(response.metas);
                }
            }
            let _ = tx.send(WorkerMsg::Search(query, metas));
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    /// Fetch streams for a specific video id (episode-aware).
    fn spawn_streams_for(&mut self, ctx: &egui::Context, meta: MetaPreview, video_id: String) {
        let tx = self.worker_tx.clone();
        let ctx = ctx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        let sources: Vec<(String, String, String)> = self
            .addons
            .active()
            .filter_map(|addon| {
                let manifest = addon.manifest.as_ref()?;
                if manifest.supports_resource("stream", &meta.r#type, &video_id) {
                    Some((
                        addon.manifest_url.clone(),
                        manifest.name.clone(),
                        video_id.clone(),
                    ))
                } else {
                    None
                }
            })
            .collect();
        let media_type = meta.r#type.clone();
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let mut groups = Vec::new();
            for (manifest_url, addon_name, id) in sources {
                match client.fetch_streams(&manifest_url, &media_type, &id) {
                    Ok(response) => groups.push(StreamGroup {
                        addon_id: manifest_url,
                        addon_name,
                        streams: response.streams,
                    }),
                    Err(err) => {
                        let _ = tx.send(WorkerMsg::StreamsError(err.to_string()));
                    }
                }
            }
            let _ = tx.send(WorkerMsg::Streams(groups));
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
        self.streams.loading = true;
    }

    fn drain_worker(&mut self) {
        while let Ok(msg) = self.worker_rx.try_recv() {
            match msg {
                WorkerMsg::Manifests(manifests) => {
                    for manifest in manifests {
                        self.addons.apply_manifest(manifest);
                    }
                    self.addons.save();
                    self.pending_boot = true;
                }
                WorkerMsg::ManifestError(message) => {
                    self.show_toast(format!("Addon failed: {message}"));
                }
                WorkerMsg::Home(payload) => {
                    self.home.set_hero(payload.hero);
                    self.home.set_sections(payload.sections);
                }
                WorkerMsg::HomeError(detail) => {
                    if self.home.state.sections.is_empty() {
                        self.home.set_error(Some(format!(
                            "Could not reach your addons ({detail}). Check your connection."
                        )));
                    }
                }
                WorkerMsg::Search(query, metas) => {
                    if query == self.search.state.submitted_query {
                        self.search.append_results(metas);
                        self.search.finish_loading(None);
                    }
                }
                WorkerMsg::Streams(groups) => {
                    self.streams.set_results(groups);
                }
                WorkerMsg::StreamsError(message) => {
                    if self.streams.groups.is_empty() {
                        self.streams.set_error(message);
                    }
                }
                WorkerMsg::Calendar(entries) => {
                    self.calendar_screen.state.set_entries(entries);
                    let candidates = self
                        .calendar_screen
                        .state
                        .entries
                        .iter()
                        .map(|e| crate::features::notifications::NotificationEntry {
                            series_id: e.series_id.clone(),
                            series_name: e.series_name.clone(),
                            episode_label: e.label(),
                            released: e.released.clone(),
                            notified: false,
                        })
                        .collect();
                    self.notifications.sync_from_calendar(candidates);
                }
                WorkerMsg::Meta(details) => {
                    if let Some(current) = &self.detail.state.meta {
                        if current.id == details.id {
                            self.detail.set_details(details);
                        }
                    }
                }
                WorkerMsg::DownloadFinished {
                    id,
                    status,
                    received,
                    error,
                } => {
                    self.downloads.update_status(&id, status, received, error);
                    if status == crate::features::downloads::DownloadStatus::Complete {
                        self.show_toast("Download complete".into());
                    } else {
                        self.show_toast("Download failed".into());
                    }
                }
                WorkerMsg::TrackerSync(message) => {
                    self.show_toast(message);
                }
                WorkerMsg::Browse(items) => {
                    self.browse_screen.append(items);
                }
                WorkerMsg::BrowseError(message) => {
                    self.browse_screen.fail(message);
                }
                WorkerMsg::UpdateStatus(message) => {
                    self.settings_screen.checking_update = false;
                    self.settings_screen.update_status = Some(message);
                }
            }
        }
    }

    fn show_toast(&mut self, message: String) {
        self.toast = Some((message, Instant::now()));
    }

    /// Fetch a page of a catalog for the browse grid.
    fn spawn_browse_fetch(&mut self, ctx: &egui::Context, target: BrowseTarget, skip: Option<u32>) {
        let tx = self.worker_tx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        let ctx = ctx.clone();
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let extra = match skip {
                Some(skip) if skip > 0 => format!("skip={skip}"),
                _ => String::new(),
            };
            let message = match client.fetch_catalog(
                &target.manifest_url,
                &target.media_type,
                &target.catalog_id,
                &extra,
            ) {
                Ok(response) => WorkerMsg::Browse(response.metas),
                Err(err) => WorkerMsg::BrowseError(err.to_string()),
            };
            let _ = tx.send(message);
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    /// Open the browse grid for one catalog, resolving the addon URL.
    fn open_browse(&mut self, ctx: &egui::Context, key: &str) {
        // Home section keys are `"{addon_name}::{catalog_id}"`.
        let Some((addon_name, catalog_id)) = key.split_once("::") else {
            return;
        };
        let target = self
            .addons
            .active()
            .find(|addon| {
                addon
                    .manifest
                    .as_ref()
                    .map(|m| m.name == addon_name && m.catalogs.iter().any(|c| c.id == catalog_id))
                    .unwrap_or(false)
            })
            .and_then(|addon| {
                let manifest = addon.manifest.as_ref()?;
                let catalog = manifest.catalogs.iter().find(|c| c.id == catalog_id)?;
                Some(BrowseTarget {
                    manifest_url: addon.manifest_url.clone(),
                    addon_name: manifest.name.clone(),
                    media_type: catalog.r#type.clone(),
                    catalog_id: catalog.id.clone(),
                    title: catalog.name.clone(),
                })
            });
        let Some(target) = target else {
            self.show_toast("Catalog not found".into());
            return;
        };
        self.browse_screen.open(target.clone());
        self.route = Route::Browse;
        self.spawn_browse_fetch(ctx, target, None);
    }

    /// Snapshot the current position into the progress store and update
    /// Discord presence. Called while playing and on stop.
    fn record_current_progress(&mut self, finishing: bool) {
        let (position, duration) = self
            .player
            .engine
            .with(|mpv| (mpv.position_seconds(), mpv.duration_seconds()))
            .unwrap_or((0.0, 0.0));
        if duration <= 0.0 {
            return;
        }
        let Some(video_id) = self.playing_video_id.clone() else {
            return;
        };
        let meta = self.playing_meta.clone();
        let (parent_id, parent_type, title, poster, background, season, episode, episode_title) =
            if let Some(meta) = &meta {
                (
                    meta.id.clone(),
                    meta.r#type.clone(),
                    meta.name.clone(),
                    meta.poster.clone(),
                    meta.background.clone(),
                    None,
                    None,
                    None,
                )
            } else {
                (
                    video_id.clone(),
                    "movie".to_string(),
                    self.player.title.clone(),
                    None,
                    None,
                    None,
                    None,
                    None,
                )
            };
        let entry = crate::features::library::WatchProgressEntry {
            video_id: video_id.clone(),
            parent_meta_id: parent_id,
            parent_meta_type: parent_type,
            title,
            poster,
            background,
            season,
            episode,
            episode_title,
            position_ms: (position.max(0.0) * 1000.0) as u64,
            duration_ms: (duration.max(0.0) * 1000.0) as u64,
            updated_at_epoch_ms: 0,
        };
        self.progress.record(entry);

        if self.settings.discord_presence {
            self.discord.set_enabled("1324500000000000000", true);
            let subtitle = if finishing {
                "Stopped".to_string()
            } else {
                format!("{} / {}", format_clock(position), format_clock(duration))
            };
            let mut activity =
                crate::features::discord::DiscordActivity::watching(&self.player.title, &subtitle);
            if let Some(meta) = &meta {
                activity.large_text = Some(meta.name.clone());
                activity.large_image = meta.poster.clone();
            }
            self.discord.update(activity);
        }
    }

    /// Queue an offline download of the best available stream for `meta`.
    fn queue_download(&mut self, meta: &MetaPreview) {
        let Some(group) = self.streams.groups.iter().find(|g| !g.streams.is_empty()) else {
            self.show_toast("Open streams first so Nuvio can pick a source".into());
            return;
        };
        let Some(stream) = group.streams.iter().find(|s| s.url.is_some()) else {
            self.show_toast("No downloadable stream available".into());
            return;
        };
        let url = stream.url.clone().unwrap_or_default();
        let extension = if url.contains(".mkv") { "mkv" } else { "mp4" };
        let file_name = crate::features::downloads::safe_file_name(&meta.name, extension);
        let job = crate::features::downloads::DownloadJob {
            title: meta.name.clone(),
            source_url: url.clone(),
            file_name: file_name.clone(),
            poster: meta.poster.clone(),
            media_type: meta.r#type.clone(),
            video_id: meta.id.clone(),
            ..Default::default()
        };
        let id = self.downloads.add(job);
        self.show_toast("Download queued".into());

        let tx = self.worker_tx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            let result =
                crate::features::downloads::download_file(&url, &file_name, |received, total| {
                    let _ = (received, total);
                });
            let message = match result {
                Ok(path) => {
                    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    WorkerMsg::DownloadFinished {
                        id,
                        status: crate::features::downloads::DownloadStatus::Complete,
                        received: size,
                        error: None,
                    }
                }
                Err(err) => WorkerMsg::DownloadFinished {
                    id,
                    status: crate::features::downloads::DownloadStatus::Failed,
                    received: 0,
                    error: Some(err),
                },
            };
            let _ = tx.send(message);
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }

    /// Start an embedded-playback session for a downloaded file.
    fn play_download(&mut self, job: &crate::features::downloads::DownloadJob) {
        let Ok(dir) = crate::features::downloads::downloads_dir() else {
            self.show_toast("Downloads folder unavailable".into());
            return;
        };
        let path = dir.join(&job.file_name);
        if !path.exists() {
            self.show_toast("Downloaded file is missing".into());
            return;
        }
        let url = path.to_string_lossy().to_string();
        self.player.open(&url, &job.title);
        self.route = Route::Player;
        self.last_mouse_move_zero();
    }

    /// Fetch calendar entries for every series in the library.
    fn spawn_calendar_fetch(&mut self, ctx: &egui::Context) {
        let series: Vec<(String, String)> = self
            .library
            .iter()
            .filter(|item| item.media_type == "series")
            .map(|item| (item.id.clone(), item.name.clone()))
            .collect();
        if series.is_empty() {
            self.calendar_screen.state.set_entries(Vec::new());
            self.show_toast("Save some series to your library first".into());
            return;
        }
        let tx = self.worker_tx.clone();
        let ctx = ctx.clone();
        let sources: Vec<(String, String)> = self
            .addons
            .active()
            .filter_map(|addon| {
                let manifest = addon.manifest.as_ref()?;
                if manifest.supports_resource("meta", "series", "tt") {
                    Some((addon.manifest_url.clone(), manifest.name.clone()))
                } else {
                    None
                }
            })
            .collect();
        std::thread::spawn(move || {
            let client = AddonClient::new();
            let mut entries = Vec::new();
            for (series_id, series_name) in &series {
                for (manifest_url, _name) in &sources {
                    let url = crate::features::addons::transport::meta_url(
                        manifest_url,
                        "series",
                        series_id,
                    );
                    let Ok(response) = client.fetch_meta_url(&url) else {
                        continue;
                    };
                    let Some(meta) = response.meta else { continue };
                    entries.extend(crate::features::calendar::entries_from_series([(
                        series_id.clone(),
                        series_name.clone(),
                        meta.poster.clone(),
                        meta.videos,
                    )]));
                    break;
                }
            }
            let _ = tx.send(WorkerMsg::Calendar(entries));
            ctx.request_repaint();
        });
    }

    /// Open the detail page for a series id known from the calendar.
    fn open_series_by_id(&mut self, series_id: &str) {
        if let Some(item) = self.library.iter().find(|i| i.id == series_id) {
            let meta = MetaPreview {
                id: item.id.clone(),
                r#type: item.media_type.clone(),
                name: item.name.clone(),
                poster: item.poster.clone(),
                background: item.background.clone(),
                logo: item.logo.clone(),
                release_info: item.release_info.clone(),
                imdb_rating: item.imdb_rating.clone(),
                ..Default::default()
            };
            self.open_detail(meta);
            return;
        }
        if let Some(entry) = self
            .calendar_screen
            .state
            .entries
            .iter()
            .find(|e| e.series_id == series_id)
        {
            let meta = MetaPreview {
                id: entry.series_id.clone(),
                r#type: "series".into(),
                name: entry.series_name.clone(),
                poster: entry.poster.clone(),
                ..Default::default()
            };
            self.open_detail(meta);
        }
    }

    /// Apply an integrations-screen action.
    fn handle_integrations_action(&mut self, ctx: &egui::Context, action: IntegrationsAction) {
        match action {
            IntegrationsAction::None => {}
            IntegrationsAction::Save(credentials) => {
                self.credentials = credentials;
                let _ = persist::save_json(files::TRACKERS, &self.credentials);
                self.show_toast("Integration settings saved".into());
            }
            IntegrationsAction::ConnectTrakt => {
                if !self.credentials.trakt_ready() {
                    self.show_toast("Trakt client id and token are required".into());
                    return;
                }
                let credentials = self.credentials.clone();
                let tx = self.worker_tx.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let client = crate::features::sync::TraktClient::new(
                        &credentials.trakt_client_id,
                        credentials.trakt_access_token.clone(),
                    );
                    match client.fetch_watchlist() {
                        Ok(items) => {
                            let _ = tx.send(WorkerMsg::TrackerSync(format!(
                                "Trakt connected · {} watchlist items",
                                items.len()
                            )));
                        }
                        Err(err) => {
                            let _ = tx.send(WorkerMsg::TrackerSync(format!("Trakt failed: {err}")));
                        }
                    }
                    ctx.request_repaint();
                });
            }
            IntegrationsAction::ConnectSimkl => {
                if !self.credentials.simkl_ready() {
                    self.show_toast("Simkl client id and token are required".into());
                    return;
                }
                let credentials = self.credentials.clone();
                let tx = self.worker_tx.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let client = crate::features::sync::SimklClient::new(
                        &credentials.simkl_client_id,
                        credentials.simkl_access_token.clone(),
                    );
                    let message = match client.fetch_watchlist() {
                        Ok(items) => format!("Simkl connected · {} items", items.len()),
                        Err(err) => format!("Simkl failed: {err}"),
                    };
                    let _ = tx.send(WorkerMsg::TrackerSync(message));
                    ctx.request_repaint();
                });
            }
            IntegrationsAction::SyncNow => {
                self.show_toast("Sync started".into());
                let credentials = self.credentials.clone();
                let tx = self.worker_tx.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    if credentials.trakt_ready() {
                        let client = crate::features::sync::TraktClient::new(
                            &credentials.trakt_client_id,
                            credentials.trakt_access_token.clone(),
                        );
                        let message = match client.fetch_watchlist() {
                            Ok(items) => format!("Trakt synced · {} items", items.len()),
                            Err(err) => format!("Trakt sync failed: {err}"),
                        };
                        let _ = tx.send(WorkerMsg::TrackerSync(message));
                    }
                    ctx.request_repaint();
                });
            }
        }
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        let theme = ResolvedTheme::new(
            self.settings.theme,
            &self.settings.custom_colors,
            self.settings.amoled,
        );
        if theme != self.theme {
            self.theme = theme;
            apply_visuals(ctx, &self.theme);
        }
    }

    fn toggle_library(&mut self, meta: &MetaPreview) {
        let key = meta.stable_key();
        if let Some(index) = self.library.iter().position(|item| item.key == key) {
            self.library.remove(index);
            self.show_toast("Removed from library".into());
        } else {
            let now = now_ms();
            self.library.push(LibraryItem {
                key,
                id: meta.id.clone(),
                media_type: meta.r#type.clone(),
                name: meta.name.clone(),
                poster: meta.poster.clone(),
                background: meta.background.clone(),
                logo: meta.logo.clone(),
                release_info: meta.release_info.clone(),
                imdb_rating: meta.imdb_rating.clone(),
                section: LibrarySection::Watchlist,
                added_at_epoch_ms: now,
                updated_at_epoch_ms: now,
            });
            self.show_toast("Added to library".into());
        }
        let _ = persist::save_json(files::LIBRARY, &self.library);
    }

    fn open_detail(&mut self, meta: MetaPreview) {
        let preview = MetaPreview {
            id: meta.id.clone(),
            r#type: meta.r#type.clone(),
            name: meta.name.clone(),
            poster: meta.poster.clone(),
            background: meta.background.clone(),
            logo: meta.logo.clone(),
            release_info: meta.release_info.clone(),
            imdb_rating: meta.imdb_rating.clone(),
            description: meta.description.clone(),
            genres: meta.genres.clone(),
            ..Default::default()
        };
        self.route = Route::Detail(preview.clone());
        self.spawn_meta_fetch(preview);
    }

    /// Fetch full meta details (episode list) for the detail screen.
    fn spawn_meta_fetch(&mut self, meta: MetaPreview) {
        if meta.r#type != "series" {
            // Movies need no episode list.
            self.detail.load(meta);
            self.detail.state.loading = false;
            return;
        }
        self.detail.load(meta.clone());
        let sources: Vec<String> = self
            .addons
            .active()
            .filter_map(|addon| {
                let manifest = addon.manifest.as_ref()?;
                if manifest.supports_resource("meta", &meta.r#type, &meta.id) {
                    Some(addon.manifest_url.clone())
                } else {
                    None
                }
            })
            .collect();
        let tx = self.worker_tx.clone();
        let busy = std::sync::Arc::clone(&self.worker_busy);
        busy.store(true, std::sync::atomic::Ordering::SeqCst);
        std::thread::spawn(move || {
            let client = AddonClient::new();
            for manifest_url in sources {
                if let Ok(response) = client.fetch_meta(&manifest_url, &meta.r#type, &meta.id) {
                    if let Some(details) = response.meta {
                        let _ = tx.send(WorkerMsg::Meta(details));
                        break;
                    }
                }
            }
            busy.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }

    fn handle_settings_action(&mut self, ctx: &egui::Context, action: SettingsAction) {
        match action {
            SettingsAction::CheckForUpdates => {
                self.settings_screen.checking_update = true;
                self.settings_screen.update_status = Some("Checking for updates…".into());
                let tx = self.worker_tx.clone();
                std::thread::spawn(move || {
                    let updater = crate::features::updater::Updater::default();
                    let message = match updater.check(crate::APP_VERSION) {
                        Ok(Some(release)) => format!(
                            "Update available: {} — download from {}",
                            release.version(),
                            release.html_url
                        ),
                        Ok(None) => "You are running the latest version.".to_string(),
                        Err(err) => format!("Update check failed: {err}"),
                    };
                    let _ = tx.send(WorkerMsg::UpdateStatus(message));
                });
            }
            SettingsAction::None => {}
            SettingsAction::OpenIntegrations => {
                self.integrations_screen.load(&self.credentials);
                self.route = Route::Integrations;
            }
            SettingsAction::LanguageChanged(code) => {
                self.translations = Translator::new(&code);
                let _ = persist::save_json(files::SETTINGS, &self.settings);
                self.show_toast(format!("Language set to {}", self.translations.code()));
            }
            SettingsAction::SaveSettings => {
                let _ = persist::save_json(files::SETTINGS, &self.settings);
                apply_text_styles(ctx, crate::core::tokens::DESKTOP_FONT_SCALE);
                self.sync_theme(ctx);
            }
            SettingsAction::InstallAddon(url) => {
                let tx = self.worker_tx.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let client = AddonClient::new();
                    match client.fetch_manifest(&url) {
                        Ok(manifest) => {
                            let _ = tx.send(WorkerMsg::Manifests(vec![manifest]));
                        }
                        Err(err) => {
                            let _ = tx.send(WorkerMsg::ManifestError(err.to_string()));
                        }
                    }
                    ctx.request_repaint();
                });
            }
            SettingsAction::RemoveAddon(url) => {
                self.addons.remove(&url);
                self.addons.save();
                self.show_toast("Addon removed".into());
            }
            SettingsAction::ToggleAddon(url, enabled) => {
                self.addons.set_enabled(&url, enabled);
                self.addons.save();
            }
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn format_clock(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

impl eframe::App for NuvioApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(self.theme.background()).to_array()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sync_theme(&ctx);
        self.drain_worker();

        if self.pending_boot {
            self.spawn_boot_fetch(&ctx);
        }
        // Autoplay hand-off queued at the end of the previous episode.
        if let Some((meta, video_id)) = self.pending_streams.take() {
            self.spawn_streams_for(&ctx, meta.clone(), video_id);
            self.streams.loading = true;
            self.route = Route::Streams(meta);
        }
        // Load home once manifests are known and empty.
        if matches!(self.route, Route::Tabs)
            && self.tab == Tab::Home
            && !self.home.state.loading
            && self.home.state.sections.is_empty()
            && self.home.state.error.is_none()
            && !self.addons.catalogs().is_empty()
        {
            self.spawn_home_fetch(&ctx);
        }

        let now = self.started.elapsed().as_secs_f64();
        let screen = ui.max_rect();

        // Splash overlay: fades out over the first 900 ms, like the Compose
        // splash. Drawn above everything and consumes input while visible.
        if now < 0.9 {
            let alpha = (1.0 - (now / 0.7).clamp(0.0, 1.0)) as f32;
            ui.painter().rect_filled(
                screen,
                0.0,
                crate::ui::with_alpha(self.theme.background(), (255.0 * alpha) as u8),
            );
            let galley = ui.painter().layout_no_wrap(
                "Nuvio".to_string(),
                FontId::proportional(46.0),
                with_alpha(self.theme.text_primary(), (255.0 * alpha) as u8),
            );
            ui.painter().galley(
                screen.center() - galley.size() * 0.5,
                galley,
                with_alpha(self.theme.text_primary(), (255.0 * alpha) as u8),
            );
            ui.interact(screen, ui.scope_id().with("splash"), Sense::click());
            ctx.request_repaint();
            return;
        }

        // Fullscreen player covers everything, including the title bar.
        if matches!(self.route, Route::Player) {
            // Ensure the embedded video surface exists and covers the player.
            self.sync_embed_host(_frame, screen);
            let action = self.player.ui(ui, &self.theme, now);
            match action {
                PlayerAction::Close => {
                    self.route = Route::Tabs;
                    self.hide_embed_host();
                    self.record_current_progress(true);
                    self.player.engine.with(|mpv| mpv.command(&["stop"]));
                    self.discord.clear();
                    if self.settings.autoplay_next_episode {
                        self.autoplay_next_episode();
                    }
                }
                PlayerAction::TogglePause => {
                    self.player.engine.with(|mpv| {
                        if mpv.is_paused() {
                            mpv.play();
                        } else {
                            mpv.pause();
                        }
                    });
                }
                PlayerAction::Seek(seconds) => {
                    self.player.engine.with(|mpv| mpv.seek_absolute(seconds));
                }
                PlayerAction::Volume(volume) => {
                    self.player.engine.with(|mpv| mpv.set_volume(volume));
                    self.settings.player_volume = volume as f32;
                }
                PlayerAction::ToggleFullscreen => {
                    self.fullscreen = !self.fullscreen;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
                }
                PlayerAction::None => {}
            }
            // Track progress roughly once per second while playing.
            if self.started.elapsed().as_millis() % 1000 < 20 {
                self.record_current_progress(false);
            }
            self.maybe_persist_window(&ctx, screen);
            return;
        }

        // Custom Windows title bar.
        let title_rect = Rect::from_min_size(
            screen.min,
            vec2(screen.width(), desktop_nav::TITLE_BAR_HEIGHT),
        );
        let window_title = match &self.route {
            Route::Tabs => format!("Nuvio — {}", self.tab.label()),
            Route::Detail(meta) => format!("Nuvio — {}", meta.name),
            Route::Streams(meta) => format!("Nuvio — Streams — {}", meta.name),
            Route::Downloads => "Nuvio — Downloads".into(),
            Route::Collections => "Nuvio — Collections".into(),
            Route::Calendar => "Nuvio — Calendar".into(),
            Route::Integrations => "Nuvio — Integrations".into(),
            Route::Browse => "Nuvio — Browse".into(),
            Route::Player => "Nuvio".into(),
        };
        if nav::title_bar(ui, title_rect, &self.theme, &window_title) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let body = Rect::from_min_max(pos2(screen.left(), title_rect.bottom()), screen.max);
        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body));

        let use_sidebar = nav::uses_sidebar(self.settings.desktop_navigation_layout);
        let show_background_sidebar = self.tab != Tab::Home
            || self.settings.nav_bar_style == crate::features::settings::NavBarStyle::Expanded;

        let mut pending_tab = None;

        let content_rect = if use_sidebar {
            let side_clicked = nav::sidebar(
                &mut body_ui,
                body,
                &self.theme,
                &mut self.sidebar,
                self.tab,
                self.settings.nav_bar_style,
                show_background_sidebar,
            );
            if let Some(tab) = side_clicked.tab {
                pending_tab = Some(tab);
            }
            if let Some(key) = side_clicked.secondary {
                self.route = match key {
                    "downloads" => Route::Downloads,
                    "collections" => Route::Collections,
                    "calendar" => Route::Calendar,
                    "integrations" => Route::Integrations,
                    _ => Route::Tabs,
                };
            }
            if self.sidebar.expansion > 0.05 {
                ctx.request_repaint();
            }
            Rect::from_min_max(
                pos2(body.left() + self.sidebar.width(), body.top()),
                body.max,
            )
        } else {
            // Top bar jelly navigation.
            let bar_area = Rect::from_min_size(
                screen.min,
                vec2(screen.width(), compact_bar_height() + 20.0),
            );
            let clicked = self.top_bar.ui(
                &mut body_ui,
                bar_area,
                &self.theme,
                self.settings.nav_bar_style,
                self.settings.hero_enabled && self.home.state.hero.is_some(),
                self.home.state.scrolled_from_top,
                self.settings.nav_bar_glow,
            );
            if let Some(tab) = clicked {
                pending_tab = Some(tab);
            }
            Rect::from_min_max(
                pos2(body.left(), body.top() + nav::top_chrome_height()),
                body.max,
            )
        };

        if let Some(tab) = pending_tab {
            if self.tab == tab && tab == Tab::Home {
                // Re-click Home: refresh.
                self.home = HomeScreen::default();
                self.home.set_loading(true);
                self.pending_boot = true;
            }
            self.tab = tab;
            if !matches!(self.route, Route::Tabs) {
                self.route = Route::Tabs;
            }
        }

        // Animate content offset while the sidebar is expanded so the main
        // content shifts like the Compose layout does.
        let target_expansion = if use_sidebar {
            self.sidebar.expansion
        } else {
            0.0
        };
        let next = smooth_toward(
            self.chrome_expansion,
            target_expansion,
            ctx.input(|i| i.stable_dt),
            0.08,
        );
        if (next - self.chrome_expansion).abs() > 0.001 {
            ctx.request_repaint();
        }
        self.chrome_expansion = next;

        let inner_rect = Rect::from_min_max(
            pos2(content_rect.left() + 24.0, content_rect.top() + 8.0),
            pos2(content_rect.right() - 24.0, content_rect.bottom() - 12.0),
        );
        let mut content_ui = body_ui.new_child(egui::UiBuilder::new().max_rect(inner_rect));

        // Routes.
        match self.route.clone() {
            Route::Detail(meta) => {
                let library_item = self
                    .library
                    .iter()
                    .find(|item| item.key == meta.stable_key())
                    .cloned();
                let action = self.detail.ui(
                    &mut content_ui,
                    &mut self.images,
                    &self.theme,
                    &meta,
                    library_item.as_ref(),
                    &self.progress,
                );
                match action {
                    DetailAction::Back => self.route = Route::Tabs,
                    DetailAction::ToggleLibrary => self.toggle_library(&meta),
                    DetailAction::Play => {
                        let video_id = self
                            .detail
                            .state
                            .details
                            .as_ref()
                            .and_then(|d| d.default_video_id().map(str::to_string))
                            .unwrap_or_else(|| meta.id.clone());
                        self.playing_video_id = Some(video_id.clone());
                        self.spawn_streams_for(&ctx, meta.clone(), video_id);
                        self.streams.loading = true;
                        self.route = Route::Streams(meta);
                    }
                    DetailAction::PlayVideo { video_id, label } => {
                        self.playing_video_id = Some(video_id.clone());
                        self.spawn_streams_for(&ctx, meta.clone(), video_id);
                        self.streams.loading = true;
                        self.show_toast(format!("Loading streams · {label}"));
                        self.route = Route::Streams(meta);
                    }
                    DetailAction::Download => {
                        self.queue_download(&meta);
                    }
                    DetailAction::SeasonChanged(season) => {
                        self.detail.state.selected_season = Some(season);
                    }
                    DetailAction::None => {}
                }
            }
            Route::Streams(meta) => {
                let action = self.streams.ui(&mut content_ui, &self.theme, &meta.name);
                match action {
                    StreamsAction::Back => self.route = Route::Detail(meta),
                    StreamsAction::Play {
                        url,
                        title,
                        subtitles,
                    } => {
                        let display = format!("{} — {}", meta.name, title);
                        self.playing_video_id = Some(meta.id.clone());
                        self.playing_meta = Some(meta.clone());
                        self.player.open(&url, &display);
                        self.attach_subtitles(&subtitles);
                        self.route = Route::Player;
                        self.last_mouse_move_zero();
                    }
                    StreamsAction::External(url) => {
                        self.show_toast(format!("External stream: {url}"));
                    }
                    StreamsAction::None => {}
                }
            }
            Route::Player => unreachable!("handled above"),
            Route::Downloads => {
                let action = self.downloads_screen.ui(
                    &mut content_ui,
                    &mut self.images,
                    &self.theme,
                    &self.downloads.jobs,
                );
                if let Some(job) = action.play {
                    self.play_download(&job);
                }
                if let Some(id) = action.cancel {
                    self.downloads.update_status(
                        &id,
                        crate::features::downloads::DownloadStatus::Cancelled,
                        0,
                        None,
                    );
                }
                if let Some(id) = action.remove {
                    self.downloads.remove(&id);
                }
            }
            Route::Collections => {
                let action = self.collections_screen.ui(
                    &mut content_ui,
                    &mut self.images,
                    &self.theme,
                    &self.collections,
                );
                if let Some(name) = action.create {
                    self.collections.create(&name);
                }
                if let Some(id) = action.delete {
                    self.collections.delete(&id);
                }
            }
            Route::Calendar => {
                let action =
                    self.calendar_screen
                        .ui(&mut content_ui, &self.theme, &self.translations);
                if action.refresh {
                    self.spawn_calendar_fetch(&ctx);
                }
                if let Some(series_id) = action.open_series {
                    self.open_series_by_id(&series_id);
                }
            }
            Route::Integrations => {
                let action =
                    self.integrations_screen
                        .ui(&mut content_ui, &self.theme, &self.translations);
                self.handle_integrations_action(&ctx, action);
            }
            Route::Browse => {
                let action = self.browse_screen.ui(
                    &mut content_ui,
                    &mut self.images,
                    &self.theme,
                    self.settings.poster_size,
                    now,
                );
                if action.back {
                    self.route = Route::Tabs;
                }
                if let Some(meta) = action.open_meta {
                    self.open_detail(meta);
                }
                if action.load_more {
                    if let Some(target) = self.browse_screen.target.clone() {
                        let skip = self.browse_screen.next_skip;
                        self.spawn_browse_fetch(&ctx, target, Some(skip));
                    }
                }
            }
            Route::Tabs => match self.tab {
                Tab::Home => {
                    let continue_watching: Vec<&crate::features::library::WatchProgressEntry> =
                        self.progress.continue_watching(12);
                    let action = self.home.ui(
                        &mut content_ui,
                        &mut self.images,
                        &self.theme,
                        self.settings.poster_size,
                        self.settings.hero_enabled,
                        now,
                        &continue_watching,
                    );
                    if action.play_hero {
                        if let Some(hero) = self.home.state.hero.clone() {
                            self.open_detail(hero);
                        }
                    }
                    if let Some(meta) = action.open_meta {
                        self.open_detail(meta);
                    }
                    if let Some((meta, video_id)) = action.resume {
                        self.playing_video_id = Some(video_id.clone());
                        self.spawn_streams_for(&ctx, meta.clone(), video_id);
                        self.streams.loading = true;
                        self.route = Route::Streams(meta);
                    }
                    if let Some(key) = action.see_all {
                        self.open_browse(&ctx, &key);
                    }
                }
                Tab::Search => {
                    let action = self.search.ui(
                        &mut content_ui,
                        &mut self.images,
                        &self.theme,
                        self.settings.poster_size,
                        now,
                    );
                    if let Some(query) = action.search {
                        self.spawn_search(&ctx, query);
                    }
                    if let Some(meta) = action.open_meta {
                        self.open_detail(meta);
                    }
                }
                Tab::Library => {
                    let action = self.library_screen.ui(
                        &mut content_ui,
                        &mut self.images,
                        &self.theme,
                        self.settings.poster_size,
                        &self.library,
                    );
                    if let Some(item) = action.open_item {
                        let meta = MetaPreview {
                            id: item.id.clone(),
                            r#type: item.media_type.clone(),
                            name: item.name.clone(),
                            poster: item.poster.clone(),
                            background: item.background.clone(),
                            logo: item.logo.clone(),
                            release_info: item.release_info.clone(),
                            imdb_rating: item.imdb_rating.clone(),
                            ..Default::default()
                        };
                        self.open_detail(meta);
                    }
                }
                Tab::Settings => {
                    let busy = self.worker_busy.load(std::sync::atomic::Ordering::SeqCst);
                    let action = self.settings_screen.ui(
                        &mut content_ui,
                        &self.theme,
                        &mut self.settings,
                        self.addons.all(),
                        busy,
                    );
                    self.handle_settings_action(&ctx, action);
                }
            },
        }

        // Toast overlay.
        if let Some((message, when)) = self.toast.clone() {
            let elapsed = when.elapsed().as_secs_f32();
            if elapsed > 2.6 {
                self.toast = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
                let alpha = if elapsed > 2.0 {
                    1.0 - (elapsed - 2.0) / 0.6
                } else {
                    1.0
                };
                let pos = pos2(screen.center().x, screen.bottom() - 48.0);
                let galley = ui.painter().layout_no_wrap(
                    message,
                    FontId::proportional(12.5),
                    self.theme.text_primary(),
                );
                let rect = Rect::from_center_size(pos, galley.size() + vec2(34.0, 20.0));
                ui.painter().rect_filled(
                    rect,
                    radius::FULL,
                    with_alpha(Color32::from_rgb(0x24, 0x24, 0x24), (235.0 * alpha) as u8),
                );
                ui.painter().galley(
                    rect.center() - galley.size() * 0.5,
                    galley,
                    with_alpha(self.theme.text_primary(), (255.0 * alpha) as u8),
                );
                let _ = Align2::CENTER_CENTER;
            }
        }

        self.images.pump(&ctx);
        if self.images.in_flight() > 0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }

        self.maybe_persist_window(&ctx, screen);
    }
}

impl NuvioApp {
    fn last_mouse_move_zero(&mut self) {
        self.player.last_mouse_move = self.started.elapsed().as_secs_f64();
    }

    /// Create (once) and position the child window libmpv renders into, so the
    /// video is composited inside the Nuvio window instead of a separate one.
    fn sync_embed_host(&mut self, frame: &eframe::Frame, screen: Rect) {
        if self.embed_host.is_none() {
            #[cfg(windows)]
            if let Some(parent) = crate::features::embed::window_handle(frame) {
                if let Some(host) = crate::features::embed::EmbedHost::new(parent) {
                    self.embed_host = Some(host);
                }
            }
            #[cfg(not(windows))]
            let _ = frame;
        }
        let Some(host) = self.embed_host.as_mut() else {
            return;
        };
        let x = screen.left() as i32 + 1;
        let y = screen.top() as i32 + 1;
        let width = (screen.width() as i32 - 2).max(1);
        // Reserve a strip at the bottom for the egui controls bar: a child
        // HWND always paints above the egui layer, so overlapping would hide
        // the play/seek UI.
        let controls_strip = 118.0;
        let height = (screen.height() as i32 - 2 - controls_strip as i32).max(1);
        host.place(x, y, width, height);
        let hwnd = host.hwnd();
        self.player
            .engine
            .with(|mpv| mpv.set_property("wid", crate::features::player::PropValue::Int(hwnd)));
    }

    fn hide_embed_host(&mut self) {
        if let Some(host) = self.embed_host.as_mut() {
            host.hide();
        }
    }
    /// After an episode finishes, open the next one in the same season.
    fn autoplay_next_episode(&mut self) {
        let Some(meta) = self.playing_meta.clone() else {
            return;
        };
        let Some(video_id) = self.playing_video_id.clone() else {
            return;
        };
        let Some(details) = self.detail.state.details.clone() else {
            return;
        };
        if details.id != meta.id {
            return;
        }
        let current = details.videos.iter().find(|v| v.id == video_id);
        let (Some(season), Some(episode)) = (
            current.and_then(|v| v.season),
            current.and_then(|v| v.episode),
        ) else {
            return;
        };
        let finished = self
            .progress
            .for_video(&video_id)
            .map(|entry| entry.is_finished())
            .unwrap_or(false);
        if !finished {
            return;
        }
        if let Some(next) = details.next_episode(season, episode) {
            let next_id = next.id.clone();
            let label = format!(
                "S{:02}E{:02}",
                next.season.unwrap_or(season),
                next.episode.unwrap_or(episode + 1)
            );
            self.show_toast(format!("Up next: {label}"));
            self.playing_video_id = Some(next_id.clone());
            self.pending_streams = Some((meta, next_id));
        }
    }

    /// Register sidecar subtitle tracks with mpv. Remote `.srt` files are
    /// fetched and normalised to WebVTT in the cache directory first.
    fn attach_subtitles(&mut self, tracks: &[crate::features::subtitles::SubtitleTrack]) {
        if tracks.is_empty() {
            return;
        }
        let cache = crate::features::persist::data_dir().join("subtitles");
        let _ = std::fs::create_dir_all(&cache);
        for (index, track) in tracks.iter().take(4).enumerate() {
            let text = match crate::features::subtitles::fetch_text(&track.url) {
                Ok(text) => text,
                Err(_) => continue,
            };
            let format = crate::features::subtitles::detect_format(&text);
            let body = if format == "srt" {
                crate::features::subtitles::srt_to_vtt(&text)
            } else {
                text
            };
            let ext = if format == "srt" { "vtt" } else { format };
            let safe_lang: String = track
                .language
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let path = cache.join(format!("track_{index}_{safe_lang}.{ext}"));
            if std::fs::write(&path, body).is_err() {
                continue;
            }
            let path_string = path.to_string_lossy().to_string();
            let lang = track.language.clone();
            let label = track.label().to_string();
            self.player.engine.with(|mpv| {
                mpv.command(&["sub-add", &path_string, "select", &label, &lang]);
            });
            break;
        }
    }

    fn maybe_persist_window(&mut self, ctx: &egui::Context, screen: Rect) {
        if self.next_window_save.elapsed().as_secs() < 4 {
            return;
        }
        self.next_window_save = Instant::now();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let state = WindowState {
            x: screen.left(),
            y: screen.top(),
            width: screen.width(),
            height: screen.height(),
            maximized,
            fullscreen: self.fullscreen,
        };
        let _ = persist::save_json(files::WINDOW_STATE, &state);
    }
}

/// Spacing constant used when laying out the content area for the sidebar.
pub fn sidebar_content_inset() -> f32 {
    desktop_nav::SIDEBAR_COLLAPSED_WIDTH + space::S16
}
