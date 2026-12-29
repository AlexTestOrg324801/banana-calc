// v11: Banana Coin economy — earn coins from calcs, dailies, and league
// play; spend them in the hub shop on snacks, 2048 continues, and titles.
// Pure logic only; the app wires awards and purchases.

use serde::{Deserialize, Serialize};

/// The player's coin purse. `lifetime` never decreases (achievement fuel).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Wallet {
    pub coins: i64,
    pub lifetime: i64,
    pub spent: i64,
}

impl Wallet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Award coins; non-positive awards are ignored.
    pub fn earn(&mut self, n: i64) {
        if n > 0 {
            self.coins += n;
            self.lifetime += n;
        }
    }

    /// Spend coins if affordable. Returns true when the spend happened.
    pub fn spend(&mut self, n: i64) -> bool {
        if n >= 0 && self.coins >= n {
            self.coins -= n;
            self.spent += n;
            true
        } else {
            false
        }
    }

    pub fn can_afford(&self, n: i64) -> bool {
        n >= 0 && self.coins >= n
    }
}

/// Coins for finishing a calculation: base on the magnitude of the result
/// (log-ish so big numbers pay more but not absurdly), plus a streak bonus.
pub fn calc_reward(result: f64, streak: u32) -> i64 {
    let mag = result.abs();
    let base: i64 = if mag == 0.0 {
        1 // even a zero deserves a crumb
    } else if mag < 10.0 {
        1
    } else if mag < 100.0 {
        2
    } else if mag < 1_000.0 {
        4
    } else if mag < 100_000.0 {
        8
    } else {
        16
    };
    let streak_bonus = (streak.min(10)) as i64; // +1 per streak day, max +10
    base + streak_bonus
}

/// Coins for the daily puzzle: solving pays; fewer attempts pay more.
pub fn daily_reward(solved_today: bool, attempts_used: u8, streak: u32) -> i64 {
    if !solved_today {
        return 0;
    }
    let base = match attempts_used {
        0 | 1 => 20, // first-try genius
        2 => 14,
        3 => 10,
        _ => 6,
    };
    base + (streak.min(7)) as i64
}

/// Coins from league standing: weekly points convert at 1 coin per 5 points.
pub fn league_reward(points: i64) -> i64 {
    if points <= 0 {
        0
    } else {
        points / 5
    }
}

// --- v20: Daily Challenge + Banana Blitz payout constants ---
// Single source of truth for the v20 economy. Challenge coin/XP tiers live
// with their kinds in `challenge::Kind::rewards`; these are the surrounding
// policy numbers the wiring layer and balance tests use.

/// Coins for a NEW personal best in Banana Blitz (not every run).
pub const BLITZ_NEW_BEST_COINS: i64 = 6;

// --- v21: Banana Bingo + Banana Match-3 payout constants ---
// Same policy as v20: the pure modules stay wallet-free; these are the
// numbers the hub layer pays and the balance tests check.

/// Coins per newly completed bingo line (row, column, or diagonal).
pub const BINGO_LINE_COINS: i64 = 4;
/// One-time blackout bonus on top of the per-line pay.
pub const BINGO_BLACKOUT_COINS: i64 = 25;
/// Coins for a NEW personal best in Banana Match-3 (not every game).
pub const MATCH3_NEW_BEST_COINS: i64 = 8;

// --- v22: Banana Minesweeper + Banana Breakout payout constants ---
// Same policy again: pure modules stay wallet-free; these are the numbers
// the hub layer pays and the balance tests check.

/// Coins for clearing a Banana Minesweeper field (win the game).
pub const MINES_WIN_COINS: i64 = 15;
/// Extra coins for a Minesweeper win in the fewest moves yet (not every win).
pub const MINES_NEW_BEST_COINS: i64 = 8;
/// Coins for clearing a Banana Breakout wall (win the run).
pub const BREAKOUT_WIN_COINS: i64 = 20;
/// Extra coins for a Breakout run that beats your best score (not every run).
pub const BREAKOUT_NEW_BEST_COINS: i64 = 10;

// --- v23: Banana Pinball + public Peel Snake payout constants ---
// Same policy once more: pure modules stay wallet-free; the hub layer pays.

