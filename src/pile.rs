// Physics banana pile: gravity, bouncing, grab/drag/fling.
use crate::colors::*;
use eframe::egui::{self, Color32, Stroke};

// ===================== Physics Banana Pile =====================

pub const PILE_MAX: usize = 32;
pub const PILE_GRAVITY: f32 = 1500.0;
pub const PILE_BOUNCE: f32 = 0.34;

#[derive(Clone)]
pub struct PhysBanana {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub va: f32,
    pub r: f32,
    pub tint: u8,
}

pub struct BananaPile {
    pub bananas: Vec<PhysBanana>,
    pub seed: u32,
    /// Index of the banana being dragged, if any.
    pub grab: Option<usize>,
    pub grab_last: egui::Pos2,
    pub grab_vel: egui::Vec2,
    /// v5 konami: +1 normal, -1 reversed gravity (bananas fall upward).
    pub gravity_scale: f32,
    /// v5 konami: size multiplier for spawned bananas (0.5 tiny, 2.0 mega).
    pub size_mult: f32,
    /// v6 weather: horizontal wind acceleration (px/s^2) pushing the pile.
    pub wind: f32,
}

impl Default for BananaPile {
    fn default() -> Self {
        Self {
            bananas: Vec::new(),
            seed: 0x9e37_79b9,
            grab: None,
            grab_last: egui::pos2(0.0, 0.0),
            grab_vel: egui::Vec2::ZERO,
            gravity_scale: 1.0,
            size_mult: 1.0,
            wind: 0.0,
        }
    }
}

