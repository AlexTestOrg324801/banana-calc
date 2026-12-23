// v12: Banana Tycoon — an idle banana empire. Buy buildings with coins,
// they earn passively while you calculate, live weather boosts yields, and
// prestige turns the whole thing into Golden Peels.
//
// Pure logic lives here; pixels/sound wiring lives in v12fx + v10hub.
use serde::{Deserialize, Serialize};

/// One building type on the empire shelf.
pub struct BuildingDef {
    pub name: &'static str,
    pub emoji: &'static str,
    /// Cost of the first unit, in coins.
    pub base_cost: i64,
    /// Coins per second per unit, before multipliers.
    pub rate: i64,
}

/// The six empire buildings, cheapest first.
pub const BUILDINGS: [BuildingDef; 6] = [
    BuildingDef { name: "Banana Farm", emoji: "\u{1f33e}", base_cost: 50, rate: 1 },
    BuildingDef { name: "Smoothie Stand", emoji: "\u{1f964}", base_cost: 150, rate: 3 },
    BuildingDef { name: "Peel Refinery", emoji: "\u{1f3ed}", base_cost: 450, rate: 8 },
    BuildingDef { name: "Monkey Cafe", emoji: "\u{1f412}", base_cost: 1200, rate: 20 },
    BuildingDef { name: "Butter Factory", emoji: "\u{1f9c8}", base_cost: 3200, rate: 50 },
    BuildingDef { name: "Golden Temple", emoji: "\u{1f3db}", base_cost: 9000, rate: 130 },
];

/// Cost growth per unit owned: base * GROWTH^n, floored to coins.
pub const GROWTH: f64 = 1.35;

/// Offline income runs at half rate and is capped at this many hours.
pub const OFFLINE_CAP_SECS: i64 = 8 * 3600;
pub const OFFLINE_RATE: f64 = 0.5;

/// Prestige: golden peels owed = floor(sqrt(empire lifetime / PRESTIGE_DIV)).
pub const PRESTIGE_DIV: i64 = 1000;
/// Each golden peel boosts income by this much (additive).
pub const PEEL_BONUS: f64 = 0.10;

/// Cost of the next unit of building `i` given `owned` units.
pub fn cost(i: usize, owned: u32) -> i64 {
    let def = &BUILDINGS[i.min(BUILDINGS.len() - 1)];
    let g = GROWTH.powf(owned as f64);
    (def.base_cost as f64 * g).floor() as i64
}

/// Weather + prestige multiplier on raw income.
///
/// `peel_demand` and `slipperiness` are 0..=100 forecast meters; no signal
/// means a plain 1.0x. Golden Peels add +10% each, additive.
pub fn income_mult(demand: u8, slip: u8, peels: u32) -> f64 {
    1.0 + demand as f64 / 250.0 + slip as f64 / 500.0 + peels as f64 * PEEL_BONUS
}

/// Raw coins/sec from owned buildings, before multipliers.
pub fn raw_rate(owned: &[u32; BUILDINGS.len()]) -> i64 {
    let mut r = 0;
    for i in 0..BUILDINGS.len() {
        r += owned[i] as i64 * BUILDINGS[i].rate;
    }
    r
}

/// Effective coins/sec after weather + peel multipliers (floored, min 0).
pub fn eff_rate(owned: &[u32; BUILDINGS.len()], demand: u8, slip: u8, peels: u32) -> i64 {
    let m = income_mult(demand, slip, peels);
    let v = raw_rate(owned) as f64 * m;
    if v <= 0.0 {
        0
    } else {
        v.floor() as i64
    }
}

/// Golden peels a player would gain by prestiging with this much empire
/// lifetime income. Never negative.
pub fn prestige_gain(empire_lifetime: i64) -> u32 {
    if empire_lifetime <= 0 {
        return 0;
    }
    let g = ((empire_lifetime as f64 / PRESTIGE_DIV as f64).sqrt()).floor();
    g as u32
}

/// Offline earnings for `elapsed` secs at half rate, capped.
pub fn offline_earn(elapsed_secs: i64, rate_per_sec: i64) -> i64 {
    if elapsed_secs <= 0 || rate_per_sec <= 0 {
        return 0;
    }
    let secs = elapsed_secs.min(OFFLINE_CAP_SECS);
    ((rate_per_sec as f64 * secs as f64 * OFFLINE_RATE).floor()) as i64
}