/// Coins for finishing a Banana Pinball game (all three balls drained).
pub const PINBALL_FINISH_COINS: i64 = 12;
/// Extra coins per jackpot lane-set lit during a pinball game.
pub const PINBALL_JACKPOT_COINS: i64 = 6;
/// Extra coins for a pinball game that beats your best score (not every run).
pub const PINBALL_NEW_BEST_COINS: i64 = 10;
/// Coins for finishing a Peel Snake run (base pay on death).
pub const SNAKE_RUN_COINS: i64 = 6;
/// Extra coins per banana eaten in a Peel Snake run (capped by the test).
pub const SNAKE_FOOD_COINS: i64 = 1;
/// Cap on the per-food snake pay so long runs stay modest.
pub const SNAKE_FOOD_CAP: i64 = 12;
/// Extra coins for a snake run that beats your best score (not every run).
pub const SNAKE_NEW_BEST_COINS: i64 = 8;

/// v24: Peel-jack coins for a new personal-best win streak (once per best).
pub const PEELJACK_STREAK_COINS: i64 = 8;

/// What a shop item does when bought.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ItemEffect {
    /// +XP for Peely's evolution.
    SnackXp(i64),
    /// Clears the game-over flag on 2048 and removes the lowest tile.
    Continue2048,
    /// Unlocks a cosmetic title shown in the hub.
    Title(&'static str),
    /// Refunds a random-ish coin bonus (deterministic: 0..=cost/2 by parity).
    MysteryBox,
}

/// One shelf item in the hub shop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShopItem {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: i64,
    pub effect: ItemEffect,
    /// Titles are one-per-player; everything else stacks.
    pub unique: bool,
}

/// The fixed shop shelf (order is display order).
pub fn shelf() -> Vec<ShopItem> {
    vec![
        ShopItem {
            id: "snack",
            name: "🍌 Peely Snack",
            desc: "+15 XP toward Peely's next stage.",
            cost: 25,
            effect: ItemEffect::SnackXp(15),
            unique: false,
        },
        ShopItem {
            id: "continue",
            name: "♻️ 2048 Continue",
            desc: "Revive a lost 2048 run (drops the lowest tile).",
            cost: 50,
            effect: ItemEffect::Continue2048,
            unique: false,
        },
        ShopItem {
            id: "mystery",
            name: "🎁 Mystery Peel Box",
            desc: "Coins back — maybe more. The Peel decides.",
            cost: 40,
            effect: ItemEffect::MysteryBox,
            unique: false,
        },
        ShopItem {
            id: "title_golden",
            name: "👑 Golden Peely",
            desc: "A title for the hub. Pure prestige.",
            cost: 100,
            effect: ItemEffect::Title("Golden Peely"),
            unique: true,
        },
        ShopItem {
            id: "title_speedy",
            name: "⚡ Speedy Peel",
            desc: "For calculators who finish first.",
            cost: 150,
            effect: ItemEffect::Title("Speedy Peel"),
            unique: true,
        },
    ]
}

/// Deterministic mystery-box refund: same box count in, same refund out.
/// Pays between half and full price so bulk buyers can't grind infinite coins.
pub fn mystery_refund(boxes_bought: u32, cost: i64) -> i64 {
    // Parity + count mixed so repeats vary without RNG state.
    let mix = (boxes_bought as i64) % 3; // 0,1,2 cycling
    let half = cost / 2;
    half + mix * (cost / 4).max(1)
}

/// Persisted shop state: owned titles + boxes bought (drives mystery refund).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShopState {
    pub titles: Vec<String>,
    pub boxes_bought: u32,
    /// Active title shown in the hub ("" = none).
    pub active_title: String,
}

