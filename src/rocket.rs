// v6: Banana Rocket — hold R to charge, release to launch a banana rocket
// diagonally across the panel with a particle trail and a big boom.
// Pure logic (phases, trajectory, charge) lives here so it is unit-testable;
// drawing and sound wiring happen in ui.rs.
use crate::colors::*;
use crate::fx::Part;
use eframe::egui::{self, Color32, FontFamily, FontId, Rect, Stroke};

/// Seconds of holding to reach full charge.
pub const CHARGE_SECS: f32 = 1.5;
/// Minimum charge needed to launch; below this the rocket fizzles.
pub const MIN_CHARGE: f32 = 0.12;
/// Rocket flight speed (px/s) at full charge, scaled by charge.
pub const ROCKET_SPEED: f32 = 900.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Idle,
    Charging,
    Flying,
    /// Brief pause while the explosion particles play.
    Exploding,
}

/// One explosion spark: position + velocity, fading out.
#[derive(Clone, Copy)]
pub struct Spark {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub hue: f32,
}

pub struct Rocket {
    pub phase: Phase,
    /// 0..1 charge built up while holding R.
    pub charge: f32,
    pub pos: egui::Pos2,
    /// Flight direction (unit-ish), set at launch.
    pub dir: egui::Vec2,
    pub speed: f32,
    /// Trail particles (bananas + sparks), panel-local coords.
    pub trail: Vec<Part>,
    pub sparks: Vec<Spark>,
    pub boom_at: Option<egui::Pos2>,
    pub boom_t: f32,
    pub seed: u32,
    /// Set when the last flight finished (for achievements/stats).
    pub just_exploded: bool,
    /// Demo-only: freeze the animation so a screenshot catches the boom.
    pub frozen: bool,
}

impl Default for Rocket {
    fn default() -> Self {
        Self {
            phase: Phase::Idle,
            charge: 0.0,
            pos: egui::pos2(60.0, 560.0),
            dir: egui::Vec2::ZERO,
            speed: 0.0,
            trail: Vec::new(),
            sparks: Vec::new(),
            boom_at: None,
            boom_t: 0.0,
            seed: 0xc0ffee,
            just_exploded: false,
            frozen: false,
        }
    }
}

/// Deterministic 0..1 random (LCG), matching the rest of the codebase.
pub fn rand(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) as f32) / 16777216.0
}

impl Rocket {
    /// Start charging (called while R is held). Returns true on the first frame.
    pub fn begin_charge(&mut self) -> bool {
        if self.phase == Phase::Idle {
            self.phase = Phase::Charging;
            self.charge = 0.0;
            true
        } else {
            false
        }
    }

    /// Grow the charge while R is held. Clamped to 1.0.
    pub fn charge_up(&mut self, dt: f32) {
        if self.phase == Phase::Charging {
            self.charge = (self.charge + dt / CHARGE_SECS).min(1.0);
        }
    }

    /// Launch with the current charge. Returns false (and fizzles) if under MIN_CHARGE.
    pub fn launch(&mut self, bounds: Rect) -> bool {
        if self.phase != Phase::Charging || self.charge < MIN_CHARGE {
            self.phase = Phase::Idle;
            self.charge = 0.0;
            return false;
        }
        // Steep diagonal launch (up and to the right) so the boom lands
        // inside the panel, slightly randomized per charge.
        let wobble = (self.charge * 17.0).sin() * 0.18;
        let ang = std::f32::consts::FRAC_PI_3 + wobble; // 60° ± wobble
        self.dir = egui::vec2(ang.cos(), -ang.sin());
        self.speed = ROCKET_SPEED * (0.4 + 0.6 * self.charge);
        self.pos = egui::pos2(
            bounds.min.x + 40.0,
            bounds.max.y - 40.0 - self.charge * 20.0,
        );
        self.phase = Phase::Flying;
        true
    }

