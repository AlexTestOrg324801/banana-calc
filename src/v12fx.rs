// v12 feature wiring: Banana Tycoon (\u{1f3e0}), Recipe Book (\u{1f4d6}),
// Peely Jukebox (\u{1f3b5}). Pure logic lives in tycoon.rs / recipe.rs /
// jukebox.rs; this file turns state into pixels and sound, steps passive
// income + jukebox playback, and hosts the v12sound demo suite.
use crate::app::BananaCalc;
use eframe::egui::{self, Color32};

/// Frame step for all v12 features. Called from ui.rs after step_v8.
pub fn step_v12(c: &mut BananaCalc, ctx: &egui::Context, dt: f32) {
    // --- Banana Tycoon: passive income ticks every frame ---
    // v13: the Banana Bourse portfolio boosts empire income (capped +50%).
    let f = crate::weather::forecast_opt(c.weather.as_ref());
    let base_rate = crate::tycoon::eff_rate(
        &c.tycoon.owned,
        f.peel_demand,
        f.slipperiness,
        c.tycoon.golden_peels,
    );
    let rate = crate::v13fx::tycoon_rate_with_bonus(c, base_rate);
    c.tycoon.tick(dt, rate);
    if c.tycoon.total_units() > 0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(1000));
    }

    // --- Peely Jukebox: playback clock + banana-wave animation ---
    let juke_active = c.jukebox.playing.is_some();
    let fired = c.jukebox.step(dt);
    if !fired.is_empty() && !c.sound.muted {
        for idx in fired {
            crate::orchestra::play_note(crate::orchestra::scale_freq(idx));
        }
    }
    if juke_active {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    } else {
        // Idle: the wave ripples gently so the jukebox always looks alive.
        static FRAME: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let t = n as f32 * 0.016;
        for (i, b) in c.jukebox.wave.iter_mut().enumerate() {
            *b = 0.14 + 0.10 * ((t * 2.0 + i as f32 * 0.55).sin() * 0.5 + 0.5);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }

    // --- Demo sound suite (BANANA_CALC_DEMO=v12sound): the jukebox plays
    // the real Song of the Day, then a custom anthem, with voice lines. ---
    if c.demo_suite_v12 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s): voice intro, song of the day starts, anthem
        // starts, voice outro, final chime.
        let cues = [0.3f32, 1.2, 6.2, 9.8, 11.6];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => {
                        crate::audio::pet_speak(
                            "welcome to the peely jukebox. here is today's song.",
                        );
                    }
                    1 => {
                        // Queue + start the real Song of the Day; playback
                        // notes fire from step_v12 above.
                        let song = crate::jukebox::song_of_day(crate::daily::day_number());
                        c.jukebox.queue.clear();
                        c.jukebox.queue.push(song);
                        let _ = c.jukebox.play(0);
                        crate::orchestra::play_note(523.0); // start blip
                    }
                    2 => {
                        // A hand-composed anthem: C E G A G E D C (x2).
                        let mut j = crate::jukebox::Jukebox::new();
                        for i in [0usize, 2, 4, 5, 4, 2, 1, 0, 0, 2, 4, 5, 4, 2, 1, 0] {
                            let _ = j.add_note(i);
                        }
                        c.jukebox.queue.clear();
                        c.jukebox.queue.push(crate::jukebox::Song {
                            name: "Banana Anthem".into(),
                            notes: j.draft.notes.clone(),
                        });
                        let _ = c.jukebox.play(0);
                    }
                    3 => {
                        crate::audio::pet_speak(
                            "song of the day. composed by peely. stay slippery.",
                        );
                    }
                    4 => {
                        // finale chime
                        crate::orchestra::play_melody(
                            &[523.0, 659.0, 784.0, 1047.0, 1319.0],
                            110,
                        );
                    }
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// Pantry hook: garden harvest -> bananas. Called from v8fx.
pub fn pantry_harvest(c: &mut BananaCalc, bananas: u32) {
    use crate::recipe::Ingredient;
    c.recipe.pantry.add(Ingredient::Banana, bananas);
}

/// Pantry hook: a fishing catch landed -> mapped ingredient.
pub fn pantry_catch(c: &mut BananaCalc, catch_idx: usize) {
    if let Some((ing, n)) = crate::recipe::catch_to_ingredient(catch_idx) {
        c.recipe.pantry.add(ing, n);
    }
}

/// Pantry hook: butter claimed -> butter.
pub fn pantry_butter(c: &mut BananaCalc) {
    use crate::recipe::Ingredient;
    c.recipe.pantry.add(Ingredient::Butter, 1);
}

/// Pay out a cooked recipe: coins to wallet, xp to evolution, title to shop.
/// Returns the CookResult payload for toasts/sounds.
pub fn pay_cook(
    c: &mut BananaCalc,
    res: crate::recipe::CookResult,
) {
    c.wallet.earn(res.coins);
    c.evolution.award_xp(res.xp);
    if let Some(title) = res.new_title {
        if !c.shop.owns_title(title) {
            c.shop.titles.push(title.to_string());
            c.shop.active_title = title.to_string();
        }
        crate::audio::pet_speak(&format!("new title unlocked. {}", title));
    }
    c.coin_msg = Some(format!(
        "\u{1f373} recipe cooked! +{} coins",
        res.coins
    ));
    c.maybe_save();
}

/// Collect the tycoon vault into the wallet; returns coins banked.
pub fn tycoon_collect(c: &mut BananaCalc) -> i64 {
    let got = c.tycoon.collect();
    if got > 0 {
        c.wallet.earn(got);
        c.coin_msg = Some(format!(
            "\u{1fa99} empire collected! +{} coins",
            got
        ));
        if !c.sound.muted {
            crate::orchestra::play_note(1047.0);
            crate::orchestra::play_note(1319.0);
        }
        c.maybe_save();
    }
    got
}

/// Buy a tycoon building; returns true on success.
pub fn tycoon_buy(c: &mut BananaCalc, i: usize) -> bool {
    let ok = c.tycoon.buy(i, &mut c.wallet);
    if ok {
        if !c.sound.muted {
            crate::orchestra::play_note(660.0);
            crate::orchestra::play_note(880.0);
        }
        c.coin_msg = Some(format!(
            "\u{1f3d7}\u{fe0f} built a {}!",
            crate::tycoon::BUILDINGS[i].name
        ));
        c.maybe_save();
    } else if !c.sound.muted {
        crate::orchestra::play_note(220.0); // sad trombone-ish
    }
    ok
}

/// Prestige the empire; returns peels gained.
pub fn tycoon_prestige(c: &mut BananaCalc) -> u32 {
    let gain = c.tycoon.prestige();
    if gain > 0 {
        if !c.sound.muted {
            crate::orchestra::play_melody(
                &[392.0, 523.0, 659.0, 784.0, 1047.0],
                110,
            );
        }
        crate::audio::pet_speak(&format!(
            "the empire is reborn. {} golden peels gained.",
            gain
        ));
        c.coin_msg = Some(format!(
            "\u{1f31f} prestige! +{} golden peels",
            gain
        ));
        c.maybe_save();
    }
    gain
}

/// Color helper used by the hub tabs (kept here so v10hub stays thin).
pub fn accent() -> Color32 {
    Color32::from_rgb(255, 214, 10)
}