impl BananaPile {
    pub fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as f32) / 16777216.0
    }

    pub fn len(&self) -> usize {
        self.bananas.len()
    }

    /// v7: remove and return the most recent banana (UFO abductions).
    pub fn pop_top(&mut self) -> Option<PhysBanana> {
        if self.grab.is_some() {
            self.grab = None;
        }
        self.bananas.pop()
    }

    /// Drop a new banana in; size scales with the result's size. With
    /// reversed gravity it launches from the bottom instead of the top.
    pub fn spawn(&mut self, value: f64) {
        let mag = value.abs();
        let r = ((9.0 + mag.max(1.0).log10() * 3.5).clamp(9.0, 20.0)
            * self.size_mult as f64) as f32;
        let reversed = self.gravity_scale < 0.0;
        // Pull all randomness into locals first: self.rand() borrows self
        // mutably, and so does self.bananas.push().
        let (r1, r2, r3, r4, r5, r6, r7) = (
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
            self.rand(),
        );
        // Spawn above the panel (normal) or below it (reversed).
        let (y, vy) = if reversed {
            (660.0 + r2 * 40.0, -(60.0 + r4 * 120.0))
        } else {
            (-20.0 - r2 * 40.0, 60.0 + r4 * 120.0)
        };
        self.bananas.push(PhysBanana {
            x: 40.0 + r1 * 280.0,
            y,
            vx: (r3 - 0.5) * 120.0,
            vy,
            angle: r5 * std::f32::consts::TAU,
            va: (r6 - 0.5) * 6.0,
            r,
            tint: (r7 * 60.0) as u8,
        });
        while self.bananas.len() > PILE_MAX {
            self.bananas.remove(0);
        }
    }

    /// One physics step within `bounds` (the panel rect). Pure-ish: deterministic
    /// given dt and starting state, so it is unit-testable.
    pub fn step(&mut self, dt: f32, bounds: egui::Rect) {
        let floor = bounds.max.y - 6.0;
        let left = bounds.min.x + 4.0;
        let right = bounds.max.x - 4.0;
        let ceiling = bounds.min.y + 6.0;
        for (i, b) in self.bananas.iter_mut().enumerate() {
            if self.grab == Some(i) {
                continue; // kinematic while dragged
            }
            b.vy += PILE_GRAVITY * self.gravity_scale * dt;
            b.vx += self.wind * dt; // v6 weather: wind gusts push sideways
            b.vx *= 0.999;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.angle += b.va * dt;
            // Floor (normal gravity) or ceiling (reversed).
            if b.y + b.r > floor {
                b.y = floor - b.r;
                if b.vy.abs() > 30.0 {
                    b.vy = -b.vy * PILE_BOUNCE;
                } else {
                    b.vy = 0.0;
                }
                b.vx *= 0.86;
                b.va *= 0.8;
            }
            if b.y - b.r < ceiling {
                b.y = ceiling + b.r;
                if b.vy.abs() > 30.0 {
                    b.vy = -b.vy * PILE_BOUNCE;
                } else {
                    b.vy = 0.0;
                }
                b.vx *= 0.86;
                b.va *= 0.8;
            }
            // Walls.
            if b.x - b.r < left {
                b.x = left + b.r;
                b.vx = b.vx.abs() * PILE_BOUNCE;
            }
            if b.x + b.r > right {
                b.x = right - b.r;
                b.vx = -b.vx.abs() * PILE_BOUNCE;
            }
        }
        // Circle-circle separation, two relaxation iterations.
        for _ in 0..2 {
            let n = self.bananas.len();
            for i in 0..n {
                for j in (i + 1)..n {
                    let (dx, dy) = (self.bananas[j].x - self.bananas[i].x,
                        self.bananas[j].y - self.bananas[i].y);
                    let dist = (dx * dx + dy * dy).sqrt();
                    let min = self.bananas[i].r + self.bananas[j].r;
                    if dist > 0.0001 && dist < min {
                        let push = (min - dist) * 0.5;
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let gi = self.grab == Some(i);
                        let gj = self.grab == Some(j);
                        if !gi {
                            self.bananas[i].x -= nx * push * if gj { 2.0 } else { 1.0 };
                            self.bananas[i].y -= ny * push * if gj { 2.0 } else { 1.0 };
                        }
                        if !gj {
                            self.bananas[j].x += nx * push * if gi { 2.0 } else { 1.0 };
                            self.bananas[j].y += ny * push * if gi { 2.0 } else { 1.0 };
                        }
                        // Damp relative velocity a touch so piles settle.
                        let rvx = self.bananas[j].vx - self.bananas[i].vx;
                        let rvy = self.bananas[j].vy - self.bananas[i].vy;
                        let damp = 0.05;
                        if !gi {
                            self.bananas[i].vx += rvx * damp;
                            self.bananas[i].vy += rvy * damp;
                        }
                        if !gj {
                            self.bananas[j].vx -= rvx * damp;
                            self.bananas[j].vy -= rvy * damp;
                        }
                    }
                }
            }
        }
    }

    /// True when nothing is moving much and nothing is grabbed (pile asleep).
    pub fn settled(&self) -> bool {
        if self.grab.is_some() {
            return false;
        }
        self.bananas.iter().all(|b| b.vx.abs() < 6.0 && b.vy.abs() < 6.0)
    }

    /// Grab the nearest banana within `reach` of `pos`. Returns true if grabbed.
    pub fn grab_at(&mut self, pos: egui::Pos2, reach: f32) -> bool {
        let mut best: Option<(usize, f32)> = None;
        for (i, b) in self.bananas.iter().enumerate() {
            let d = egui::pos2(b.x, b.y).distance(pos);
            if d < b.r + reach && (best.is_none() || d < best.unwrap().1) {
                best = Some((i, d));
            }
        }
        if let Some((i, _)) = best {
            self.grab = Some(i);
            self.grab_last = pos;
            self.grab_vel = egui::Vec2::ZERO;
            true
        } else {
            false
        }
    }

    /// Move the grabbed banana toward `pos`, tracking velocity for the fling.
    pub fn drag_to(&mut self, pos: egui::Pos2, dt: f32) {
        if let Some(i) = self.grab {
            if let Some(b) = self.bananas.get_mut(i) {
                let dv = pos - self.grab_last;
                if dt > 0.0001 {
                    let mut v = egui::vec2(dv.x / dt, dv.y / dt);
                    let len = v.length();
                    if len > 1600.0 {
                        v = v * (1600.0 / len);
                    }
                    self.grab_vel = v;
                }
                b.x = pos.x;
                b.y = pos.y;
                b.vx = 0.0;
                b.vy = 0.0;
                b.angle += dv.x * 0.01;
            }
            self.grab_last = pos;
        }
    }

    /// Let go; the banana keeps its tracked velocity (the fling).
    pub fn release(&mut self) {
        if let Some(i) = self.grab {
            if let Some(b) = self.bananas.get_mut(i) {
                b.vx = self.grab_vel.x;
                b.vy = self.grab_vel.y;
                b.va = self.grab_vel.x * 0.01;
            }
        }
        self.grab = None;
    }
}

/// Draw a rotated banana crescent centered at `c` with circumradius `r`.
pub fn paint_banana_rot(
    painter: &egui::Painter,
    c: egui::Pos2,
    r: f32,
    angle: f32,
    fill: Color32,
) {
    let (cos, sin) = (angle.cos(), angle.sin());
    let rot = |px: f32, py: f32| {
        egui::pos2(c.x + px * cos - py * sin, c.y + px * sin + py * cos)
    };
    let mut pts = Vec::new();
    let steps = 16;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.15 + 0.7 * t);
        pts.push(rot(-a.cos() * r, a.sin() * r * 0.55));
    }
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.85 - 0.7 * t);
        pts.push(rot(-a.cos() * r * 0.92, a.sin() * r * 0.30 - r * 0.10));
    }
    painter.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.2, TIP)));
}
