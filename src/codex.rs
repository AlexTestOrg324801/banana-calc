// v15: Banana Codex \u{1f4d6} — an unlockable encyclopedia of the banana-verse.
// Entries unlock as you play: every feature, creature, and secret gets a page.
// Pure logic: the UI layer snapshots game state into Facts and calls sync().
use serde::{Deserialize, Serialize};

/// A snapshot of everything the codex checks. Built by the UI layer.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub calcs: u64,
    pub max_streak: u32,
    pub div_zeros: u64,
    pub fish_total: u32,
    pub coins: i64,
    pub coins_lifetime: i64,
    pub deepest: u32,
    pub artifacts: usize,
    pub cave_runs: u32,
    pub cave_deaths: u32,
    pub spins: u32,
    pub jackpots: u32,
    pub wagered: i64,
    pub bourse_profit: i64,
    pub tycoon_lifetime: i64,
    pub td_wave: u32,
    pub g2048_best: u64,
    pub rhythm_best: u64,
    pub care_best: u32,
    pub dreams: usize,
    pub achievements: usize,
}

/// One codex page.
pub struct EntryDef {
    pub emoji: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    /// Shown while locked — a nudge, not a spoiler.
    pub hint: &'static str,
    /// Shown once unlocked.
    pub flavor: &'static str,
    pub cond: fn(&Facts) -> bool,
}

pub const CATEGORIES: &[&str] = &[
    "\u{1f41d} Peely",
    "\u{1f5fa}\u{fe0f} Places",
    "\u{1f4c8} Market",
    "\u{26cf}\u{fe0f} Caves",
    "\u{1f3b0} Casino",
    "\u{1f92b} Secrets",
];

