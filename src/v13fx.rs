// v13 feature wiring: Banana Bourse (\u{1f4c8}), Monkey Tower Defense
// (\u{1f412}), Peely Rhythm Game (\u{1f3ae}). Pure logic lives in
// bourse.rs / td.rs / rhythm.rs; this file turns state into pixels and
// sound, steps the market + battle + song, and hosts the v13sound demo
// suite. Also applies the Bourse portfolio bonus to Tycoon income.
use crate::app::BananaCalc;
use eframe::egui::{self, Color32};

/// v13: Bourse portfolio multiplier applied to Tycoon income (v12fx hook).
pub fn tycoon_rate_with_bonus(c: &BananaCalc, base_rate: i64) -> i64 {
    (base_rate as f64 * c.bourse.income_bonus()) as i64
}

/// Frame step for all v13 features. Called from ui.rs after step_v12.
pub fn step_v13(c: &mut BananaCalc, ctx: &egui::Context, dt: f32) {
    // --- Banana Bourse: market ticks every second ---
    if c.bourse.tick(dt) {
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }

    // --- Monkey Tower Defense: battle runs while a wave is live ---
    if c.td.running {
        let ev = c.td.step(dt);
        if !c.sound.muted {
            if ev.killed > 0 {
                crate::orchestra::play_note(660.0); // pop
            }
            if ev.leaked > 0 {
                crate::orchestra::play_note(196.0); // sad thud
            }
        }
        if ev.wave_cleared {
            let reward = crate::td::wave_reward(c.td.wave);
            c.wallet.earn(reward);
            c.coin_msg = Some(format!(
                "\u{1f6e1}\u{fe0f} wave {} cleared! +{} coins",
                c.td.wave, reward
            ));
            if !c.sound.muted {
                crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 110);
            }
            // Milestone waves grant a golden peel for the empire.
            if c.td.wave % crate::td::PEEL_MILESTONE == 0 {
                c.tycoon.golden_peels += 1;
                crate::audio::pet_speak(
                    "the monkeys retreat. a golden peel for the empire.",
                );
            }
            c.maybe_save();
        }
        if ev.base_failed {
            // Survivors raid the Tycoon vault (10% of the bank, max).
            let stolen = c.tycoon.bank / 10;
            c.tycoon.bank -= stolen;
            c.td.base_hp = crate::td::BASE_HP;
            if !c.sound.muted {
                crate::orchestra::play_boom();
            }
            crate::audio::pet_speak("the monkeys breached the base!");
            c.coin_msg = Some(format!(
                "\u{1f412} base breached! the monkeys stole {} coins",
                stolen
            ));
            c.maybe_save();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }

    // --- Peely Rhythm Game: melody plays on note arrival ---
    if c.rhythm.phase == crate::rhythm::Phase::Playing {
        let ev = c.rhythm.step(dt);
        if !ev.arrived.is_empty() && !c.sound.muted {
            for i in ev.arrived {
                let idx = c.rhythm.note_idx[i];
                crate::orchestra::play_note(crate::orchestra::scale_freq(idx));
            }
        }
        if ev.finished {
            rhythm_finish(c);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }

    // --- Demo sound suite (BANANA_CALC_DEMO=v13sound) ---
    if c.demo_suite_v13 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Auto-play the rhythm run: tap every note right as it arrives.
        if c.rhythm.phase == crate::rhythm::Phase::Playing {
            let rt = c.rhythm.t;
            for i in 0..c.rhythm.total() {
                if c.rhythm.hit[i] == 0 && rt >= c.rhythm.note_times[i] - 0.03 {
                    let _ = c.rhythm.tap();
                }
            }
        }
        let cues = [0.3f32, 1.0, 6.0, 8.0, 10.5, 12.8];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => {
                        crate::audio::pet_speak("welcome to the peely arcade.");
                    }
                    1 => {
                        // Start a rhythm run on the Song of the Day.
                        let song =
                            crate::jukebox::song_of_day(crate::daily::day_number());
                        c.rhythm.start(&song);
                        crate::orchestra::play_note(523.0); // start blip
                    }
                    2 => {
                        // Bourse: demo money, buy two, sell one.
                        c.wallet.earn(2000);
                        let _ = c.bourse.buy(0, &mut c.wallet);
                        let _ = c.bourse.buy(2, &mut c.wallet);
                        crate::orchestra::play_note(988.0);
                        crate::orchestra::play_note(1319.0);
                        let _ = c.bourse.sell(2, &mut c.wallet);
                        crate::orchestra::play_note(1319.0);
                        crate::orchestra::play_note(988.0);
                    }
                    3 => {
                        // Tower defense: two slingers, then start a wave.
                        let mut w = crate::economy::Wallet::new();
                        w.earn(500);
                        let _ = c.td.place_paid(0, 1, crate::td::TowerKind::Slinger, &mut w);
                        let _ = c.td.place_paid(1, 2, crate::td::TowerKind::Slinger, &mut w);
                        let _ = c.td.start_wave();
                        crate::orchestra::play_note(440.0);
                    }
                    4 => {
                        crate::audio::pet_speak(
                            "banana bourse. monkey defense. peely rhythm. the arcade is open.",
                        );
                    }
                    5 => {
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

/// Finish a rhythm run: leaderboard + coins + fanfare.
pub fn rhythm_finish(c: &mut BananaCalc) {
    let acc = c.rhythm.accuracy();
    let score = c.rhythm.score;
    let song = c.rhythm.song_name.clone();
    let coins = c.rhythm.reward_coins();
    let best_before = c.rhythm_board.entries.first().map(|e| e.score).unwrap_or(0);
    c.rhythm_board.record(crate::rhythm::ScoreEntry {
        song: song.clone(),
        score,
        acc,
        day: crate::daily::day_number(),
    });
    if coins > 0 {
        c.wallet.earn(coins);
    }
    c.coin_msg = Some(format!(
        "\u{1f3b5} {} — {} pts, {:.0}%{}",
        song,
        score,
        acc * 100.0,
        if coins > 0 {
            format!(", +{} coins", coins)
        } else {
            String::new()
        }
    ));
    if !c.sound.muted {
        if acc >= crate::rhythm::PAY_ACC {
            crate::orchestra::play_melody(&[659.0, 784.0, 1047.0], 110);
        } else {
            crate::orchestra::play_note(330.0);
        }
    }
    if score > best_before && score > 0 {
        crate::audio::pet_speak("new high score! peely is impressed.");
    }
    c.maybe_save();
}

/// Tap handler: judges the tap and plays the matching sting.
pub fn rhythm_tap(c: &mut BananaCalc) {
    let j = c.rhythm.tap();
    if !c.sound.muted {
        match j {
            crate::rhythm::Judge::Perfect => crate::orchestra::play_note(1319.0),
            crate::rhythm::Judge::Good => crate::orchestra::play_note(880.0),
            crate::rhythm::Judge::Whiff => crate::orchestra::play_note(196.0),
        }
    }
    if c.rhythm.phase == crate::rhythm::Phase::Results {
        rhythm_finish(c);
    }
}

/// Buy one share of an asset; returns true on success.
pub fn bourse_buy(c: &mut BananaCalc, i: usize) -> bool {
    let ok = c.bourse.buy(i, &mut c.wallet);
    if ok {
        if !c.sound.muted {
            crate::orchestra::play_note(988.0);
            crate::orchestra::play_note(1319.0);
        }
        c.coin_msg = Some(format!(
            "\u{1f4c8} bought {} @ {}",
            crate::bourse::ASSETS[i].sym,
            c.bourse.buy_price(i)
        ));
        c.maybe_save();
    } else if !c.sound.muted {
        crate::orchestra::play_note(220.0);
    }
    ok
}

/// Sell one share; returns coins gained (0 when nothing held).
pub fn bourse_sell(c: &mut BananaCalc, i: usize) -> i64 {
    let got = c.bourse.sell(i, &mut c.wallet);
    if got > 0 {
        if !c.sound.muted {
            crate::orchestra::play_note(1319.0);
            crate::orchestra::play_note(988.0);
        }
        c.coin_msg = Some(format!(
            "\u{1f4b0} sold {} for {} coins",
            crate::bourse::ASSETS[i].sym, got
        ));
        c.maybe_save();
    }
    got
}

/// Start a tower defense wave; returns true when it begins.
pub fn td_start_wave(c: &mut BananaCalc) -> bool {
    let ok = c.td.start_wave();
    if ok && !c.sound.muted {
        crate::orchestra::play_note(440.0);
        crate::orchestra::play_note(554.0);
    }
    ok
}

/// Color helper for the v13 hub tabs.
pub fn accent() -> Color32 {
    Color32::from_rgb(255, 214, 10)
}