/// The persisted empire state.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Tycoon {
    /// Units owned per building (index-aligned with BUILDINGS).
    pub owned: [u32; BUILDINGS.len()],
    /// Un-collected income waiting in the vault.
    pub bank: i64,
    /// Fractional coin accumulator so small rates still pay out.
    pub bank_frac: f64,
    /// Lifetime coins the empire has ever earned (prestige math).
    pub empire_lifetime: i64,
    /// Prestige currency: +10% income each.
    pub golden_peels: u32,
    /// How many times the empire has been reborn.
    pub prestiges: u32,
    /// Last-seen unix seconds, for offline income.
    pub last_seen: i64,
}

impl Default for Tycoon {
    fn default() -> Self {
        Self {
            owned: [0; BUILDINGS.len()],
            bank: 0,
            bank_frac: 0.0,
            empire_lifetime: 0,
            golden_peels: 0,
            prestiges: 0,
            last_seen: 0,
        }
    }
}

impl Tycoon {
    pub fn new() -> Self {
        Self::default()
    }

    /// Total buildings owned (for UI flair).
    pub fn total_units(&self) -> u32 {
        self.owned.iter().sum()
    }

    /// Advance passive income. `dt` in seconds; multipliers precomputed by
    /// the caller (weather changes rarely, so it passes eff_rate in).
    pub fn tick(&mut self, dt: f32, eff_rate_per_sec: i64) {
        if eff_rate_per_sec <= 0 || dt <= 0.0 {
            return;
        }
        let gain = eff_rate_per_sec as f64 * dt as f64;
        let total = self.bank_frac + gain;
        let whole = total.floor() as i64;
        self.bank_frac = total - whole as f64;
        self.bank = self.bank.saturating_add(whole);
        self.empire_lifetime = self.empire_lifetime.saturating_add(whole);
    }

    /// Empty the vault into the player's wallet. Returns coins collected.
    pub fn collect(&mut self) -> i64 {
        let got = std::mem::take(&mut self.bank);
        self.bank_frac = 0.0;
        got
    }

    /// Buy one unit of building `i` if affordable. Returns true on success.
    pub fn buy(&mut self, i: usize, wallet: &mut crate::economy::Wallet) -> bool {
        if i >= BUILDINGS.len() {
            return false;
        }
        let c = cost(i, self.owned[i]);
        if !wallet.spend(c) {
            return false;
        }
        self.owned[i] += 1;
        true
    }

