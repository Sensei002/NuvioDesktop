//! Native entry point. No webview, no browser runtime: a winit window,
//! egui rendering and libmpv video.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use nuvio_desktop_rs::app::NuvioApp;

fn main() -> eframe::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let settings = NuvioApp::load_settings();
    let window_state = NuvioApp::load_window_state();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Nuvio")
        .with_app_id("tv.nuvio.desktop")
        .with_inner_size([window_state.width, window_state.height])
        .with_min_inner_size([900.0, 600.0])
        .with_transparent(false);

    // Windows: undecorated window, we draw our own title bar
    // (`DesktopWindowChrome.kt` equivalent). Other platforms keep decorations.
    if cfg!(windows) {
        viewport = viewport.with_decorations(false);
    }

    if window_state.has_position() {
        viewport = viewport.with_position([window_state.x, window_state.y]);
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        multisampling: 4,
        ..Default::default()
    };

    eframe::run_native(
        "Nuvio",
        options,
        Box::new(move |cc| Ok(Box::new(NuvioApp::new(cc, settings)))),
    )
}
