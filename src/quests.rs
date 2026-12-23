// v16: Banana Quest Board — chained quests from three NPC quest-givers.
// Pure logic: quests read a Facts snapshot (monotonic lifetime counters), so
// progress only ever goes up and the module stays unit-testable with no file
// I/O or wallet. Accepting / turning in / banking coins happens in v16hub.
use serde::{Deserialize, Serialize};

// ===================== Givers =====================

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Giver {
    Mayor,
    Professor,
    Captain,
}

impl Giver {
    pub const ALL: [Giver; 3] = [Giver::Mayor, Giver::Professor, Giver::Captain];

    pub fn name(self) -> &'static str {
        match self {
            Giver::Mayor => "Mayor Peel",
            Giver::Professor => "Professor Pome",
            Giver::Captain => "Captain Cannona",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Giver::Mayor => "\u{1f3db}\u{fe0f}",
            Giver::Professor => "\u{1f9ea}",
            Giver::Captain => "\u{1f3f4}\u{fe0f}",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Giver::Mayor => "wants the town growing, calculating, and cashed up",
            Giver::Professor => "studies the banana-verse and wants data, badly",
            Giver::Captain => "champions the deep places and the long shot",
        }
    }
}

// ===================== Goals =====================

/// A monotonic lifetime goal. `progress(facts)` is compared against the
/// target; quests are only completable once current >= target.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Goal {
    Calcs(u64),
    Streak(u32),
    Fish(u32),
    CaveDepth(u32),
    CaveRuns(u32),
    Spins(u32),
    Jackpots(u32),
    Harvest(u32),
    Coins(i64),
    Feeds(u32),
    Pets(u32),
    Artifacts(u32),
    DivZero(u32),
    /// v16 lab: hybrids discovered.
    Hybrids(u32),
    /// v16 space: launches completed.
    Launches(u32),
}

impl Goal {
    /// The target number for this goal.
    pub fn target(self) -> i64 {
        match self {
            Goal::Calcs(n) => n as i64,
            Goal::Streak(n) => n as i64,
            Goal::Fish(n) => n as i64,
            Goal::CaveDepth(n) => n as i64,
            Goal::CaveRuns(n) => n as i64,
            Goal::Spins(n) => n as i64,
            Goal::Jackpots(n) => n as i64,
            Goal::Harvest(n) => n as i64,
            Goal::Coins(n) => n,
            Goal::Feeds(n) => n as i64,
            Goal::Pets(n) => n as i64,
            Goal::Artifacts(n) => n as i64,
            Goal::DivZero(n) => n as i64,
            Goal::Hybrids(n) => n as i64,
            Goal::Launches(n) => n as i64,
        }
    }

    /// Current progress read from a facts snapshot (never exceeds target here;
    /// the caller clamps for display).
    pub fn current(self, f: &QuestFacts) -> i64 {
        match self {
            Goal::Calcs(_) => f.calcs as i64,
            Goal::Streak(_) => f.streak as i64,
            Goal::Fish(_) => f.fish as i64,
            Goal::CaveDepth(_) => f.cave_depth as i64,
            Goal::CaveRuns(_) => f.cave_runs as i64,
            Goal::Spins(_) => f.spins as i64,
            Goal::Jackpots(_) => f.jackpots as i64,
            Goal::Harvest(_) => f.harvest as i64,
            Goal::Coins(_) => f.coins,
            Goal::Feeds(_) => f.feeds as i64,
            Goal::Pets(_) => f.pets as i64,
            Goal::Artifacts(_) => f.artifacts as i64,
            Goal::DivZero(_) => f.div_zero as i64,
            Goal::Hybrids(_) => f.hybrids as i64,
            Goal::Launches(_) => f.launches as i64,
        }
    }

