// v7: UFO Abduction — a random UFO tractor-beams your pile bananas one at
// a time. Mash keys to zap it before it escapes. Saved bananas = achievement
// + the pet salutes you.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UfoPhase {
    Idle,
    Approaching,
    Beaming,
    Zapped,
    Escaped,
}

pub struct Ufo {
    pub phase: UfoPhase,
    pub t: f32,
    /// Seconds until the next random visit (only meaningful in Idle).
    pub next_in: f32,
    pub pos: Pos2,
    /// 0..1 zap progress built by key mashing during the beam.
    pub zap: f32,
    /// Bananas stolen this visit.
    pub taken: u32,
    /// Bananas that were beamed up but rescued by zapping.
    pub saved: u32,
    pub seed: u32,
}

impl Default for Ufo {
    fn default() -> Self {
        Self {
            phase: UfoPhase::Idle,
            t: 0.0,
            next_in: 45.0,
            pos: egui::pos2(180.0, 60.0),
            zap: 0.0,
            taken: 0,
            saved: 0,
            seed: 0x9f0u32 | 1,
        }
    }
}

/// Zap progress per keypress; reaching 1.0 zaps the UFO.
pub const MASH_POWER: f32 = 0.12;
/// Zap decays this fast while beaming.
pub const ZAP_DECAY: f32 = 0.25;
/// Bananas beam up this often during a visit.
pub const BEAM_INTERVAL: f32 = 0.9;
/// The UFO leaves with this many bananas if not zapped.
pub const TAKE_LIMIT: u32 = 4;

/// Events the UI/app layer should react to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UfoEvent {
    None,
    /// A banana just got tractor-beamed (pile pops one out).
    Beam,
    /// The player zapped it: confetti + pet salute.
    Zapped,
    /// It escaped with bananas.
    Escaped,
}

impl Ufo {
    /// Start a visit from Idle (used by the random timer and demo hooks).
    pub fn visit(&mut self, bounds: Rect) {
        let mut s = self.seed;
        let x = bounds.min.x + 60.0
            + (crate::ninja::next_u32(&mut s) as f32 / u32::MAX as f32) * (bounds.width() - 120.0);
        self.pos = egui::pos2(x, bounds.min.y + 46.0);
        self.phase = UfoPhase::Approaching;
        self.t = 0.0;
        self.zap = 0.0;
        self.taken = 0;
        self.saved = 0;
        self.seed = s;
    }

    /// A keypress during the beam adds zap energy.
    pub fn mash(&mut self) {
        if self.phase == UfoPhase::Beaming {
            self.zap = (self.zap + MASH_POWER).min(1.0);
        }
    }

    /// Step the encounter. Returns one event per frame at most.
    pub fn step(&mut self, dt: f32, bounds: Rect) -> UfoEvent {
        match self.phase {
            UfoPhase::Idle => {
                self.next_in -= dt;
                if self.next_in <= 0.0 {
                    self.visit(bounds);
                    UfoEvent::None
                } else {
                    UfoEvent::None
                }
            }
            UfoPhase::Approaching => {
                self.t += dt;
                // Ease down toward hover height.
                let target = bounds.min.y + 70.0;
                self.pos.y += (target - self.pos.y) * (dt * 2.0).min(1.0);
                if self.t >= 2.2 {
                    self.phase = UfoPhase::Beaming;
                    self.t = 0.0;
                }
                UfoEvent::None
            }
            UfoPhase::Beaming => {
                self.t += dt;
                // Gentle hover bob.
                self.pos.y += (self.t * 2.0).sin() * 12.0 * dt;
                // Check the zap threshold BEFORE decaying: mash() caps at
                // 1.0, so decay-first would make a zap unreachable.
                if self.zap >= 1.0 {
                    self.phase = UfoPhase::Zapped;
                    self.t = 0.0;
                    self.saved = self.taken;
                    return UfoEvent::Zapped;
                }
                self.zap = (self.zap - ZAP_DECAY * dt).max(0.0);
                if self.t >= BEAM_INTERVAL {
                    self.t = 0.0;
                    self.taken += 1;
                    if self.taken >= TAKE_LIMIT {
                        self.phase = UfoPhase::Escaped;
                        self.t = 0.0;
                        return UfoEvent::Escaped;
                    }
                    return UfoEvent::Beam;
                }
                UfoEvent::None
            }
            UfoPhase::Zapped => {
                self.t += dt;
                if self.t >= 1.6 {
                    self.phase = UfoPhase::Idle;
                    self.next_in = 60.0;
                }
                UfoEvent::None
            }
            UfoPhase::Escaped => {
                self.t += dt;
                self.pos.y -= 160.0 * dt; // fly away upward
                if self.t >= 1.8 {
                    self.phase = UfoPhase::Idle;
                    self.next_in = 50.0 + (crate::ninja::next_u32(&mut self.seed) as f32 / u32::MAX as f32) * 40.0;
                }
                UfoEvent::None
            }
        }
    }