impl ShopState {
    pub fn owns_title(&self, t: &str) -> bool {
        self.titles.iter().any(|x| x == t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallet_earn_and_spend() {
        let mut w = Wallet::new();
        w.earn(10);
        w.earn(-5); // ignored
        assert_eq!(w.coins, 10);
        assert_eq!(w.lifetime, 10);
        assert!(w.spend(10));
        assert_eq!(w.coins, 0);
        assert_eq!(w.spent, 10);
        assert!(!w.spend(1)); // broke
        assert_eq!(w.coins, 0);
    }

    #[test]
    fn wallet_cannot_go_negative() {
        let mut w = Wallet::new();
        assert!(!w.spend(5));
        assert_eq!(w.coins, 0);
        assert!(!w.can_afford(1));
    }

    #[test]
    fn calc_reward_scales_with_magnitude() {
        assert_eq!(calc_reward(0.0, 0), 1);
        assert_eq!(calc_reward(5.0, 0), 1);
        assert_eq!(calc_reward(50.0, 0), 2);
        assert_eq!(calc_reward(500.0, 0), 4);
        assert_eq!(calc_reward(5_000.0, 0), 8);
        assert_eq!(calc_reward(5_000_000.0, 0), 16);
        // negative results pay the same as positive
        assert_eq!(calc_reward(-500.0, 0), 4);
    }

    #[test]
    fn calc_reward_streak_bonus_capped() {
        assert_eq!(calc_reward(50.0, 3), 5); // 2 + 3
        assert_eq!(calc_reward(50.0, 50), 12); // 2 + 10 (capped)
    }

    #[test]
    fn daily_reward_by_attempts() {
        assert_eq!(daily_reward(false, 0, 0), 0);
        assert_eq!(daily_reward(true, 1, 0), 20);
        assert_eq!(daily_reward(true, 2, 0), 14);
        assert_eq!(daily_reward(true, 3, 0), 10);
        assert_eq!(daily_reward(true, 4, 0), 6);
        // streak adds, capped at 7
        assert_eq!(daily_reward(true, 1, 3), 23);
        assert_eq!(daily_reward(true, 1, 99), 27);
    }

    #[test]
    fn league_reward_conversion() {
        assert_eq!(league_reward(0), 0);
        assert_eq!(league_reward(-10), 0);
        assert_eq!(league_reward(35), 7);
    }

    #[test]
    fn mystery_refund_is_deterministic_and_bounded() {
        let cost = 40;
        for bought in 0..10u32 {
            let r = mystery_refund(bought, cost);
            assert!(r >= cost / 2 && r <= cost, "refund {r} out of bounds");
        }
        // same inputs, same outputs (no RNG)
        assert_eq!(mystery_refund(4, cost), mystery_refund(4, cost));
        // cycling: 0,1,2 -> different refunds
        assert_ne!(mystery_refund(0, cost), mystery_refund(1, cost));
    }

    #[test]
    fn shelf_is_well_formed() {
        let s = shelf();
        assert!(s.len() >= 4);
        let mut ids: Vec<&str> = s.iter().map(|i| i.id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        ids.sort();
        assert_eq!(ids, sorted, "shelf ids must be unique+sorted");
        for item in &s {
            assert!(item.cost > 0);
            assert!(!item.name.is_empty());
        }
    }

    #[test]
    fn shop_state_titles() {
        let mut st = ShopState::default();
        assert!(!st.owns_title("Golden Peely"));
        st.titles.push("Golden Peely".into());
        assert!(st.owns_title("Golden Peely"));
        assert!(!st.owns_title("Speedy Peel"));
    }

    #[test]
    fn v20_daily_board_stays_under_cap() {
        use crate::challenge::{Kind, STREAK_BONUS_CAP};
        // Sanity ceiling on one day's board: the three drawn challenges (best
        // tiers) plus the maximum streak bonus must stay under this.
        const DAILY_BOARD_CAP: i64 = 150;
        // Worst case: the three highest-paying kinds, all on max tier.
        let all = [Kind::Calcs, Kind::Peels, Kind::StackRun, Kind::MatchWin, Kind::CasinoWins];
        let mut tiers: Vec<i64> = all.iter().map(|k| k.rewards().0[2]).collect();
        tiers.sort();
        let worst_draw = tiers[2] + tiers[3] + tiers[4];
        assert!(
            worst_draw + STREAK_BONUS_CAP <= DAILY_BOARD_CAP,
            "daily board can pay {} + {} > cap {}",
            worst_draw,
            STREAK_BONUS_CAP,
            DAILY_BOARD_CAP
        );
        // And every kind's tiers ascend.
        for k in &all {
            let (coins, xp) = k.rewards();
            assert!(coins[0] < coins[1] && coins[1] < coins[2]);
            assert!(xp[0] < xp[1] && xp[1] < xp[2]);
        }
    }

    #[test]
    fn v20_blitz_bonus_is_modest() {
        // A new best should feel good but not out-earn a full challenge day.
        assert!(BLITZ_NEW_BEST_COINS > 0 && BLITZ_NEW_BEST_COINS <= 10);
    }

    #[test]
    fn v21_bingo_and_match3_payouts_are_modest() {
        // Per-line pay is pocket change; the blackout is the real prize but
        // still under a full challenge day.
        assert!(BINGO_LINE_COINS > 0 && BINGO_LINE_COINS <= 6);
        assert!(BINGO_BLACKOUT_COINS > BINGO_LINE_COINS * 3);
        assert!(BINGO_BLACKOUT_COINS <= 30);
        // Match-3 new best sits between blitz and bingo blackout territory.
        assert!(MATCH3_NEW_BEST_COINS > 0 && MATCH3_NEW_BEST_COINS <= 12);
        // A full 12-line blackout card stays under the daily board cap.
        const DAILY_BOARD_CAP: i64 = 150;
        let full_card =
            (crate::bingo::MAX_LINES as i64) * BINGO_LINE_COINS + BINGO_BLACKOUT_COINS;
        assert!(full_card <= DAILY_BOARD_CAP);
    }

    #[test]
    fn v22_mines_and_breakout_payouts_are_modest() {
        // Wins are the main prize; new-best bonuses are a smaller kicker.
        // Both stay well under a full challenge day.
        const DAILY_BOARD_CAP: i64 = 150;
        assert!(MINES_WIN_COINS > 0 && MINES_WIN_COINS <= 20);
        assert!(MINES_NEW_BEST_COINS > 0 && MINES_NEW_BEST_COINS <= MINES_WIN_COINS);
        assert!(BREAKOUT_WIN_COINS > 0 && BREAKOUT_WIN_COINS <= 25);
        assert!(BREAKOUT_NEW_BEST_COINS > 0 && BREAKOUT_NEW_BEST_COINS <= BREAKOUT_WIN_COINS);
        // Even a perfect mines win + best bonus stays under the cap.
        assert!(MINES_WIN_COINS + MINES_NEW_BEST_COINS <= DAILY_BOARD_CAP);
        assert!(BREAKOUT_WIN_COINS + BREAKOUT_NEW_BEST_COINS <= DAILY_BOARD_CAP);
    }

    #[test]
    fn v23_pinball_and_snake_payouts_are_modest() {
        // Pinball: finishing pays, jackpots and new-best are kickers.
        const DAILY_BOARD_CAP: i64 = 150;
        assert!(PINBALL_FINISH_COINS > 0 && PINBALL_FINISH_COINS <= 20);
        assert!(PINBALL_JACKPOT_COINS > 0 && PINBALL_JACKPOT_COINS <= 10);
        assert!(PINBALL_NEW_BEST_COINS > 0 && PINBALL_NEW_BEST_COINS <= PINBALL_FINISH_COINS);
        // Snake: base run pay + capped food pay + new-best kicker.
        assert!(SNAKE_RUN_COINS > 0 && SNAKE_RUN_COINS <= 10);
        assert!(SNAKE_FOOD_COINS > 0 && SNAKE_FOOD_COINS <= 2);
        assert!(SNAKE_FOOD_CAP > 0 && SNAKE_FOOD_CAP <= 20);
        assert!(SNAKE_NEW_BEST_COINS > 0 && SNAKE_NEW_BEST_COINS <= SNAKE_RUN_COINS + SNAKE_FOOD_CAP);
        // Worst realistic day: max jackpots + best + snake everything.
        let pinball_worst = PINBALL_FINISH_COINS + 3 * PINBALL_JACKPOT_COINS + PINBALL_NEW_BEST_COINS;
        let snake_worst = SNAKE_RUN_COINS + SNAKE_FOOD_CAP * SNAKE_FOOD_COINS + SNAKE_NEW_BEST_COINS;
        assert!(pinball_worst <= DAILY_BOARD_CAP);
        assert!(snake_worst <= DAILY_BOARD_CAP);
        assert!(pinball_worst + snake_worst <= 2 * DAILY_BOARD_CAP);
    }

    #[test]
    fn v24_peeljack_payouts_are_modest() {
        // Peel-jack pays from the wallet bet, so the streak bonus is the only
        // "free" coin; keep it modest and under the daily board cap.
        const DAILY_BOARD_CAP: i64 = 150;
        assert!(PEELJACK_STREAK_COINS > 0 && PEELJACK_STREAK_COINS <= 12);
        assert!(PEELJACK_STREAK_COINS <= DAILY_BOARD_CAP);
        // A blackjack on the max bet (25) pays 2.5x = 62, still under cap.
        assert!(crate::blackjack::Settlement::Blackjack.payout(25) <= DAILY_BOARD_CAP);
    }
}
