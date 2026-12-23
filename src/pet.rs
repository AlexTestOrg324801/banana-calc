// The tamagotchi banana pet: state machine, mood, and face painting.
use crate::colors::*;
use crate::fx::lerp_color;
use eframe::egui::{self, Color32, Stroke};
use serde::{Deserialize, Serialize};

// ===================== Banana Pet (tamagotchi) =====================

/// How fast hunger builds while the app is open (seconds to go full->starve).
pub const PET_HUNGER_SECS: f32 = 600.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PetMood {
    Ecstatic,
    Happy,
    Content,
    Bored,
    Hungry,
    Sad,
}

impl PetMood {
    pub fn label(self) -> &'static str {
        match self {
            PetMood::Ecstatic => "ECSTATIC!",
            PetMood::Happy => "happy",
            PetMood::Content => "content",
            PetMood::Bored => "bored...",
            PetMood::Hungry => "HUNGRY!",
            PetMood::Sad => "sad :(",
        }
    }
    pub fn color(self) -> Color32 {
        match self {
            PetMood::Ecstatic => Color32::from_rgb(124, 217, 124),
            PetMood::Happy => Color32::from_rgb(190, 230, 120),
            PetMood::Content => CREAM,
            PetMood::Bored => PEEL_LIGHT,
            PetMood::Hungry => Color32::from_rgb(255, 190, 90),
            PetMood::Sad => Color32::from_rgb(150, 180, 255),
        }
    }
}

/// Persisted pet state (serde so it survives between sessions).
#[derive(Clone, Serialize, Deserialize)]
pub struct PetState {
    pub name: String,
    /// 0 = full, 1 = starving.
    pub hunger: f32,
    /// 0 = miserable, 1 = ecstatic.
    pub happiness: f32,
    /// 0 = green, 1 = overripe.
    pub ripeness: f32,
    pub total_calcs: u64,
    /// unix millis of last seen, for offline hunger catch-up.
    pub last_seen_ms: i64,
}

