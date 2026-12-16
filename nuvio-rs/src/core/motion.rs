//! Spring physics used by the jelly navigation bar and other animated
//! surfaces. This is a direct port of `JellySpring.kt` and `JellyMotion.kt`
//! so the motion feels identical to the Compose build.

use std::f32::consts::PI;

/// A critically/under-damped spring solved analytically per frame.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    stiffness: f32,
    damping_ratio: f32,
}

impl Spring {
    pub fn new(value: f32, stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
            stiffness,
            damping_ratio,
        }
    }

    pub fn is_at_rest(&self, target: f32) -> bool {
        (self.value - target).abs() < 0.0001 && self.velocity.abs() < 0.0001
    }

    pub fn snap_to(&mut self, target: f32) {
        self.value = target;
        self.velocity = 0.0;
    }

    /// Advance the spring by `seconds` toward `target`, solving the damped
    /// harmonic oscillator in closed form (matching the Kotlin implementation).
    pub fn advance(&mut self, target: f32, seconds: f32) {
        if self.is_at_rest(target) {
            self.snap_to(target);
            return;
        }
        let displacement = self.value - target;
        let frequency = self.stiffness.sqrt();
        if (self.damping_ratio - 1.0).abs() < f32::EPSILON {
            let decay = (-frequency * seconds).exp();
            let coefficient = self.velocity + frequency * displacement;
            self.value = target + (displacement + coefficient * seconds) * decay;
            self.velocity = (self.velocity - frequency * coefficient * seconds) * decay;
        } else {
            let damping = self.damping_ratio * frequency;
            let damped = frequency
                * (1.0 - self.damping_ratio * self.damping_ratio)
                    .max(0.0)
                    .sqrt();
            let decay = (-damping * seconds).exp();
            let (sin, cos) = ((damped * seconds).sin(), (damped * seconds).cos());
            let position_coefficient = (self.velocity + damping * displacement) / damped;
            let velocity_coefficient =
                (damping * self.velocity + self.stiffness * displacement) / damped;
            self.value = target + decay * (displacement * cos + position_coefficient * sin);
            self.velocity = decay * (self.velocity * cos - velocity_coefficient * sin);
        }
    }
}

/// Rubber-band easing for drag overscroll (port of `jellyRubberBand`).
pub fn jelly_rubber_band(distance: f32, dimension: f32) -> f32 {
    if distance == 0.0 || dimension <= 0.0 {
        return 0.0;
    }
    let damped = (1.0 - 1.0 / (distance.abs() * 0.14 / dimension + 1.0)) * dimension;
    if distance < 0.0 { -damped } else { damped }
}

/// Panel offset easing for the jelly drag (port of `jellyPanelOffset`).
pub fn jelly_panel_offset(raw_offset: f32, width: f32) -> f32 {
    if width <= 0.0 || raw_offset == 0.0 {
        return 0.0;
    }
    let fraction = (raw_offset / width).clamp(-1.0, 1.0);
    let x = fraction.abs();
    let (mut low, mut high) = (0.0f32, 1.0f32);
    let mut parameter = x;
    for _ in 0..10 {
        let bezier_x = parameter * parameter * (3.0 * (1.0 - parameter) * 0.58 + parameter);
        if bezier_x < x {
            low = parameter;
        } else {
            high = parameter;
        }
        parameter = (low + high) / 2.0;
    }
    let eased = parameter * parameter * (3.0 * (1.0 - parameter) + parameter);
    (if fraction < 0.0 { -4.0 } else { 4.0 }) * eased
}

/// Per-frame snapshot consumed by the renderer. Mirrors `JellyFrame`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JellyFrame {
    pub position: f32,
    pub pill_scale_x: f32,
    pub pill_scale_y: f32,
    pub content_scale: f32,
    pub panel_offset: f32,
    pub track_scale: f32,
    pub track_scale_x: f32,
    pub track_offset_y: f32,
    pub origin_x: f32,
    pub glow_y: f32,
    pub glow_opacity: f32,
}

