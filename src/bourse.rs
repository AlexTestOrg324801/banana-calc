// v13: Banana Bourse \u{1f4c8} — the LIVE STOCK FEED stops being wallpaper.
// Four tradeable assets (BANAN, SLIP, PEEL, MONK) random-walk in real time;
// you buy and sell with banana coins, and your portfolio value feeds a
// multiplier into the Tycoon empire's income. Wall Street, but peel.
use crate::economy::Wallet;

pub const TICK_SECS: f32 = 1.0;
pub const HISTORY_MAX: usize = 40;
pub const MIN_PRICE: f64 = 1.0;
pub const MAX_PRICE: f64 = 9999.0;
/// Portfolio coins for +5% tycoon income (sqrt scaling, capped at +50%).
pub const BONUS_STEP: f64 = 10_000.0;
pub const BONUS_CAP: f64 = 1.5;

pub const N_ASSETS: usize = 4;

pub struct AssetDef {
    pub sym: &'static str,
    pub name: &'static str,
    pub start: f64,
    /// Per-tick random-walk volatility.
    pub vol: f64,
    /// Per-tick drift (positive = gentle climb).
    pub drift: f64,
}

pub const ASSETS: [AssetDef; N_ASSETS] = [
    AssetDef {
        sym: "BANAN",
        name: "Banana Futures",
        start: 42.0,
        vol: 0.06,
        drift: 0.002,
    },
    AssetDef {
        sym: "SLIP",
        name: "Slipperiness Index",
        start: 100.0,
        vol: 0.10,
        drift: 0.0,
    },
    AssetDef {
        sym: "PEEL",
        name: "Peel & Peel Corp",
        start: 7.5,
        vol: 0.14,
        drift: 0.004,
    },
    AssetDef {
        sym: "MONK",
        name: "Monkey United",
        start: 250.0,
        vol: 0.08,
        drift: -0.001,
    },
];

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Bourse {
    /// Current price per asset.
    pub prices: [f64; N_ASSETS],
    /// Price history per asset (oldest first), for sparklines.
    pub history: [Vec<f64>; N_ASSETS],
    /// Shares held per asset.
    pub holdings: [u32; N_ASSETS],
    /// Average cost basis per held share.
    pub avg_cost: [f64; N_ASSETS],
    pub seed: u32,
    tick_t: f32,
    pub trades: u32,
    /// Best single-trade profit (for the hall of flame).
    pub best_profit: i64,
    /// Realized profit across all trades.
    pub lifetime_profit: i64,
}

impl Default for Bourse {
    fn default() -> Self {
        Self::new()
    }
}

impl Bourse {
    pub fn new() -> Self {
        let mut b = Self {
            prices: [0.0; N_ASSETS],
            history: Default::default(),
            holdings: [0; N_ASSETS],
            avg_cost: [0.0; N_ASSETS],
            seed: 0xb0u32 ^ 0x855,
            tick_t: 0.0,
            trades: 0,
            best_profit: 0,
            lifetime_profit: 0,
        };
        for (i, a) in ASSETS.iter().enumerate() {
            b.prices[i] = a.start;
            b.history[i] = vec![a.start; 8];
        }
        b
    }

