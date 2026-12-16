//! Screen modules.

pub mod addons;
pub mod browse;
pub mod calendar;
pub mod collections;
pub mod detail;
pub mod downloads;
pub mod home;
pub mod integrations;
pub mod library;
pub mod player;
pub mod search;
pub mod settings;
pub mod streams;

pub use home::HomeScreen;
pub use library::LibraryScreen;
pub use search::SearchScreen;
pub use settings::SettingsScreen;
