// v15: Banana Casino \u{1f3b0} — slots, dice, and a progressive jackpot pot.
// Every spin feeds the pot (10% of the bet); three bananas take it all.
// VIP tiers unlock from lifetime wagering and sweeten every non-jackpot win.
// Pure logic — wallet banking happens in the hub/UI layer.
use serde::{Deserialize, Serialize};

use crate::caves::next_rand;

/// Slot symbols: (emoji, name, triple-pay multiplier). Bananas are special:
/// a triple pays the whole progressive pot instead of a multiplier.
pub const SYMS: &[(&str, &str, i32)] = &[
    ("\u{1f34c}", "Banana", 0),
    ("\u{1f412}", "Monkey", 5),
    ("\u{1f9c8}", "Butter", 8),
    ("\u{1f48e}", "Diamond", 15),
    ("7\u{fe0f}\u{20e3}", "Lucky Seven", 25),
];

/// Reel weights (percent): bananas are everywhere, sevens are rare.
const WEIGHTS: [u64; 5] = [40, 25, 18, 12, 5];

/// The pot starts here and grows with every bet.
pub const POT_BASE: i64 = 100;

/// VIP tiers from lifetime wagering: (name, threshold, payout bonus %).
pub const VIP_TIERS: &[(&str, i64, i32)] = &[
    ("Bronze", 0, 0),
    ("Silver", 1_000, 2),
    ("Gold", 10_000, 5),
    ("Platinum", 50_000, 10),
];

/// Weighted reel pick.
pub fn reel_spin(rng: &mut u64) -> usize {
    let total: u64 = WEIGHTS.iter().sum();
    let mut r = next_rand(rng) % total;
    for (i, w) in WEIGHTS.iter().enumerate() {
        if r < *w {
            return i;
        }
        r -= *w;
    }
    WEIGHTS.len() - 1
}

/// Outcome of one slot spin.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpinResult {
    /// Coins won (0 = loss). Jackpots report the pot that was paid.
    pub win: i64,
    pub jackpot: bool,
    pub label: String,
    /// The three reels, for the UI to show.
    pub reels: [usize; 3],
}

/// Evaluate a spin. `pot` is the current jackpot pot; a triple-banana win
/// takes exactly that much. VIP bonus % sweetens non-jackpot wins.
pub fn spin_with(reels: [usize; 3], bet: i64, pot: i64, vip_bonus_pct: i32) -> SpinResult {
    let [a, b, c] = reels;
    let (win, jackpot, label) = if a == b && b == c {
        if a == 0 {
            (pot, true, "\u{1f38a} JACKPOT! Three bananas — the pot is yours!".into())
        } else {
            let mult = SYMS[a].2 as i64;
            (bet * mult, false, format!("Triple {}! {}x pay.", SYMS[a].1, mult))
        }
    } else if a == b || b == c || a == c {
        (0, false, "Two of a kind — your bet back.".into())
    } else {
        (0, false, "No luck. The cave bananas laugh.".into())
    };
    // VIP bonus applies to non-jackpot wins only.
    let win = if !jackpot && win > 0 && vip_bonus_pct > 0 {
        win + win * vip_bonus_pct as i64 / 100
    } else {
        win
    };
    SpinResult {
        win,
        jackpot,
        label,
        reels,
    }
}

/// Dice bet kinds: (name, payout per 10 of the bet).
pub const DICE_BETS: &[(&str, i64)] = &[
    ("Even Red", 35),  // both even (25%) pays 3.5x
    ("Doubles", 55),   // 1/6 pays 5.5x
    ("Lucky Seven", 55), // 1/6 pays 5.5x
];

/// Roll two dice (1-6 each).
pub fn dice_roll(rng: &mut u64) -> (u8, u8) {
    let d1 = (next_rand(rng) % 6 + 1) as u8;
    let d2 = (next_rand(rng) % 6 + 1) as u8;
    (d1, d2)
}

