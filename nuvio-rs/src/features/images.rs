//! Asynchronous image loading and texture caching, replacing Coil from the
//! Kotlin implementation.
//!
//! Downloads run on a small worker pool; egui textures are created on the UI
//! thread when results arrive. Memory is bounded with a coarse LRU.

use eframe::egui::{self, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};

/// Maximum number of decoded textures kept around.
const MAX_TEXTURES: usize = 240;

struct DecodedImage {
    url: String,
    size: [usize; 2],
    pixels: Vec<u8>,
}

pub struct ImageCache {
    textures: HashMap<String, Option<TextureHandle>>,
    order: Vec<String>,
    requested: std::collections::HashSet<String>,
    tx: Sender<DecodedImage>,
    rx: Receiver<DecodedImage>,
    in_flight: Arc<Mutex<usize>>,
}

impl Default for ImageCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageCache {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self {
            textures: HashMap::new(),
            order: Vec::new(),
            requested: std::collections::HashSet::new(),
            tx,
            rx,
            in_flight: Arc::new(Mutex::new(0)),
        }
    }

    /// Queue a download if the URL is unknown. Returns a texture when ready.
    pub fn get(&mut self, ctx: &egui::Context, url: &str) -> Option<TextureHandle> {
        self.pump(ctx);

        if let Some(slot) = self.textures.get(url) {
            return slot.clone();
        }
        if self.requested.insert(url.to_string()) {
            let tx = self.tx.clone();
            let url = url.to_string();
            let in_flight = Arc::clone(&self.in_flight);
            *in_flight.lock().unwrap() += 1;
            std::thread::spawn(move || {
                if let Some(decoded) = download_and_decode(&url) {
                    let _ = tx.send(decoded);
                }
                *in_flight.lock().unwrap() -= 1;
            });
        }
        None
    }

    /// Process completed downloads and upload textures.
    pub fn pump(&mut self, ctx: &egui::Context) {
        loop {
            match self.rx.try_recv() {
                Ok(image) => {
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(
                        [image.size[0], image.size[1]],
                        &image.pixels,
                    );
                    let handle = ctx.load_texture(
                        format!("nuvio-img-{}", self.order.len()),
                        color_image,
                        TextureOptions::LINEAR,
                    );
                    self.order.push(image.url.clone());
                    self.textures.insert(image.url, Some(handle));
                    ctx.request_repaint();
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }

        while self.order.len() > MAX_TEXTURES {
            let oldest = self.order.remove(0);
            self.textures.remove(&oldest);
        }
    }

    pub fn in_flight(&self) -> usize {
        *self.in_flight.lock().unwrap()
    }

    /// Draw a poster in the given rect, filling with the theme's card colour
    /// while loading. The image is centre-cropped to preserve aspect.
    pub fn draw_cropped(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        url: Option<&str>,
        fallback: egui::Color32,
        corner_radius: u8,
    ) {
        let painter = ui.painter();
        painter.rect_filled(rect, corner_radius, fallback);
        let Some(url) = url else { return };
        let ctx = ui.ctx().clone();
        if let Some(texture) = self.get(&ctx, url) {
            let size = texture.resolution_vec2();
            if size.x > 0.0 && size.y > 0.0 {
                let scale = (rect.width() / size.x).max(rect.height() / size.y);
                let drawn = size * scale;
                let uv = egui::Rect::from_min_max(
                    egui::pos2(
                        (1.0 - rect.width() / drawn.x) * 0.5,
                        (1.0 - rect.height() / drawn.y) * 0.5,
                    ),
                    egui::pos2(
                        1.0 - (1.0 - rect.width() / drawn.x) * 0.5,
                        1.0 - (1.0 - rect.height() / drawn.y) * 0.5,
                    ),
                );
                ui.painter()
                    .image(texture.id(), rect, uv, egui::Color32::WHITE);
            }
        }
    }
}

fn download_and_decode(url: &str) -> Option<DecodedImage> {
    let response = ureq::get(url).call().ok()?;
    let bytes = response.into_body().read_to_vec().ok()?;
    let image = image::load_from_memory(&bytes).ok()?;
    let rgba = image.to_rgba8();
    let (w, h) = rgba.dimensions();
    // Downscale very large artwork to keep GPU memory sane.
    let max_dim = 1024;
    if w > max_dim || h > max_dim {
        let scale = max_dim as f32 / w.max(h) as f32;
        let resized = image::imageops::resize(
            &rgba,
            (w as f32 * scale) as u32,
            (h as f32 * scale) as u32,
            image::imageops::FilterType::Triangle,
        );
        let (rw, rh) = resized.dimensions();
        Some(DecodedImage {
            url: url.to_string(),
            size: [rw as usize, rh as usize],
            pixels: resized.into_raw(),
        })
    } else {
        Some(DecodedImage {
            url: url.to_string(),
            size: [w as usize, h as usize],
            pixels: rgba.into_raw(),
        })
    }
}
