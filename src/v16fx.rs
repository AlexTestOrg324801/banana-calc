// v16 feature wiring: Banana Quest Board, Banana Laboratory, and the Banana
// Space Program. The quest board and lab are player-driven (their hub tabs
// handle accept/turn-in/mixing and wallet banking); this file steps the two
// passive loops — colony income and reagent grants — and builds the quest
// facts snapshot.
use crate::app::BananaCalc;
use eframe::egui::Context;

/// Snapshot of lifetime counters, used to grant reagents by delta.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Tick {
    pub calcs: u64,
    pub fish: u32,
    pub harvest: u32,
    pub deepest: u32,
    pub spins: u32,
    pub mashes: u32,
}

/// Seconds between reagent-grant checks.
pub const REAGENT_SECS: f32 = 5.0;
/// Coins per second are paid out whole; this holds the fraction.
const INCOME_STEP: f32 = 1.0;

/// Frame step for all v16 passive loops.
pub fn step_v16(c: &mut BananaCalc, _ctx: &Context, dt: f32) {
    // --- Space colonies pay idle income ---
    let income = c.space.colony_income();
    if income > 0 {
        c.colony_acc += income as f32 * dt;
        if c.colony_acc >= INCOME_STEP {
            let whole = c.colony_acc as i64;
            c.wallet.earn(whole);
            c.colony_acc -= whole as f32;
        }
    }

    // --- Lab reagents trickle in from everything you do ---
    c.v16_t += dt;
    if c.v16_t >= REAGENT_SECS {
        c.v16_t = 0.0;
        grant_reagents(c);
    }
}

/// Grant reagents proportional to counter deltas since the last tick.
fn grant_reagents(c: &mut BananaCalc) {
    let prev = c.v16_tick;
    let now = Tick {
        calcs: c.stats.calcs,
        fish: c.fishing.total,
        harvest: c.garden.harvested,
        deepest: c.caves.deepest,
        spins: c.casino.spins,
        mashes: c.butter.mashes,
    };
    c.v16_tick = now;

    use crate::lab::Reagent;
    let d_harvest = now.harvest.saturating_sub(prev.harvest);
    let d_fish = now.fish.saturating_sub(prev.fish);
    let d_deepest = now.deepest.saturating_sub(prev.deepest);
    let d_spins = now.spins.saturating_sub(prev.spins);
    let d_mashes = now.mashes.saturating_sub(prev.mashes);
    let d_calcs = now.calcs.saturating_sub(prev.calcs);

    if d_harvest > 0 {
        c.lab.add(Reagent::Sap, d_harvest.min(3));
    }
    if d_fish > 0 {
        c.lab.add(Reagent::Slime, d_fish.min(3));
    }
    if d_deepest > 0 {
        c.lab.add(Reagent::Dew, d_deepest.min(2));
    }
    if d_spins >= 5 {
        c.lab.add(Reagent::Dust, (d_spins / 5).min(3));
    }
    if d_mashes >= 3 {
        c.lab.add(Reagent::Butter, (d_mashes / 3).min(3));
    }
    if d_calcs >= 10 {
        c.lab.add(Reagent::Essence, (d_calcs / 10).min(5) as u32);
    }
}

/// Snapshot the whole game into the quest board's facts.
pub fn build_quest_facts(c: &BananaCalc) -> crate::quests::QuestFacts {
    crate::quests::QuestFacts {
        calcs: c.stats.calcs,
        streak: c.stats.max_streak,
        fish: c.fishing.total,
        cave_depth: c.caves.deepest,
        cave_runs: c.caves.runs,
        spins: c.casino.spins,
        jackpots: c.casino.jackpots,
        harvest: c.garden.harvested,
        coins: c.wallet.lifetime,
        feeds: c.stats.feeds as u32,
        pets: c.stats.pets as u32,
        artifacts: c.caves.artifacts.len(),
        div_zero: c.stats.div_zero,
        hybrids: c.lab.discovered_count() as u32,
        launches: c.space.launches,
    }
}
