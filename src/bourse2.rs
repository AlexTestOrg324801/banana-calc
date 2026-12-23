// v14: Bourse 2.0 — Banana News Network \u{1f4f0} \u{1f4c8}
// The market got a news desk. Random headlines shock individual asset prices
// (and flash on the ticker), the portfolio gets its own value history for a
// sparkline, and every day an anonymous "insider ape" posts a tip. The ape is
// wrong more often than right. That is the product.
use serde::{Deserialize, Serialize};

/// How many portfolio-value points the sparkline keeps.
pub const PORTFOLIO_HISTORY_MAX: usize = 60;

/// A single news event.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NewsItem {
    pub headline: String,
    /// Asset index in crate::bourse::ASSETS.
    pub asset: usize,
    /// +1 pump, -1 dump.
    pub direction: i32,
    /// Price multiplier applied to the asset (e.g. 1.12 = +12%).
    pub shock: f64,
}

/// The static headline pool. Each entry: (template, asset, direction, shock).
/// Templates may contain `{sym}` (the asset ticker) and `{pct}`.
pub const HEADLINES: &[(&str, usize, i32, f64)] = &[
    ("Monkey blockade at the {sym} docks!", 0, 1, 1.12),
    ("Peel shortage rumored — {sym} climbers.", 0, -1, 0.88),
    ("SLIP analysts stunned by squeaky floors report.", 1, 1, 1.10),
    ("Butter futures spill; {sym} slides with it.", 1, -1, 0.90),
    ("PEEL & Peel Corp unveils self-peeling app.", 2, 1, 1.18),
    ("Insider peeling at PEEL & Peel under review.", 2, -1, 0.85),
    ("Monkey United signs a banana futures pact.", 3, 1, 1.14),
    ("Banana embargo threatens Monkey United exports.", 3, -1, 0.87),
    ("Mystery buyer sweeps the {sym} order book.", 0, 1, 1.08),
    ("Slipperiness Index hits record highs.", 1, 1, 1.09),
    ("PEEL dividends suspended for 'peel-itical reasons'.", 2, -1, 0.92),
    ("MONK CEO spotted riding a butter barricade.", 3, 1, 1.07),
    ("Banana futures glitch: traders report 'vibes'.", 0, -1, 0.94),
    ("Floor at the Bourse is suddenly very slippery.", 1, -1, 0.93),
    ("Rumor: a golden peel funds a PEEL buyout.", 2, 1, 1.15),
];

/// Deterministically pick a headline index for a seed.
pub fn pick_news(seed: u32) -> usize {
    let s = seed as u64;
    // xorshift64 for a decent spread without pulling in rand.
    let mut h = s | 1;
    h ^= h << 13;
    h ^= h >> 7;
    h ^= h << 17;
    (h % HEADLINES.len() as u64) as usize
}

/// Build a NewsItem from the pool entry `idx`.
pub fn news_item(idx: usize) -> NewsItem {
    let (tpl, asset, dir, shock) = HEADLINES[idx % HEADLINES.len()];
    let sym = crate::bourse::ASSETS[asset].sym;
    let pct = ((shock - 1.0).abs() * 100.0).round() as i64;
    NewsItem {
        headline: tpl.replace("{sym}", sym).replace("{pct}", &format!("{}%", pct)),
        asset,
        direction: dir,
        shock,
    }
}

/// Apply a news shock to a price array (in place), clamped like the bourse.
pub fn apply_shock(prices: &mut [f64; crate::bourse::N_ASSETS], item: &NewsItem) {
    let i = item.asset.min(crate::bourse::N_ASSETS - 1);
    prices[i] = (prices[i] * item.shock).clamp(crate::bourse::MIN_PRICE, crate::bourse::MAX_PRICE);
}

/// Rolling ticker of recent headlines (newest last), capped.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Ticker {
    pub items: Vec<NewsItem>,
}

impl Ticker {
    pub const MAX: usize = 5;

    pub fn push(&mut self, item: NewsItem) {
        self.items.push(item);
        if self.items.len() > Self::MAX {
            let drop = self.items.len() - Self::MAX;
            self.items.drain(0..drop);
        }
    }
}

/// Portfolio value history (one point per recorded sample), capped.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct PortfolioHistory {
    pub points: Vec<i64>,
}

impl PortfolioHistory {
    pub fn push(&mut self, value: i64) {
        self.points.push(value);
        if self.points.len() > PORTFOLIO_HISTORY_MAX {
            let drop = self.points.len() - PORTFOLIO_HISTORY_MAX;
            self.points.drain(0..drop);
        }
    }
}

/// The daily insider ape tip.
#[derive(Clone, Serialize, Deserialize)]
pub struct ApeTip {
    /// Day number the tip was posted for.
    pub day: i64,
    /// Asset index being tipped.
    pub asset: usize,
    /// +1 = "to the moon", -1 = "she's cooked".
    pub direction: i32,
    /// Price at tip time (for resolution).
    pub entry_price: f64,
    /// Resolution: Some(true) hit, Some(false) miss, None = still open.
    pub resolved: Option<bool>,
    /// Running accuracy stats.
    pub hits: u32,
    pub misses: u32,
}

