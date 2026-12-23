// v6: Weather Wars — the live local weather starts messing with the calc.
// Snow falls when it's snowing (or below freezing), wind gusts push the
// banana pile sideways, and thunderstorms flash lightning + rumble thunder.
// Pure logic (flake motion, wind force, storm detection) is unit-testable.
use eframe::egui::{self, Color32};

/// A single snowflake: drifts down, sways with the wind.
#[derive(Clone, Copy)]
pub struct SnowFlake {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub size: f32,
    pub phase: f32,
}

pub struct Snow {
    pub flakes: Vec<SnowFlake>,
    pub seed: u32,
    /// Horizontal wind acceleration applied to flakes (px/s^2).
    pub wind: f32,
}

impl Default for Snow {
    fn default() -> Self {
        Self {
            flakes: Vec::new(),
            seed: 0x5a0e,
            wind: 0.0,
        }
    }
}

fn lcg(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) as f32) / 16777216.0
}

impl Snow {
    /// Top up the flake count (call each frame while snowing).
    pub fn top_up(&mut self, target: usize, bounds: egui::Rect) {
        while self.flakes.len() < target {
            let (r1, r2, r3, r4) = (lcg(&mut self.seed), lcg(&mut self.seed), lcg(&mut self.seed), lcg(&mut self.seed));
            self.flakes.push(SnowFlake {
                x: bounds.min.x + r1 * bounds.width(),
                y: bounds.min.y - 20.0 - r2 * 200.0,
                vy: 40.0 + r3 * 70.0,
                size: 2.5 + r4 * 4.5,
                phase: r1 * std::f32::consts::TAU,
            });
        }
    }

    /// Advance flakes; recycle those that fall past the bottom.
    pub fn step(&mut self, dt: f32, t: f32, bounds: egui::Rect) {
        for f in self.flakes.iter_mut() {
            f.y += f.vy * dt;
            // Sway: a gentle sine plus the wind push.
            f.x += ((t * 1.5 + f.phase).sin() * 18.0 + self.wind) * dt;
            if f.y > bounds.max.y + 10.0 {
                // Recycle at the top.
                let r = lcg(&mut self.seed);
                f.y = bounds.min.y - 10.0 - r * 40.0;
                f.x = bounds.min.x + r * bounds.width();
            }
            if f.x < bounds.min.x - 10.0 {
                f.x = bounds.max.x;
            } else if f.x > bounds.max.x + 10.0 {
                f.x = bounds.min.x;
            }
        }
    }

    pub fn draw(&self, painter: &egui::Painter, offset: egui::Pos2) {
        for f in &self.flakes {
            let pos = egui::pos2(offset.x + f.x, offset.y + f.y);
            painter.circle_filled(pos, f.size, Color32::from_rgba_unmultiplied(255, 255, 255, 220));
        }
    }
}

/// True when the weather code (WMO) means snow.
pub fn is_snowy(code: i64) -> bool {
    matches!(code, 71 | 73 | 75 | 77 | 85 | 86)
}

/// True when the weather code (WMO) means a thunderstorm.
pub fn is_stormy(code: i64) -> bool {
    matches!(code, 95 | 96 | 99)
}

/// True when we should show snow: snowy code, or it's below freezing.
pub fn snow_active(code: i64, temp_f: f64) -> bool {
    is_snowy(code) || temp_f < 32.0
}

/// Horizontal wind acceleration (px/s^2) for the pile: gusts that swing back
/// and forth. `wind_mph` is the live wind speed; `t` is seconds since launch.
/// Calm days (low wind) produce almost no push.
pub fn wind_force(wind_mph: f64, t: f32) -> f32 {
    if wind_mph < 3.0 {
        return 0.0;
    }
    let gust = (t * 0.4).sin(); // smooth back-and-forth gusts
    let strength = (wind_mph as f32) * 5.0;
    strength * gust
}

/// Lightning state: fires a flash on a pseudo-random schedule during storms.
pub struct Lightning {
    pub seed: u32,
    /// Seconds until the next flash.
    pub next_in: f32,
    /// Current flash brightness 0..1 (decays fast).
    pub flash: f32,
    /// Set true on the frame a flash fires (so ui can play thunder).
    pub just_struck: bool,
}

impl Default for Lightning {
    fn default() -> Self {
        Self {
            seed: 0x1ce3,
            next_in: 4.0,
            flash: 0.0,
            just_struck: false,
        }
    }
}

impl Lightning {
    /// Advance the storm clock. Returns true on the frame a bolt fires.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.just_struck = false;
        self.flash = (self.flash - dt * 3.0).max(0.0);
        self.next_in -= dt;
        if self.next_in <= 0.0 {
            // Fire a flash and schedule the next one (2-9 s out).
            self.flash = 1.0;
            self.just_struck = true;
            let r = lcg(&mut self.seed);
            self.next_in = 2.0 + r * 7.0;
            return true;
        }
        false
    }
}