impl Default for JellyFrame {
    fn default() -> Self {
        Self {
            position: 0.0,
            pill_scale_x: 1.0,
            pill_scale_y: 1.0,
            content_scale: 1.0,
            panel_offset: 0.0,
            track_scale: 1.0,
            track_scale_x: 1.0,
            track_offset_y: 0.0,
            origin_x: 0.0,
            glow_y: 0.0,
            glow_opacity: 0.0,
        }
    }
}

/// Full jelly motion controller, port of `JellyMotion`.
pub struct JellyMotion {
    position: Spring,
    velocity: Spring,
    press: Spring,
    scale_x: Spring,
    scale_y: Spring,
    panel: Spring,
    track_y: Spring,
    track_x: Spring,
    track_press: Spring,
    glow: Spring,
    target: f32,
    press_target: f32,
    shape_target: f32,
    release_pending: bool,
    down_x: f32,
    down_y: f32,
    drag_start_target: f32,
    drag_start_panel: f32,
    drag_start_y: f32,
    moved_distance: f32,
    origin_x: f32,
    width: f32,
    height: f32,
    tab_count: usize,
    pub dragging: bool,
    pub running: bool,
    pub frame: JellyFrame,
}

impl JellyMotion {
    pub fn new(initial_index: usize, count: usize) -> Self {
        let distortion_damping = 18.0 / (2.0 * (240.0f32 * 0.9).sqrt());
        let pos = initial_index as f32;
        Self {
            position: Spring::new(pos, 1000.0, 1.0),
            velocity: Spring::new(0.0, 300.0, 0.5),
            press: Spring::new(0.0, 1000.0, 1.0),
            scale_x: Spring::new(1.0, 250.0, 0.6),
            scale_y: Spring::new(1.0, 250.0, 0.7),
            panel: Spring::new(0.0, 300.0, 1.0),
            track_y: Spring::new(0.0, 240.0 / 0.9, distortion_damping),
            track_x: Spring::new(1.0, 240.0 / 0.9, distortion_damping),
            track_press: Spring::new(1.0, 240.0 / 0.9, distortion_damping),
            glow: Spring::new(0.0, 240.0 / 0.9, distortion_damping),
            target: pos,
            press_target: 0.0,
            shape_target: 1.0,
            release_pending: false,
            down_x: 0.0,
            down_y: 0.0,
            drag_start_target: pos,
            drag_start_panel: 0.0,
            drag_start_y: 0.0,
            moved_distance: 0.0,
            origin_x: 0.0,
            width: 0.0,
            height: 64.0,
            tab_count: count,
            dragging: false,
            running: false,
            frame: JellyFrame {
                position: pos,
                ..Default::default()
            },
        }
    }

    fn max_index(&self) -> f32 {
        (self.tab_count.saturating_sub(1)) as f32
    }

    fn tab_width(&self) -> f32 {
        ((self.width - 8.0) / self.tab_count.max(1) as f32).max(0.0)
    }

    pub fn resize(&mut self, width: f32, height: f32, count: usize) {
        self.width = width;
        self.height = height;
        self.tab_count = count;
        self.target = self.target.clamp(0.0, self.max_index());
        if !self.dragging {
            self.origin_x = self.width / 2.0;
        }
        self.publish();
    }

    pub fn select(&mut self, index: usize) {
        self.dragging = false;
        self.target = (index as f32).min(self.max_index());
        self.release_pending = true;
        self.press_target = 0.0;
        self.shape_target = 1.0;
        self.running = true;
    }

    fn index_at(&self, x: f32) -> usize {
        if self.tab_width() <= 0.0 {
            return 0;
        }
        let idx = ((x - 4.0) / self.tab_width()).floor();
        idx.clamp(0.0, self.max_index()) as usize
    }

