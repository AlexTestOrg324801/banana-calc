// v7: Volcano Equals — 10 equals in a row without clearing makes the
// display erupt: lava sprays, digits drip, ash darkens the panel for 10s.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

pub const ERUPT_SECS: f32 = 10.0;
const LAVA_GRAVITY: f32 = 540.0;

#[derive(Clone)]
pub struct LavaDrop {
    pub pos: Pos2,
    pub vel: Vec2,
    pub r: f32,
}

pub struct Volcano {
    /// Armed when the 10-equals streak lands; the UI erupts it with the
    /// real display rect (app.rs doesn't know layout).
    pub armed: bool,
    pub active: bool,
    pub t: f32,
    pub lava: Vec<LavaDrop>,
    /// Melted-digit drips: (x within display, length grown over time).
    pub drips: Vec<(f32, f32)>,
    pub seed: u32,
}

impl Default for Volcano {
    fn default() -> Self {
        Self {
            armed: false,
            active: false,
            t: 0.0,
            lava: Vec::new(),
            drips: Vec::new(),
            seed: 0x4e17u32 & 0x7fff_ffff,
        }
    }
}

impl Volcano {
    /// Begin an eruption anchored at the display rect.
    pub fn erupt(&mut self, display_rect: Rect) {
        self.active = true;
        self.armed = false;
        self.t = 0.0;
        self.lava.clear();
        self.drips.clear();
        let mut s = self.seed;
        // Lava fan upward from the display's bottom edge.
        for _ in 0..46 {
            let x = display_rect.min.x + 6.0
                + (crate::ninja::next_u32(&mut s) as f32 / u32::MAX as f32)
                    * (display_rect.width() - 12.0);
            let up = 200.0 + (crate::ninja::next_u32(&mut s) as f32 / u32::MAX as f32) * 260.0;
            let drift = (crate::ninja::next_u32(&mut s) as f32 / u32::MAX as f32 - 0.5) * 240.0;
            self.lava.push(LavaDrop {
                pos: egui::pos2(x, display_rect.max.y - 4.0),
                vel: egui::vec2(drift, -up),
                r: 3.0 + (crate::ninja::next_u32(&mut s) as f32 / u32::MAX as f32) * 5.0,
            });
        }
        // Melted digits: one drip per ~12px of display width.
        let n = ((display_rect.width() / 12.0) as usize).max(4);
        for i in 0..n {
            let x = 6.0 + (i as f32 / n as f32) * (display_rect.width() - 12.0);
            self.drips.push((x, 0.0));
        }
        self.seed = s;
    }

    /// Step lava + drips + ash timer. Returns true the frame the eruption
    /// fully ends (so the caller can stop repainting).
    pub fn step(&mut self, dt: f32, bounds: Rect) -> bool {
        if !self.active {
            return true;
        }
        self.t += dt;
        for d in &mut self.lava {
            d.vel.y += LAVA_GRAVITY * dt;
            d.pos += d.vel * dt;
        }
        self.lava.retain(|d| d.pos.y < bounds.max.y + 30.0);
        // Drips grow, then slow as the display "cools".
        let grow = (1.0 - self.t / ERUPT_SECS).max(0.0);
        for drip in &mut self.drips {
            drip.1 += dt * 46.0 * grow;
        }
        self.t >= ERUPT_SECS
    }

    /// Ash overlay alpha: quick rise, long hold, gentle fade.
    pub fn ash_alpha(&self) -> f32 {
        if !self.active {
            return 0.0;
        }
        let t = self.t;
        if t < 0.8 {
            t / 0.8
        } else if t > ERUPT_SECS - 2.0 {
            ((ERUPT_SECS - t) / 2.0).max(0.0)
        } else {
            1.0
        }
    }

    pub fn draw(&self, painter: &egui::Painter, panel_area: Rect, display_rect: Rect) {
        if !self.active {
            return;
        }
        let min = panel_area.min;
        // display_rect arrives panel-local; shift it into screen space.
        let dr = egui::Rect::from_min_size(
            egui::pos2(display_rect.min.x + min.x, display_rect.min.y + min.y),
            display_rect.size(),
        );
        // Lava drops.
        for d in &self.lava {
            let p = egui::pos2(d.pos.x + min.x, d.pos.y + min.y);
            painter.circle_filled(p, d.r, Color32::from_rgb(255, 90, 20));
            painter.circle_filled(p, d.r * 0.5, Color32::from_rgb(255, 200, 60));
        }
        // Melted-digit drips hanging off the display's bottom edge.
        let y0 = dr.max.y;
        for (x, len) in &self.drips {
            let len = len.min(90.0);
            let x = dr.min.x + *x;
            painter.rect_filled(
                Rect::from_two_pos(egui::pos2(x - 2.0, y0), egui::pos2(x + 2.0, y0 + len)),
                2.0,
                Color32::from_rgb(255, 120, 30),
            );
            painter.circle_filled(egui::pos2(x, y0 + len), 3.0, Color32::from_rgb(255, 170, 40));
        }
        // Ash darkening over the whole panel.
        let a = (self.ash_alpha() * 110.0) as u8;
        if a > 0 {
            painter.rect_filled(panel_area, 0.0, Color32::from_rgba_unmultiplied(40, 30, 28, a));
        }
        // Glowing crater rim on the display while active.
        if self.t < 3.0 {
            painter.rect_stroke(
                dr,
                8.0,
                Stroke::new(3.0, Color32::from_rgba_unmultiplied(255, 100, 20, 200)),
                egui::StrokeKind::Middle,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display() -> Rect {
        Rect::from_min_size(egui::pos2(10.0, 60.0), egui::vec2(340.0, 80.0))
    }
    fn bounds() -> Rect {
        Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0))
    }

    #[test]
    fn erupt_spawns_lava_and_drips() {
        let mut v = Volcano::default();
        v.erupt(display());
        assert!(v.active && !v.armed);
        assert_eq!(v.lava.len(), 46);
        assert!(v.drips.len() >= 4);
        // All lava starts near the display's bottom edge, moving upward.
        assert!(v.lava.iter().all(|d| d.vel.y < 0.0));
    }

    #[test]
    fn ash_rises_holds_and_fades() {
        let mut v = Volcano::default();
        v.erupt(display());
        assert!(v.ash_alpha() < 0.1);
        v.t = 2.0;
        assert!((v.ash_alpha() - 1.0).abs() < 1e-3);
        v.t = ERUPT_SECS - 0.5;
        assert!(v.ash_alpha() < 0.8 && v.ash_alpha() > 0.0);
    }

    #[test]
    fn eruption_ends_after_ten_seconds() {
        let mut v = Volcano::default();
        v.erupt(display());
        let mut done = false;
        for _ in 0..700 {
            done = v.step(0.016, bounds());
            if done {
                break;
            }
        }
        assert!(done);
        assert!(v.t >= ERUPT_SECS);
    }

    #[test]
    fn lava_falls_back_down() {
        let mut v = Volcano::default();
        v.erupt(display());
        for _ in 0..60 {
            v.step(0.016, bounds());
        }
        // After ~1s the fan has arced over: drops fall back down. Gravity is
        // 540 px/s^2 and drops start at 200..460 px/s up, so all have passed
        // their apex by t=0.85s. (Check early: by ~2.5s the fastest drops
        // have fallen out of bounds and been culled.)
        let falling = v.lava.iter().filter(|d| d.vel.y > 0.0).count();
        assert!(falling > 0, "expected some lava falling back down");
    }
}
