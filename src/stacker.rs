// v18: Banana Stack — a timing/stacking mini-game in the hub.
// A banana slides side to side over a growing tower; drop it and it lands on
// the layer below. Land it clean and the tower grows; clip the edge and the
// overhang gets cut off; miss entirely and the run ends. Pure logic only —
// rendering, sound, and coin awards live in the wiring layer (v18hub).
// No audio, no file I/O, deterministic (no RNG at all).

use serde::{Deserialize, Serialize};

/// Visual width of the base layer, in px within the hub tab's play area.
pub const BASE_WIDTH: f32 = 130.0;
/// Height of one stacked layer, in px.
pub const LAYER_H: f32 = 20.0;
/// Width of the horizontal play area, in px.
pub const PLAY_W: f32 = 300.0;
/// Alignment tolerance (px) that counts a drop as PERFECT.
pub const PERFECT_EPS: f32 = 5.0;
/// Starting slide speed, px/sec.
pub const BASE_SPEED: f32 = 130.0;
/// Extra speed added per stacked layer.
pub const SPEED_STEP: f32 = 7.0;
/// Speed cap, px/sec.
pub const MAX_SPEED: f32 = 340.0;
/// Coins awarded each time a run sets a new best.
pub const NEW_BEST_COINS: i64 = 6;
/// Perfect streak (within one run) that earns a toast.
pub const STREAK_TOAST_AT: u32 = 3;

/// One stacked banana layer: horizontal center + width.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub center: f32,
    pub width: f32,
}

/// What a drop did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropResult {
    /// Landed within PERFECT_EPS of the layer below — snapped, no cut.
    Perfect,
    /// Landed with an overhang that got cut off.
    Stacked,
    /// No overlap at all — the banana is gone and the run is over.
    Missed,
}

/// The Banana Stack game state.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stacker {
    /// True while a run is live (a banana is sliding, waiting to be dropped).
    pub active: bool,
    /// Demo/capture freeze: when true, step() is a no-op so the pose holds.
    pub frozen: bool,
    /// Stacked layers, bottom first. Index 0 is the base.
    pub layers: Vec<Layer>,
    /// Current center of the sliding banana.
    pub active_x: f32,
    /// Width of the sliding banana.
    pub active_w: f32,
    /// Slide direction (+1 right, -1 left).
    pub dir: f32,
    /// Current slide speed, px/sec.
    pub speed: f32,
    /// Layers stacked this run (== layers.len() - 1).
    pub score: u32,
    /// Consecutive perfect drops this run.
    pub perfect_streak: u32,
    /// Best score ever. Persisted with the rest of the state.
    pub best: u32,
    /// True after a miss, until the next reset().
    pub over: bool,
    /// Which side the next banana spawns on (alternates each spawn).
    spawn_left: bool,
}

impl Default for Stacker {
    fn default() -> Self {
        // NOTE: starts idle. A run only begins via reset() (the Play button) —
        // never at app startup.
        Self {
            active: false,
            frozen: false,
            layers: Vec::new(),
            active_x: PLAY_W / 2.0,
            active_w: BASE_WIDTH,
            dir: 1.0,
            speed: BASE_SPEED,
            score: 0,
            perfect_streak: 0,
            best: 0,
            over: false,
            spawn_left: true,
        }
    }
}

impl Stacker {
    /// Start a fresh run. Keeps `best` (it is the all-time record).
    pub fn reset(&mut self) {
        self.layers = vec![Layer {
            center: PLAY_W / 2.0,
            width: BASE_WIDTH,
        }];
        self.score = 0;
        self.perfect_streak = 0;
        self.over = false;
        self.spawn_left = true;
        self.spawn_active();
        self.active = true;
        self.frozen = false;
    }

    /// Quit the run (back to the hub). The run is lost; best is kept.
    pub fn quit(&mut self) {
        self.active = false;
        self.over = true;
    }

    /// Place the next sliding banana at an edge, moving inward. Speed scales
    /// with the current height so tall towers get twitchier.
    fn spawn_active(&mut self) {
        let top = self.layers.last().copied().unwrap_or(Layer {
            center: PLAY_W / 2.0,
            width: BASE_WIDTH,
        });
        self.active_w = top.width;
        self.speed = (BASE_SPEED + self.score as f32 * SPEED_STEP).min(MAX_SPEED);
        let half = self.active_w / 2.0;
        if self.spawn_left {
            self.active_x = half;
            self.dir = 1.0;
        } else {
            self.active_x = PLAY_W - half;
            self.dir = -1.0;
        }
        self.spawn_left = !self.spawn_left;
    }