    /// Advance the rocket one frame. Returns true when it just exploded.
    pub fn step(&mut self, dt: f32, bounds: Rect) -> bool {
        if self.frozen {
            return false; // demo freeze: hold the current frame
        }
        self.just_exploded = false;
        match self.phase {
            Phase::Flying => {
                self.pos += self.dir * self.speed * dt;
                // Emit trail particles behind the rocket.
                for _ in 0..3 {
                    let r = rand(&mut self.seed);
                    let r2 = rand(&mut self.seed);
                    self.trail.push(Part {
                        x: self.pos.x - self.dir.x * 14.0 + (r - 0.5) * 10.0,
                        y: self.pos.y - self.dir.y * 14.0 + (r2 - 0.5) * 10.0,
                        vy: 40.0 + r * 60.0,
                        size: 8.0 + r2 * 10.0,
                        phase: r * std::f32::consts::TAU,
                    });
                }
                // Explode near the top of the panel (or if it somehow exits).
                let near_top = self.pos.y < bounds.min.y + 110.0;
                let out = self.pos.x > bounds.max.x + 30.0
                    || self.pos.y < bounds.min.y - 30.0
                    || self.pos.x < bounds.min.x - 30.0
                    || self.pos.y > bounds.max.y + 30.0;
                if near_top || out {
                    self.explode(bounds);
                    return true;
                }
            }
            Phase::Exploding => {
                self.boom_t += dt;
                if self.boom_t > 1.2 {
                    self.phase = Phase::Idle;
                    self.charge = 0.0;
                    self.boom_at = None;
                    self.trail.clear();
                    self.sparks.clear();
                }
            }
            _ => {}
        }
        // Age trail particles (they drift down like embers).
        for p in self.trail.iter_mut() {
            p.y += p.vy * dt;
            p.phase += dt * 6.0;
        }
        self.trail.retain(|p| p.y < bounds.max.y + 20.0);
        if self.trail.len() > 160 {
            let excess = self.trail.len() - 160;
            self.trail.drain(..excess);
        }
        // Age sparks.
        for s in self.sparks.iter_mut() {
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += 500.0 * dt; // gravity on sparks
            s.life -= dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        false
    }

    /// Demo helper: place the rocket mid-panel and detonate it so a
    /// screenshot catches the boom at full bloom (used by the rocketboom hook).
    pub fn demo_boom(&mut self, bounds: Rect) {
        self.pos = bounds.center();
        self.charge = 1.0;
        self.explode(bounds);
        // Pre-advance the sparks ~0.3 s so they spread into a visible ring
        // instead of stacking at the center (the demo freezes after this).
        let dt = 0.016;
        for _ in 0..19 {
            for s in self.sparks.iter_mut() {
                s.x += s.vx * dt;
                s.y += s.vy * dt;
                s.vy += 500.0 * dt;
                s.life -= dt;
            }
            self.sparks.retain(|s| s.life > 0.0);
        }
        self.boom_t = 0.22; // mid-flash
        self.phase = Phase::Exploding;
        self.frozen = true;
    }

    /// Trigger the explosion at the rocket's current position.
    fn explode(&mut self, bounds: Rect) {
        let n = 40 + (self.charge * 40.0) as usize;
        for _ in 0..n {
            let a = rand(&mut self.seed) * std::f32::consts::TAU;
            let sp = 120.0 + rand(&mut self.seed) * 420.0;
            let life = 0.5 + rand(&mut self.seed) * 0.7;
            self.sparks.push(Spark {
                x: self.pos.x,
                y: self.pos.y,
                vx: a.cos() * sp,
                vy: a.sin() * sp,
                life,
                max_life: life,
                size: 6.0 + rand(&mut self.seed) * 12.0,
                hue: rand(&mut self.seed),
            });
        }
        self.boom_at = Some(self.pos);
        self.boom_t = 0.0;
        self.phase = Phase::Exploding;
        self.just_exploded = true;
        let _ = bounds;
    }
}

/// Draw the charging rocket + charge bar at the bottom of the panel.
pub fn draw_charge(painter: &egui::Painter, bounds: Rect, charge: f32, wobble: f32) {
    let c = egui::pos2(bounds.min.x + 60.0, bounds.max.y - 44.0);
    // Shake grows with charge.
    let shake = charge * 3.0;
    let c = egui::pos2(
        c.x + (wobble * 31.0).sin() * shake,
        c.y + (wobble * 27.0).cos() * shake,
    );
    let r = 16.0 + charge * 10.0;
    // Rocket body: a fat banana pointing up-right.
    let mut pts = Vec::new();
    let steps = 16;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.15 + 0.7 * t);
        pts.push(egui::pos2(c.x - a.cos() * r, c.y + a.sin() * r * 0.6));
    }
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.85 - 0.7 * t);
        pts.push(egui::pos2(
            c.x - a.cos() * r * 0.92,
            c.y + a.sin() * r * 0.34 - r * 0.12,
        ));
    }
    painter.add(egui::Shape::convex_polygon(
        pts,
        BANANA,
        Stroke::new(2.0, TIP),
    ));
    // Fuse spark at the tip when charging hard.
    if charge > 0.5 {
        let tip = egui::pos2(c.x + r * 0.9, c.y - r * 0.3);
        painter.circle_filled(tip, 3.0 + charge * 3.0, Color32::from_rgb(255, 120, 40));
    }
    // Charge bar above the rocket.
    let bar_w = 90.0;
    let bar_h = 8.0;
    let bar = Rect::from_min_size(egui::pos2(c.x - bar_w / 2.0, c.y - r - 18.0), egui::vec2(bar_w, bar_h));
    painter.rect_filled(bar, 3.0, Color32::from_rgb(40, 30, 12));
    let fill_w = bar_w * charge;
    if fill_w > 1.0 {
        let fill = Rect::from_min_size(bar.min, egui::vec2(fill_w, bar_h));
        let col = if charge >= 1.0 {
            Color32::from_rgb(120, 255, 120)
        } else {
            Color32::from_rgb(255, 200, 60)
        };
        painter.rect_filled(fill, 3.0, col);
    }
    painter.rect_stroke(bar, 3.0, Stroke::new(1.5, TIP), egui::StrokeKind::Middle);
    if charge >= 1.0 {
        painter.text(
            egui::pos2(bar.center().x, bar.min.y - 8.0),
            egui::Align2::CENTER_CENTER,
            "MAX CHARGE!",
            FontId { size: 11.0, family: FontFamily::Proportional },
            Color32::from_rgb(120, 255, 120),
        );
    }
}