/// Deterministically pick today's tip (asset, direction) from day + seed.
pub fn tip_for_day(day: i64, seed: u64) -> (usize, i32) {
    let mut h = seed ^ (day as u64).wrapping_mul(0xd1b5_4a32_7119_2dbe);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    let asset = (h % crate::bourse::N_ASSETS as u64) as usize;
    let direction = if (h >> 8) & 1 == 1 { 1 } else { -1 };
    (asset, direction)
}

/// Resolve a tip: did the price end the day moving in the tipped direction?
/// Exactly-flat counts as a miss (the ape owes excitement).
pub fn resolve_tip(entry_price: f64, end_price: f64, direction: i32) -> bool {
    if direction > 0 {
        end_price > entry_price
    } else {
        end_price < entry_price
    }
}

/// Bourse 2.0 persisted state.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Bourse2 {
    pub ticker: Ticker,
    pub portfolio: PortfolioHistory,
    /// Today's tip, if posted.
    pub tip: Option<ApeTip>,
    /// Lifetime ape accuracy.
    pub ape_hits: u32,
    pub ape_misses: u32,
    /// Seed source for news picks (bumped on each pick).
    pub seed: u32,
    /// Last day we posted/resolved a tip.
    pub tip_day: i64,
    /// Seconds accumulator toward the next news shock.
    #[serde(default)]
    pub news_t: f32,
}

impl Bourse2 {
    pub fn accuracy(&self) -> f64 {
        let total = self.ape_hits + self.ape_misses;
        if total == 0 {
            0.0
        } else {
            self.ape_hits as f64 / total as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn news_pick_is_deterministic_and_in_range() {
        let a = pick_news(777);
        let b = pick_news(777);
        assert_eq!(a, b);
        assert!(a < HEADLINES.len());
        // Different seeds can (but need not always) differ; just check range.
        for s in [1, 2, 3, 42, 9999] {
            assert!(pick_news(s) < HEADLINES.len());
        }
    }

    #[test]
    fn news_item_fills_template() {
        let item = news_item(0);
        assert!(item.headline.contains("BANAN"));
        assert!(!item.headline.contains("{sym}"));
        assert_eq!(item.asset, 0);
        assert_eq!(item.direction, 1);
    }

    #[test]
    fn shock_applies_to_target_only() {
        let mut prices = [100.0f64; crate::bourse::N_ASSETS];
        let item = NewsItem {
            headline: "test".into(),
            asset: 2,
            direction: 1,
            shock: 1.2,
        };
        apply_shock(&mut prices, &item);
        assert!((prices[2] - 120.0).abs() < 1e-9);
        assert!((prices[0] - 100.0).abs() < 1e-9);
        assert!((prices[1] - 100.0).abs() < 1e-9);
        assert!((prices[3] - 100.0).abs() < 1e-9);
    }

    #[test]
    fn shock_clamps() {
        let mut prices = [1.0f64; crate::bourse::N_ASSETS];
        let item = NewsItem {
            headline: "dump".into(),
            asset: 0,
            direction: -1,
            shock: 0.5,
        };
        apply_shock(&mut prices, &item);
        assert!(prices[0] >= crate::bourse::MIN_PRICE);
    }

    #[test]
    fn portfolio_history_caps() {
        let mut h = PortfolioHistory::default();
        for i in 0..(PORTFOLIO_HISTORY_MAX + 25) {
            h.push(i as i64);
        }
        assert_eq!(h.points.len(), PORTFOLIO_HISTORY_MAX);
        assert_eq!(h.points[0], 25);
        assert_eq!(h.points[PORTFOLIO_HISTORY_MAX - 1], (PORTFOLIO_HISTORY_MAX + 24) as i64);
    }

    #[test]
    fn ticker_caps() {
        let mut t = Ticker::default();
        for _ in 0..10 {
            t.push(news_item(0));
        }
        assert_eq!(t.items.len(), Ticker::MAX);
    }

    #[test]
    fn tip_determinism_and_accuracy() {
        let (a1, d1) = tip_for_day(42, 999);
        let (a2, d2) = tip_for_day(42, 999);
        assert_eq!((a1, d1), (a2, d2));
        assert!(a1 < crate::bourse::N_ASSETS);
        assert!(d1 == 1 || d1 == -1);

        let mut b = Bourse2::default();
        assert_eq!(b.accuracy(), 0.0);
        b.ape_hits = 3;
        b.ape_misses = 1;
        assert!((b.accuracy() - 0.75).abs() < 1e-9);
    }

    #[test]
    fn tip_resolution() {
        assert!(resolve_tip(100.0, 110.0, 1));
        assert!(!resolve_tip(100.0, 90.0, 1));
        assert!(resolve_tip(100.0, 90.0, -1));
        assert!(!resolve_tip(100.0, 100.0, -1)); // flat = miss
    }
}
