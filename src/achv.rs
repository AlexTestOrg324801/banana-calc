// Achievement system: running stats, fixed predicates, toast queue.
use serde::{Deserialize, Serialize};

// ===================== Achievements =====================

/// Running counters the achievement predicates read.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub calcs: u64,
    pub max_streak: u32,
    pub div_zero: u64,
    pub peels: u64,
    pub banana_izes: u64,
    pub rains: u64,
    pub confetti: u64,
    pub feeds: u64,
    pub pets: u64,
    pub max_result: f64,
    pub million: u64,
    pub negative: u64,
    pub voice_on: u64,
    pub pile_max: usize,
    /// v5: konami secret codes found.
    pub secrets: u32,
    /// v7: ninja-mode banana slices.
    pub ninja_slices: u64,
    /// v7: UFOs zapped out of the sky.
    pub ufo_zaps: u32,
    /// v7: volcano eruptions caused.
    pub volcano_erupts: u32,
    /// v7: mini-calc puzzles solved.
    pub micro_solves: u32,
    /// v7: best single-trade profit on BANANA futures.
    pub market_best: f64,
    /// v7: minutes of lo-fi banana radio listened to.
    pub radio_minutes: u64,
}

impl Default for Stats {
    fn default() -> Self {
        Self {
            calcs: 0,
            max_streak: 0,
            div_zero: 0,
            peels: 0,
            banana_izes: 0,
            rains: 0,
            confetti: 0,
            feeds: 0,
            pets: 0,
            max_result: 0.0,
            million: 0,
            negative: 0,
            voice_on: 0,
            pile_max: 0,
            secrets: 0,
            ninja_slices: 0,
            ufo_zaps: 0,
            volcano_erupts: 0,
            micro_solves: 0,
            market_best: 0.0,
            radio_minutes: 0,
        }
    }
}

pub struct Achievement {
    pub title: &'static str,
    pub desc: &'static str,
    pub pred: fn(&Stats) -> bool,
}

pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement { title: "Hello, Banana", desc: "Do your first calculation", pred: |s| s.calcs >= 1 },
    Achievement { title: "Divide by Zero Enjoyer", desc: "Hit divide-by-zero once", pred: |s| s.div_zero >= 1 },
    Achievement { title: "Zero Tolerance", desc: "Hit divide-by-zero 5 times", pred: |s| s.div_zero >= 5 },
    Achievement { title: "Streak Starter", desc: "Reach a x5 streak", pred: |s| s.max_streak >= 5 },
    Achievement { title: "Streak Master", desc: "Reach a x10 streak", pred: |s| s.max_streak >= 10 },
    Achievement { title: "Banana Legend", desc: "Reach a x50 streak", pred: |s| s.max_streak >= 50 },
    Achievement { title: "First Peel", desc: "Use peel mode once", pred: |s| s.peels >= 1 },
    Achievement { title: "Peel Addict", desc: "Use peel mode 10 times", pred: |s| s.peels >= 10 },
    Achievement { title: "Going Bananas", desc: "Banana-ize a number", pred: |s| s.banana_izes >= 1 },
    Achievement { title: "Banana Accountant", desc: "Banana-ize 25 numbers", pred: |s| s.banana_izes >= 25 },
    Achievement { title: "Rain Maker", desc: "Trigger banana rain", pred: |s| s.rains >= 1 },
    Achievement { title: "Storm Chaser", desc: "Trigger rain 10 times", pred: |s| s.rains >= 10 },
    Achievement { title: "Confetti Connoisseur", desc: "Hit a streak milestone", pred: |s| s.confetti >= 1 },
    Achievement { title: "Big Spender", desc: "Get a result of 1,000+", pred: |s| s.max_result >= 1000.0 },
    Achievement { title: "Banana Millionaire", desc: "Get a result of 1,000,000+", pred: |s| s.million >= 1 },
    Achievement { title: "Negative Vibes", desc: "Produce a negative result", pred: |s| s.negative >= 1 },
    Achievement { title: "Pet Parent", desc: "Feed your banana pet", pred: |s| s.feeds >= 1 },
    Achievement { title: "Best Friends", desc: "Pet your banana 25 times", pred: |s| s.pets >= 25 },
    Achievement { title: "Hoarder", desc: "Pile up 20 bananas", pred: |s| s.pile_max >= 20 },
    Achievement { title: "Voice of the Banana", desc: "Turn on voice mode", pred: |s| s.voice_on >= 1 },
    Achievement { title: "Code Breaker", desc: "Find a secret konami code", pred: |s| s.secrets >= 1 },
    Achievement { title: "Secret Society", desc: "Find all 4 secret codes", pred: |s| s.secrets >= 4 },
    // --- v7 ---
    Achievement { title: "Peel Zilla", desc: "Slice 10 bananas in ninja mode", pred: |s| s.ninja_slices >= 10 },
    Achievement { title: "Volcano Enthusiast", desc: "Cause a 10-equals eruption", pred: |s| s.volcano_erupts >= 1 },
    Achievement { title: "Wall Street Peely", desc: "Profit 100+ on one BANANA trade", pred: |s| s.market_best >= 100.0 },
    Achievement { title: "UFO Defender", desc: "Zap a banana-snatching UFO", pred: |s| s.ufo_zaps >= 1 },
    Achievement { title: "Calc-ception", desc: "Solve the mini calculator's puzzle", pred: |s| s.micro_solves >= 1 },
    Achievement { title: "Study Buddy", desc: "Listen to 5 minutes of lo-fi radio", pred: |s| s.radio_minutes >= 5 },
];

pub struct Toast {
    pub title: &'static str,
    pub desc: &'static str,
    /// v5: emoji prefix (defaults to the trophy for achievements).
    pub icon: &'static str,
    pub start: std::time::Instant,
}

pub const TOAST_SECS: f32 = 4.0;

pub struct Achievements {
    pub unlocked: Vec<bool>,
    pub toasts: Vec<Toast>,
}

impl Default for Achievements {
    fn default() -> Self {
        Self {
            unlocked: vec![false; ACHIEVEMENTS.len()],
            toasts: Vec::new(),
        }
    }
}

impl Achievements {
    /// Unlock every achievement whose predicate now holds; queue toasts.
    pub fn check(&mut self, stats: &Stats, now: std::time::Instant) -> usize {
        let mut newly = 0;
        for (i, a) in ACHIEVEMENTS.iter().enumerate() {
            if !self.unlocked[i] && (a.pred)(stats) {
                self.unlocked[i] = true;
                newly += 1;
                self.toasts.push(Toast {
                    title: a.title,
                    desc: a.desc,
                    icon: "\u{1f3c6}",
                    start: now,
                });
            }
        }
        newly
    }

    pub fn unlocked_count(&self) -> usize {
        self.unlocked.iter().filter(|u| **u).count()
    }

    pub fn prune_toasts(&mut self, now: std::time::Instant) {
        self.toasts.retain(|t| now.saturating_duration_since(t.start).as_secs_f32() < TOAST_SECS);
    }
}