/// Evaluate a dice bet. Returns coins won (0 = loss).
pub fn dice_payout(kind: usize, d1: u8, d2: u8, bet: i64) -> i64 {
    let per10 = DICE_BETS[kind.min(DICE_BETS.len() - 1)].1;
    let won = match kind {
        0 => d1 % 2 == 0 && d2 % 2 == 0, // Even Red = both dice even
        1 => d1 == d2,
        _ => d1 + d2 == 7, // Lucky Seven
    };
    if won {
        bet * per10 / 10
    } else {
        0
    }
}

/// The casino: pot + lifetime stats.
#[derive(Clone, Serialize, Deserialize)]
pub struct Casino {
    /// Progressive jackpot pot.
    pub pot: i64,
    /// Lifetime coins wagered (drives VIP).
    pub wagered: i64,
    pub spins: u32,
    pub wins: u32,
    pub jackpots: u32,
    pub best_win: i64,
    pub dice_rolls: u32,
    pub rng: u64,
}

impl Default for Casino {
    fn default() -> Self {
        Casino {
            pot: POT_BASE,
            wagered: 0,
            spins: 0,
            wins: 0,
            jackpots: 0,
            best_win: 0,
            dice_rolls: 0,
            rng: 0,
        }
    }
}

impl Casino {
    /// Current VIP tier index (0-3).
    pub fn vip(&self) -> usize {
        let mut tier = 0;
        for (i, (_, threshold, _)) in VIP_TIERS.iter().enumerate() {
            if self.wagered >= *threshold {
                tier = i;
            }
        }
        tier
    }

    /// Payout bonus % for the current VIP tier.
    pub fn vip_bonus_pct(&self) -> i32 {
        VIP_TIERS[self.vip()].2
    }

    /// One slot spin: grows the pot by 10% of the bet, then evaluates.
    /// Jackpots reset the pot to base.
    pub fn spin(&mut self, bet: i64) -> SpinResult {
        if self.rng == 0 {
            self.rng = 0xB0BA7E_u64 ^ (self.spins as u64 + 1);
        }
        let pot_at_spin = self.pot;
        self.pot += bet.max(0) / 10;
        self.wagered += bet.max(0);
        self.spins += 1;
        let reels = [
            reel_spin(&mut self.rng),
            reel_spin(&mut self.rng),
            reel_spin(&mut self.rng),
        ];
        let mut res = spin_with(reels, bet, pot_at_spin, self.vip_bonus_pct());
        if res.jackpot {
            self.jackpots += 1;
            self.pot = POT_BASE;
        }
        if res.win > 0 {
            self.wins += 1;
            self.best_win = self.best_win.max(res.win);
        }
        res
    }

