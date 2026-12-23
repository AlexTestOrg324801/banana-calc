// v10: Weekly League — daily-puzzle streaks feed a weekly ladder. Points
// bank during the week; at week's end you're promoted or relegated. Rivals
// are deterministic banana personalities seeded from the week number, so
// everyone faces the same field.
use serde::{Deserialize, Serialize};

pub const TIERS: [&str; 5] = [
    "Bronze Peel",
    "Silver Peel",
    "Gold Peel",
    "Platinum Peel",
    "MEGA BANANA",
];

/// Points needed to promote OUT of tier t (t = 0..3). Missing tier 4.
pub const PROMOTE_AT: [u32; 4] = [20, 40, 60, 80];
/// Below this many points at week's end, you drop a tier (if any).
pub const RELEGATE_BELOW: u32 = 10;

pub const RIVALS: [&str; 5] = [
    "Sir Peels-a-Lot",
    "Banana Zamba",
    "Lord Slippy",
    "Miss Monke",
    "The Big Peel",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct League {
    /// Week number of the current scoring week (-1 = never played).
    pub week: i64,
    /// Current tier 0..=4.
    pub tier: u8,
    /// Points scored in the current week.
    pub points: u32,
    /// Final tiers of past weeks, (week, tier), newest last. Capped at 8.
    pub history: Vec<(i64, u8)>,
    /// Set when a rollover just promoted/demoted you (UI toast, cleared after).
    pub last_change: i8, // +1 promoted, -1 relegated, 0 none
}

impl Default for League {
    fn default() -> Self {
        Self {
            week: -1,
            tier: 0,
            points: 0,
            history: Vec::new(),
            last_change: 0,
        }
    }
}

/// ISO-ish week number from a day number (daily::day_number).
pub fn week_of(day: i64) -> i64 {
    day.div_euclid(7)
}

impl League {
    /// Roll the league onto `day`. Idempotent within a week. On a new week:
    /// finalize the old week (promote/relegate), reset points, start fresh.
    pub fn rollover(&mut self, day: i64) {
        let w = week_of(day);
        if self.week == w {
            return;
        }
        self.last_change = 0;
        if self.week >= 0 {
            // Finalize the previous week.
            if self.points >= PROMOTE_AT[(self.tier as usize).min(3)] && self.tier < 4 {
                self.tier += 1;
                self.last_change = 1;
            } else if self.points < RELEGATE_BELOW && self.tier > 0 {
                self.tier -= 1;
                self.last_change = -1;
            }
            self.history.push((self.week, self.tier));
            if self.history.len() > 8 {
                self.history.drain(0..self.history.len() - 8);
            }
        }
        self.week = w;
        self.points = 0;
    }

    /// A daily puzzle was solved: 10 base points + up to 5 streak bonus.
    pub fn award_solve(&mut self, streak: u32) {
        self.points += 10 + streak.min(5);
    }

    /// Where the player stands this week among the rivals. Returns a sorted
    /// list of (name, points) with the player labeled "You".
    pub fn standings(&self) -> Vec<(String, u32)> {
        let mut rows: Vec<(String, u32)> = RIVALS
            .iter()
            .enumerate()
            .map(|(i, name)| (name.to_string(), rival_score(self.week.max(0), i as u64)))
            .collect();
        rows.push(("You".to_string(), self.points));
        rows.sort_by(|a, b| b.1.cmp(&a.1));
        rows
    }

    /// The player's rank (1-based) in this week's standings.
    pub fn rank(&self) -> usize {
        self.standings()
            .iter()
            .position(|(n, _)| n == "You")
            .unwrap_or(1)
            + 1
    }
}

/// Deterministic rival score for (week, rival). xorshift-hash, no allocs.
pub fn rival_score(week: i64, rival: u64) -> u32 {
    let mut x = (week as u64)
        .wrapping_mul(0x9e3779b97f4a7c15)
        ^ rival.wrapping_mul(0x517cc1b727220a95);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    (x % 90) as u32
}

pub fn tier_name(t: u8) -> &'static str {
    TIERS[(t as usize).min(4)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn week_boundaries() {
        assert_eq!(week_of(0), 0);
        assert_eq!(week_of(6), 0);
        assert_eq!(week_of(7), 1);
        assert_eq!(week_of(13), 1);
        assert_eq!(week_of(14), 2);
    }

    #[test]
    fn first_rollover_starts_fresh() {
        let mut l = League::default();
        l.rollover(100);
        assert_eq!(l.week, week_of(100));
        assert_eq!(l.points, 0);
        assert_eq!(l.tier, 0);
        assert_eq!(l.last_change, 0);
    }

    #[test]
    fn rollover_idempotent_within_week() {
        let mut l = League::default();
        l.rollover(100);
        l.award_solve(3);
        l.rollover(101); // same week
        assert_eq!(l.points, 13);
    }

    #[test]
    fn promotion_at_week_end() {
        let mut l = League::default();
        l.rollover(100);
        l.points = 25; // >= 20: promote out of Bronze
        l.rollover(107);
        assert_eq!(l.tier, 1);
        assert_eq!(l.last_change, 1);
        assert_eq!(l.points, 0);
        assert_eq!(l.history.len(), 1);
    }

    #[test]
    fn no_promotion_below_threshold() {
        let mut l = League::default();
        l.rollover(100);
        l.points = 15; // >= 10 but < 20: hold
        l.rollover(107);
        assert_eq!(l.tier, 0);
        assert_eq!(l.last_change, 0);
    }

    #[test]
    fn relegation_when_cold() {
        let mut l = League::default();
        l.tier = 2;
        l.rollover(100);
        l.points = 3; // < 10: drop
        l.rollover(107);
        assert_eq!(l.tier, 1);
        assert_eq!(l.last_change, -1);
    }

    #[test]
    fn never_relegate_from_bottom() {
        let mut l = League::default();
        l.tier = 0;
        l.rollover(100);
        l.points = 0;
        l.rollover(107);
        assert_eq!(l.tier, 0);
        assert_eq!(l.last_change, 0);
    }

    #[test]
    fn award_solve_streak_bonus() {
        let mut l = League::default();
        l.rollover(100);
        l.award_solve(0);
        assert_eq!(l.points, 10);
        l.award_solve(3);
        assert_eq!(l.points, 23);
        l.award_solve(99); // bonus caps at 5
        assert_eq!(l.points, 38);
    }

    #[test]
    fn history_capped_at_8() {
        let mut l = League::default();
        for w in 0..12 {
            l.rollover(w * 7);
        }
        assert!(l.history.len() <= 8);
    }

    #[test]
    fn rival_scores_deterministic_and_bounded() {
        for w in 0..50 {
            for r in 0..5 {
                let a = rival_score(w, r);
                let b = rival_score(w, r);
                assert_eq!(a, b);
                assert!(a < 90);
            }
        }
        // Different weeks produce different fields (not guaranteed for every
        // pair, but week 0 vs week 1 must differ for at least one rival).
        let mut differs = false;
        for r in 0..5 {
            if rival_score(0, r) != rival_score(1, r) {
                differs = true;
            }
        }
        assert!(differs);
    }

    #[test]
    fn standings_sorted_with_player() {
        let mut l = League::default();
        l.rollover(100);
        l.points = 1000; // surely first
        let s = l.standings();
        assert_eq!(s.len(), 6);
        assert_eq!(s[0].0, "You");
        for w in s.windows(2) {
            assert!(w[0].1 >= w[1].1);
        }
        assert_eq!(l.rank(), 1);
    }

    #[test]
    fn tier_names() {
        assert_eq!(tier_name(0), "Bronze Peel");
        assert_eq!(tier_name(4), "MEGA BANANA");
        assert_eq!(tier_name(9), "MEGA BANANA"); // clamped
    }
}