    /// Prestige: reset buildings + bank, bank the golden peels.
    /// Returns the peels gained (0 if nothing to gain).
    pub fn prestige(&mut self) -> u32 {
        let gain = prestige_gain(self.empire_lifetime);
        if gain == 0 {
            return 0;
        }
        self.owned = [0; BUILDINGS.len()];
        self.bank = 0;
        self.bank_frac = 0.0;
        self.empire_lifetime = 0;
        self.golden_peels += gain;
        self.prestiges += 1;
        gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_units_cost_base_price() {
        assert_eq!(cost(0, 0), 50);
        assert_eq!(cost(5, 0), 9000);
    }

    #[test]
    fn costs_grow_by_growth_factor() {
        let c1 = cost(0, 1);
        let c2 = cost(0, 2);
        assert_eq!(c1, 67); // 50 * 1.35 = 67.5 -> 67
        assert_eq!(c2, 91); // 50 * 1.35^2 = 91.125 -> 91
        assert!(c2 > c1);
    }

    #[test]
    fn raw_rate_sums_buildings() {
        let owned = [2, 1, 0, 0, 0, 0];
        // 2 farms * 1 + 1 smoothie * 3 = 5
        assert_eq!(raw_rate(&owned), 5);
        let owned2 = [0, 0, 0, 0, 0, 1];
        assert_eq!(raw_rate(&owned2), 130);
    }

    #[test]
    fn no_signal_multiplier_is_one_plus_peels() {
        // demand=0, slip=0 -> 1.0 + peels*0.1
        assert!((income_mult(0, 0, 0) - 1.0).abs() < 1e-9);
        assert!((income_mult(0, 0, 3) - 1.3).abs() < 1e-9);
    }

    #[test]
    fn weather_boosts_income() {
        let base = income_mult(0, 0, 0);
        let rainy = income_mult(100, 50, 0);
        assert!(rainy > base);
        // 1 + 100/250 + 50/500 = 1.5
        assert!((rainy - 1.5).abs() < 1e-9);
    }

    #[test]
    fn eff_rate_floors_and_scales() {
        let owned = [1, 0, 0, 0, 0, 0]; // 1 coin/sec raw
        assert_eq!(eff_rate(&owned, 0, 0, 0), 1);
        assert_eq!(eff_rate(&owned, 50, 0, 0), 1); // 1.2 -> floor 1
        assert_eq!(eff_rate(&owned, 0, 0, 10), 2); // 2.0 -> 2
        assert_eq!(eff_rate(&[0; 6], 100, 100, 9), 0); // nothing owned
    }

    #[test]
    fn tick_accumulates_whole_coins() {
        let mut t = Tycoon::new();
        t.tick(0.5, 2); // 1 coin
        assert_eq!(t.bank, 1);
        assert!((t.bank_frac - 0.0).abs() < 1e-9);
        t.tick(0.25, 2); // +0.5 -> stays fractional
        assert_eq!(t.bank, 1);
        t.tick(0.25, 2); // +0.5 -> crosses to 2
        assert_eq!(t.bank, 2);
        assert_eq!(t.empire_lifetime, 2);
    }

    #[test]
    fn tick_ignores_nonpositive() {
        let mut t = Tycoon::new();
        t.tick(1.0, 0);
        t.tick(-1.0, 5);
        assert_eq!(t.bank, 0);
        assert_eq!(t.empire_lifetime, 0);
    }

    #[test]
    fn collect_empties_vault() {
        let mut t = Tycoon::new();
        t.bank = 42;
        t.bank_frac = 0.5;
        assert_eq!(t.collect(), 42);
        assert_eq!(t.bank, 0);
        assert!((t.bank_frac).abs() < 1e-9);
    }

    #[test]
    fn buy_spends_and_increments() {
        let mut t = Tycoon::new();
        let mut w = crate::economy::Wallet::new();
        w.earn(60);
        assert!(t.buy(0, &mut w));
        assert_eq!(t.owned[0], 1);
        assert_eq!(w.coins, 60 - 50);
        // next farm costs 67, wallet has 10 -> refused
        assert!(!t.buy(0, &mut w));
        assert_eq!(t.owned[0], 1);
        assert_eq!(w.coins, 10);
    }

    #[test]
    fn buy_rejects_bad_index() {
        let mut t = Tycoon::new();
        let mut w = crate::economy::Wallet::new();
        w.earn(1_000_000);
        assert!(!t.buy(99, &mut w));
        assert_eq!(w.coins, 1_000_000);
    }

    #[test]
    fn prestige_gain_matches_sqrt_rule() {
        assert_eq!(prestige_gain(0), 0);
        assert_eq!(prestige_gain(999), 0); // below one peel
        assert_eq!(prestige_gain(1000), 1);
        assert_eq!(prestige_gain(4000), 2);
        assert_eq!(prestige_gain(9000), 3);
    }

    #[test]
    fn prestige_resets_and_grants() {
        let mut t = Tycoon::new();
        t.owned = [3, 1, 0, 0, 0, 0];
        t.bank = 500;
        t.empire_lifetime = 4000;
        let gain = t.prestige();
        assert_eq!(gain, 2);
        assert_eq!(t.owned, [0; 6]);
        assert_eq!(t.bank, 0);
        assert_eq!(t.empire_lifetime, 0);
        assert_eq!(t.golden_peels, 2);
        assert_eq!(t.prestiges, 1);
        // peels boost income: 1 raw with 2 peels -> 1.2 -> 1
        let owned = [1, 0, 0, 0, 0, 0];
        assert_eq!(eff_rate(&owned, 0, 0, t.golden_peels), 1);
    }

    #[test]
    fn prestige_nothing_to_gain() {
        let mut t = Tycoon::new();
        t.empire_lifetime = 500;
        assert_eq!(t.prestige(), 0);
        assert_eq!(t.prestiges, 0);
    }

    #[test]
    fn offline_earn_half_rate_and_cap() {
        assert_eq!(offline_earn(0, 10), 0);
        assert_eq!(offline_earn(-5, 10), 0);
        assert_eq!(offline_earn(100, 10), 500); // 100 * 10 * 0.5
        // cap: 8h = 28800s at 10/s half rate = 144000
        assert_eq!(offline_earn(999_999, 10), 144_000);
        assert_eq!(offline_earn(OFFLINE_CAP_SECS, 10), 144_000);
    }

    #[test]
    fn default_is_fresh() {
        let t = Tycoon::new();
        assert_eq!(t.total_units(), 0);
        assert_eq!(t.bank, 0);
        assert_eq!(t.golden_peels, 0);
    }
}
