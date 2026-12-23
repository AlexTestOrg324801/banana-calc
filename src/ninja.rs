// v7: Ninja Peel — bananas launch from the pile, you slash them with
// mouse swipes. Combos build a multiplier; missed bananas splat and stain
// the panel for the rest of the session.
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

/// Deterministic LCG so demo mode can reproduce launches.
pub fn next_u32(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[derive(Clone)]
pub struct NinjaBanana {
    pub pos: Pos2,
    pub vel: Vec2,
    pub sliced: bool,
    pub spin: f32,
}

/// A permanent-ish stain where an unsliced banana hit the bottom.
#[derive(Clone)]
pub struct Splat {
    pub pos: Pos2,
    pub age: f32,
    pub r: f32,
}

pub struct Ninja {
    pub active: bool,
    pub bananas: Vec<NinjaBanana>,
    pub splats: Vec<Splat>,
    /// Swipe trail: point + age (fades over TRAIL_SECS).
    pub trail: Vec<(Pos2, f32)>,
    pub combo: u32,
    pub best_combo: u32,
    pub score: u32,
    pub next_spawn: f32,
    pub seed: u32,
    /// Last pointer position, for swipe segment slicing.
    pub last_pos: Option<egui::Pos2>,
}

pub const TRAIL_SECS: f32 = 0.25;
pub const SLICE_RADIUS: f32 = 26.0;
const GRAVITY: f32 = 620.0;

impl Default for Ninja {
    fn default() -> Self {
        Self {
            active: false,
            bananas: Vec::new(),
            splats: Vec::new(),
            trail: Vec::new(),
            combo: 0,
            best_combo: 0,
            score: 0,
            next_spawn: 0.4,
            seed: 0x91a7u32 | 1,
            last_pos: None,
        }
    }
}

impl Ninja {
    /// Launch one banana up from the bottom of the panel.
    pub fn launch(&mut self, bounds: Rect) {
        let mut s = self.seed;
        let span = bounds.width() - 70.0;
        let x = bounds.min.x + 35.0 + (next_u32(&mut s) as f32 / u32::MAX as f32) * span;
        let up = 560.0 + (next_u32(&mut s) as f32 / u32::MAX as f32) * 160.0;
        let drift = (next_u32(&mut s) as f32 / u32::MAX as f32 - 0.5) * 160.0;
        self.bananas.push(NinjaBanana {
            pos: egui::pos2(x, bounds.max.y - 10.0),
            vel: egui::vec2(drift, -up),
            sliced: false,
            spin: (next_u32(&mut s) as f32 / u32::MAX as f32 - 0.5) * 8.0,
        });
        self.seed = s;
    }

    /// Step physics + spawning. Returns the number of bananas missed
    /// (fell off the bottom unsliced) this frame.
    pub fn step(&mut self, dt: f32, bounds: Rect) -> u32 {
        if !self.active {
            return 0;
        }
        let mut missed = 0;
        self.next_spawn -= dt;
        if self.next_spawn <= 0.0 && self.bananas.len() < 6 {
            self.launch(bounds);
            self.next_spawn = 0.55 + (next_u32(&mut self.seed) as f32 / u32::MAX as f32) * 0.8;
        }
        for b in &mut self.bananas {
            b.vel.y += GRAVITY * dt;
            b.pos += b.vel * dt;
            b.spin += dt * 2.0;
        }
        self.bananas.retain(|b| {
            if b.sliced {
                b.pos.y < bounds.max.y + 40.0
            } else if b.pos.y > bounds.max.y + 20.0 && b.vel.y > 0.0 {
                missed += 1;
                false
            } else {
                true
            }
        });
        if missed > 0 {
            // Stain the panel where each missed banana landed.
            for _ in 0..missed {
                let mut s = self.seed;
                self.splats.push(Splat {
                    pos: egui::pos2(
                        bounds.min.x + 20.0
                            + (next_u32(&mut s) as f32 / u32::MAX as f32) * (bounds.width() - 40.0),
                        bounds.max.y - 14.0 - (next_u32(&mut s) as f32 / u32::MAX as f32) * 30.0,
                    ),
                    age: 0.0,
                    r: 14.0 + (next_u32(&mut s) as f32 / u32::MAX as f32) * 10.0,
                });
                self.seed = s;
            }
            self.combo = 0;
        }
        // Age the splats and the trail.
        for s in &mut self.splats {
            s.age += dt;
        }
        for (_, age) in &mut self.trail {
            *age += dt;
        }
        self.trail.retain(|(_, age)| *age < TRAIL_SECS);
        missed
    }

    /// Add a swipe point (called while dragging over the panel).
    pub fn swipe(&mut self, p: Pos2) {
        if self.active {
            self.trail.push((p, 0.0));
        }
    }

    /// Slash along the segment a→b. Returns how many bananas were sliced.
    pub fn slice(&mut self, a: Pos2, b: Pos2) -> u32 {
        if !self.active {
            return 0;
        }
        let mut n = 0;
        for bnn in &mut self.bananas {
            if !bnn.sliced && seg_dist(a, b, bnn.pos) < SLICE_RADIUS {
                bnn.sliced = true;
                // Half the momentum kicks the slices apart.
                bnn.vel.y *= 0.4;
                n += 1;
            }
        }
        if n > 0 {
            self.combo += n as u32;
            self.best_combo = self.best_combo.max(self.combo);
            // Combo multiplier: every 3-chain is worth +1 bonus.
            self.score += n as u32 + self.combo / 3;
        }
        n
    }

    pub fn draw(&self, painter: &egui::Painter, panel_area: Rect) {
        let m = panel_area.min;
        // Session splat stains (fade very slowly, cap at 40).
        for s in self.splats.iter().rev().take(40) {
            let a = (160.0 * (1.0 - s.age / 120.0).max(0.15)) as u8;
            painter.circle_filled(
                egui::pos2(s.pos.x + m.x, s.pos.y + m.y),
                s.r,
                Color32::from_rgba_unmultiplied(190, 150, 40, a),
            );
        }
        // Bananas.
        for b in &self.bananas {
            let p = egui::pos2(b.pos.x + m.x, b.pos.y + m.y);
            painter.circle_filled(p, 13.0, Color32::from_rgb(255, 214, 10));
            painter.circle_stroke(p, 13.0, Stroke::new(2.0, Color32::from_rgb(120, 90, 10)));
            if b.sliced {
                painter.line_segment(
                    [p + egui::vec2(-9.0, -4.0), p + egui::vec2(9.0, 4.0)],
                    Stroke::new(3.0, Color32::from_rgb(255, 250, 220)),
                );
            }
        }
        // Swipe trail: fading white ribbon.
        if self.trail.len() >= 2 {
            for w in self.trail.windows(2) {
                let age = w[0].1.max(w[1].1);
                let a = (255.0 * (1.0 - age / TRAIL_SECS)) as u8;
                painter.line_segment(
                    [
                        egui::pos2(w[0].0.x + m.x, w[0].0.y + m.y),
                        egui::pos2(w[1].0.x + m.x, w[1].0.y + m.y),
                    ],
                    Stroke::new(5.0, Color32::from_rgba_unmultiplied(255, 255, 255, a)),
                );
            }
        }
    }
}

/// Shortest distance from point p to segment ab.
pub fn seg_dist(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 < 1e-6 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> Rect {
        Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0))
    }

    #[test]
    fn launch_stays_in_bounds_and_rises() {
        let mut n = Ninja::default();
        n.active = true;
        n.launch(bounds());
        let b = n.bananas[0].clone();
        assert!(b.pos.x > 0.0 && b.pos.x < 360.0);
        assert!(b.vel.y < 0.0); // upward
        // Step a few frames: it must rise then fall.
        let mut n2 = n.clone_min();
        for _ in 0..10 {
            n2.step(0.016, bounds());
        }
        assert!(n2.bananas[0].pos.y < 640.0);
    }

    #[test]
    fn slice_counts_and_combo_grows() {
        let mut n = Ninja::default();
        n.active = true;
        n.bananas.push(NinjaBanana {
            pos: egui::pos2(100.0, 300.0),
            vel: egui::vec2(0.0, 0.0),
            sliced: false,
            spin: 0.0,
        });
        n.bananas.push(NinjaBanana {
            pos: egui::pos2(300.0, 300.0),
            vel: egui::vec2(0.0, 0.0),
            sliced: false,
            spin: 0.0,
        });
        let cut = n.slice(egui::pos2(50.0, 300.0), egui::pos2(150.0, 300.0));
        assert_eq!(cut, 1);
        assert_eq!(n.score, 1);
        assert_eq!(n.combo, 1);
        // Miss far away: nothing sliced, combo untouched by this call.
        let cut2 = n.slice(egui::pos2(200.0, 500.0), egui::pos2(210.0, 510.0));
        assert_eq!(cut2, 0);
    }

    #[test]
    fn missed_banana_splats_and_resets_combo() {
        let mut n = Ninja::default();
        n.active = true;
        n.combo = 5;
        n.bananas.push(NinjaBanana {
            pos: egui::pos2(180.0, 700.0),
            vel: egui::vec2(0.0, 100.0),
            sliced: false,
            spin: 0.0,
        });
        let missed = n.step(0.016, bounds());
        assert_eq!(missed, 1);
        assert_eq!(n.combo, 0);
        assert_eq!(n.splats.len(), 1);
    }

    #[test]
    fn seg_dist_basics() {
        let a = egui::pos2(0.0, 0.0);
        let b = egui::pos2(10.0, 0.0);
        assert!((seg_dist(a, b, egui::pos2(5.0, 3.0)) - 3.0).abs() < 1e-4);
        assert!((seg_dist(a, b, egui::pos2(-5.0, 0.0)) - 5.0).abs() < 1e-4);
        assert!((seg_dist(a, b, egui::pos2(15.0, 0.0)) - 5.0).abs() < 1e-4);
    }

    impl Ninja {
        /// Test-only shallow clone (fields are all Copy/Vec).
        fn clone_min(&self) -> Ninja {
            Ninja {
                active: self.active,
                bananas: self.bananas.clone(),
                splats: self.splats.clone(),
                trail: self.trail.clone(),
                combo: self.combo,
                best_combo: self.best_combo,
                score: self.score,
                next_spawn: self.next_spawn,
                seed: self.seed,
                last_pos: self.last_pos,
            }
        }
    }
}
