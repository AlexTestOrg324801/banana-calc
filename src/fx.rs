// Banana rain (B B B), peel mode (hold =), facts, and color lerp.
use crate::colors::*;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke};

/// Real banana facts, cycled through the peel overlay. Keep lines short.
pub const FACTS: [&str; 10] = [
    "Bananas are berries.\nStrawberries are not.",
    "Banana plants are\ngiant herbs, not trees.",
    "Bananas curve up,\nreaching for the sun.",
    "Bananas are mildly\nradioactive (potassium).",
    "We share ~60% of\nour DNA with bananas.",
    "Every Cavendish\nis a clone. All of them.",
    "Bananas float:\nless dense than water.",
    "~100 billion bananas\neaten every year.",
    "A bunch of bananas\nis called a hand.",
    "Banana blossoms taste\nlike artichoke hearts.",
];

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}
// --- Banana rain (B B B) and peel mode (hold =) ---

#[derive(Clone, Copy)]
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub size: f32,
    pub phase: f32,
}

pub struct Rain {
    pub start: std::time::Instant,
    pub t: f32,
    pub parts: Vec<Part>,
    pub seed: u32,
    /// true when everything spawns at once (streak-milestone confetti).
    pub burst: bool,
}

impl Rain {
    pub fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
            t: 0.0,
            parts: Vec::new(),
            seed: 0x2f6e_ed2b,
            burst: false,
        }
    }

    /// Instant full-screen burst for streak milestones.
    pub fn burst() -> Self {
        let mut r = Self::new();
        r.burst = true;
        for _ in 0..130 {
            let (rx, ry, rv, rs, rp) = (r.rand(), r.rand(), r.rand(), r.rand(), r.rand());
            r.parts.push(Part {
                x: rx * 340.0,
                y: -20.0 - ry * 260.0,
                vy: 240.0 + rv * 320.0,
                size: 14.0 + rs * 18.0,
                phase: rp * std::f32::consts::TAU,
            });
        }
        r
    }

    /// Deterministic 0..1 random (LCG), so no rand dependency.
    pub fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as f32) / 16777216.0
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let elapsed = self.start.elapsed().as_secs_f32();
        // Spawn for the first 3 s, then let the leftovers fall.
        if !self.burst && elapsed < 3.0 && self.parts.len() < 90 {
            for _ in 0..3 {
                let (rx, ry, rv, rs, rp) = (self.rand(), self.rand(), self.rand(), self.rand(), self.rand());
                self.parts.push(Part {
                    x: rx * 340.0,
                    y: -20.0 - ry * 140.0,
                    vy: 240.0 + rv * 320.0,
                    size: 14.0 + rs * 18.0,
                    phase: rp * std::f32::consts::TAU,
                });
            }
        }
        for p in self.parts.iter_mut() {
            p.y += p.vy * dt;
            p.x += (self.t * 2.0 + p.phase).sin() * 40.0 * dt;
        }
        self.parts.retain(|p| p.y < 680.0);
    }

    pub fn done(&self) -> bool {
        let e = self.start.elapsed().as_secs_f32();
        e > 8.0 || (e > 3.2 && self.parts.is_empty())
    }
}

pub struct Peel {
    pub start: std::time::Instant,
}

pub const PEEL_OPEN: f32 = 1.0;
/// Long enough to read the banana fact in the center.
pub const PEEL_HOLD: f32 = 2.6;
pub const PEEL_CLOSE: f32 = 1.0;

impl Peel {
    pub fn new() -> Self {
        Self {
            start: std::time::Instant::now(),
        }
    }

    /// 0..1 openness: smooth open, brief hold, smooth close; negative = done.
    pub fn openness(&self) -> f32 {
        let t = self.start.elapsed().as_secs_f32();
        let smooth = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        if t < PEEL_OPEN {
            smooth(t / PEEL_OPEN)
        } else if t < PEEL_OPEN + PEEL_HOLD {
            1.0
        } else if t < PEEL_OPEN + PEEL_HOLD + PEEL_CLOSE {
            smooth(1.0 - (t - PEEL_OPEN - PEEL_HOLD) / PEEL_CLOSE)
        } else {
            -1.0
        }
    }

    pub fn done(&self) -> bool {
        self.openness() < 0.0
    }
}