    /// A short human label for the goal, for the quest log.
    pub fn label(self) -> &'static str {
        match self {
            Goal::Calcs(_) => "calculations",
            Goal::Streak(_) => "best streak",
            Goal::Fish(_) => "fish caught",
            Goal::CaveDepth(_) => "caves depth reached",
            Goal::CaveRuns(_) => "cave delves",
            Goal::Spins(_) => "casino spins",
            Goal::Jackpots(_) => "jackpots hit",
            Goal::Harvest(_) => "bananas harvested",
            Goal::Coins(_) => "coins earned",
            Goal::Feeds(_) => "times Peely fed",
            Goal::Pets(_) => "Peely boops",
            Goal::Artifacts(_) => "artifacts held",
            Goal::DivZero(_) => "divide-by-zeros",
            Goal::Hybrids(_) => "hybrids discovered",
            Goal::Launches(_) => "rocket launches",
        }
    }
}

// ===================== Facts snapshot =====================

/// Monotonic lifetime counters the quest goals read. Built by the wiring layer
/// from whatever systems exist; lab/space fields stay 0 until those ship.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuestFacts {
    pub calcs: u64,
    pub streak: u32,
    pub fish: u32,
    pub cave_depth: u32,
    pub cave_runs: u32,
    pub spins: u32,
    pub jackpots: u32,
    pub harvest: u32,
    pub coins: i64,
    pub feeds: u32,
    pub pets: u32,
    pub artifacts: usize,
    pub div_zero: u64,
    pub hybrids: u32,
    pub launches: u32,
}

// ===================== Quests =====================

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Quest {
    pub giver: Giver,
    pub title: &'static str,
    pub flavor: &'static str,
    pub goal: Goal,
    pub reward_coins: i64,
    pub reward_xp: u32,
}

/// The full quest table: 3 givers x 4 chained quests = 12. Quest `i` for a
/// giver is at index `giver_index * 4 + i`; chains complete in order.
pub const QUESTS: [Quest; 12] = [
    // ---- Mayor Peel: town growth ----
    Quest { giver: Giver::Mayor, title: "Morning Numbers", flavor: "The town wants its morning math done. Do 50 calculations.", goal: Goal::Calcs(50), reward_coins: 60, reward_xp: 10 },
    Quest { giver: Giver::Mayor, title: "Green Thumbs", flavor: "Harvest 15 bananas from the town garden.", goal: Goal::Harvest(15), reward_coins: 90, reward_xp: 15 },
    Quest { giver: Giver::Mayor, title: "Full Bellies", flavor: "Feed Peely 10 times — a fed pet is a happy town.", goal: Goal::Feeds(10), reward_coins: 120, reward_xp: 20 },
    Quest { giver: Giver::Mayor, title: "Town Coffers", flavor: "Earn 2,500 lifetime coins for the town coffers.", goal: Goal::Coins(2500), reward_coins: 300, reward_xp: 40 },
    // ---- Professor Pome: banana-verse science ----
    Quest { giver: Giver::Professor, title: "Preliminary Data", flavor: "Log 25 calculations. The data must flow.", goal: Goal::Calcs(25), reward_coins: 50, reward_xp: 10 },
    Quest { giver: Giver::Professor, title: "Pond Study", flavor: "Catch 8 fish for the pond ecology report.", goal: Goal::Fish(8), reward_coins: 90, reward_xp: 15 },
    Quest { giver: Giver::Professor, title: "Error Analysis", flavor: "Trigger 5 divide-by-zeros. Failure is data too.", goal: Goal::DivZero(5), reward_coins: 110, reward_xp: 20 },
    Quest { giver: Giver::Professor, title: "Streak Theory", flavor: "Reach a best streak of 10. Prove the theorem.", goal: Goal::Streak(10), reward_coins: 250, reward_xp: 35 },
    // ---- Captain Cannona: the deep places ----
    Quest { giver: Giver::Captain, title: "First Descent", flavor: "Complete 1 cave delve. The caves await.", goal: Goal::CaveRuns(1), reward_coins: 70, reward_xp: 10 },
    Quest { giver: Giver::Captain, title: "Deeper Still", flavor: "Reach cave depth 5.", goal: Goal::CaveDepth(5), reward_coins: 120, reward_xp: 20 },
    Quest { giver: Giver::Captain, title: "Trophy Hunter", flavor: "Hold 3 cave artifacts at once.", goal: Goal::Artifacts(3), reward_coins: 160, reward_xp: 25 },
    Quest { giver: Giver::Captain, title: "The Long Shot", flavor: "Hit 1 casino jackpot. Luck favors champions.", goal: Goal::Jackpots(1), reward_coins: 400, reward_xp: 50 },
];