    pub fn begin(&mut self, x: f32, y: f32) {
        self.down_x = x;
        self.down_y = y.clamp(0.0, self.height);
        self.origin_x = x.clamp(0.0, self.width);
        self.drag_start_y = self.track_y.value;
        self.moved_distance = 0.0;
        if self.tab_width() > 0.0 {
            self.target = self.index_at(x) as f32;
        }
        self.drag_start_target = self.target;
        self.drag_start_panel = self.panel.value;
        self.dragging = true;
        self.release_pending = false;
        self.press_target = 1.0;
        self.shape_target = 1.3;
        self.panel.velocity = 0.0;
        self.running = true;
    }

    pub fn drag(&mut self, x: f32, y: f32) {
        if !self.dragging || self.tab_width() <= 0.0 {
            return;
        }
        self.target = (self.drag_start_target + x / self.tab_width()).clamp(0.0, self.max_index());
        self.panel.snap_to(self.drag_start_panel + x);
        self.track_y
            .snap_to(self.drag_start_y + jelly_rubber_band(y, self.height) * 0.25);
        self.track_x
            .snap_to(1.0 - (y.abs() / 700.0).min(1.0) * 0.08);
        self.origin_x = (self.down_x + x).clamp(0.0, self.width);
        self.moved_distance = self.moved_distance.max(x.abs().max(y.abs()));
        self.publish();
    }

    /// Finish a drag, returning the newly selected index.
    pub fn finish(&mut self) -> usize {
        let index = if self.moved_distance < 4.0 && self.tab_width() > 0.0 {
            self.drag_start_target as usize
        } else {
            (self.target + 0.5).floor() as usize
        }
        .min(self.tab_count.saturating_sub(1));
        self.dragging = false;
        self.panel.velocity = 0.0;
        self.target = index as f32;
        self.release_pending = true;
        self.running = true;
        index
    }

    pub fn cancel(&mut self, selected_index: usize) {
        self.dragging = false;
        self.panel.velocity = 0.0;
        self.select(selected_index);
    }

    /// Advance all springs. `seconds` is the frame delta.
    pub fn advance(&mut self, seconds: f32) {
        let delta = seconds.clamp(0.0, 0.064);
        self.target = self.target.clamp(0.0, self.max_index());
        self.position.advance(self.target, delta);
        let vel_target = if self.dragging && self.max_index() > 0.0 {
            self.position.velocity / self.max_index()
        } else {
            0.0
        };
        self.velocity.advance(vel_target, delta);
        if !self.dragging {
            self.panel.advance(0.0, delta);
        }
        if self.release_pending
            && (self.position.value - self.target).abs() < self.max_index().max(1.0) * 0.025
        {
            self.release_pending = false;
            self.press_target = 0.0;
            self.shape_target = 1.0;
        }
        self.press.advance(self.press_target, delta);
        self.scale_x.advance(self.shape_target, delta);
        self.scale_y.advance(self.shape_target, delta);
        self.track_press
            .advance(if self.dragging { 1.025 } else { 1.0 }, delta);
        self.glow
            .advance(if self.dragging { 1.0 } else { 0.0 }, delta);
        if !self.dragging {
            self.track_y.advance(0.0, delta);
            self.track_x.advance(1.0, delta);
            if self.track_x.is_at_rest(1.0) {
                self.origin_x = self.width / 2.0;
            }
        }
        self.publish();
        self.running = self.dragging
            || self.release_pending
            || !self.position.is_at_rest(self.target)
            || !self.velocity.is_at_rest(0.0)
            || !self.press.is_at_rest(0.0)
            || !self.scale_x.is_at_rest(1.0)
            || !self.scale_y.is_at_rest(1.0)
            || !self.panel.is_at_rest(0.0)
            || !self.track_y.is_at_rest(0.0)
            || !self.track_x.is_at_rest(1.0)
            || !self.track_press.is_at_rest(1.0)
            || !self.glow.is_at_rest(0.0);
    }

