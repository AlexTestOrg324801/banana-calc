// v6: Haunted Calc — when the sun goes down (or you summon them), the calc
// gets possessed: green glow, ghost bananas drifting through the panel, and
// espeak whispers from beyond the peel.
use eframe::egui::{self, Color32};

/// True when it's "after dark" locally: 22:00-05:00.
pub fn is_after_dark(local_hour: u32) -> bool {
    local_hour >= 22 || local_hour < 5
}

/// A single ghost banana: drifts upward, wobbles, fades in and out.
#[derive(Clone, Copy)]
pub struct Ghost {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub phase: f32,
    pub alpha: f32,
    pub size: f32,
}

fn lcg(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) as f32) / 16777216.0
}

pub struct Ghosts {
    pub list: Vec<Ghost>,
    pub seed: u32,
    /// Seconds until the next whisper fires (negative = not scheduled).
    pub next_whisper: f32,
    /// Set on the frame a whisper should be spoken.
    pub whisper_now: bool,
}

impl Default for Ghosts {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            seed: 0x6e0e7fu32,
            next_whisper: 6.0,
            whisper_now: false,
        }
    }
}

impl Ghosts {
    /// Top up the ghost count (call each frame while haunted).
    pub fn top_up(&mut self, target: usize, bounds: egui::Rect) {
        while self.list.len() < target {
            let (r1, r2, r3, r4) = (
                lcg(&mut self.seed),
                lcg(&mut self.seed),
                lcg(&mut self.seed),
                lcg(&mut self.seed),
            );
            self.list.push(Ghost {
                x: bounds.min.x + 20.0 + r1 * (bounds.width() - 40.0),
                y: bounds.max.y + r2 * 120.0,
                vy: 25.0 + r3 * 35.0,
                phase: r4 * std::f32::consts::TAU,
                alpha: 0.35 + r1 * 0.45,
                size: 9.0 + r2 * 8.0,
            });
        }
    }

    /// Advance ghosts; recycle those that float off the top. Returns true on
    /// frames where a whisper should be spoken (roughly every 7-14 s).
    pub fn step(&mut self, dt: f32, t: f32, bounds: egui::Rect) -> bool {
        self.whisper_now = false;
        for g in self.list.iter_mut() {
            g.y -= g.vy * dt;
            g.x += (t * 1.2 + g.phase).sin() * 22.0 * dt;
            // Gentle fade pulse so ghosts shimmer.
            g.alpha = (g.alpha + dt * 0.4).min(0.8);
            if g.y < bounds.min.y - 40.0 {
                let r = lcg(&mut self.seed);
                g.y = bounds.max.y + 10.0 + r * 60.0;
                g.x = bounds.min.x + 20.0 + r * (bounds.width() - 40.0);
            }
        }
        self.next_whisper -= dt;
        if self.next_whisper <= 0.0 {
            self.next_whisper = 7.0 + lcg(&mut self.seed) * 7.0;
            self.whisper_now = true;
            return true;
        }
        false
    }

    /// Paint the ghosts: pale green glow, round body, wavy bottom, dark eyes.
    pub fn draw(&self, painter: &egui::Painter, offset: egui::Pos2) {
        for g in &self.list {
            let pos = egui::pos2(offset.x + g.x, offset.y + g.y);
            let s = g.size;
            let a = (g.alpha * 255.0) as u8;
            // Glow halo.
            painter.circle_filled(
                pos,
                s * 1.9,
                Color32::from_rgba_unmultiplied(120, 255, 140, (a / 4).max(10)),
            );
            // Body: rounded head + scalloped bottom.
            let body = Color32::from_rgba_unmultiplied(190, 255, 200, a);
            painter.circle_filled(pos, s, body);
            for k in 0..3 {
                let bx = pos.x - s + (k as f32) * s;
                painter.circle_filled(
                    egui::pos2(bx + s / 2.0, pos.y + s * 0.75),
                    s * 0.55,
                    body,
                );
            }
            // Eyes.
            let eye = Color32::from_rgba_unmultiplied(20, 60, 30, a);
            painter.circle_filled(
                egui::pos2(pos.x - s * 0.35, pos.y - s * 0.15),
                s * 0.16,
                eye,
            );
            painter.circle_filled(
                egui::pos2(pos.x + s * 0.35, pos.y - s * 0.15),
                s * 0.16,
                eye,
            );
            // Mouth: a little "o".
            painter.circle_filled(
                egui::pos2(pos.x, pos.y + s * 0.3),
                s * 0.12,
                eye,
            );
        }
    }
}

/// Spooky whispers from beyond the peel. Seeded so they rotate.
pub fn whisper(seed: &mut u32) -> String {
    const POOL: &[&str] = &[
        "boo... we are the peeled ones...",
        "get out of my bunch...",
        "the fridge hums with the voices of bananas past...",
        "he was ripe... so ripe...",
        "you cannot escape the peel...",
        "we waited in the fruit bowl for you...",
        "one of us is not like the others...",
        "the smoothie remembers everything...",
    ];
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let idx = ((*seed >> 8) as usize) % POOL.len();
    POOL[idx].to_string()
}
