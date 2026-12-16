//! Nuvio Desktop, rewritten in native Rust.
//!
//! No WebView2, no Electron, no Tauri. Rendering is egui/eframe, video is
//! libmpv via FFI, networking is pure-Rust HTTP.
//!
//! * [`core`]    – design tokens, palettes, spring motion.
//! * [`features`] – protocol models, repositories, persistence, services.
//! * [`ui`]      – egui widgets and screens.
//! * [`app`]     – application state and wiring.

pub mod app;
pub mod core;
pub mod features;
pub mod ui;

pub use app::NuvioApp;

/// Brand name shown in the title bar and about dialogs.
pub const APP_NAME: &str = "Nuvio";

/// Visible version string (kept in sync with `Cargo.toml`).
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
