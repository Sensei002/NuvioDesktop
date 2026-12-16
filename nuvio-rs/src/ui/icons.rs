//! Vector icons drawn with the egui painter.
//!
//! Instead of shipping an icon font, the handful of glyphs Nuvio needs are
//! stroked directly, which keeps the binary small and the rendering crisp at
//! any scale (matching the SVG assets in the Compose build).

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2, pos2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Search,
    Library,
    Settings,
    Play,
    Pause,
    Plus,
    ChevronLeft,
    ChevronRight,
    Expand,
    Volume,
    VolumeMuted,
    Check,
    Close,
    Refresh,
    Info,
    External,
    Download,
    Folder,
    Calendar,
    Link,
}

/// Draw an icon centred in `rect` with the given colour.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, stroke_width: f32) {
    let c = rect.center();
    let size = rect.width().min(rect.height());
    let s = size * 0.5;
    let stroke = Stroke::new(stroke_width, color);

    match icon {
        Icon::Home => {
            let roof = [
                pos2(c.x - s * 0.9, c.y - s * 0.05),
                pos2(c.x, c.y - s * 0.9),
                pos2(c.x + s * 0.9, c.y - s * 0.05),
            ];
            painter.add(eframe::egui::Shape::line(roof.to_vec(), stroke));
            painter.line_segment(
                [
                    pos2(c.x - s * 0.65, c.y - s * 0.1),
                    pos2(c.x - s * 0.65, c.y + s * 0.8),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(c.x + s * 0.65, c.y - s * 0.1),
                    pos2(c.x + s * 0.65, c.y + s * 0.8),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    pos2(c.x - s * 0.65, c.y + s * 0.8),
                    pos2(c.x + s * 0.65, c.y + s * 0.8),
                ],
                stroke,
            );
        }
        Icon::Search => {
            painter.circle_stroke(c - Vec2::splat(s * 0.15), s * 0.62, stroke);
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.32, s * 0.32),
                    c + Vec2::new(s * 0.85, s * 0.85),
                ],
                stroke,
            );
        }
        Icon::Library => {
            for i in 0..3 {
                let x = c.x - s * 0.8 + i as f32 * s * 0.62;
                let height = if i == 1 { s * 1.2 } else { s * 1.5 };
                painter.line_segment(
                    [pos2(x, c.y + s * 0.7), pos2(x, c.y + s * 0.7 - height)],
                    Stroke::new(stroke_width * 1.6, color),
                );
            }
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.38, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(angle.cos(), angle.sin());
                painter.line_segment([c + dir * (s * 0.62), c + dir * (s * 0.9)], stroke);
            }
        }
        Icon::Play => {
            let pts = vec![
                pos2(c.x - s * 0.5, c.y - s * 0.75),
                pos2(c.x + s * 0.75, c.y),
                pos2(c.x - s * 0.5, c.y + s * 0.75),
            ];
            painter.add(eframe::egui::Shape::convex_polygon(
                pts,
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            let w = stroke_width * 2.2;
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(c.x - s * 0.45, c.y - s * 0.75),
                    pos2(c.x - s * 0.45 + w, c.y + s * 0.75),
                ),
                1.0,
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(c.x + s * 0.45 - w, c.y - s * 0.75),
                    pos2(c.x + s * 0.45, c.y + s * 0.75),
                ),
                1.0,
                color,
            );
        }
        Icon::Plus => {
            painter.line_segment(
                [c - Vec2::new(s * 0.7, 0.0), c + Vec2::new(s * 0.7, 0.0)],
                stroke,
            );
            painter.line_segment(
                [c - Vec2::new(0.0, s * 0.7), c + Vec2::new(0.0, s * 0.7)],
                stroke,
            );
        }
        Icon::ChevronLeft => {
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.35, -s * 0.6),
                    c + Vec2::new(-s * 0.35, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.35, 0.0),
                    c + Vec2::new(s * 0.35, s * 0.6),
                ],
                stroke,
            );
        }
        Icon::ChevronRight => {
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.35, -s * 0.6),
                    c + Vec2::new(s * 0.35, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.35, 0.0),
                    c + Vec2::new(-s * 0.35, s * 0.6),
                ],
                stroke,
            );
        }
        Icon::Expand => {
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = c + Vec2::new(s * 0.75 * dx, s * 0.75 * dy);
                let arm_x = corner - Vec2::new(s * 0.4 * dx, 0.0);
                let arm_y = corner - Vec2::new(0.0, s * 0.4 * dy);
                painter.line_segment([corner, arm_x], stroke);
                painter.line_segment([corner, arm_y], stroke);
            }
        }
        Icon::Volume | Icon::VolumeMuted => {
            let pts = vec![
                pos2(c.x - s * 0.8, c.y - s * 0.3),
                pos2(c.x - s * 0.4, c.y - s * 0.3),
                pos2(c.x + s * 0.05, c.y - s * 0.75),
                pos2(c.x + s * 0.05, c.y + s * 0.75),
                pos2(c.x - s * 0.4, c.y + s * 0.3),
                pos2(c.x - s * 0.8, c.y + s * 0.3),
            ];
            painter.add(eframe::egui::Shape::convex_polygon(
                pts,
                color,
                Stroke::NONE,
            ));
            if matches!(icon, Icon::Volume) {
                painter.circle_stroke(c + Vec2::new(s * 0.25, 0.0), s * 0.45, stroke);
            } else {
                painter.line_segment(
                    [
                        c + Vec2::new(s * 0.35, -s * 0.35),
                        c + Vec2::new(s * 0.85, s * 0.35),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        c + Vec2::new(s * 0.85, -s * 0.35),
                        c + Vec2::new(s * 0.35, s * 0.35),
                    ],
                    stroke,
                );
            }
        }
        Icon::Check => {
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.6, 0.0),
                    c + Vec2::new(-s * 0.15, s * 0.5),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.15, s * 0.5),
                    c + Vec2::new(s * 0.65, -s * 0.5),
                ],
                stroke,
            );
        }
        Icon::Close => {
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.55, -s * 0.55),
                    c + Vec2::new(s * 0.55, s * 0.55),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.55, -s * 0.55),
                    c + Vec2::new(-s * 0.55, s * 0.55),
                ],
                stroke,
            );
        }
        Icon::Refresh => {
            let radius = s * 0.62;
            let start = -std::f32::consts::FRAC_PI_2;
            let mut points = Vec::new();
            let steps = 20;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let angle = start + t * std::f32::consts::TAU * 0.82;
                points.push(Pos2::new(
                    c.x + radius * angle.cos(),
                    c.y + radius * angle.sin(),
                ));
            }
            painter.add(eframe::egui::Shape::line(points, stroke));
            let tip = c + Vec2::new(radius * 0.15, -radius * 0.9);
            painter.add(eframe::egui::Shape::convex_polygon(
                vec![
                    tip,
                    tip + Vec2::new(-s * 0.28, -s * 0.05),
                    tip + Vec2::new(-s * 0.05, s * 0.28),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Info => {
            painter.circle_stroke(c, s * 0.85, stroke);
            painter.circle_filled(c + Vec2::new(0.0, -s * 0.42), stroke_width * 1.1, color);
            painter.line_segment(
                [c + Vec2::new(0.0, -s * 0.1), c + Vec2::new(0.0, s * 0.5)],
                stroke,
            );
        }
        Icon::External => {
            let box_rect =
                Rect::from_center_size(c - Vec2::new(s * 0.15, -s * 0.15), Vec2::splat(s * 1.1));
            painter.rect_stroke(box_rect, 2.0, stroke, eframe::egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.05, -s * 0.85),
                    c + Vec2::new(s * 0.85, -s * 0.85),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.85, -s * 0.85),
                    c + Vec2::new(s * 0.85, -s * 0.05),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.25, -s * 0.25),
                    c + Vec2::new(s * 0.75, -s * 0.75),
                ],
                stroke,
            );
        }
        Icon::Download => {
            painter.line_segment(
                [c + Vec2::new(0.0, -s * 0.85), c + Vec2::new(0.0, s * 0.45)],
                stroke,
            );
            let tip = c + Vec2::new(0.0, s * 0.9);
            painter.add(eframe::egui::Shape::convex_polygon(
                vec![
                    tip + Vec2::new(-s * 0.45, -s * 0.35),
                    tip + Vec2::new(s * 0.45, -s * 0.35),
                    tip,
                ],
                color,
                Stroke::NONE,
            ));
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.85, s * 0.95),
                    c + Vec2::new(s * 0.85, s * 0.95),
                ],
                stroke,
            );
        }
        Icon::Folder => {
            let tab = Rect::from_min_size(
                pos2(c.x - s * 0.9, c.y - s * 0.7),
                Vec2::new(s * 0.75, s * 0.28),
            );
            painter.rect_filled(tab, 1.5, color);
            painter.rect_stroke(
                Rect::from_center_size(c + Vec2::new(0.0, s * 0.1), Vec2::new(s * 1.8, s * 1.35)),
                2.0,
                stroke,
                eframe::egui::StrokeKind::Inside,
            );
        }
        Icon::Calendar => {
            let body =
                Rect::from_center_size(c + Vec2::new(0.0, s * 0.1), Vec2::new(s * 1.8, s * 1.6));
            painter.rect_stroke(body, 2.0, stroke, eframe::egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    pos2(body.left(), body.top() + body.height() * 0.32),
                    pos2(body.right(), body.top() + body.height() * 0.32),
                ],
                stroke,
            );
            for dx in [-0.5f32, 0.5] {
                painter.line_segment(
                    [
                        pos2(c.x + s * dx, body.top()),
                        pos2(c.x + s * dx, body.top() - s * 0.3),
                    ],
                    stroke,
                );
            }
        }
        Icon::Link => {
            painter.circle_stroke(c + Vec2::new(-s * 0.35, 0.0), s * 0.45, stroke);
            painter.circle_stroke(c + Vec2::new(s * 0.35, 0.0), s * 0.45, stroke);
        }
    }
}
