// Theme shop: classic + achievement-gated color themes.
use crate::achv::Stats;
use crate::colors::*;
use crate::fx::lerp_color;
use eframe::egui::Color32;

/// Full UI color scheme. The painter functions (bananas, pet) stay classic
/// yellow; only the UI chrome follows the theme.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub name: &'static str,
    /// Panel background when fresh (lerped toward `ripe` as the calc rots).
    pub panel: Color32,
    pub ripe: Color32,
    pub banana: Color32,
    pub banana_dark: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub cream: Color32,
    pub display_bg: Color32,
    pub tip: Color32,
    pub key_fill: Color32,
    pub key_text: Color32,
    pub op_fill: Color32,
    pub op_text: Color32,
    pub eq_fill: Color32,
    pub eq_text: Color32,
}

/// HSV -> RGB, h in [0,360), s/v in [0,1]. Used for the DISCO cycle.
pub fn hsv_rgb(h: f32, s: f32, v: f32) -> Color32 {
    let c = v * s;
    let hh = (h % 360.0 + 360.0) % 360.0 / 60.0;
    let x = c * (1.0 - ((hh % 2.0) - 1.0).abs());
    let (r, g, b) = match hh as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    Color32::from_rgb(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

const CLASSIC: Theme = Theme {
    name: "Classic",
    panel: BANANA,
    ripe: RIPE_BROWN,
    banana: BANANA,
    banana_dark: BANANA_DARK,
    text: PEEL,
    text_dim: PEEL_LIGHT,
    cream: CREAM,
    display_bg: DISPLAY_BG,
    tip: TIP,
    key_fill: CREAM,
    key_text: PEEL,
    op_fill: BANANA_DARK,
    op_text: PEEL,
    eq_fill: PEEL,
    eq_text: BANANA,
};

const MIDNIGHT: Theme = Theme {
    name: "Midnight Banana",
    panel: Color32::from_rgb(30, 27, 52),
    ripe: Color32::from_rgb(58, 45, 78),
    banana: Color32::from_rgb(255, 224, 102),
    banana_dark: Color32::from_rgb(230, 195, 60),
    text: Color32::from_rgb(240, 236, 255),
    text_dim: Color32::from_rgb(168, 160, 205),
    cream: Color32::from_rgb(245, 240, 255),
    display_bg: Color32::from_rgb(12, 10, 26),
    tip: Color32::from_rgb(70, 60, 120),
    key_fill: Color32::from_rgb(52, 47, 84),
    key_text: Color32::from_rgb(245, 240, 255),
    op_fill: Color32::from_rgb(255, 214, 10),
    op_text: Color32::from_rgb(30, 27, 52),
    eq_fill: Color32::from_rgb(255, 214, 10),
    eq_text: Color32::from_rgb(30, 27, 52),
};

const UNRIPE: Theme = Theme {
    name: "Unripe Green",
    panel: Color32::from_rgb(156, 186, 92),
    ripe: Color32::from_rgb(110, 120, 60),
    banana: Color32::from_rgb(214, 230, 140),
    banana_dark: Color32::from_rgb(180, 200, 100),
    text: Color32::from_rgb(40, 60, 20),
    text_dim: Color32::from_rgb(80, 100, 45),
    cream: Color32::from_rgb(240, 245, 220),
    display_bg: Color32::from_rgb(38, 54, 18),
    tip: Color32::from_rgb(90, 110, 45),
    key_fill: Color32::from_rgb(235, 242, 210),
    key_text: Color32::from_rgb(40, 60, 20),
    op_fill: Color32::from_rgb(110, 135, 55),
    op_text: Color32::from_rgb(240, 245, 220),
    eq_fill: Color32::from_rgb(70, 90, 35),
    eq_text: Color32::from_rgb(214, 230, 140),
};

const FROZEN: Theme = Theme {
    name: "Frozen",
    panel: Color32::from_rgb(214, 232, 242),
    ripe: Color32::from_rgb(150, 175, 195),
    banana: Color32::from_rgb(255, 236, 170),
    banana_dark: Color32::from_rgb(230, 210, 140),
    text: Color32::from_rgb(30, 58, 82),
    text_dim: Color32::from_rgb(90, 120, 145),
    cream: Color32::from_rgb(245, 250, 255),
    display_bg: Color32::from_rgb(18, 38, 58),
    tip: Color32::from_rgb(120, 160, 190),
    key_fill: Color32::from_rgb(250, 252, 255),
    key_text: Color32::from_rgb(30, 58, 82),
    op_fill: Color32::from_rgb(120, 170, 210),
    op_text: Color32::from_rgb(255, 255, 255),
    eq_fill: Color32::from_rgb(40, 90, 140),
    eq_text: Color32::from_rgb(220, 240, 255),
};

const GOLDEN: Theme = Theme {
    name: "Golden",
    panel: Color32::from_rgb(255, 223, 120),
    ripe: Color32::from_rgb(200, 150, 60),
    banana: Color32::from_rgb(255, 240, 170),
    banana_dark: Color32::from_rgb(240, 200, 80),
    text: Color32::from_rgb(90, 60, 10),
    text_dim: Color32::from_rgb(140, 100, 30),
    cream: Color32::from_rgb(255, 250, 225),
    display_bg: Color32::from_rgb(80, 52, 10),
    tip: Color32::from_rgb(255, 215, 0),
    key_fill: Color32::from_rgb(255, 248, 210),
    key_text: Color32::from_rgb(90, 60, 10),
    op_fill: Color32::from_rgb(212, 160, 23),
    op_text: Color32::from_rgb(60, 40, 5),
    eq_fill: Color32::from_rgb(255, 215, 0),
    eq_text: Color32::from_rgb(80, 52, 10),
};

/// All themes in shop order. Index 0 = classic (always available).
pub fn themes() -> Vec<Theme> {
    vec![CLASSIC, MIDNIGHT, UNRIPE, FROZEN, GOLDEN]
}

/// v23: coin-purchasable themes live at indices SHOP_THEME_BASE + i so they
/// can never collide with achievement themes (0-4), DISCO (5), or custom
/// forged themes (6+). Ownership is tracked in the save file.
pub const SHOP_THEME_BASE: usize = 100;

const NEON_JUNGLE: Theme = Theme {
    name: "Neon Jungle",
    panel: Color32::from_rgb(10, 34, 26),
    ripe: Color32::from_rgb(16, 52, 38),
    banana: Color32::from_rgb(57, 255, 136),
    banana_dark: Color32::from_rgb(30, 200, 105),
    text: Color32::from_rgb(220, 255, 235),
    text_dim: Color32::from_rgb(120, 200, 160),
    cream: Color32::from_rgb(18, 46, 34),
    display_bg: Color32::from_rgb(4, 20, 14),
    tip: Color32::from_rgb(0, 255, 213),
    key_fill: Color32::from_rgb(14, 42, 30),
    key_text: Color32::from_rgb(220, 255, 235),
    op_fill: Color32::from_rgb(0, 255, 213),
    op_text: Color32::from_rgb(4, 20, 14),
    eq_fill: Color32::from_rgb(57, 255, 136),
    eq_text: Color32::from_rgb(4, 20, 14),
};

const PAPER_PEEL: Theme = Theme {
    name: "Paper Peel",
    panel: Color32::from_rgb(245, 240, 228),
    ripe: Color32::from_rgb(228, 218, 196),
    banana: Color32::from_rgb(255, 214, 10),
    banana_dark: Color32::from_rgb(230, 185, 20),
    text: Color32::from_rgb(45, 42, 38),
    text_dim: Color32::from_rgb(120, 112, 100),
    cream: Color32::from_rgb(252, 250, 244),
    display_bg: Color32::from_rgb(250, 247, 238),
    tip: Color32::from_rgb(200, 60, 50),
    key_fill: Color32::from_rgb(252, 250, 244),
    key_text: Color32::from_rgb(45, 42, 38),
    op_fill: Color32::from_rgb(45, 42, 38),
    op_text: Color32::from_rgb(252, 250, 244),
    eq_fill: Color32::from_rgb(200, 60, 50),
    eq_text: Color32::from_rgb(252, 250, 244),
};

/// v23: the coin shop's theme lineup, in display order.
pub fn shop_themes() -> Vec<Theme> {
    vec![NEON_JUNGLE, PAPER_PEEL]
}

/// Price of shop theme `i` (coins). First one is the cheap entry point.
pub fn shop_theme_price(i: usize) -> i64 {
    match i {
        0 => 150,
        1 => 100,
        _ => 999,
    }
}

/// Which stats gate each theme (index-aligned with `themes()`).
/// `None` = always available.
pub fn theme_gates() -> Vec<Option<fn(&Stats) -> bool>> {
    vec![
        None,
        Some(|s: &Stats| s.calcs >= 100),
        Some(|s: &Stats| s.peels >= 5),
        Some(|s: &Stats| s.div_zero >= 5),
        Some(|s: &Stats| s.max_result >= 1_000_000.0),
    ]
}

/// Is theme `idx` unlocked for these stats? (DISCO is handled separately.)
pub fn theme_unlocked(idx: usize, stats: &Stats) -> bool {
    match theme_gates().get(idx).copied().flatten() {
        None => true,
        Some(gate) => gate(stats),
    }
}

/// The active theme for a theme index, with DISCO (idx 5) animated by time.
pub fn theme_for(idx: usize, now: std::time::Instant, start: std::time::Instant) -> Theme {
    let base = themes();
    let mut th = match base.get(idx) {
        Some(t) => *t,
        None => {
            // v23: coin-shop themes live at SHOP_THEME_BASE + i.
            if idx >= SHOP_THEME_BASE {
                shop_themes()
                    .get(idx - SHOP_THEME_BASE)
                    .copied()
                    .unwrap_or(CLASSIC)
            } else {
                CLASSIC
            }
        }
    };
    if idx == 5 {
        let t = now.saturating_duration_since(start).as_secs_f32();
        let hue = t * 120.0;
        let panel = hsv_rgb(hue, 0.45, 0.30);
        let banana = hsv_rgb(hue + 40.0, 0.85, 1.0);
        th.panel = panel;
        th.ripe = hsv_rgb(hue + 180.0, 0.5, 0.35);
        th.banana = banana;
        th.banana_dark = hsv_rgb(hue + 40.0, 0.9, 0.8);
        th.text = Color32::WHITE;
        th.text_dim = hsv_rgb(hue + 90.0, 0.4, 0.8);
        th.display_bg = hsv_rgb(hue + 120.0, 0.7, 0.15);
        th.tip = hsv_rgb(hue + 60.0, 0.8, 0.9);
        th.key_fill = hsv_rgb(hue + 200.0, 0.35, 0.25);
        th.key_text = Color32::WHITE;
        th.op_fill = hsv_rgb(hue + 160.0, 0.8, 0.85);
        th.op_text = Color32::BLACK;
        th.eq_fill = hsv_rgb(hue + 300.0, 0.9, 0.95);
        th.eq_text = Color32::BLACK;
    }
    th
}

/// Panel fill for the current ripeness under a theme.
pub fn panel_fill(th: &Theme, ripe_smooth: f32) -> Color32 {
    lerp_color(th.panel, th.ripe, ripe_smooth)
}