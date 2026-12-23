// v14: Peely's Daily Life \u{1f319} — the pet is not a sprite, he's a banana
// with a schedule. Peely sleeps at night (local hour < 7 or >= 22), wakes up
// dreaming, and keeps a dream journal seeded by the day and your calc stats.
// Care for him every day (feed + boop) and the streak pays coin bonuses.
use serde::{Deserialize, Serialize};

/// Peely is awake from this local hour (inclusive) until WAKE_END (exclusive).
pub const WAKE_START: u32 = 7;
pub const WAKE_END: u32 = 22;

/// How many dreams the journal keeps.
pub const DREAM_MAX: usize = 7;

/// Is Peely awake at the given local hour? Pure, so tests can inject any hour.
pub fn is_awake(hour: u32) -> bool {
    hour >= WAKE_START && hour < WAKE_END
}

/// A single journal entry.
#[derive(Clone, Serialize, Deserialize)]
pub struct Dream {
    /// Day number (crate::daily::day_number) the dream belongs to.
    pub day: i64,
    pub text: String,
}

/// Dream journal: newest last, capped at DREAM_MAX.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Journal {
    pub dreams: Vec<Dream>,
}

impl Journal {
    /// Record a dream for `day`, deduping (one dream per day) and capping.
    pub fn record(&mut self, day: i64, text: String) {
        self.dreams.retain(|d| d.day != day);
        self.dreams.push(Dream { day, text });
        if self.dreams.len() > DREAM_MAX {
            let drop = self.dreams.len() - DREAM_MAX;
            self.dreams.drain(0..drop);
        }
    }
}