    /// Slide the active banana. Call every frame with dt; bounces at the
    /// play-area edges. A no-op while idle, frozen, or after a miss.
    pub fn step(&mut self, dt: f32) {
        if !self.active || self.frozen || self.over {
            return;
        }
        self.active_x += self.dir * self.speed * dt;
        let half = self.active_w / 2.0;
        if self.active_x < half {
            self.active_x = half;
            self.dir = 1.0;
        } else if self.active_x > PLAY_W - half {
            self.active_x = PLAY_W - half;
            self.dir = -1.0;
        }
    }

    /// Drop the active banana onto the tower. Returns what happened. Only
    /// meaningful while a run is live; otherwise it is a no-op Missed.
    pub fn drop(&mut self) -> DropResult {
        if !self.active || self.over {
            return DropResult::Missed;
        }
        let top = self.layers.last().copied().unwrap();
        let a_left = self.active_x - self.active_w / 2.0;
        let a_right = self.active_x + self.active_w / 2.0;
        let t_left = top.center - top.width / 2.0;
        let t_right = top.center + top.width / 2.0;
        let ov_left = a_left.max(t_left);
        let ov_right = a_right.min(t_right);
        let ov_w = ov_right - ov_left;
        if ov_w <= 0.0 {
            // Total miss: the banana tumbles into the abyss. Run over.
            self.over = true;
            self.active = false;
            return DropResult::Missed;
        }
        let perfect = (self.active_x - top.center).abs() <= PERFECT_EPS
            && (self.active_w - top.width).abs() < 0.5;
        let new_layer = if perfect {
            self.perfect_streak += 1;
            // Snap to the layer below: precision is never punished.
            Layer {
                center: top.center,
                width: top.width,
            }
        } else {
            self.perfect_streak = 0;
            Layer {
                center: (ov_left + ov_right) / 2.0,
                width: ov_w,
            }
        };
        self.layers.push(new_layer);
        self.score += 1;
        if self.score > self.best {
            self.best = self.score;
        }
        self.spawn_active();
        if perfect {
            DropResult::Perfect
        } else {
            DropResult::Stacked
        }
    }

    /// The top stacked layer (or a neutral base if the tower is empty).
    pub fn top(&self) -> Layer {
        self.layers.last().copied().unwrap_or(Layer {
            center: PLAY_W / 2.0,
            width: BASE_WIDTH,
        })
    }