    fn publish(&mut self) {
        let speed = self.velocity.value / 10.0;
        self.frame = JellyFrame {
            position: self.position.value,
            pill_scale_x: self.scale_x.value / (1.0 - (speed * 0.75).clamp(-0.2, 0.2)),
            pill_scale_y: self.scale_y.value * (1.0 - (speed * 0.25).clamp(-0.2, 0.2)),
            content_scale: 1.0 + 0.2 * self.press.value,
            panel_offset: jelly_panel_offset(self.panel.value, self.width),
            track_scale: self.track_press.value,
            track_scale_x: self.track_x.value,
            track_offset_y: self.track_y.value,
            origin_x: self.origin_x,
            glow_y: self.down_y,
            glow_opacity: self.glow.value.clamp(0.0, 1.0),
        };
    }

    /// The selected index implied by the current target.
    pub fn target_index(&self) -> usize {
        self.target.round().max(0.0) as usize
    }
}

/// A simple damped oscillator helper for generic hover/press animations
/// (faster to converge than a physical spring, matching tween feel).
pub fn smooth_toward(current: f32, target: f32, dt: f32, half_life_seconds: f32) -> f32 {
    if half_life_seconds <= 0.0 {
        return target;
    }
    let factor = 1.0 - 0.5f32.powf(dt / half_life_seconds);
    current + (target - current) * factor
}

/// Normalized sine pulse in 0..1 over a period.
pub fn pulse(phase: f32) -> f32 {
    ((phase * 2.0 * PI).sin() + 1.0) * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles_at_target() {
        let mut s = Spring::new(0.0, 1000.0, 1.0);
        for _ in 0..240 {
            s.advance(3.0, 1.0 / 60.0);
        }
        assert!(s.is_at_rest(3.0), "value={} vel={}", s.value, s.velocity);
    }

    #[test]
    fn jelly_select_settles_without_stretch() {
        let mut m = JellyMotion::new(0, 4);
        m.resize(400.0, 48.0, 4);
        m.select(3);
        for _ in 0..300 {
            m.advance(1.0 / 60.0);
        }
        assert!(
            (m.frame.position - 3.0).abs() < 0.001,
            "pos={}",
            m.frame.position
        );
        // Programmatic selection keeps the velocity spring at rest, matching
        // the Kotlin `advance` which only feeds velocity while dragging.
        assert!((m.frame.pill_scale_x - 1.0).abs() < 1e-3);
        assert!(!m.running);
    }

    #[test]
    fn jelly_drag_stretches_track() {
        let mut m = JellyMotion::new(0, 4);
        m.resize(400.0, 48.0, 4);
        m.begin(10.0, 20.0);
        for step in 0..30 {
            m.drag(step as f32 * 6.0, 20.0 + (step as f32 * 2.0).sin() * 14.0);
            m.advance(1.0 / 60.0);
        }
        assert!(m.running);
        assert!(
            (m.frame.track_scale - 1.0).abs() > 0.001,
            "track_scale={}",
            m.frame.track_scale
        );
        assert!(m.frame.pill_scale_x > 0.0);
        let index = m.finish();
        assert!(index < 4);
    }

    #[test]
    fn rubber_band_is_signed_and_bounded() {
        assert_eq!(jelly_rubber_band(0.0, 48.0), 0.0);
        assert!(jelly_rubber_band(40.0, 48.0) > 0.0);
        assert!(jelly_rubber_band(-40.0, 48.0) < 0.0);
        assert!(jelly_rubber_band(10_000.0, 48.0) <= 48.0 + 1e-3);
    }

    #[test]
    fn smooth_toward_converges() {
        let mut v = 0.0;
        for _ in 0..120 {
            v = smooth_toward(v, 1.0, 1.0 / 60.0, 0.08);
        }
        assert!(v > 0.99, "v={v}");
    }
}