/// All codex entries, grouped by category (6 categories x 4 entries).
pub const ENTRIES: &[EntryDef] = &[
    // --- Peely ---
    EntryDef {
        emoji: "\u{1f446}",
        title: "The First Boop",
        category: CATEGORIES[0],
        hint: "Feed AND boop Peely on the same day.",
        flavor: "It begins with a boop. It ends with a bond.",
        cond: |f| f.care_best >= 1,
    },
    EntryDef {
        emoji: "\u{1f4a4}",
        title: "The Dreamer",
        category: CATEGORIES[0],
        hint: "Let a night pass. Peely dreams of numbers.",
        flavor: "Last night Peely dreamed the decimals aligned. He wept.",
        cond: |f| f.dreams >= 1,
    },
    EntryDef {
        emoji: "\u{1f319}",
        title: "Night Owl",
        category: CATEGORIES[0],
        hint: "Keep the care streak going for 7 days.",
        flavor: "Seven days of care. Peely now sleeps like royalty.",
        cond: |f| f.care_best >= 7,
    },
    EntryDef {
        emoji: "\u{1f451}",
        title: "Fully Evolved",
        category: CATEGORIES[0],
        hint: "Unlock 10 achievements.",
        flavor: "Ten triumphs in. The Wise Peely recognizes a kindred spirit.",
        cond: |f| f.achievements >= 10,
    },
    // --- Places ---
    EntryDef {
        emoji: "\u{1f3db}\u{fe0f}",
        title: "The Museum Wing",
        category: CATEGORIES[1],
        hint: "Unlock 5 achievements.",
        flavor: "A pedestal reserved for you. The plaque is already engraved.",
        cond: |f| f.achievements >= 5,
    },
    EntryDef {
        emoji: "\u{1f9ee}",
        title: "Master Calculator",
        category: CATEGORIES[1],
        hint: "Press equals 1,000 times.",
        flavor: "One thousand equals signs. The keypad wears a medal.",
        cond: |f| f.calcs >= 1000,
    },
    EntryDef {
        emoji: "\u{1f525}",
        title: "Streak Legend",
        category: CATEGORIES[1],
        hint: "Reach a 20-calc streak.",
        flavor: "Twenty without a break. Monks train for decades to match this.",
        cond: |f| f.max_streak >= 20,
    },
    EntryDef {
        emoji: "\u{1f30c}",
        title: "Zero Hero",
        category: CATEGORIES[1],
        hint: "Divide by zero, 10 times. Embrace the void.",
        flavor: "The void divides back. You are not afraid anymore.",
        cond: |f| f.div_zeros >= 10,
    },
    // --- Market ---
    EntryDef {
        emoji: "\u{1f4b1}",
        title: "First Trade",
        category: CATEGORIES[2],
        hint: "Turn a profit on the Bourse.",
        flavor: "You bought low. You sold higher. You are a market animal.",
        cond: |f| f.bourse_profit >= 1,
    },
    EntryDef {
        emoji: "\u{1f433}",
        title: "Banana Whale",
        category: CATEGORIES[2],
        hint: "Earn 1,000 coins of Bourse profit.",
        flavor: "The Bourse knows your order book. It trembles slightly.",
        cond: |f| f.bourse_profit >= 1000,
    },
    EntryDef {
        emoji: "\u{1f3f0}",
        title: "The Empire",
        category: CATEGORIES[2],
        hint: "Earn 10,000 lifetime coins from the Tycoon.",
        flavor: "Farms, refineries, temples. The empire hums while you calculate.",
        cond: |f| f.tycoon_lifetime >= 10_000,
    },
    EntryDef {
        emoji: "\u{1f4b0}",
        title: "Coin Baron",
        category: CATEGORIES[2],
        hint: "Earn 25,000 coins lifetime.",
        flavor: "Twenty-five thousand coins. The peanut gallery applauds.",
        cond: |f| f.coins_lifetime >= 25_000,
    },
    // --- Caves ---
    EntryDef {
        emoji: "\u{1f56f}\u{fe0f}",
        title: "First Descent",
        category: CATEGORIES[3],
        hint: "Start a delve into the Banana Caves.",
        flavor: "The torch flickers. The vegetables whisper. You descend.",
        cond: |f| f.cave_runs >= 1,
    },
    EntryDef {
        emoji: "\u{2b07}\u{fe0f}",
        title: "Deep Delver",
        category: CATEGORIES[3],
        hint: "Reach depth 5 in the caves.",
        flavor: "Depth five. The Eggplant Empress has heard of you.",
        cond: |f| f.deepest >= 5,
    },
    EntryDef {
        emoji: "\u{1f3c6}",
        title: "Relic Hunter",
        category: CATEGORIES[3],
        hint: "Bring an artifact back from the caves.",
        flavor: "An artifact, surface-side. The museum will want a word.",
        cond: |f| f.artifacts >= 1,
    },
    EntryDef {
        emoji: "\u{1faa6}",
        title: "Tombstone",
        category: CATEGORIES[3],
        hint: "Let the caves win. Once.",
        flavor: "You died in the dark. The tombstone remembers. Dig deeper.",
        cond: |f| f.cave_deaths >= 1,
    },
    // --- Casino ---
    EntryDef {
        emoji: "\u{1f3b0}",
        title: "First Spin",
        category: CATEGORIES[4],
        hint: "Pull the slot lever once.",
        flavor: "The reels turn. Fortune, like bananas, is unpredictable.",
        cond: |f| f.spins >= 1,
    },
    EntryDef {
        emoji: "\u{1f911}",
        title: "High Roller",
        category: CATEGORIES[4],
        hint: "Wager 5,000 coins lifetime at the casino.",
        flavor: "Five thousand wagered. The pit boss saves you a seat.",
        cond: |f| f.wagered >= 5_000,
    },
    EntryDef {
        emoji: "\u{1f38a}",
        title: "Jackpot!",
        category: CATEGORIES[4],
        hint: "Hit the progressive jackpot. Three bananas.",
        flavor: "Three bananas. The pot is yours. The cave monkeys chant your name.",
        cond: |f| f.jackpots >= 1,
    },
    EntryDef {
        emoji: "\u{1f48e}",
        title: "Golden Ticket",
        category: CATEGORIES[4],
        hint: "Reach Gold VIP (wager 10,000).",
        flavor: "Gold VIP. Every win arrives with a little extra banana.",
        cond: |f| f.wagered >= 10_000,
    },
    // --- Secrets ---
    EntryDef {
        emoji: "\u{1f9e9}",
        title: "The 2048",
        category: CATEGORIES[5],
        hint: "Merge a 2048 tile in Peely 2048.",
        flavor: "2048. The tile of legend. Peely bows.",
        cond: |f| f.g2048_best >= 2048,
    },
    EntryDef {
        emoji: "\u{1f3b5}",
        title: "Rhythm Star",
        category: CATEGORIES[5],
        hint: "Score 800+ in the Peely Rhythm Game.",
        flavor: "800 points of pure banana funk. The jukebox requests an encore.",
        cond: |f| f.rhythm_best >= 800,
    },
    EntryDef {
        emoji: "\u{1f6e1}\u{fe0f}",
        title: "Wave Defender",
        category: CATEGORIES[5],
        hint: "Survive to wave 5 in Monkey Tower Defense.",
        flavor: "Wave five, held. The vault is safe. The monkeys are furious.",
        cond: |f| f.td_wave >= 5,
    },
    EntryDef {
        emoji: "\u{1f3a3}",
        title: "Angler of Bananas",
        category: CATEGORIES[5],
        hint: "Catch 10 fish in the Banana Fishing pond.",
        flavor: "Ten catches. The pond keeps its secrets... mostly.",
        cond: |f| f.fish_total >= 10,
    },
];