/// Number of quests per giver chain.
pub const CHAIN_LEN: usize = 4;

// ===================== Board state =====================

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Quests {
    /// Per-giver index of the NEXT quest to offer (0..CHAIN_LEN; CHAIN_LEN =
    /// chain complete).
    pub stage: [u32; 3],
    /// Per-giver: is the current quest accepted (in progress)?
    pub accepted: [bool; 3],
    /// Total quests turned in.
    pub claimed: u32,
    /// Coins earned from quests (for stats / codex).
    pub quest_coins: i64,
}

impl Quests {
    /// Index of the giver in Giver::ALL.
    fn gidx(g: Giver) -> usize {
        match g {
            Giver::Mayor => 0,
            Giver::Professor => 1,
            Giver::Captain => 2,
        }
    }

    /// The quest currently offered by `giver`, or None if the chain is done.
    pub fn offered(&self, giver: Giver) -> Option<&'static Quest> {
        let i = Self::gidx(giver);
        let stage = self.stage[i] as usize;
        if stage >= CHAIN_LEN {
            return None;
        }
        Some(&QUESTS[i * CHAIN_LEN + stage])
    }

    /// Accept the currently-offered quest for `giver`. Returns true if a quest
    /// was accepted (false if the chain is already done or one is active).
    pub fn accept(&mut self, giver: Giver) -> bool {
        let i = Self::gidx(giver);
        if self.accepted[i] || self.stage[i] >= CHAIN_LEN as u32 {
            return false;
        }
        self.accepted[i] = true;
        true
    }

    /// Is the accepted quest for `giver` complete given `facts`?
    pub fn is_complete(&self, giver: Giver, facts: &QuestFacts) -> bool {
        let i = Self::gidx(giver);
        if !self.accepted[i] {
            return false;
        }
        let stage = self.stage[i] as usize;
        if stage >= CHAIN_LEN {
            return false;
        }
        let q = &QUESTS[i * CHAIN_LEN + stage];
        q.goal.current(facts) >= q.goal.target()
    }

    /// Turn in the accepted quest for `giver` if complete. Returns the reward
    /// (coins, xp) on success. Advances the chain.
    pub fn turn_in(&mut self, giver: Giver, facts: &QuestFacts) -> Option<(i64, u32)> {
        if !self.is_complete(giver, facts) {
            return None;
        }
        let i = Self::gidx(giver);
        let stage = self.stage[i] as usize;
        let q = &QUESTS[i * CHAIN_LEN + stage];
        let reward = (q.reward_coins, q.reward_xp);
        self.accepted[i] = false;
        self.stage[i] += 1;
        self.claimed += 1;
        self.quest_coins += reward.0;
        Some(reward)
    }

    /// Clamped (current, target) for the accepted quest of `giver`, for the UI
    /// progress bar. Returns None if no quest is accepted.
    pub fn progress(&self, giver: Giver, facts: &QuestFacts) -> Option<(i64, i64)> {
        let i = Self::gidx(giver);
        if !self.accepted[i] || self.stage[i] >= CHAIN_LEN as u32 {
            return None;
        }
        let q = &QUESTS[i * CHAIN_LEN + self.stage[i] as usize];
        Some((q.goal.current(facts).clamp(0, q.goal.target()), q.goal.target()))
    }

    /// Number of chains fully complete (stage == CHAIN_LEN).
    pub fn chains_done(&self) -> usize {
        self.stage.iter().filter(|&&s| s >= CHAIN_LEN as u32).count()
    }
}

