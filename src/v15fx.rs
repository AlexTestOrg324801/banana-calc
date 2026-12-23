// v15 feature wiring: Banana Caves (\u{26cf}\u{fe0f}), Banana Casino (\u{1f3b0}),
// Banana Codex (\u{1f4d6}). Caves and casino are player-driven (their hub tabs
// handle wallet banking); this file steps the codex sync — a periodic scan
// that pages the encyclopedia as the banana-verse grows around you.
use crate::app::BananaCalc;
use eframe::egui::Context;

/// Seconds between codex scans.
pub const CODEX_SECS: f32 = 3.0;

/// Frame step for all v15 features.
pub fn step_v15(c: &mut BananaCalc, _ctx: &Context, dt: f32) {
    c.codex_t += dt;
    if c.codex_t >= CODEX_SECS {
        c.codex_t = 0.0;
        sync_codex(c);
    }
}

/// Snapshot the whole game into the codex's Facts.
pub fn build_facts(c: &BananaCalc) -> crate::codex::Facts {
    crate::codex::Facts {
        calcs: c.stats.calcs,
        max_streak: c.stats.max_streak,
        div_zeros: c.stats.div_zero,
        fish_total: c.fishing.total,
        coins: c.wallet.coins,
        coins_lifetime: c.wallet.lifetime,
        deepest: c.caves.deepest,
        artifacts: c.caves.artifacts.len(),
        cave_runs: c.caves.runs,
        cave_deaths: c.caves.deaths,
        spins: c.casino.spins,
        jackpots: c.casino.jackpots,
        wagered: c.casino.wagered,
        bourse_profit: c.bourse.lifetime_profit,
        tycoon_lifetime: c.tycoon.empire_lifetime,
        td_wave: c.td.best_wave,
        g2048_best: c.game2048.best,
        rhythm_best: c.rhythm_board.entries.first().map(|e| e.score).unwrap_or(0),
        care_best: c.peely_life.care.best,
        dreams: c.peely_life.journal.dreams.len(),
        achievements: c.achievements.unlocked.iter().filter(|u| **u).count(),
    }
}

/// Scan + page the codex. Returns pages newly unlocked.
pub fn sync_codex(c: &mut BananaCalc) -> usize {
    let facts = build_facts(c);
    let newly = c.codex.sync(&facts);
    if newly > 0 {
        let plural = if newly == 1 { "" } else { "s" };
        c.coin_msg = Some(format!(
            "\u{1f4d6} codex: {} new page{} unlocked! ({} / {})",
            newly,
            plural,
            c.codex.unlocked_count(),
            crate::codex::ENTRIES.len()
        ));
    }
    newly
}