/// Codex state: one bool per entry.
#[derive(Clone, Serialize, Deserialize)]
pub struct Codex {
    pub unlocked: Vec<bool>,
}

impl Default for Codex {
    fn default() -> Self {
        Codex {
            unlocked: vec![false; ENTRIES.len()],
        }
    }
}

impl Codex {
    pub fn is_unlocked(&self, i: usize) -> bool {
        self.unlocked.get(i).copied().unwrap_or(false)
    }

    pub fn unlocked_count(&self) -> usize {
        self.unlocked.iter().filter(|u| **u).count()
    }

    /// Mark newly-earned pages. Returns how many unlocked this call.
    pub fn sync(&mut self, facts: &Facts) -> usize {
        let mut newly = 0;
        for (i, e) in ENTRIES.iter().enumerate() {
            if i >= self.unlocked.len() {
                self.unlocked.resize(ENTRIES.len(), false);
            }
            if !self.unlocked[i] && (e.cond)(facts) {
                self.unlocked[i] = true;
                newly += 1;
            }
        }
        newly
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_codex_is_all_locked() {
        let c = Codex::default();
        assert_eq!(c.unlocked.len(), ENTRIES.len());
        assert_eq!(c.unlocked_count(), 0);
        assert!(!c.is_unlocked(0));
    }

    #[test]
    fn empty_facts_unlock_nothing() {
        let mut c = Codex::default();
        let n = c.sync(&Facts::default());
        assert_eq!(n, 0);
        assert_eq!(c.unlocked_count(), 0);
    }

    #[test]
    fn max_facts_unlock_everything() {
        let facts = Facts {
            calcs: 5000,
            max_streak: 50,
            div_zeros: 20,
            fish_total: 30,
            coins: 99999,
            coins_lifetime: 99999,
            deepest: 20,
            artifacts: 10,
            cave_runs: 10,
            cave_deaths: 5,
            spins: 500,
            jackpots: 3,
            wagered: 60000,
            bourse_profit: 5000,
            tycoon_lifetime: 50000,
            td_wave: 10,
            g2048_best: 4096,
            rhythm_best: 950,
            care_best: 10,
            dreams: 7,
            achievements: 20,
        };
        let mut c = Codex::default();
        let n = c.sync(&facts);
        assert_eq!(n, ENTRIES.len(), "every page unlocks");
        assert_eq!(c.unlocked_count(), ENTRIES.len());
    }

    #[test]
    fn sync_is_idempotent() {
        let facts = Facts {
            jackpots: 1,
            ..Default::default()
        };
        let mut c = Codex::default();
        let first = c.sync(&facts);
        let second = c.sync(&facts);
        assert_eq!(first, 1, "first pass unlocks Jackpot!");
        assert_eq!(second, 0, "no re-unlocks on the second pass");
        assert!(c.is_unlocked(18), "Jackpot! entry is index 18");
    }

    #[test]
    fn targeted_facts_unlock_only_their_entry() {
        // Only the jackpot condition met.
        let facts = Facts {
            jackpots: 1,
            ..Default::default()
        };
        let mut c = Codex::default();
        c.sync(&facts);
        let mut unlocked = Vec::new();
        for (i, e) in ENTRIES.iter().enumerate() {
            if c.is_unlocked(i) {
                unlocked.push(e.title);
            }
        }
        assert_eq!(unlocked, vec!["Jackpot!"]);
    }

    #[test]
    fn categories_are_six_by_four() {
        assert_eq!(CATEGORIES.len(), 6);
        for cat in CATEGORIES {
            let n = ENTRIES.iter().filter(|e| e.category == *cat).count();
            assert_eq!(n, 4, "category {} has {} entries", cat, n);
        }
    }
}
