// v14: The Banana Museum \u{1f3db}\u{fe0f} — a grand hall of everything Peely has
// ever achieved. Exhibits derive live from stats, achievements, and every
// minigame record (2048, Tower Defense, Rhythm, fishing, league, tycoon,
// bourse). Earned exhibits light up on pedestals; locked ones show silhouettes
// with a hint. Curator Mode reorders the halls.
use serde::{Deserialize, Serialize};

/// An exhibit's display metadata. Derivation happens in `exhibits()`; the
/// museum only persists curator choices.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exhibit {
    pub id: String,
    pub title: &'static str,
    pub desc: &'static str,
    pub hint: &'static str,
    pub icon: &'static str,
    pub unlocked: bool,
    /// Value text shown on the plaque (e.g. "x50 streak").
    pub value: String,
}

/// One museum row of the grid.
pub const GRID: usize = 3;

/// Deterministically derive the full exhibit list from live state.
/// Inputs are read by the caller (BananaCalc) and passed in as plain data so
/// this module stays pure and testable without file I/O.
pub fn exhibits(
    stats: &crate::achv::Stats,
    achievements: &[bool],
    game2048_best: u64,
    td_best_wave: u32,
    td_score: u64,
    rhythm_best: u64,
    fishing_total: u32,
    league_points: u32,
    tycoon_lifetime: i64,
    bourse_profit: i64,
    wallet_lifetime: i64,
) -> Vec<Exhibit> {
    let mut out: Vec<Exhibit> = Vec::new();

    // ---- Achievement exhibits (one per unlocked achievement) ----
    for (i, a) in crate::achv::ACHIEVEMENTS.iter().enumerate() {
        let unlocked = achievements.get(i).copied().unwrap_or(false);
        out.push(Exhibit {
            id: format!("achv:{}", i),
            title: a.title,
            desc: a.desc,
            hint: "Keep calculating to reveal this one.",
            icon: "\u{1f3c5}",
            unlocked,
            value: if unlocked { "Awarded".into() } else { "???".into() },
        });
    }

    // ---- Minigame trophy exhibits ----
    out.push(trophy(
        "g2048",
        "\u{1f9e9} The Golden Tile",
        "Peely 2048 — best tile ever merged",
        "Play Peely 2048 and merge a big tile.",
        game2048_best > 0,
        format!("{}", game2048_best),
    ));
    out.push(trophy(
        "tdwave",
        "\u{1f6e1}\u{fe0f} Monkey Wall",
        "Tower Defense — deepest wave survived",
        "Defend the vault in Monkey Tower Defense.",
        td_best_wave > 0,
        format!("wave {}", td_best_wave),
    ));
    out.push(trophy(
        "tdscore",
        "\u{1f4a5} Peel Storm",
        "Tower Defense — best score in one run",
        "Score big holding the line.",
        td_score >= 100,
        format!("{}", td_score),
    ));
    out.push(trophy(
        "rhythm",
        "\u{1f3b5} Peely Platinum",
        "Rhythm Game — highest score on the board",
        "Tap along to the Peely Rhythm Game.",
        rhythm_best > 0,
        format!("{}", rhythm_best),
    ));
    out.push(trophy(
        "fish",
        "\u{1f3a3} The Great Catch",
        "Fishing — total catches logged",
        "Cast a line in the Banana Pond.",
        fishing_total > 0,
        format!("{} caught", fishing_total),
    ));
    out.push(trophy(
        "league",
        "\u{1f3c6} League Glory",
        "Weekly League — points this week",
        "Climb the Weekly League standings.",
        league_points > 0,
        format!("{} pts", league_points),
    ));
    out.push(trophy(
        "tycoon",
        "\u{1f3e0} Empire Foundation",
        "Banana Tycoon — lifetime coins earned",
        "Build the Tycoon empire.",
        tycoon_lifetime > 0,
        format!("{} coins", tycoon_lifetime),
    ));
    out.push(trophy(
        "bourse",
        "\u{1f4c8} Wall Street Peel",
        "Bourse — lifetime trading profit",
        "Turn coins into bananas on the Bourse.",
        bourse_profit > 0,
        format!("{} profit", bourse_profit),
    ));
    out.push(trophy(
        "wealth",
        "\u{1f451} Banana Crown",
        "Wallet — lifetime coins ever earned",
        "Earn coins from any activity.",
        wallet_lifetime > 0,
        format!("{} lifetime", wallet_lifetime),
    ));
    out.push(trophy(
        "streak",
        "\u{26a1} Streak Relic",
        "Best calculation streak ever",
        "Chain calculations without a break.",
        stats.max_streak >= 5,
        format!("x{} streak", stats.max_streak),
    ));
    out.push(trophy(
        "zerodiv",
        "\u{1f573}\u{fe0f} The Forbidden Division",
        "Divide-by-zero — times courted",
        "Divide by zero. Bold of you.",
        stats.div_zero >= 1,
        format!("{} times", stats.div_zero),
    ));
    out.push(trophy(
        "calc",
        "\u{1f522} The First Sum",
        "Total calculations performed",
        "Do some math.",
        stats.calcs >= 1,
        format!("{} calcs", stats.calcs),
    ));

    out
}

