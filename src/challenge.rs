// v20: Daily Banana Challenge — three rotating challenges per day, drawn from
// a seed so everyone playing that day gets the same board. Progress is read
// from today's counters (explicit) and the casino's lifetime win counter
// (delta vs a day-start baseline — no hooks needed there). Claiming pays
// coins + Peely XP, and consecutive-day claims build a streak bonus.
// Pure logic: dates and draws are functions of inputs; no I/O here.
use serde::{Deserialize, Serialize};

/// Challenges on each day's board.
pub const CHALLENGES_PER_DAY: usize = 3;
/// Streak bonus is +2 coins per streak day past the first, capped.
pub const STREAK_BONUS_PER_DAY: i64 = 2;
pub const STREAK_BONUS_CAP: i64 = 20;

/// What a challenge asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Do N calculations (normal or sci).
    Calcs,
    /// Peel N bananas.
    Peels,
    /// Reach N layers in one Banana Stack run.
    StackRun,
    /// Win N Banana Memory Match boards.
    MatchWin,
    /// Win N casino spins.
    CasinoWins,
}

impl Kind {
    /// Goal tiers, easiest → hardest.
    pub fn goals(&self) -> [u32; 3] {
        match self {
            Kind::Calcs => [10, 25, 50],
            Kind::Peels => [3, 6, 10],
            Kind::StackRun => [5, 8, 12],
            Kind::MatchWin => [1, 2, 3],
            Kind::CasinoWins => [3, 6, 10],
        }
    }

    /// Coin rewards per tier, and XP per tier.
    pub fn rewards(&self) -> ([i64; 3], [u64; 3]) {
        match self {
            Kind::Calcs => ([10, 20, 35], [15, 25, 40]),
            Kind::Peels => ([10, 18, 30], [15, 25, 40]),
            Kind::StackRun => ([12, 22, 38], [20, 30, 50]),
            Kind::MatchWin => ([12, 22, 36], [20, 30, 50]),
            Kind::CasinoWins => ([10, 20, 35], [15, 25, 40]),
        }
    }

    /// Player-facing description with the goal filled in.
    pub fn desc(&self, goal: u32) -> String {
        match self {
            Kind::Calcs => format!("Do {} calculations", goal),
            Kind::Peels => format!("Peel {} bananas", goal),
            Kind::StackRun => format!("Stack {} layers in one run", goal),
            Kind::MatchWin => format!("Win {} memory matches", goal),
            Kind::CasinoWins => format!("Win {} casino spins", goal),
        }
    }
}

/// One challenge on today's board.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Challenge {
    pub kind: Kind,
    pub goal: u32,
    pub coins: i64,
    pub xp: u64,
    pub claimed: bool,
}

/// Today's progress counters. Casino wins are a delta against the baseline
/// snapshot taken when the day rolled over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TodayCounters {
    pub calcs: u32,
    pub peels: u32,
    /// Best Banana Stack score achieved today (per run, not lifetime best).
    pub stack_best: u32,
    pub match_wins: u32,
    pub casino_baseline: u32,
}

/// The persisted daily board.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChallengeBoard {
    /// YYYY-MM-DD the board was drawn for.
    pub day: String,
    pub challenges: Vec<Challenge>,
    pub today: TodayCounters,
    /// Consecutive days with at least one claim.
    pub streak: u32,
    /// YYYY-MM-DD of the most recent claim ("" = never).
    pub last_claim_day: String,
    pub best_streak: u32,
    /// Lifetime challenges claimed (stats).
    pub total_claimed: u32,
}

// --- Dates (Howard Hinnant's civil-calendar algorithms; pure, no chrono) ---

/// Days since the unix epoch for "now".
pub fn days_since_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64 / 86_400)
        .unwrap_or(0)
}

/// Civil date (year, month, day) from days since the epoch (1970-01-01 = 0).
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Today's date as YYYY-MM-DD.
pub fn today_str() -> String {
    ymd(days_since_epoch())
}

/// Format a day number as YYYY-MM-DD.
pub fn ymd(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}", y, m, d)
}