// ===================== Tests =====================

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> QuestFacts {
        QuestFacts::default()
    }

    #[test]
    fn table_shape() {
        assert_eq!(QUESTS.len(), 12);
        assert_eq!(CHAIN_LEN, 4);
        // Each giver appears exactly 4 times, in order.
        for g in Giver::ALL {
            let count = QUESTS.iter().filter(|q| q.giver == g).count();
            assert_eq!(count, CHAIN_LEN, "giver {} quest count", g.name());
        }
    }

    #[test]
    fn offers_in_chain_order() {
        let mut q = Quests::default();
        let first = q.offered(Giver::Mayor).unwrap();
        assert_eq!(first.title, "Morning Numbers");
        assert!(q.accept(Giver::Mayor));
        // Can't accept twice.
        assert!(!q.accept(Giver::Mayor));
    }

    #[test]
    fn chain_done_offers_none() {
        let mut q = Quests::default();
        for _ in 0..CHAIN_LEN {
            q.stage[0] = CHAIN_LEN as u32;
            break;
        }
        q.stage[0] = CHAIN_LEN as u32;
        assert!(q.offered(Giver::Mayor).is_none());
        assert!(!q.accept(Giver::Mayor));
    }

    #[test]
    fn accept_requires_offered() {
        let mut q = Quests::default();
        // Professor chain not started; accepting works.
        assert!(q.accept(Giver::Professor));
        assert!(q.accepted[1]);
    }

    #[test]
    fn not_complete_without_accept() {
        let q = Quests::default();
        let f = facts();
        assert!(!q.is_complete(Giver::Mayor, &f));
    }

    #[test]
    fn complete_when_goal_met() {
        let mut q = Quests::default();
        q.accept(Giver::Mayor); // Morning Numbers: 50 calcs
        let mut f = facts();
        f.calcs = 49;
        assert!(!q.is_complete(Giver::Mayor, &f));
        f.calcs = 50;
        assert!(q.is_complete(Giver::Mayor, &f));
    }

    #[test]
    fn turn_in_advances_chain_and_pays() {
        let mut q = Quests::default();
        q.accept(Giver::Mayor);
        let mut f = facts();
        f.calcs = 100;
        let reward = q.turn_in(Giver::Mayor, &f).unwrap();
        assert_eq!(reward.0, 60);
        assert_eq!(reward.1, 10);
        assert_eq!(q.stage[0], 1);
        assert!(!q.accepted[0]);
        assert_eq!(q.claimed, 1);
        assert_eq!(q.quest_coins, 60);
        // Next offer is the second Mayor quest.
        assert_eq!(q.offered(Giver::Mayor).unwrap().title, "Green Thumbs");
    }

    #[test]
    fn turn_in_fails_if_incomplete() {
        let mut q = Quests::default();
        q.accept(Giver::Mayor);
        let f = facts(); // 0 calcs
        assert!(q.turn_in(Giver::Mayor, &f).is_none());
        assert_eq!(q.stage[0], 0);
    }

    #[test]
    fn progress_clamps() {
        let mut q = Quests::default();
        q.accept(Giver::Mayor); // 50 calcs
        let mut f = facts();
        f.calcs = 999;
        let (cur, tgt) = q.progress(Giver::Mayor, &f).unwrap();
        assert_eq!(cur, 50);
        assert_eq!(tgt, 50);
    }

    #[test]
    fn chains_done_counts() {
        let mut q = Quests::default();
        assert_eq!(q.chains_done(), 0);
        q.stage[0] = CHAIN_LEN as u32;
        q.stage[2] = CHAIN_LEN as u32;
        assert_eq!(q.chains_done(), 2);
    }

    #[test]
    fn goal_targets_and_labels_sane() {
        let g = Goal::Coins(2500);
        assert_eq!(g.target(), 2500);
        assert_eq!(g.label(), "coins earned");
        let h = Goal::Hybrids(3);
        assert_eq!(h.target(), 3);
    }

    #[test]
    fn all_goals_have_labels() {
        // Every Goal variant must produce a non-empty label (compile + runtime).
        let gs = [
            Goal::Calcs(1), Goal::Streak(1), Goal::Fish(1), Goal::CaveDepth(1),
            Goal::CaveRuns(1), Goal::Spins(1), Goal::Jackpots(1), Goal::Harvest(1),
            Goal::Coins(1), Goal::Feeds(1), Goal::Pets(1), Goal::Artifacts(1),
            Goal::DivZero(1), Goal::Hybrids(1), Goal::Launches(1),
        ];
        for g in gs {
            assert!(!g.label().is_empty());
            assert!(g.target() >= 0);
        }
    }
}