    /// One dice roll: returns (d1, d2, coins won).
    pub fn roll_dice(&mut self, bet: i64, kind: usize) -> (u8, u8, i64) {
        if self.rng == 0 {
            self.rng = 0xD1CE_u64 ^ (self.dice_rolls as u64 + 7);
        }
        self.wagered += bet.max(0);
        self.dice_rolls += 1;
        let (d1, d2) = dice_roll(&mut self.rng);
        let win = dice_payout(kind, d1, d2, bet);
        if win > 0 {
            self.wins += 1;
            self.best_win = self.best_win.max(win);
        }
        (d1, d2, win)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reel_distribution_favors_bananas() {
        let mut rng = 777u64;
        let mut counts = [0u32; 5];
        for _ in 0..5000 {
            counts[reel_spin(&mut rng)] += 1;
        }
        assert!(counts[0] > counts[4], "bananas out-frequent sevens");
        assert!(counts[0] > 1500, "bananas ~40%: {}", counts[0]);
    }

    #[test]
    fn triple_sevens_pay_25x() {
        let res = spin_with([4, 4, 4], 10, 100, 0);
        assert!(!res.jackpot);
        assert_eq!(res.win, 250);
    }

    #[test]
    fn triple_bananas_take_the_pot() {
        let res = spin_with([0, 0, 0], 10, 1234, 0);
        assert!(res.jackpot);
        assert_eq!(res.win, 1234);
    }

    #[test]
    fn two_of_a_kind_is_a_push_and_junk_loses() {
        let push = spin_with([1, 1, 2], 10, 100, 0);
        assert_eq!(push.win, 0);
        assert!(push.label.contains("back"));
        let loss = spin_with([1, 2, 3], 10, 100, 0);
        assert_eq!(loss.win, 0);
        assert!(!loss.jackpot);
    }

    #[test]
    fn vip_bonus_sweetens_non_jackpot_wins_only() {
        let sweet = spin_with([3, 3, 3], 100, 100, 10); // diamond 15x + 10%
        assert_eq!(sweet.win, 1500 + 150);
        let pot_win = spin_with([0, 0, 0], 100, 500, 10);
        assert_eq!(pot_win.win, 500, "jackpot pays pot, no bonus");
    }

    #[test]
    fn pot_grows_with_bets() {
        let mut c = Casino::default();
        assert_eq!(c.pot, POT_BASE);
        for _ in 0..10 {
            c.spin(50);
        }
        assert!(c.pot > POT_BASE, "pot grew: {}", c.pot);
        assert_eq!(c.wagered, 500);
        assert_eq!(c.spins, 10);
    }

    #[test]
    fn jackpot_resets_the_pot() {
        // Triple bananas is ~6.4% per spin; 2000 spins will surely land one.
        let mut c = Casino::default();
        c.rng = 20_261_216;
        c.spin(100);
        let mut seen_jackpot = false;
        for _ in 0..2000 {
            let res = c.spin(100);
            if res.jackpot {
                seen_jackpot = true;
                assert_eq!(c.pot, POT_BASE, "pot resets after jackpot");
                break;
            }
        }
        assert!(seen_jackpot, "a jackpot landed within 2000 spins");
    }

    #[test]
    fn vip_tiers_from_wagering() {
        let mut c = Casino::default();
        assert_eq!(c.vip(), 0);
        c.wagered = 999;
        assert_eq!(c.vip(), 0);
        c.wagered = 1_000;
        assert_eq!(c.vip(), 1);
        c.wagered = 10_000;
        assert_eq!(c.vip(), 2);
        assert_eq!(c.vip_bonus_pct(), 5);
        c.wagered = 50_000;
        assert_eq!(c.vip(), 3);
        assert_eq!(c.vip_bonus_pct(), 10);
    }

    #[test]
    fn dice_payouts_match_the_table() {
        // Even Red: both dice even, 3.5x.
        assert_eq!(dice_payout(0, 2, 4, 100), 350);
        assert_eq!(dice_payout(0, 2, 3, 100), 0);
        // Doubles, 5.5x.
        assert_eq!(dice_payout(1, 5, 5, 100), 550);
        assert_eq!(dice_payout(1, 5, 4, 100), 0);
        // Lucky seven, 5.5x.
        assert_eq!(dice_payout(2, 3, 4, 100), 550);
        assert_eq!(dice_payout(2, 3, 5, 100), 0);
    }

    #[test]
    fn dice_rolls_stay_in_range() {
        let mut rng = 4242u64;
        for _ in 0..2000 {
            let (d1, d2) = dice_roll(&mut rng);
            assert!((1..=6).contains(&d1));
            assert!((1..=6).contains(&d2));
        }
    }

    #[test]
    fn casino_spin_tracks_stats_and_best_win() {
        let mut c = Casino::default();
        c.rng = 31337;
        for _ in 0..50 {
            c.spin(20);
        }
        assert_eq!(c.spins, 50);
        assert_eq!(c.wagered, 1000);
        if c.wins > 0 {
            assert!(c.best_win > 0);
        }
    }
}
