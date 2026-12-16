# Nuvio Desktop — native Rust (Windows)

Nuvio Desktop rewritten from scratch as a native Windows application in Rust.

**No WebView2, no Electron, no Tauri.** Rendering is `egui`/`eframe` on top of
`winit` + OpenGL; video is decoded by libmpv through FFI into a child window
embedded inside the app; all networking is pure Rust (`ureq`).

This repository now contains only the native Rust implementation. The previous
Kotlin Multiplatform sources (Android, iOS, Compose Desktop) have been removed.

## Features

| Area | Status |
| --- | --- |
| Design tokens (spacing, radius, motion, type) | ported 1:1 from the original design system |
| 13 accent themes, custom palette, AMOLED | full |
| Jelly navigation (spring physics, drag stretch, rubber band) | full |
| JetBrains Sans typography at the original 1.08 scale | full |
| Custom undecorated window chrome (drag, maximize, controls) | full |
| Hover-expanding sidebar (76 → 240 dp) and jelly top bar | full |
| Stremio addon protocol: manifest, catalog, meta, streams | full |
| Addon management: install, enable, rename, reorder, remove | full |
| Home: hero banner, catalog rails, “See all” browse grid, skeletons | full |
| Search across every searchable catalog | full |
| Library: watchlist / watching / finished, sorting, poster grid | full |
| Detail page: artwork header, actions, seasons and episodes | full |
| Stream picker grouped per addon with provider chips | full |
| libmpv playback embedded in-window | full |
| Resume prompts, Continue Watching row, autoplay next episode | full |
| Subtitles: sidecar tracks, SRT → WebVTT normalisation | full |
| Downloads: queue, progress, offline playback | full |
| Collections with folders, ordering and dedupe | full |
| Release calendar with month grid and day detail | full |
| Episode release notifications | full |
| Trakt / Simkl / MDBList clients (watchlist, scrobble) | full |
| Discord Rich Presence over local IPC | full |
| Localization: 30 locales, English fallback | full |
| Update check against GitHub Releases | full |
| Splash animation, toasts, full settings suite | full |

## Layout

```
.
├── .github/workflows/rust-desktop.yml   # fmt, clippy, test, build, package
├── runtime/libmpv-2.dll                 # vendored video engine (Git LFS)
├── LICENSE
└── nuvio-rs/
    ├── Cargo.toml
    ├── Cargo.lock
    ├── assets/
    │   ├── fonts/                       # JetBrains Sans
    │   ├── i18n/                        # 30 locale tables
    │   └── app_logo_wordmark*.png
    └── src/
        ├── main.rs                      # native entry point
        ├── app.rs                       # state machine, routing, workers
        ├── core/                        # tokens, palettes, spring physics
        ├── features/                    # addons, meta, streams, subtitles,
        │                                # progress, library, collections,
        │                                # downloads, calendar, notifications,
        │                                # sync, discord, updater, embed, player,
        │                                # images, i18n, settings, persist
        └── ui/                          # icons, jelly bar, chrome, widgets,
                                         # screens
```

## Build

Requirements: Rust stable (MSVC toolchain), Windows 10 or later.

```powershell
cd nuvio-rs
cargo build --release --locked
```

The binary lands in `nuvio-rs/target/release/nuvio-desktop-rs.exe`. Copy
`runtime/libmpv-2.dll` next to it to enable playback; the CI package step does
this automatically.

## Test

```powershell
cd nuvio-rs
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

78 unit tests cover the design tokens, palettes, spring solver, jelly
controller, Stremio protocol URLs and manifest parsing, stream and meta models,
progress maths, collections, downloads, calendar, notifications, tracker DTOs,
Discord framing, updater version comparison, subtitle conversion, settings and
persistence. Every locale table is parsed in a test.

## CI

`.github/workflows/rust-desktop.yml` runs on `windows-latest`:

1. `cargo fmt --check`
2. `cargo clippy --all-targets -D warnings`
3. `cargo test --all-targets`
4. `cargo build --release --locked`
5. Portable zip artifact: executable + `libmpv-2.dll` + LICENSE

## Data locations

Settings, addons, library, watch progress, collections, downloads, calendar
notifications, tracker credentials and window geometry are stored as JSON under
`%APPDATA%\Nuvio`.

## License

GPL-3.0. See [LICENSE](LICENSE).
