// v7: Banana Futures — a fake BANANA stock with a live chart. Calculations
// earn peel coins; buy low, sell high; the portfolio's health drives Peely's
// mood. Wall Street, but peel.
use eframe::egui::{self, Color32, Rect, Stroke};

pub const START_PRICE: f64 = 42.0;
pub const START_COINS: f64 = 100.0;
pub const MIN_PRICE: f64 = 3.0;
pub const MAX_PRICE: f64 = 999.0;
pub const TICK_SECS: f32 = 0.8;
pub const HISTORY_MAX: usize = 60;

pub struct Market {
    pub price: f64,
    pub history: Vec<f64>,
    pub coins: f64,
    pub shares: f64,
    /// Total coins spent on currently-held shares (cost basis).
    pub cost: f64,
    pub best_profit: f64,
    pub trades: u32,
    pub tick_t: f32,
    pub seed: u32,
}

impl Default for Market {
    fn default() -> Self {
        Self {
            price: START_PRICE,
            history: vec![START_PRICE; 8],
            coins: START_COINS,
            shares: 0.0,
            cost: 0.0,
            best_profit: 0.0,
            trades: 0,
            tick_t: 0.0,
            seed: 0xba4a4a2u32,
        }
    }
}

impl Market {
    /// Random-walk the price. Returns Some(new_price) when it moved.
    pub fn tick(&mut self, dt: f32) -> Option<f64> {
        self.tick_t += dt;
        if self.tick_t < TICK_SECS {
            return None;
        }
        self.tick_t = 0.0;
        let mut s = self.seed;
        let n = crate::ninja::next_u32(&mut s) as f64 / u32::MAX as f64;
        // Mild drift upward so long-term holders aren't doomed, with fat wiggles.
        let move_ = (n - 0.48) * 0.09;
        self.price = (self.price * (1.0 + move_)).clamp(MIN_PRICE, MAX_PRICE);
        self.history.push(self.price);
        if self.history.len() > HISTORY_MAX {
            self.history.remove(0);
        }
        self.seed = s;
        Some(self.price)
    }

    /// Peel coins earned per calculation (bigger streak = bigger paycheck).
    pub fn earn_for(&self, streak: u32) -> f64 {
        5.0 + streak as f64 * 2.0
    }

    pub fn earn(&mut self, streak: u32) {
        self.coins += self.earn_for(streak);
    }

    /// Buy one share. False if you can't afford it.
    pub fn buy(&mut self) -> bool {
        if self.coins >= self.price {
            self.coins -= self.price;
            self.cost += self.price;
            self.shares += 1.0;
            self.trades += 1;
            true
        } else {
            false
        }
    }

    /// Sell one share. False if you hold none.
    pub fn sell(&mut self) -> bool {
        if self.shares >= 1.0 {
            self.shares -= 1.0;
            // Pro-rate the cost basis out of the books.
            let per_share = self.cost / (self.shares + 1.0);
            self.cost -= per_share;
            let profit = self.price - per_share;
            self.coins += self.price;
            self.best_profit = self.best_profit.max(profit);
            self.trades += 1;
            true
        } else {
            false
        }
    }

    /// Current portfolio value (shares marked to market).
    pub fn value(&self) -> f64 {
        self.shares * self.price
    }

    /// Realized + unrealized P&L since starting.
    pub fn pnl(&self) -> f64 {
        self.coins + self.value() - START_COINS
    }

    /// Draw the price chart + coins/shares readout into rect.
    pub fn draw_chart(&self, painter: &egui::Painter, rect: Rect) {
        let pad = 6.0;
        let inner = Rect::from_min_size(rect.min + egui::vec2(pad, pad), rect.size() - egui::vec2(2.0 * pad, 2.0 * pad));
        painter.rect_filled(rect, 10.0, Color32::from_rgb(24, 20, 34));
        // Price line, normalized to the window's min/max.
        let (lo, hi) = self
            .history
            .iter()
            .fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let span = (hi - lo).max(1.0);
        let n = self.history.len().max(2);
        let up = self.history.last().unwrap_or(&START_PRICE) >= &START_PRICE;
        let line_color = if up {
            Color32::from_rgb(124, 217, 124)
        } else {
            Color32::from_rgb(255, 122, 92)
        };
        for i in 0..self.history.len() - 1 {
            let x0 = inner.min.x + i as f32 / (n - 1) as f32 * inner.width();
            let x1 = inner.min.x + (i + 1) as f32 / (n - 1) as f32 * inner.width();
            let y0 = inner.max.y - (self.history[i] - lo) as f32 / span as f32 * inner.height();
            let y1 = inner.max.y - (self.history[i + 1] - lo) as f32 / span as f32 * inner.height();
            painter.line_segment(
                [egui::pos2(x0, y0), egui::pos2(x1, y1)],
                Stroke::new(2.0, line_color),
            );
        }
        // Readout.
        painter.text(
            rect.min + egui::vec2(8.0, 8.0),
            egui::Align2::LEFT_TOP,
            format!("BANANA  {:.2} {}", self.price, if up { "\u{25b2}" } else { "\u{25bc}" }),
            egui::FontId::monospace(12.0),
            Color32::from_rgb(255, 224, 130),
        );
        painter.text(
            rect.min + egui::vec2(8.0, rect.max.y - 20.0),
            egui::Align2::LEFT_BOTTOM,
            format!(
                "\u{1f4b0} {:.0} coins   \u{1f34c} {:.0} shares   P&L {:+.0}",
                self.coins,
                self.shares,
                self.pnl()
            ),
            egui::FontId::monospace(11.0),
            Color32::from_rgb(200, 200, 210),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_walk_stays_in_bounds() {
        let mut m = Market::default();
        for _ in 0..2000 {
            m.tick(TICK_SECS);
            assert!(m.price >= MIN_PRICE && m.price <= MAX_PRICE);
        }
        assert!(m.history.len() <= HISTORY_MAX);
    }

    #[test]
    fn earn_scales_with_streak() {
        let mut m = Market::default();
        assert_eq!(m.earn_for(0), 5.0);
        assert_eq!(m.earn_for(5), 15.0);
        m.earn(3);
        assert!((m.coins - (START_COINS + 11.0)).abs() < 1e-9);
    }

    #[test]
    fn buy_sell_roundtrip() {
        let mut m = Market::default();
        let price = m.price;
        assert!(m.buy());
        assert!((m.coins - (START_COINS - price)).abs() < 1e-9);
        assert_eq!(m.shares, 1.0);
        assert!(m.sell());
        assert!((m.coins - START_COINS).abs() < 1e-9);
        assert_eq!(m.shares, 0.0);
        assert!((m.pnl()).abs() < 1e-9);
        assert!(!m.sell()); // nothing left to sell
    }

    #[test]
    fn buy_fails_when_broke() {
        let mut m = Market::default();
        m.coins = 1.0;
        assert!(!m.buy());
        assert_eq!(m.shares, 0.0);
    }

    #[test]
    fn profit_tracked_on_good_sell() {
        let mut m = Market::default();
        m.buy();
        m.price = 100.0; // sell high
        assert!(m.sell());
        assert!(m.best_profit > 50.0);
        assert!(m.pnl() > 50.0);
    }
}