/// Deterministically pick a dream for the day from the templates.
/// `seed` mixes the day number with a couple of live stats so dreams feel
/// personal but stay reproducible for tests.
pub fn dream_for_day(day: i64, seed: u64, templates: &[&str]) -> String {
    if templates.is_empty() {
        return "Peely dreams nothing. A rare, quiet banana.".into();
    }
    let mut h = seed ^ (day as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    // splitmix64 finalizer for a good avalanche.
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    let idx = (h % templates.len() as u64) as usize;
    templates[idx].to_string()
}

/// The dream template pool. `{n}`-free plain text; stat flavor comes from the
/// seed mixing. (Kept as &'static str so it costs nothing.)
pub const DREAMS: &[&str] = &[
    "I dreamed I was a number and you divided me by zero...",
    "I dreamed the bananas rained upward.",
    "I dreamed I was a skyscraper in your tycoon empire.",
    "I dreamed a monkey stole my peel and then apologized.",
    "I dreamed I hit a x50 streak and woke up hungry.",
    "I dreamed the Bourse crashed and I bought the dip with teeth.",
    "I dreamed I was a tower and the monkeys politely walked around.",
    "I dreamed I played a rhythm solo for an audience of buttercups.",
    "I dreamed the pond froze over with banana smoothies.",
    "I dreamed I was exhibited in the museum. The plaque said 'Delicious'.",
    "I dreamed I was 2048 tiles tall and couldn't fit through the door.",
    "I dreamed the weather forecast was all bananas, no degrees.",
];

/// Care state: daily feed+boop streak with coin rewards.
#[derive(Clone, Serialize, Deserialize)]
pub struct Care {
    /// Current streak length (days of full care).
    pub streak: u32,
    /// Best streak ever.
    pub best: u32,
    /// Day number the streak was last extended on (0 = never).
    pub last_day: i64,
    /// Day number the fed/boop flags belong to (0 = never).
    #[serde(default)]
    pub flag_day: i64,
    /// Today: fed?
    pub fed_today: bool,
    /// Today: booped?
    pub booped_today: bool,
}

impl Default for Care {
    fn default() -> Self {
        Self { streak: 0, best: 0, last_day: 0, flag_day: 0, fed_today: false, booped_today: false }
    }
}

/// Coin bonus for completing a care streak. Day 1 pays CARE_BASE; each extra
/// day adds CARE_STEP, capped so the wallet can't explode.
pub const CARE_BASE: i64 = 25;
pub const CARE_STEP: i64 = 10;
pub const CARE_CAP: i64 = 100;

pub fn care_bonus(streak: u32) -> i64 {
    if streak == 0 {
        return 0;
    }
    (CARE_BASE + CARE_STEP * (streak.saturating_sub(1) as i64)).min(CARE_CAP)
}

impl Care {
    /// Rollover to `today`: if a day was skipped without full care, reset the
    /// streak. Then clear today's flags for the new day.
    pub fn rollover(&mut self, today: i64) {
        if self.last_day != 0 && today > self.last_day + 1 {
            // Missed at least one day: streak dies.
            self.streak = 0;
        }
        if self.flag_day != today {
            // New day: clear yesterday's care flags.
            self.fed_today = false;
            self.booped_today = false;
            self.flag_day = today;
        }
    }

    /// Record care action `fed` or `booped` for `today`. Returns the coin
    /// bonus earned (0 unless this completed a full-care day), and whether the
    /// streak extended.
    pub fn care_event(&mut self, today: i64, fed: bool, booped: bool) -> (i64, bool) {
        self.rollover(today);
        if fed {
            self.fed_today = true;
        }
        if booped {
            self.booped_today = true;
        }
        if !(self.fed_today && self.booped_today) {
            return (0, false);
        }
        // Full care achieved today.
        if self.last_day == today {
            // Already counted today; no double payout.
            return (0, false);
        }
        self.streak += 1;
        self.best = self.best.max(self.streak);
        self.last_day = today;
        (care_bonus(self.streak), true)
    }
}

/// Everything persisted for Peely's daily life.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PeelyLife {
    pub journal: Journal,
    pub care: Care,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_window() {
        assert!(!is_awake(0));
        assert!(!is_awake(6));
        assert!(is_awake(7));
        assert!(is_awake(13));
        assert!(is_awake(21));
        assert!(!is_awake(22));
        assert!(!is_awake(23));
    }

    #[test]
    fn dream_determinism() {
        let d1 = dream_for_day(42, 12345, DREAMS);
        let d2 = dream_for_day(42, 12345, DREAMS);
        assert_eq!(d1, d2);
        // Different day, same seed: likely different dream (not guaranteed
        // but with 12 templates the collision chance is tiny; assert the
        // mapping is stable instead of differing).
        let d3 = dream_for_day(43, 12345, DREAMS);
        assert_eq!(d3, dream_for_day(43, 12345, DREAMS));
    }

    #[test]
    fn journal_caps_and_dedups() {
        let mut j = Journal::default();
        for day in 0..20 {
            j.record(day, format!("dream {}", day));
        }
        assert_eq!(j.dreams.len(), DREAM_MAX);
        assert_eq!(j.dreams[0].day, 20 - DREAM_MAX as i64);
        // Re-recording a day replaces it.
        j.record(19, "replaced".into());
        assert_eq!(j.dreams.len(), DREAM_MAX);
        assert_eq!(j.dreams.last().unwrap().text, "replaced");
    }

    #[test]
    fn streak_extends_and_caps() {
        let mut c = Care::default();
        assert_eq!(care_bonus(0), 0);
        assert_eq!(care_bonus(1), 25);
        assert_eq!(care_bonus(2), 35);
        assert_eq!(care_bonus(20), CARE_CAP);

        let (b1, ext) = c.care_event(100, true, true);
        assert_eq!(b1, 25);
        assert!(ext);
        assert_eq!(c.streak, 1);
        // Same day again: no double payout.
        let (b2, _) = c.care_event(100, true, true);
        assert_eq!(b2, 0);
        // Next day.
        let (b3, _) = c.care_event(101, true, true);
        assert_eq!(b3, 35);
        assert_eq!(c.streak, 2);
    }

    #[test]
    fn half_care_does_not_extend() {
        let mut c = Care::default();
        let (b, ext) = c.care_event(100, true, false);
        assert_eq!(b, 0);
        assert!(!ext);
        assert_eq!(c.streak, 0);
        // Boop later the same day completes it.
        let (b2, ext2) = c.care_event(100, false, true);
        assert!(ext2);
        assert_eq!(c.streak, 1);
    }

    #[test]
    fn missed_day_resets_streak() {
        let mut c = Care::default();
        c.care_event(100, true, true);
        c.care_event(101, true, true);
        assert_eq!(c.streak, 2);
        // Skip two days.
        c.rollover(103);
        assert_eq!(c.streak, 0);
        assert_eq!(c.best, 2);
        // Starting fresh works again.
        let (b, _) = c.care_event(103, true, true);
        assert_eq!(b, CARE_BASE);
        assert_eq!(c.streak, 1);
    }
}