    pub fn draw(&self, painter: &egui::Painter, panel_area: Rect) {
        if self.phase == UfoPhase::Idle {
            return;
        }
        let min = panel_area.min;
        let p = egui::pos2(self.pos.x + min.x, self.pos.y + min.y);
        if self.phase == UfoPhase::Beaming {
            // Tractor beam cone down to the pile.
            let beam_a = if self.zap >= 1.0 { 40 } else { 90 };
            let half = 34.0;
            let pts = [
                p + egui::vec2(-10.0, 8.0),
                p + egui::vec2(10.0, 8.0),
                p + egui::vec2(half, 480.0),
                p + egui::vec2(-half, 480.0),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts.to_vec(),
                Color32::from_rgba_unmultiplied(140, 255, 170, beam_a),
                Stroke::NONE,
            ));
        }
        // Saucer body (poly approximations; egui 0.38 has no ellipse shape).
        painter.add(ellipse_shape(p, egui::vec2(32.0, 10.0), Color32::from_rgb(150, 160, 180)));
        painter.add(ellipse_shape(
            p + egui::vec2(0.0, -8.0),
            egui::vec2(15.0, 9.0),
            Color32::from_rgb(190, 240, 255),
        ));
        // Lights.
        for i in -1..=1 {
            painter.circle_filled(p + egui::vec2(i as f32 * 20.0, 4.0), 3.0, Color32::from_rgb(255, 240, 120));
        }
        // Zap meter while beaming.
        if self.phase == UfoPhase::Beaming {
            let bar = Rect::from_min_size(p + egui::vec2(-32.0, -34.0), egui::vec2(64.0, 7.0));
            painter.rect_filled(bar, 3.0, Color32::from_rgba_unmultiplied(0, 0, 0, 140));
            painter.rect_filled(
                Rect::from_min_size(bar.min, egui::vec2(bar.width() * self.zap, bar.height())),
                3.0,
                Color32::from_rgb(120, 255, 140),
            );
        }
        if self.phase == UfoPhase::Zapped {
            // Explosion stars.
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::TAU / 8.0;
                let r = 20.0 + self.t * 40.0;
                painter.circle_filled(p + egui::vec2(ang.cos() * r, ang.sin() * r), 4.0, Color32::from_rgb(255, 220, 90));
            }
        }
    }
}

/// Filled ellipse approximated as a convex polygon.
fn ellipse_shape(center: Pos2, radius: egui::Vec2, fill: Color32) -> egui::Shape {
    let n = 24;
    let pts: Vec<Pos2> = (0..n)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            egui::pos2(center.x + a.cos() * radius.x, center.y + a.sin() * radius.y)
        })
        .collect();
    egui::Shape::convex_polygon(pts, fill, Stroke::NONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect {
        Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0))
    }

    #[test]
    fn idle_counts_down_then_visits() {
        let mut u = Ufo::default();
        u.next_in = 0.5;
        u.step(0.6, bounds());
        assert_eq!(u.phase, UfoPhase::Approaching);
    }

    #[test]
    fn beam_then_escape_without_mashing() {
        let mut u = Ufo::default();
        u.visit(bounds());
        // Approaching takes 2.2 s.
        for _ in 0..150 {
            u.step(0.016, bounds());
        }
        assert_eq!(u.phase, UfoPhase::Beaming);
        // No mashing: it takes 4 bananas and escapes.
        let mut escaped = false;
        for _ in 0..400 {
            if u.step(0.016, bounds()) == UfoEvent::Escaped {
                escaped = true;
                break;
            }
        }
        assert!(escaped);
        assert_eq!(u.phase, UfoPhase::Escaped);
        assert_eq!(u.taken, TAKE_LIMIT);
    }

    #[test]
    fn mashing_zaps_the_ufo() {
        let mut u = Ufo::default();
        u.visit(bounds());
        for _ in 0..150 {
            u.step(0.016, bounds());
        }
        assert_eq!(u.phase, UfoPhase::Beaming);
        // Mash until zapped (decay means we need sustained mashing: 11
        // mashes at 0.09 each beat the 0.25/s decay over ~1s of stepping).
        let mut zapped = false;
        for _ in 0..60 {
            u.mash();
            if u.step(0.016, bounds()) == UfoEvent::Zapped {
                zapped = true;
                break;
            }
        }
        assert!(zapped, "zap stuck at {}", u.zap);
        assert_eq!(u.phase, UfoPhase::Zapped);
        assert!(u.saved >= 0);
    }

    #[test]
    fn zap_decays_when_idle_mashing_stops() {
        let mut u = Ufo::default();
        u.visit(bounds());
        for _ in 0..150 {
            u.step(0.016, bounds());
        }
        u.mash();
        let z1 = u.zap;
        u.step(0.5, bounds());
        assert!(u.zap < z1);
    }

    #[test]
    fn zapped_returns_to_idle() {
        let mut u = Ufo::default();
        u.phase = UfoPhase::Zapped;
        u.t = 0.0;
        for _ in 0..120 {
            u.step(0.016, bounds());
        }
        assert_eq!(u.phase, UfoPhase::Idle);
        assert!(u.next_in > 0.0);
    }
}