#[derive(Default)]
pub struct RainTrigger {
    pub presses: Vec<std::time::Instant>,
}

impl RainTrigger {
    /// Record a B press; true when three presses land within 1.5 s.
    pub fn record(&mut self, now: std::time::Instant) -> bool {
        self.presses.push(now);
        self.presses.retain(|t| {
            now.saturating_duration_since(*t) < std::time::Duration::from_millis(1500)
        });
        if self.presses.len() >= 3 {
            self.presses.clear();
            true
        } else {
            false
        }
    }
}
/// Draw the peel-mode overlay: dark interior with bananas, five yellow
/// flaps opening from the center, and a label at full open.
pub fn draw_peel(painter: &egui::Painter, rect: egui::Rect, t: f32, fact: &str) {
    let c = rect.center();
    let max_r = rect.width().max(rect.height()) * 0.62 * t;
    // Revealed interior.
    painter.circle_filled(c, max_r * 1.25, DISPLAY_BG);
    for i in 0..16 {
        let fx = (i as f32 * 0.618034) % 1.0;
        let fy = (i as f32 * 0.7548776) % 1.0;
        let p = egui::pos2(rect.min.x + fx * rect.width(), rect.min.y + fy * rect.height());
        let sz = 16.0 + (i as f32 * 7.0) % 16.0;
        if p.distance(c) < max_r * 1.15 {
            paint_banana(painter, egui::Rect::from_center_size(p, egui::vec2(sz, sz)));
        }
    }
    // Flaps radiating from the center.
    for k in 0..5 {
        let a0 = std::f32::consts::TAU * k as f32 / 5.0 - 0.4 + t * 0.3;
        let a1 = a0 + 0.8;
        let am = (a0 + a1) / 2.0;
        let pts = vec![
            c,
            egui::pos2(c.x + a0.cos() * max_r, c.y + a0.sin() * max_r),
            egui::pos2(c.x + am.cos() * max_r * 1.15, c.y + am.sin() * max_r * 1.15),
            egui::pos2(c.x + a1.cos() * max_r, c.y + a1.sin() * max_r),
        ];
        painter.add(egui::Shape::convex_polygon(pts, BANANA, Stroke::new(2.0, TIP)));
    }
    painter.circle_filled(c, max_r * 0.22, BANANA_DARK);
    painter.circle_stroke(c, max_r * 0.22, Stroke::new(2.0, TIP));
    if t > 0.8 && !fact.is_empty() {
        // Banana fact revealed in the center, with a small caption above.
        let line_h = 17.0;
        let lines: Vec<&str> = fact.split('\n').collect();
        let block_h = lines.len() as f32 * line_h;
        let mut y = c.y - block_h / 2.0 + line_h / 2.0;
        for line in &lines {
            painter.text(
                egui::pos2(c.x, y),
                egui::Align2::CENTER_CENTER,
                line,
                FontId {
                    size: 13.0,
                    family: FontFamily::Proportional,
                },
                CREAM,
            );
            y += line_h;
        }
        painter.text(
            egui::pos2(c.x, c.y - block_h / 2.0 - 12.0),
            egui::Align2::CENTER_CENTER,
            "PEEL MODE",
            FontId {
                size: 10.0,
                family: FontFamily::Proportional,
            },
            PEEL,
        );
    }
}

/// Draw a crescent banana centered in `rect`.
pub fn paint_banana(painter: &egui::Painter, rect: egui::Rect) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let mut pts = Vec::new();
    let steps = 24;
    // Outer arc (bottom): left tip -> right tip
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.15 + 0.7 * t);
        pts.push(egui::pos2(c.x - a.cos() * r, c.y + a.sin() * r * 0.55));
    }
    // Inner arc (top): right tip -> left tip, bulging less
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.85 - 0.7 * t);
        pts.push(egui::pos2(
            c.x - a.cos() * r * 0.92,
            c.y + a.sin() * r * 0.30 - r * 0.10,
        ));
    }
    painter.add(egui::Shape::convex_polygon(
        pts,
        BANANA,
        Stroke::new(1.5, TIP),
    ));
    painter.circle_filled(egui::pos2(c.x - r * 0.98, c.y + r * 0.10), r * 0.07, TIP);
    painter.circle_filled(egui::pos2(c.x + r * 0.98, c.y + r * 0.10), r * 0.07, TIP);
}