    /// Random-walk all prices. Returns true when a tick fired.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.tick_t += dt;
        if self.tick_t < TICK_SECS {
            return false;
        }
        self.tick_t = 0.0;
        for i in 0..N_ASSETS {
            let a = &ASSETS[i];
            let n = crate::ninja::next_u32(&mut self.seed) as f64 / u32::MAX as f64;
            let m = (n - 0.5) * 2.0 * a.vol + a.drift;
            self.prices[i] = (self.prices[i] * (1.0 + m)).clamp(MIN_PRICE, MAX_PRICE);
            let h = &mut self.history[i];
            h.push(self.prices[i]);
            if h.len() > HISTORY_MAX {
                h.remove(0);
            }
        }
        true
    }

    /// Percent change vs the oldest visible history point.
    pub fn change_pct(&self, i: usize) -> f64 {
        let h = &self.history[i];
        let old = h.first().copied().unwrap_or(ASSETS[i].start);
        if old <= 0.0 {
            0.0
        } else {
            (self.prices[i] / old - 1.0) * 100.0
        }
    }

    /// Whole-coin cost of one share.
    pub fn buy_price(&self, i: usize) -> i64 {
        self.prices[i].ceil() as i64
    }

    /// Whole-coin proceeds of one share.
    pub fn sell_price(&self, i: usize) -> i64 {
        self.prices[i].floor() as i64
    }

    /// Buy one share with wallet coins. False when unaffordable.
    pub fn buy(&mut self, i: usize, wallet: &mut Wallet) -> bool {
        let cost = self.buy_price(i);
        if !wallet.spend(cost) {
            return false;
        }
        let held = self.holdings[i] as f64;
        let old_cost = self.avg_cost[i];
        self.holdings[i] += 1;
        let n = held + 1.0;
        self.avg_cost[i] = (old_cost * held + cost as f64) / n;
        self.trades += 1;
        true
    }

    /// Sell one share; returns coins gained (0 when nothing held).
    pub fn sell(&mut self, i: usize, wallet: &mut Wallet) -> i64 {
        if self.holdings[i] == 0 {
            return 0;
        }
        let proceeds = self.sell_price(i);
        let profit = proceeds as i64 - self.avg_cost[i].round() as i64;
        self.holdings[i] -= 1;
        if self.holdings[i] == 0 {
            self.avg_cost[i] = 0.0;
        }
        self.lifetime_profit += profit;
        if profit > self.best_profit {
            self.best_profit = profit;
        }
        self.trades += 1;
        wallet.earn(proceeds);
        proceeds
    }

    /// Total portfolio value in coins.
    pub fn portfolio_value(&self) -> i64 {
        let mut v = 0i64;
        for i in 0..N_ASSETS {
            v += (self.holdings[i] as f64 * self.prices[i]).floor() as i64;
        }
        v
    }

    /// Tycoon income multiplier from portfolio wealth: sqrt-scaled,
    /// +5% per sqrt(10k) of portfolio, capped at +50%.
    pub fn income_bonus(&self) -> f64 {
        let v = self.portfolio_value() as f64;
        let bonus = 1.0 + (v / BONUS_STEP).sqrt() * 0.05;
        bonus.min(BONUS_CAP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wallet(coins: i64) -> Wallet {
        let mut w = Wallet::new();
        w.earn(coins);
        w
    }

    #[test]
    fn fresh_bourse_matches_start_prices() {
        let b = Bourse::new();
        for i in 0..N_ASSETS {
            assert!((b.prices[i] - ASSETS[i].start).abs() < 1e-9);
            assert_eq!(b.holdings[i], 0);
            assert_eq!(b.portfolio_value(), 0);
        }
        assert!((b.income_bonus() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn ticks_are_deterministic() {
        let mut a = Bourse::new();
        let mut b = Bourse::new();
        for _ in 0..50 {
            a.tick(0.5);
            b.tick(0.5);
        }
        assert_eq!(a.prices, b.prices);
    }

    #[test]
    fn prices_stay_clamped() {
        let mut b = Bourse::new();
        for _ in 0..5000 {
            b.tick(0.5);
            for i in 0..N_ASSETS {
                assert!(b.prices[i] >= MIN_PRICE);
                assert!(b.prices[i] <= MAX_PRICE);
            }
        }
    }

    #[test]
    fn history_caps_at_max() {
        let mut b = Bourse::new();
        for _ in 0..200 {
            b.tick(0.5);
        }
        for i in 0..N_ASSETS {
            assert!(b.history[i].len() <= HISTORY_MAX);
        }
    }

    #[test]
    fn buy_spends_and_holds() {
        let mut b = Bourse::new();
        let mut w = wallet(10_000);
        assert!(b.buy(0, &mut w));
        assert_eq!(b.holdings[0], 1);
        assert_eq!(w.coins, 10_000 - b.buy_price(0));
        assert_eq!(b.trades, 1);
    }

    #[test]
    fn buy_fails_when_broke() {
        let mut b = Bourse::new();
        let mut w = wallet(0);
        assert!(!b.buy(0, &mut w));
        assert_eq!(b.holdings[0], 0);
        assert_eq!(w.coins, 0);
    }

    #[test]
    fn sell_pays_and_tracks_profit() {
        let mut b = Bourse::new();
        let mut w = wallet(10_000);
        b.buy(2, &mut w); // PEEL ~8 coins
        let before = w.coins;
        let got = b.sell(2, &mut w);
        assert_eq!(b.holdings[2], 0);
        assert_eq!(w.coins, before + got);
        assert_eq!(b.trades, 2);
    }

    #[test]
    fn sell_without_shares_is_noop() {
        let mut b = Bourse::new();
        let mut w = wallet(100);
        assert_eq!(b.sell(0, &mut w), 0);
        assert_eq!(w.coins, 100);
        assert_eq!(b.trades, 0);
    }

    #[test]
    fn portfolio_value_rises_with_holdings() {
        let mut b = Bourse::new();
        let mut w = wallet(100_000);
        for i in 0..N_ASSETS {
            b.buy(i, &mut w);
        }
        assert!(b.portfolio_value() > 0);
        assert!(b.income_bonus() > 1.0);
    }

    #[test]
    fn income_bonus_scales_and_caps() {
        let mut b = Bourse::new();
        assert!((b.income_bonus() - 1.0).abs() < 1e-9);
        // Fake a huge portfolio by pushing holdings up.
        b.holdings = [1_000_000; N_ASSETS];
        assert!((b.income_bonus() - BONUS_CAP).abs() < 1e-9);
        // Moderate portfolio lands between.
        b.holdings = [10; N_ASSETS];
        let mid = b.income_bonus();
        assert!(mid > 1.0 && mid < BONUS_CAP);
    }

    #[test]
    fn change_pct_zero_on_fresh_book() {
        let b = Bourse::new();
        for i in 0..N_ASSETS {
            assert!(b.change_pct(i).abs() < 1e-9);
        }
    }
}