/// The day before `day_str` (YYYY-MM-DD), as a string.
pub fn yesterday_str(day_str: &str) -> String {
    // Parse YYYY-MM-DD back to a day number via the civil inverse.
    let mut it = day_str.split('-');
    let (y, m, d) = match (it.next(), it.next(), it.next()) {
        (Some(y), Some(mo), Some(dd)) => {
            let (y, m, d) = (
                y.parse().unwrap_or(1970),
                mo.parse().unwrap_or(1),
                dd.parse().unwrap_or(1),
            );
            (y, m, d)
        }
        _ => return String::new(),
    };
    ymd(days_from_civil(y, m, d) - 1)
}

/// Days from the epoch for a civil date (inverse of `civil_from_days`).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let mp = if m > 2 { m as u64 - 3 } else { m as u64 + 9 }; // [0, 11]
    let doy = (153 * mp + 2) / 5 + d as u64 - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era as i64 * 146_097 + doe as i64 - 719_468
}

// --- Deterministic draw ---

/// FNV-1a over the day string → seed. (pub for v21: bingo daily card.)
pub fn day_seed(day: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in day.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Draw the board for `day`: three distinct kinds, tiered goals/rewards.
pub fn draw(day: &str) -> Vec<Challenge> {
    let mut s = day_seed(day);
    let mut kinds = [Kind::Calcs, Kind::Peels, Kind::StackRun, Kind::MatchWin, Kind::CasinoWins];
    // Partial Fisher-Yates over the kinds.
    for i in 0..CHALLENGES_PER_DAY {
        let j = i + (next_u64(&mut s) % (kinds.len() - i) as u64) as usize;
        kinds.swap(i, j);
    }
    kinds[..CHALLENGES_PER_DAY]
        .iter()
        .map(|k| {
            let tier = (next_u64(&mut s) % 3) as usize;
            let (coins, xp) = k.rewards();
            Challenge {
                kind: *k,
                goal: k.goals()[tier],
                coins: coins[tier],
                xp: xp[tier],
                claimed: false,
            }
        })
        .collect()
}

impl ChallengeBoard {
    /// A fresh board for today (used by Default and tests).
    pub fn fresh(day: &str, casino_wins: u32) -> Self {
        Self {
            day: day.to_string(),
            challenges: draw(day),
            today: TodayCounters {
                casino_baseline: casino_wins,
                ..Default::default()
            },
            streak: 0,
            last_claim_day: String::new(),
            best_streak: 0,
            total_claimed: 0,
        }
    }

    /// Progress toward a challenge's goal (0..=goal+).
    pub fn progress_of(&self, kind: Kind, casino_wins: u32) -> u32 {
        match kind {
            Kind::Calcs => self.today.calcs,
            Kind::Peels => self.today.peels,
            Kind::StackRun => self.today.stack_best,
            Kind::MatchWin => self.today.match_wins,
            Kind::CasinoWins => casino_wins.saturating_sub(self.today.casino_baseline),
        }
    }

    /// Is challenge `i` complete?
    pub fn complete(&self, i: usize, casino_wins: u32) -> bool {
        self.challenges
            .get(i)
            .map(|c| self.progress_of(c.kind, casino_wins) >= c.goal)
            .unwrap_or(false)
    }

    /// Claim challenge `i` if it is complete and unclaimed. Returns
    /// (coins, xp, streak_after) with the streak bonus already included.
    pub fn claim(&mut self, i: usize, casino_wins: u32, today: &str) -> Option<(i64, u64, u32)> {
        let (coins, xp) = {
            let ch = self.challenges.get(i)?;
            if ch.claimed || !self.complete(i, casino_wins) {
                return None;
            }
            (ch.coins, ch.xp)
        };
        // Streak bookkeeping.
        if self.last_claim_day != today {
            self.streak = if self.last_claim_day == yesterday_str(today) {
                self.streak + 1
            } else {
                1
            };
            self.last_claim_day = today.to_string();
            self.best_streak = self.best_streak.max(self.streak);
        }
        let bonus = (STREAK_BONUS_PER_DAY * self.streak.saturating_sub(1) as i64)
            .min(STREAK_BONUS_CAP);
        self.challenges[i].claimed = true;
        self.total_claimed += 1;
        Some((coins + bonus, xp, self.streak))
    }

    /// Roll over to a new day if needed. Returns true when the board was
    /// re-drawn (caller should save + repaint).
    pub fn maybe_roll(&mut self, today: &str, casino_wins: u32) -> bool {
        if self.day == today {
            return false;
        }
        // A streak survives only if the last claim was yesterday or today.
        if self.last_claim_day != today && self.last_claim_day != yesterday_str(today) {
            self.streak = 0;
        }
        self.day = today.to_string();
        self.challenges = draw(today);
        self.today = TodayCounters {
            casino_baseline: casino_wins,
            ..Default::default()
        };
        true
    }
}

impl Default for ChallengeBoard {
    fn default() -> Self {
        Self::fresh("1970-01-01", 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_are_correct() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        // 2024 is a leap year: Feb 29 exists.
        let feb29 = days_from_civil(2024, 2, 29);
        assert_eq!(civil_from_days(feb29), (2024, 2, 29));
        // Round trip across month/year boundaries.
        for days in [0, 365, 1_000_000, 20_000, 719_467] {
            let (y, m, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, m, d), days);
        }
    }

    #[test]
    fn yesterday_str_walks_back() {
        assert_eq!(yesterday_str("1970-01-01"), "1969-12-31");
        assert_eq!(yesterday_str("2024-03-01"), "2024-02-29"); // leap
        assert_eq!(yesterday_str("2026-12-23"), "2026-12-22");
        assert_eq!(yesterday_str("junk"), "");
    }

    #[test]
    fn today_str_is_formatted() {
        let t = today_str();
        assert_eq!(t.len(), 10);
        assert_eq!(t.as_bytes()[4], b'-');
        assert_eq!(t.as_bytes()[7], b'-');
        assert_eq!(yesterday_str(&t), ymd(days_since_epoch() - 1));
    }

    #[test]
    fn draw_is_deterministic_and_varied() {
        let a = draw("2026-12-23");
        let b = draw("2026-12-23");
        assert_eq!(a, b);
        assert_eq!(a.len(), CHALLENGES_PER_DAY);
        // Three distinct kinds.
        let mut kinds: Vec<Kind> = a.iter().map(|c| c.kind).collect();
        kinds.dedup();
        assert_eq!(kinds.len(), CHALLENGES_PER_DAY);
        // Goals/rewards match the kind's tiers.
        for c in &a {
            assert!(c.kind.goals().contains(&c.goal));
        }
        // Different days draw different boards (with high probability; the
        // seeds are fixed so this is exact, not flaky).
        assert_ne!(draw("2026-12-23"), draw("2026-12-24"));
    }

    #[test]
    fn progress_maps_each_kind() {
        let mut b = ChallengeBoard::fresh("2026-12-23", 100);
        b.today.calcs = 7;
        b.today.peels = 2;
        b.today.stack_best = 9;
        b.today.match_wins = 1;
        assert_eq!(b.progress_of(Kind::Calcs, 100), 7);
        assert_eq!(b.progress_of(Kind::Peels, 100), 2);
        assert_eq!(b.progress_of(Kind::StackRun, 100), 9);
        assert_eq!(b.progress_of(Kind::MatchWin, 100), 1);
        // Casino is a delta vs the baseline, and saturates at zero.
        assert_eq!(b.progress_of(Kind::CasinoWins, 105), 5);
        assert_eq!(b.progress_of(Kind::CasinoWins, 50), 0);
    }

    #[test]
    fn claim_requires_completion_and_once_only() {
        let mut b = ChallengeBoard::fresh("2026-12-23", 0);
        // Force the first challenge complete.
        b.today.calcs = 999;
        b.today.peels = 999;
        b.today.stack_best = 999;
        b.today.match_wins = 999;
        // Claim what is complete, refuse the rest.
        let res = b.claim(0, 999, "2026-12-23");
        assert!(res.is_some());
        assert!(b.challenges[0].claimed);
        assert_eq!(b.claim(0, 999, "2026-12-23"), None); // twice
        assert_eq!(b.total_claimed, 1);
        // A not-complete challenge refuses.
        let mut c = ChallengeBoard::fresh("2026-12-23", 0);
        // Find a challenge whose goal is unreachable from zero counters:
        let idx = c.challenges.iter().position(|ch| ch.goal > 0).unwrap();
        assert_eq!(c.claim(idx, 0, "2026-12-23"), None);
    }

    #[test]
    fn streak_builds_with_consecutive_days() {
        let mut b = ChallengeBoard::fresh("2026-12-22", 0);
        b.today.calcs = 999;
        b.today.peels = 999;
        b.today.stack_best = 999;
        b.today.match_wins = 999;
        // Day 1.
        let (_, _, s1) = b.claim(0, 999, "2026-12-22").unwrap();
        assert_eq!(s1, 1);
        // Same day again: streak holds.
        b.today.calcs = 999;
        let (_, _, s1b) = b.claim(1, 999, "2026-12-22").unwrap();
        assert_eq!(s1b, 1);
        // Next day: streak grows, bonus applies.
        b.maybe_roll("2026-12-23", 0);
        b.today.calcs = 999;
        b.today.peels = 999;
        b.today.stack_best = 999;
        b.today.match_wins = 999;
        let (coins, _, s2) = b.claim(0, 999, "2026-12-23").unwrap();
        assert_eq!(s2, 2);
        assert_eq!(coins, b.challenges[0].coins + STREAK_BONUS_PER_DAY);
        // A gap resets the streak.
        b.maybe_roll("2026-12-27", 0);
        assert_eq!(b.streak, 0);
        b.today.calcs = 999;
        b.today.peels = 999;
        b.today.stack_best = 999;
        b.today.match_wins = 999;
        let (_, _, s1again) = b.claim(0, 999, "2026-12-27").unwrap();
        assert_eq!(s1again, 1);
        assert_eq!(b.best_streak, 2);
    }

    #[test]
    fn streak_bonus_is_capped() {
        let mut b = ChallengeBoard::fresh("2026-01-01", 0);
        b.streak = 1_000; // pretend a long streak; bonus must cap.
        b.today.calcs = 999;
        b.today.peels = 999;
        b.today.stack_best = 999;
        b.today.match_wins = 999;
        b.last_claim_day = "2025-12-31".into();
        let (coins, _, _) = b.claim(0, 999, "2026-01-01").unwrap();
        assert_eq!(coins, b.challenges[0].coins + STREAK_BONUS_CAP);
    }

    #[test]
    fn maybe_roll_redraws_and_resets() {
        let mut b = ChallengeBoard::fresh("2026-12-23", 5);
        b.today.calcs = 42;
        assert!(!b.maybe_roll("2026-12-23", 5)); // same day: no-op
        assert_eq!(b.today.calcs, 42);
        assert!(b.maybe_roll("2026-12-24", 9));
        assert_eq!(b.day, "2026-12-24");
        assert_eq!(b.today.calcs, 0);
        assert_eq!(b.today.casino_baseline, 9);
        assert_eq!(b.challenges, draw("2026-12-24"));
        assert!(b.challenges.iter().all(|c| !c.claimed));
    }

    #[test]
    fn serde_roundtrip() {
        let mut b = ChallengeBoard::fresh("2026-12-23", 3);
        b.streak = 4;
        b.best_streak = 7;
        b.total_claimed = 12;
        b.last_claim_day = "2026-12-22".into();
        let json = serde_json::to_string(&b).unwrap();
        let back: ChallengeBoard = serde_json::from_str(&json).unwrap();
        assert_eq!(back.day, b.day);
        assert_eq!(back.challenges, b.challenges);
        assert_eq!(back.streak, 4);
        assert_eq!(back.best_streak, 7);
    }

    #[test]
    fn old_saves_default_to_a_fresh_board() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            b: ChallengeBoard,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert_eq!(h.b.challenges.len(), CHALLENGES_PER_DAY);
        assert_eq!(h.b.streak, 0);
        assert_eq!(h.b.total_claimed, 0);
    }
}
