// v10: Peely Evolution — the desktop pet grows through life stages based on
// how you treat it: boops, daily puzzles, and shop feedings all earn XP.
// Pure logic here; the pet window renders the stage (size/hat/glow).
use serde::{Deserialize, Serialize};

/// XP needed to REACH each stage. Stage 0 (Sprout) is free.
pub const STAGE_XP: [u64; 4] = [0, 50, 150, 400];

pub const STAGE_NAMES: [&str; 4] = ["Sprout", "Kid", "Prime", "Wise Peely"];
/// Hat emoji per stage ("" = no hat). Rendered above Peely's head.
pub const STAGE_HATS: [&str; 4] = ["", "\u{1f3a9}", "\u{1f576}\u{fe0f}", "\u{1f451}"];
/// Body scale per stage, applied to the pet window drawing.
pub const STAGE_SCALE: [f32; 4] = [0.85, 1.0, 1.15, 1.3];

pub const XP_BOOP: u64 = 2;
pub const XP_PUZZLE: u64 = 10;
pub const XP_FEEDING: u64 = 5;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Evolution {
    pub xp: u64,
    pub boops: u32,
    pub puzzles_solved: u32,
    pub feedings: u32,
}

impl Evolution {
    pub fn stage(&self) -> usize {
        stage_of(self.xp)
    }

    pub fn stage_name(&self) -> &'static str {
        STAGE_NAMES[self.stage()]
    }

    pub fn stage_hat(&self) -> &'static str {
        STAGE_HATS[self.stage()]
    }

    pub fn stage_scale(&self) -> f32 {
        STAGE_SCALE[self.stage()]
    }

    /// XP still needed for the next stage (0 at max stage).
    pub fn to_next(&self) -> u64 {
        let s = self.stage();
        if s >= 3 {
            0
        } else {
            STAGE_XP[s + 1].saturating_sub(self.xp)
        }
    }

    /// Progress through the current stage, 0.0..=1.0, for the progress bar.
    pub fn progress(&self) -> f32 {
        let s = self.stage();
        if s >= 3 {
            return 1.0;
        }
        let lo = STAGE_XP[s] as f32;
        let hi = STAGE_XP[s + 1] as f32;
        ((self.xp as f32 - lo) / (hi - lo)).clamp(0.0, 1.0)
    }

    pub fn award_boop(&mut self) {
        self.xp += XP_BOOP;
        self.boops += 1;
    }

    pub fn award_puzzle(&mut self) {
        self.xp += XP_PUZZLE;
        self.puzzles_solved += 1;
    }

    pub fn award_feeding(&mut self) {
        self.xp += XP_FEEDING;
        self.feedings += 1;
    }

    /// v11: arbitrary XP (shop snacks). Counted toward neither counter.
    pub fn award_xp(&mut self, n: u64) {
        self.xp += n;
    }

    /// True if the last award crossed a stage boundary (for the evolve toast).
    pub fn stage_after(&self, before: usize) -> bool {
        self.stage() > before
    }
}

pub fn stage_of(xp: u64) -> usize {
    let mut s = 0;
    for i in 0..STAGE_XP.len() {
        if xp >= STAGE_XP[i] {
            s = i;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_boundaries() {
        assert_eq!(stage_of(0), 0);
        assert_eq!(stage_of(49), 0);
        assert_eq!(stage_of(50), 1);
        assert_eq!(stage_of(149), 1);
        assert_eq!(stage_of(150), 2);
        assert_eq!(stage_of(399), 2);
        assert_eq!(stage_of(400), 3);
        assert_eq!(stage_of(99999), 3);
    }

    #[test]
    fn awards_accumulate() {
        let mut e = Evolution::default();
        e.award_boop();
        e.award_boop();
        e.award_puzzle();
        e.award_feeding();
        assert_eq!(e.xp, XP_BOOP * 2 + XP_PUZZLE + XP_FEEDING);
        assert_eq!(e.boops, 2);
        assert_eq!(e.puzzles_solved, 1);
        assert_eq!(e.feedings, 1);
    }

    #[test]
    fn progress_and_to_next() {
        let mut e = Evolution::default();
        assert!((e.progress() - 0.0).abs() < 1e-6);
        assert_eq!(e.to_next(), 50);
        e.xp = 25;
        assert!((e.progress() - 0.5).abs() < 1e-6);
        e.xp = 500;
        assert_eq!(e.stage(), 3);
        assert_eq!(e.to_next(), 0);
        assert!((e.progress() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn evolve_detection() {
        let mut e = Evolution::default();
        let before = e.stage();
        e.xp = 50; // cross into Kid
        assert!(e.stage_after(before));
        let before2 = e.stage();
        e.xp = 51;
        assert!(!e.stage_after(before2));
    }

    #[test]
    fn names_and_hats_match_stages() {
        let e = Evolution { xp: 400, ..Default::default() };
        assert_eq!(e.stage_name(), "Wise Peely");
        assert_eq!(e.stage_hat(), "\u{1f451}");
        assert!((e.stage_scale() - 1.3).abs() < 1e-6);
    }

    #[test]
    fn award_xp_adds_without_counters() {
        let mut e = Evolution::default();
        let before_stage = e.stage();
        e.award_xp(30);
        assert_eq!(e.xp, 30);
        assert_eq!(e.boops, 0);
        assert_eq!(e.puzzles_solved, 0);
        assert_eq!(e.feedings, 0);
        assert_eq!(e.stage(), before_stage); // 30 < 50, still Sprout
    }
}
