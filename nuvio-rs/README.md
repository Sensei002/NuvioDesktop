# Nuvio Desktop — native Rust rewrite (Windows)

A native Rust implementation of Nuvio Desktop. **No WebView2, no Electron, no
Tauri.** The window is a winit/egui surface, video is decoded by libmpv inside
an embedded child window, and all HTTP is pure Rust.

## Feature parity with the Compose build

| Area | Status |
| --- | --- |
| Design tokens (spacing, radius, motion, type) | ported 1:1 |
| 13 accent themes + custom + AMOLED | ported 1:1 |
| Jelly nav bar (spring physics, drag stretch, rubber band) | ported 1:1 |
| JetBrains Sans, 1.08 font scale | bundled, same files |
| Custom undecorated Windows chrome | window controls, drag, double-click maximize |
| Hover-expanding sidebar (76 → 240 dp) / jelly top bar | both layouts |
| Stremio addon protocol (manifest, catalog, meta, streams) | full |
| Addon management (install, enable, rename, reorder, remove) | full |
| Home: hero, catalog rails, See all browse grid, skeletons | full |
| Search across all searchable catalogs | full |
| Library (watchlist/watching/finished, sort, grid) | full |
| Detail page: artwork header, actions, seasons, episode progress | full |
| Stream picker with per-addon grouping and provider chips | full |
| Video playback via libmpv, embedded in-window | full |
| Resume prompts + Continue Watching row | full |
| Autoplay next episode | full |
| Subtitles: sidecar tracks, SRT→WebVTT normalisation | full |
| Downloads (queue, progress, offline playback) | full |
| Collections (folders, ordering, dedupe) | full |
| Release calendar (month grid, day detail) | full |
| Episode notifications (Windows toast/balloon) | full |
| Trakt / Simkl / MDBList clients (watchlist, scrobble) | full |
| Discord Rich Presence (IPC, watching activity) | full |
| Localization — 30 locales from `values*/strings.xml` | generated + embedded |
| Update check (GitHub Releases) | full |
| Splash animation, toasts, settings pages | full |

## Layout

```
nuvio-rs/
├── Cargo.toml
├── tools/gen-i18n.ps1      # regenerates assets/i18n/*.json from Compose strings
├── assets/
│   ├── fonts/              # JetBrains Sans
│   ├── i18n/               # 30 locale JSON tables
│   └── app_logo_wordmark*.png
└── src/
    ├── main.rs             # native entry point (eframe + glow)
    ├── app.rs              # state machine, routing, worker threads
    ├── core/               # tokens, palettes, jelly spring physics
    ├── features/
    │   ├── addons.rs       # Stremio protocol + client
    │   ├── store.rs        # addon store
    │   ├── meta.rs         # meta details + episodes
    │   ├── streams.rs      # stream DTOs (+ subtitles)
    │   ├── subtitles.rs    # SRT→VTT, sidecars
    │   ├── watchprogress.rs# progress + Continue Watching + next episode
    │   ├── library.rs      # library models
    │   ├── collections.rs  # collections + folders
    │   ├── downloads.rs    # download manager
    │   ├── calendar.rs     # release calendar
    │   ├── notifications.rs# episode notifications
    │   ├── sync.rs         # Trakt / Simkl / MDBList
    │   ├── discord.rs      # Discord IPC presence
    │   ├── updater.rs      # GitHub Releases check
    │   ├── embed.rs        # Win32 child window for mpv video
    │   ├── player.rs       # libmpv FFI
    │   ├── images.rs       # async image cache
    │   ├── i18n.rs         # translator with English fallback
    │   ├── settings.rs     # user settings
    │   └── persist.rs      # atomic JSON persistence
    └── ui/
        ├── icons.rs        # vector icons
        ├── jelly.rs        # JellyNavBar
        ├── nav.rs          # title bar, sidebar, top bar, secondary nav
        ├── widgets/        # poster cards, rails, chips, skeletons, modals
        └── screens/        # home, browse, search, library, detail, streams,
                            # player, settings, addons, downloads, collections,
                            # calendar, integrations
```

## Build

```powershell
cd nuvio-rs
cargo build --release --locked
```

The binary lands in `nuvio-rs/target/release/nuvio-desktop-rs.exe` (~19 MB).
Place `libmpv-2.dll` next to it for playback; CI copies it automatically from
`composeApp/src/desktopMain/native/windows/runtime/`.

## Test

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

78 unit tests cover tokens, palettes, springs, the jelly controller, addon
protocol URLs and manifest parsing, stream DTOs, meta seasons/episodes,
progress maths, collections, downloads, calendar, notifications, sync DTOs,
Discord framing, updater version comparison, subtitle conversion, settings
round-trips and persistence. Every one of the 30 locale files is parsed in a
test to guarantee the generated tables are valid.

## Localization

`tools/gen-i18n.ps1` reads every `composeApp/src/commonMain/composeResources/values*/strings.xml`,
converts `%1$s` placeholders to `{0}`, and writes `assets/i18n/<locale>.json`.
`features/i18n.rs` embeds the results with `include_str!` and falls back to
English for missing keys.

## CI

`.github/workflows/rust-desktop.yml` runs on `windows-latest`:

1. `cargo fmt --check`
2. `cargo clippy -D warnings`
3. `cargo test`
4. `cargo build --release --locked`
5. Portable zip artifact (exe + `libmpv-2.dll` + LICENSE)

## Data locations

Settings, addons, library, watch progress, collections, downloads, calendar
notifications, tracker credentials and window geometry are stored as JSON under
`%APPDATA%\Nuvio`.

## License

GPL-3.0, matching the upstream project.