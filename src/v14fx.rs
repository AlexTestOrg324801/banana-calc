// v14 feature wiring: Banana Museum (\u{1f3db}\u{fe0f}), Peely's Daily Life
// (\u{1f319}), Bourse 2.0 / Banana News Network (\u{1f4f0}). Pure logic lives in
// museum.rs / peelylife.rs / bourse2.rs; this file steps the world (news
// shocks, portfolio sampling, the daily ape tip, Peely's sleep + dream + care)
// and hosts the demo hooks. Called from ui.rs after step_v13.
use crate::app::BananaCalc;
use eframe::egui::Context;

/// Seconds between news shocks.
pub const NEWS_SECS: f32 = 20.0;
/// Seconds between portfolio-value samples (finer than news, for the chart).
pub const SAMPLE_SECS: f32 = 5.0;

/// Frame step for all v14 features.
pub fn step_v14(c: &mut BananaCalc, _ctx: &Context, dt: f32) {
    // --- Bourse 2.0: news shocks + portfolio sampling ---
    c.bourse2.news_t += dt;
    c.sample_t += dt;
    if c.sample_t >= SAMPLE_SECS {
        c.sample_t = 0.0;
        let v = c.bourse.portfolio_value();
        c.bourse2.portfolio.push(v);
    }
    if c.bourse2.news_t >= NEWS_SECS {
        c.bourse2.news_t = 0.0;
        fire_news(c);
    }

    // --- Daily ape tip: post it once per day, resolve yesterday's ---
    let day = crate::daily::day_number();
    if c.bourse2.tip_day != day {
        // Resolve any open tip from a previous day against today's prices.
        if let Some(tip) = c.bourse2.tip.take() {
            if tip.resolved.is_none() {
                let end = c.bourse.prices[tip.asset];
                let hit = crate::bourse2::resolve_tip(tip.entry_price, end, tip.direction);
                c.bourse2.ape_hits += hit as u32;
                c.bourse2.ape_misses += (!hit) as u32;
            }
        }
        // Post today's tip.
        let (asset, direction) = crate::bourse2::tip_for_day(day, c.bourse2.seed as u64);
        c.bourse2.tip = Some(crate::bourse2::ApeTip {
            day,
            asset,
            direction,
            entry_price: c.bourse.prices[asset],
            resolved: None,
            hits: 0,
            misses: 0,
        });
        c.bourse2.tip_day = day;
    }

    // --- Peely's Daily Life: sleep window + dream journal + care rollover ---
    let hour = crate::app::local_hour();
    let awake = crate::peelylife::is_awake(hour);
    // Rollover the care streak onto today (clears flags if a day passed).
    c.peely_life.care.rollover(day);
    // On the first frame Peely is awake each day, log a dream.
    if awake && c.peely_life.journal.dreams.last().map(|d| d.day) != Some(day) {
        let seed = (c.stats.calcs as u64) ^ ((c.peely_life.care.best as u64) << 32);
        let text = crate::peelylife::dream_for_day(day, seed, crate::peelylife::DREAMS);
        c.peely_life.journal.record(day, text);
        if !c.sound.muted {
            crate::audio::pet_speak("peely woke up from a very banana dream.");
        }
    }
}

/// Fire one news shock: pick a headline, apply it to the market, log it.
pub fn fire_news(c: &mut BananaCalc) {
    // Advance the seed deterministically, then pick.
    c.bourse2.seed = c.bourse2.seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let idx = crate::bourse2::pick_news(c.bourse2.seed);
    let item = crate::bourse2::news_item(idx);
    crate::bourse2::apply_shock(&mut c.bourse.prices, &item);
    c.bourse2.ticker.push(item.clone());
    if !c.sound.muted {
        // Up news gets a rising sting, down news a falling one.
        if item.direction > 0 {
            crate::orchestra::play_note(880.0);
            crate::orchestra::play_note(1175.0);
        } else {
            crate::orchestra::play_note(330.0);
            crate::orchestra::play_note(220.0);
        }
    }
    crate::audio::pet_speak(&headline_spoken(&item));
    c.maybe_save();
}

/// Shorter spoken version of a headline for the announcer.
fn headline_spoken(item: &crate::bourse2::NewsItem) -> String {
    let sym = crate::bourse::ASSETS[item.asset].sym;
    format!("banana news network: {} {} moved.", item.headline, sym)
}

/// Record a care action (feed or boop) for Peely's daily-life streak.
/// Returns the coin bonus earned (0 unless today just became a full-care day).
pub fn care_event(c: &mut BananaCalc, fed: bool, booped: bool) -> i64 {
    let day = crate::daily::day_number();
    let (bonus, extended) = c.peely_life.care.care_event(day, fed, booped);
    if bonus > 0 {
        c.wallet.earn(bonus);
        c.coin_msg = Some(format!(
            "\u{1f319} care streak x{}! +{} coins",
            c.peely_life.care.streak, bonus
        ));
        if extended && !c.sound.muted {
            crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 110);
        }
        c.maybe_save();
    }
    bonus
}

/// Build the live exhibit list for the museum from current state.
pub fn museum_exhibits(c: &BananaCalc) -> Vec<crate::museum::Exhibit> {
    crate::museum::exhibits(
        &c.stats,
        &c.achievements.unlocked,
        c.game2048.best,
        c.td.best_wave,
        c.td.score,
        c.rhythm_board.entries.first().map(|e| e.score).unwrap_or(0),
        c.fishing.total,
        c.league.points,
        c.tycoon.empire_lifetime,
        c.bourse.lifetime_profit,
        c.wallet.lifetime,
    )
}