    /// True when the current run just set a new all-time best.
    pub fn is_new_best(&self) -> bool {
        self.score > 0 && self.score as u32 == self.best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_idle() {
        let s = Stacker::default();
        assert!(!s.active);
        assert!(s.layers.is_empty());
        assert!(!s.over);
        assert_eq!(s.score, 0);
    }

    #[test]
    fn reset_starts_a_live_run_with_a_base() {
        let mut s = Stacker::default();
        s.reset();
        assert!(s.active);
        assert!(!s.over);
        assert_eq!(s.layers.len(), 1); // just the base
        assert_eq!(s.score, 0);
        // The base is centered and full width.
        let base = s.top();
        assert_eq!(base.center, PLAY_W / 2.0);
        assert_eq!(base.width, BASE_WIDTH);
    }

    #[test]
    fn reset_keeps_best() {
        let mut s = Stacker::default();
        s.best = 12;
        s.reset();
        assert_eq!(s.best, 12);
    }

    #[test]
    fn step_slides_and_bounces_at_edges() {
        let mut s = Stacker::default();
        s.reset();
        // First spawn is from the left, moving right.
        let x0 = s.active_x;
        s.step(0.5);
        assert!(s.active_x > x0, "should slide right");
        // Run far past the right edge; it must clamp and reverse.
        for _ in 0..200 {
            s.step(0.05);
        }
        let half = s.active_w / 2.0;
        assert!(s.active_x <= PLAY_W - half + 0.001);
        assert_eq!(s.dir, -1.0, "should be moving left after the bounce");
    }

    #[test]
    fn step_is_noop_when_frozen_or_idle() {
        let mut s = Stacker::default();
        // Idle: nothing moves.
        let x0 = s.active_x;
        s.step(1.0);
        assert_eq!(s.active_x, x0);
        // Frozen: nothing moves.
        s.reset();
        s.frozen = true;
        let x1 = s.active_x;
        s.step(1.0);
        assert_eq!(s.active_x, x1);
    }

    #[test]
    fn perfect_drop_snaps_and_scores() {
        let mut s = Stacker::default();
        s.reset();
        // Force a perfectly aligned active banana over the base.
        s.active_x = s.top().center;
        let res = s.drop();
        assert_eq!(res, DropResult::Perfect);
        assert_eq!(s.score, 1);
        assert_eq!(s.perfect_streak, 1);
        assert_eq!(s.layers.len(), 2);
        // The new layer matches the base exactly (no cut).
        assert_eq!(s.top(), s.layers[0]);
    }

    #[test]
    fn clipped_drop_shrinks_the_layer() {
        let mut s = Stacker::default();
        s.reset();
        // Offset the active banana so it overlaps only part of the base.
        let base = s.top();
        s.active_x = base.center + base.width / 2.0; // half hanging off
        let res = s.drop();
        assert_eq!(res, DropResult::Stacked);
        assert_eq!(s.score, 1);
        assert_eq!(s.perfect_streak, 0);
        // Overlap width is half the base; the new layer is narrower.
        let top = s.top();
        assert!(top.width < base.width);
        assert!(top.width > 0.0);
    }

    #[test]
    fn total_miss_ends_the_run() {
        let mut s = Stacker::default();
        s.reset();
        // A wide centered base can't be fully missed on drop one (the sliding
        // banana always overlaps it), so craft a real miss: a thin top layer
        // far to the left, and the same-width banana parked far to the right.
        s.layers = vec![
            Layer { center: PLAY_W / 2.0, width: BASE_WIDTH },
            Layer { center: 10.0, width: 10.0 },
        ];
        s.score = 1;
        s.active_w = 10.0;
        s.active_x = 250.0;
        let res = s.drop();
        assert_eq!(res, DropResult::Missed);
        assert!(s.over);
        assert!(!s.active);
        // A miss never adds to the score.
        assert_eq!(s.score, 1);
    }

    #[test]
    fn drop_is_noop_after_game_over() {
        let mut s = Stacker::default();
        s.reset();
        s.over = true;
        let res = s.drop();
        assert_eq!(res, DropResult::Missed);
        assert_eq!(s.layers.len(), 1);
    }

    #[test]
    fn best_tracks_the_highest_score() {
        let mut s = Stacker::default();
        s.reset();
        // Stack a few perfect drops to raise the score and the best.
        for _ in 0..5 {
            s.active_x = s.top().center;
            s.drop();
        }
        assert_eq!(s.score, 5);
        assert_eq!(s.best, 5);
        assert!(s.is_new_best());
        // A lower second run does not lower the best.
        s.reset();
        s.active_x = s.top().center;
        s.drop();
        assert_eq!(s.score, 1);
        assert_eq!(s.best, 5);
        assert!(!s.is_new_best());
    }

    #[test]
    fn speed_scales_with_height_and_is_capped() {
        let mut s = Stacker::default();
        s.reset();
        assert_eq!(s.speed, BASE_SPEED);
        // Climb high enough to hit the cap.
        for _ in 0..200 {
            s.active_x = s.top().center;
            s.drop();
        }
        assert_eq!(s.speed, MAX_SPEED);
    }

    #[test]
    fn spawn_alternates_sides() {
        let mut s = Stacker::default();
        s.reset();
        let first = s.active_x;
        s.active_x = s.top().center;
        s.drop();
        let second = s.active_x;
        assert_ne!(first, second, "second spawn should be on the other side");
    }

    #[test]
    fn perfect_streak_counts_consecutive_only() {
        let mut s = Stacker::default();
        s.reset();
        s.active_x = s.top().center;
        s.drop();
        assert_eq!(s.perfect_streak, 1);
        // A clipped drop resets the streak.
        let base = s.top();
        s.active_x = base.center + base.width / 4.0;
        s.drop();
        assert_eq!(s.perfect_streak, 0);
    }

    #[test]
    fn quit_marks_over_and_deactivates() {
        let mut s = Stacker::default();
        s.reset();
        s.quit();
        assert!(!s.active);
        assert!(s.over);
    }

    #[test]
    fn state_serde_roundtrip() {
        let mut s = Stacker::default();
        s.reset();
        s.active_x = s.top().center;
        s.drop();
        s.best = 9;
        let json = serde_json::to_string(&s).unwrap();
        let back: Stacker = serde_json::from_str(&json).unwrap();
        assert_eq!(back.layers.len(), s.layers.len());
        assert_eq!(back.score, s.score);
        assert_eq!(back.best, 9);
        assert_eq!(back.active, s.active);
    }

    #[test]
    fn old_save_without_stacker_field_defaults() {
        #[derive(Deserialize)]
        struct Wrapper {
            #[serde(default)]
            stack: Stacker,
        }
        let w: Wrapper = serde_json::from_str("{}").unwrap();
        assert!(!w.stack.active);
        assert_eq!(w.stack.best, 0);
    }
}