impl Default for PetState {
    fn default() -> Self {
        Self {
            name: "Peely".into(),
            hunger: 0.3,
            happiness: 0.6,
            ripeness: 0.1,
            total_calcs: 0,
            last_seen_ms: now_ms(),
        }
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub struct Pet {
    pub state: PetState,
    pub last_tick: std::time::Instant,
    /// Animation phase for the idle wobble.
    pub wobble: f32,
    pub bubble: String,
    pub bubble_until: std::time::Instant,
}

impl Default for Pet {
    fn default() -> Self {
        Self {
            state: PetState::default(),
            last_tick: std::time::Instant::now(),
            wobble: 0.0,
            bubble: String::new(),
            bubble_until: std::time::Instant::now(),
        }
    }
}

impl Pet {
    pub fn mood(&self) -> PetMood {
        let s = &self.state;
        if s.hunger > 0.9 {
            return PetMood::Hungry;
        }
        let score = (s.happiness - s.hunger * 0.6).clamp(0.0, 1.0);
        if score > 0.8 {
            PetMood::Ecstatic
        } else if score > 0.6 {
            PetMood::Happy
        } else if score > 0.4 {
            PetMood::Content
        } else if score > 0.2 {
            PetMood::Bored
        } else {
            PetMood::Sad
        }
    }

    pub fn say(&mut self, text: &str, now: std::time::Instant) {
        self.bubble = text.to_string();
        self.bubble_until = now + std::time::Duration::from_secs(4);
    }

    pub fn bubble_active(&self, now: std::time::Instant) -> bool {
        !self.bubble.is_empty() && now < self.bubble_until
    }

    /// Advance hunger/happiness/wobble with real time.
    pub fn tick(&mut self, dt: f32, now: std::time::Instant) {
        let elapsed = self.last_tick.elapsed().as_secs_f32();
        self.last_tick = now;
        self.state.hunger = (self.state.hunger + elapsed / PET_HUNGER_SECS).clamp(0.0, 1.0);
        // Happiness drifts toward a neutral 0.5 when neglected.
        let target = 0.5 - self.state.hunger * 0.3;
        self.state.happiness += (target - self.state.happiness) * (elapsed * 0.02).min(0.1);
        self.state.happiness = self.state.happiness.clamp(0.0, 1.0);
        self.wobble += dt * 2.0;
    }

    /// Apply hunger for time the app was closed.
    pub fn offline_catchup(&mut self) {
        let delta_ms = now_ms() - self.state.last_seen_ms;
        if delta_ms > 0 {
            let secs = (delta_ms as f32 / 1000.0).min(PET_HUNGER_SECS * 2.0);
            self.state.hunger = (self.state.hunger + secs / PET_HUNGER_SECS).clamp(0.0, 1.0);
        }
        self.state.last_seen_ms = now_ms();
        self.last_tick = std::time::Instant::now();
    }

    pub fn on_calc(&mut self, now: std::time::Instant) {
        self.state.happiness = (self.state.happiness + 0.03).clamp(0.0, 1.0);
        self.state.ripeness = (self.state.ripeness + 0.004).clamp(0.0, 1.0);
        self.state.total_calcs += 1;
        self.state.last_seen_ms = now_ms();
        if self.state.total_calcs % 10 == 0 {
            self.say("we make a good team!", now);
        }
    }

    pub fn on_error(&mut self, now: std::time::Instant) {
        self.state.happiness = (self.state.happiness - 0.18).clamp(0.0, 1.0);
        self.say("why did you do that :(", now);
    }

    pub fn feed(&mut self, now: std::time::Instant) -> bool {
        if self.state.hunger < 0.05 {
            self.say("I'm full, thanks!", now);
            return false;
        }
        self.state.hunger = 0.0;
        self.state.happiness = (self.state.happiness + 0.12).clamp(0.0, 1.0);
        self.say("yum! banana for me!", now);
        true
    }

    pub fn pet_touch(&mut self, now: std::time::Instant) {
        self.state.happiness = (self.state.happiness + 0.06).clamp(0.0, 1.0);
        self.say("hehe, that tickles!", now);
    }
}

/// Draw the pet: a ripeness-tinted banana with a mood face, in `rect`.
pub fn paint_pet(painter: &egui::Painter, rect: egui::Rect, mood: PetMood, wobble: f32, ripe: f32) {
    let body_tint = lerp_color(BANANA, RIPE_BROWN, ripe * 0.7);
    let bob = (wobble * 1.3).sin() * 2.0;
    let c = egui::pos2(rect.center().x, rect.center().y + bob);
    // Body: reuse the crescent but tinted.
    let r = rect.width().min(rect.height()) * 0.40;
    // The crescent arcs all sit below `c.y`; shift the body up so the banana
    // is centered on the rect (the face is anchored at the rect center and
    // must land on the body, not float above it).
    let y_off = -r * 0.35;
    let mut pts = Vec::new();
    let steps = 20;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.15 + 0.7 * t);
        pts.push(egui::pos2(c.x - a.cos() * r, c.y + y_off + a.sin() * r * 0.62));
    }
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = std::f32::consts::PI * (0.85 - 0.7 * t);
        pts.push(egui::pos2(
            c.x - a.cos() * r * 0.92,
            c.y + y_off + a.sin() * r * 0.34 - r * 0.12,
        ));
    }
    painter.add(egui::Shape::convex_polygon(
        pts,
        body_tint,
        Stroke::new(1.5, TIP),
    ));
    // Face sits in the middle of the crescent.
    let face = egui::pos2(c.x, c.y - r * 0.05);
    let eye_dx = r * 0.22;
    let eye_r = r * 0.07;
    let sad = matches!(mood, PetMood::Sad | PetMood::Bored);
    painter.circle_filled(face + egui::vec2(-eye_dx, -r * 0.05), eye_r, TIP);
    painter.circle_filled(face + egui::vec2(eye_dx, -r * 0.05), eye_r, TIP);
    // Mouth: a short polyline curve (smile or frown).
    let mut mouth = Vec::new();
    for i in 0..=6 {
        let t = i as f32 / 6.0;
        let x = face.x - r * 0.20 + t * r * 0.40;
        let curve = (t * std::f32::consts::PI).sin() * r * 0.10;
        let y = if sad {
            face.y + r * 0.22 - curve
        } else {
            face.y + r * 0.14 + curve
        };
        mouth.push(egui::pos2(x, y));
    }
    for w in mouth.windows(2) {
        painter.line_segment([w[0], w[1]], Stroke::new(1.6, TIP));
    }
}
