//! Protocol and domain models, ported from the Kotlin `features` packages.

pub mod addons;
pub mod calendar;
pub mod collections;
pub mod discord;
pub mod downloads;
pub mod embed;
pub mod i18n;
pub mod images;
pub mod library;
pub mod meta;
pub mod notifications;
pub mod persist;
pub mod player;
pub mod settings;
pub mod store;
pub mod streams;
pub mod subtitles;
pub mod sync;
pub mod updater;
pub mod watchprogress;

pub use addons::{AddonCatalog, AddonManifest, ManagedAddon};
pub use library::{LibraryItem, LibrarySourceMode};
pub use settings::{DesktopNavigationLayout, NavBarStyle, UserSettings};