/// Draw the flying rocket + trail + explosion. `offset` is the panel origin (Pos2).
pub fn draw_flight(painter: &egui::Painter, r: &Rocket, offset: egui::Pos2) {
    // Trail embers.
    for p in &r.trail {
        let pos = egui::pos2(offset.x + p.x, offset.y + p.y);
        let alpha = (1.0 - (p.y / 640.0).clamp(0.0, 1.0)) * 0.8;
        let col = Color32::from_rgba_unmultiplied(255, 180, 60, (alpha * 255.0) as u8);
        painter.circle_filled(pos, p.size * 0.4, col);
    }
    // Sparks.
    for s in &r.sparks {
        let pos = egui::pos2(offset.x + s.x, offset.y + s.y);
        let t = s.life / s.max_life;
        // Orange/red/white so sparks pop against the yellow panel.
        let col = if s.hue > 0.66 {
            Color32::from_rgba_unmultiplied(255, 255, 255, (t * 255.0) as u8)
        } else if s.hue > 0.33 {
            Color32::from_rgba_unmultiplied(255, 120, 30, (t * 255.0) as u8)
        } else {
            Color32::from_rgba_unmultiplied(200, 40, 20, (t * 255.0) as u8)
        };
        painter.circle_filled(pos, s.size * t, col);
    }
    // The rocket itself.
    if r.phase == Phase::Flying {
        let c = egui::pos2(offset.x + r.pos.x, offset.y + r.pos.y);
        let ang = r.dir.y.atan2(r.dir.x);
        let (cos, sin) = (ang.cos(), ang.sin());
        let rot = |px: f32, py: f32| {
            egui::pos2(c.x + px * cos - py * sin, c.y + px * sin + py * cos)
        };
        let rr = 18.0;
        let mut pts = Vec::new();
        let steps = 14;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = std::f32::consts::PI * (0.15 + 0.7 * t);
            pts.push(rot(-a.cos() * rr, a.sin() * rr * 0.6));
        }
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let a = std::f32::consts::PI * (0.85 - 0.7 * t);
            pts.push(rot(-a.cos() * rr * 0.92, a.sin() * rr * 0.34 - rr * 0.12));
        }
        painter.add(egui::Shape::convex_polygon(pts, BANANA, Stroke::new(2.0, TIP)));
        // Flame behind.
        let flame = rot(-rr * 1.2, 0.0);
        painter.circle_filled(flame, 6.0, Color32::from_rgb(255, 140, 40));
        painter.circle_filled(flame, 3.0, Color32::from_rgb(255, 240, 120));
    }
    // Boom flash: bright core + expanding orange ring.
    if let Some(b) = r.boom_at {
        let t = r.boom_t;
        if t < 0.5 {
            let c = egui::pos2(offset.x + b.x, offset.y + b.y);
            let alpha = (1.0 - t * 2.0).max(0.0);
            let rad = 24.0 + t * 220.0;
            painter.circle_filled(
                c,
                rad,
                Color32::from_rgba_unmultiplied(255, 150, 40, (alpha * 220.0) as u8),
            );
            painter.circle_filled(
                c,
                rad * 0.55,
                Color32::from_rgba_unmultiplied(255, 240, 150, (alpha * 255.0) as u8),
            );
        }
    }
}