fn trophy(
    id: &'static str,
    title: &'static str,
    desc: &'static str,
    hint: &'static str,
    unlocked: bool,
    value: String,
) -> Exhibit {
    Exhibit {
        id: id.into(),
        title,
        desc,
        hint,
        icon: "\u{1f3c6}",
        unlocked,
        value,
    }
}

/// Number of exhibits for a full achievement set + the 12 trophy exhibits.
pub fn total_exhibits(achievement_count: usize) -> usize {
    achievement_count + 12
}

/// Museum persisted state: curator order + which exhibit is selected.
#[derive(Clone, Serialize, Deserialize)]
pub struct Museum {
    /// Curator layout: permutation of exhibit ids. Empty = default order.
    pub order: Vec<String>,
    /// Index into the current exhibit list the user is inspecting.
    pub selected: usize,
    /// Curator mode toggle.
    pub curator: bool,
}

impl Default for Museum {
    fn default() -> Self {
        Self { order: Vec::new(), selected: 0, curator: false }
    }
}

impl Museum {
    /// Apply the curator order to the derived list, keeping any exhibits the
    /// order doesn't mention at the end (in their derived order).
    pub fn ordered<'a>(&self, list: &'a [Exhibit]) -> Vec<&'a Exhibit> {
        if self.order.is_empty() {
            return list.iter().collect();
        }
        let mut out: Vec<&Exhibit> = Vec::with_capacity(list.len());
        for id in &self.order {
            if let Some(e) = list.iter().find(|e| &e.id == id) {
                out.push(e);
            }
        }
        for e in list.iter() {
            if !out.iter().any(|o| std::ptr::eq(*o, e)) {
                out.push(e);
            }
        }
        out
    }

    /// Curator Mode: swap exhibit `a` with exhibit `b` (by id).
    pub fn swap(&mut self, list: &[Exhibit], a: usize, b: usize) {
        if a == b {
            return;
        }
        let ordered = self.ordered(list);
        if a >= ordered.len() || b >= ordered.len() {
            return;
        }
        let mut ids: Vec<String> = ordered.iter().map(|e| e.id.to_string()).collect();
        ids.swap(a, b);
        self.order = ids;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> crate::achv::Stats {
        crate::achv::Stats::default()
    }

    #[test]
    fn derives_expected_count() {
        let n_achv = crate::achv::ACHIEVEMENTS.len();
        let s = stats();
        let achv: Vec<bool> = vec![true; n_achv];
        let list = exhibits(&s, &achv, 1024, 5, 250, 800, 3, 40, 5000, 300, 9000);
        assert_eq!(list.len(), total_exhibits(n_achv));
    }

    #[test]
    fn unlocked_reflects_inputs() {
        let s = stats();
        let achv: Vec<bool> = vec![false; crate::achv::ACHIEVEMENTS.len()];
        let list = exhibits(&s, &achv, 0, 0, 0, 0, 0, 0, 0, 0, 0);
        // No progress anywhere: nothing unlocked.
        assert!(list.iter().all(|e| !e.unlocked));

        let s2 = crate::achv::Stats { calcs: 10, max_streak: 12, div_zero: 2, ..stats() };
        let list2 = exhibits(&s2, &achv, 2048, 0, 0, 0, 0, 0, 0, 0, 0);
        let calc = list2.iter().find(|e| e.id == "calc").unwrap();
        assert!(calc.unlocked);
        let streak = list2.iter().find(|e| e.id == "streak").unwrap();
        assert!(streak.unlocked);
        let g = list2.iter().find(|e| e.id == "g2048").unwrap();
        assert!(g.unlocked);
        let td = list2.iter().find(|e| e.id == "tdwave").unwrap();
        assert!(!td.unlocked);
    }

    #[test]
    fn curator_swap_reorders() {
        let s = stats();
        let achv: Vec<bool> = vec![true; crate::achv::ACHIEVEMENTS.len()];
        let list = exhibits(&s, &achv, 1024, 5, 250, 800, 3, 40, 5000, 300, 9000);
        let mut m = Museum::default();
        let first = list[0].id.clone();
        let second = list[1].id.clone();
        m.swap(&list, 0, 1);
        let ordered = m.ordered(&list);
        assert_eq!(ordered[0].id, second);
        assert_eq!(ordered[1].id, first);
    }

    #[test]
    fn curator_order_is_stable_and_complete() {
        let s = stats();
        let achv: Vec<bool> = vec![true; crate::achv::ACHIEVEMENTS.len()];
        let list = exhibits(&s, &achv, 1024, 5, 250, 800, 3, 40, 5000, 300, 9000);
        let mut m = Museum::default();
        m.swap(&list, 0, 5);
        let ordered = m.ordered(&list);
        assert_eq!(ordered.len(), list.len());
        // Every id present exactly once.
        let mut ids: Vec<String> = ordered.iter().map(|e| e.id.clone()).collect();
        ids.sort();
        let mut want: Vec<String> = list.iter().map(|e| e.id.clone()).collect();
        want.sort();
        assert_eq!(ids, want);
    }
}
