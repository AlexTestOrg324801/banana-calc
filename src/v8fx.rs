// v8 feature wiring: Ask the Peel (🎱), Banana Fishing (🎣), Butter Churn (🧈).
// Logic lives in the feature modules; this file turns state into pixels and
// sound and hosts the v8 deck row + windows, mirroring v7fx.
use crate::app::BananaCalc;
use crate::askpeel::{PeelEvent, PeelPhase};
use crate::butter::{ButterEvent, ButterPhase};
use crate::fishing::{CATCHES, FishEvent, FishPhase, Rarity};
use crate::monkeys::MonkeyPhase;
use eframe::egui::{self, Color32};

/// Frame step for all v8 features.
pub fn step_v8(c: &mut BananaCalc, ctx: &egui::Context, dt: f32) {
    // --- Ask the Peel ---
    if c.ask.phase != PeelPhase::Idle {
        if let Some(ev) = c.ask.step(dt) {
            if !c.sound.muted {
                match ev {
                    PeelEvent::Rattle => crate::orchestra::play_note(294.0),
                    PeelEvent::Revealed => {
                        crate::orchestra::play_note(880.0);
                        crate::audio::pet_speak(c.ask.answer_text());
                    }
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Banana Fishing ---
    if c.show_fishing {
        if let Some(ev) = c.fishing.step(dt) {
            // v12: pantry hook — mapped catches feed the recipe book
            // (outside the mute gate so cooking works silently too).
            if ev == FishEvent::Caught {
                if let Some(idx) = c.fishing.last {
                    crate::v12fx::pantry_catch(c, idx);
                }
            }
            if !c.sound.muted {
                fish_sound(c, ev);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Butter Churn ---
    if c.show_butter {
        if let Some(ev) = c.butter.step(dt) {
            if !c.sound.muted {
                butter_sound(ev);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Monkey Swarm ---
    if c.swarm.active {
        let stolen = c.swarm.step(dt);
        if stolen > 0 && !c.sound.muted {
            // A bandit got away with the goods: a cheeky squeak.
            crate::orchestra::play_note(660.0);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Banana Garden ---
    if c.show_garden {
        step_garden(c, dt);
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
    // --- Peel Snake (hidden mini-game) ---
    if c.snake.active {
        step_snake(c, dt);
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Boss Battles ---
    if c.show_boss && c.boss.phase == crate::boss::BossPhase::Fighting {
        step_boss(c, dt);
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- Demo sound suite (BANANA_CALC_DEMO=v8sound): fires the v8 one-shot
    // sounds in sequence so a single mic recording showcases them. ---
    if c.demo_suite_v8 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s): ask rattle, ask ding, cast, splash, bite, clicks,
        // catch fanfare, squishes, butter ready, butter fanfare, burnt boom.
        let cues = [
            0.6f32, 1.2, 2.0, 2.8, 3.6, 4.2, 4.6, 5.4, 6.4, 7.0, 7.8, 8.8, 10.2,
        ];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => crate::orchestra::play_note(294.0), // ask rattle
                    1 => crate::orchestra::play_note(880.0), // ask reveal ding
                    2 => crate::orchestra::play_whoosh(),    // fishing cast
                    3 => crate::orchestra::play_note(196.0), // splash
                    4 => crate::orchestra::play_note(988.0), // bite
                    5 => crate::orchestra::play_note(440.0), // reel click
                    6 => crate::orchestra::play_note(440.0), // reel click
                    7 => crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 110), // catch
                    8 => crate::orchestra::play_note(174.0), // butter squish
                    9 => crate::orchestra::play_note(174.0), // butter squish
                    10 => crate::orchestra::play_melody(&[659.0, 880.0], 100), // butter ready
                    11 => {
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1046.0], 110) // fanfare
                    }
                    12 => crate::orchestra::play_boom(), // burnt
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    // --- Demo sound suite (BANANA_CALC_DEMO=v9sound): the v9 features'
    // sounds in sequence for a single mic recording: monkey raid whoosh +
    // steal squeaks, garden chimes, boss booms/hits/block, victory melody,
    // Peely voice line, then the div-zero slide whistle + monkey call. ---
    if c.demo_suite_v9 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s): raid whoosh, squeak, squeak, sprout, sprout,
        // harvest, boss boom, thud, thud, block, fanfare, voice, slide+call.
        let cues = [
            0.5f32, 1.2, 1.8, 2.6, 3.2, 3.8, 4.6, 5.4, 6.0, 6.6, 7.4, 8.8, 12.0,
        ];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => crate::orchestra::play_whoosh(), // monkey raid incoming
                    1 => crate::orchestra::play_note(660.0), // bandit squeak
                    2 => crate::orchestra::play_note(660.0), // bandit squeak
                    3 => crate::orchestra::play_note(523.0), // sprout chime
                    4 => crate::orchestra::play_note(523.0), // sprout chime
                    5 => crate::orchestra::play_note(659.0), // harvest chime
                    6 => crate::orchestra::play_boom(),    // boss attack
                    7 => crate::orchestra::play_note(330.0), // mash thud
                    8 => crate::orchestra::play_note(330.0), // mash thud
                    9 => crate::orchestra::play_note(440.0), // block
                    10 => {
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 100)
                    } // victory
                    11 => {
                        crate::audio::pet_speak("boss banana defeated! snack rewards unlocked.")
                    }
                    12 => c.sound.play_div_zero(), // slide whistle + monkey call
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    // --- Demo sound suite (BANANA_CALC_DEMO=v10sound): the v10 features'
    // sounds in sequence for a single mic recording: 2048 slide/merge blips,
    // time-machine replay dings, theme-forge chime, league ding + promotion
    // fanfare, evolution level-up arpeggio, card-save shutter, Peely voice
    // line, then the div-zero slide whistle. ---
    if c.demo_suite_v10 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s): slide, merge, big merge, replay ding, replay ding,
        // forge chime, league ding, promo fanfare, evolution arpeggio,
        // shutter, voice, div-zero.
        let cues = [
            0.5f32, 1.1, 1.7, 2.5, 3.1, 3.9, 5.0, 5.6, 7.0, 8.4, 9.4, 12.0,
        ];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => crate::orchestra::play_note(392.0), // 2048 slide
                    1 => crate::orchestra::play_note(523.0), // 2048 merge
                    2 => {
                        // big merge: two-note pop
                        crate::orchestra::play_note(659.0);
                        crate::orchestra::play_note(784.0);
                    }
                    3 => crate::orchestra::play_note(880.0), // time-machine ding
                    4 => crate::orchestra::play_note(988.0), // time-machine ding
                    5 => {
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 100)
                    } // forge chime
                    6 => crate::orchestra::play_note(659.0), // league ding
                    7 => {
                        // promotion fanfare
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 100)
                    }
                    8 => {
                        // evolution level-up arpeggio
                        crate::orchestra::play_melody(&[392.0, 494.0, 587.0, 784.0], 90)
                    }
                    9 => {
                        // card-save shutter: click + ding
                        crate::orchestra::play_note(1047.0);
                        crate::orchestra::play_note(1319.0);
                    }
                    10 => {
                        crate::audio::pet_speak(
                            "welcome to version ten. the big banana.",
                        )
                    }
                    11 => c.sound.play_div_zero(), // slide whistle
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    // --- Demo sound suite (BANANA_CALC_DEMO=v11sound): the v11 features' for
    // a single mic recording: coin ching, purchase blips, mystery refund,
    // weather chime, forecast arpeggio, settings toggles, export/import
    // whooshes, a Peely voice line, and the save-safety chime. ---
    if c.demo_suite_v11 {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s): ching, blip, refund, weather, forecast, toggle on,
        // toggle off, export, import, voice, save chime.
        let cues = [
            0.5f32, 1.2, 2.0, 3.0, 4.2, 5.5, 6.2, 7.0, 7.8, 9.0, 11.5,
        ];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => {
                        // coin ching
                        crate::orchestra::play_note(1047.0);
                        crate::orchestra::play_note(1319.0);
                    }
                    1 => crate::orchestra::play_note(880.0), // purchase blip
                    2 => {
                        // mystery refund
                        crate::orchestra::play_note(659.0);
                        crate::orchestra::play_note(784.0);
                    }
                    3 => {
                        // weather chime
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 100);
                    }
                    4 => {
                        // forecast arpeggio
                        crate::orchestra::play_melody(&[392.0, 494.0, 587.0, 784.0], 90);
                    }
                    5 => crate::orchestra::play_note(660.0), // toggle ON
                    6 => crate::orchestra::play_note(440.0), // toggle off
                    7 => crate::orchestra::play_note(988.0), // export whoosh
                    8 => {
                        // import whoosh
                        crate::orchestra::play_note(880.0);
                        crate::orchestra::play_note(1047.0);
                    }
                    9 => {
                        crate::audio::pet_speak(
                            "settings saved. coins collected. stay slippery.",
                        );
                    }
                    10 => {
                        // save-safety chime
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 100);
                    }
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// Turn a butter event into sound.
fn butter_sound(ev: ButterEvent) {
    match ev {
        ButterEvent::Squish => crate::orchestra::play_note(174.0),
        ButterEvent::Ready => crate::orchestra::play_melody(&[659.0, 880.0], 100),
        ButterEvent::Fanfare => {
            crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1046.0], 110);
        }
        ButterEvent::Burnt => crate::orchestra::play_boom(),
    }
}

/// Turn a fishing event into sound.
fn fish_sound(c: &BananaCalc, ev: FishEvent) {
    match ev {
        FishEvent::Splash => crate::orchestra::play_bytes(
            crate::orchestra::synth_note(196.0, 0.25),
            "fish_splash",
            400,
        ),
        FishEvent::Bite => crate::orchestra::play_note(988.0),
        FishEvent::Click => crate::orchestra::play_note(440.0),
        FishEvent::Caught => {
            let legendary = c
                .fishing
                .last
                .map(|i| CATCHES[i].rarity == Rarity::Legendary)
                .unwrap_or(false);
            if legendary {
                crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1046.0, 1318.0], 110);
                crate::orchestra::play_boom();
            } else {
                crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 110);
            }
        }
        FishEvent::Fled => crate::orchestra::play_melody(&[330.0, 247.0], 140),
    }
}

/// Cast wrapper (key F + button + demo): plays the cast whoosh.
pub fn fish_cast(c: &mut BananaCalc) {
    if c.fishing.cast() && !c.sound.muted {
        crate::orchestra::play_whoosh();
    }
}

/// Reel wrapper (key Space + button + demo): plays click/fanfare and logs
/// Hall of Fame catches.
pub fn fish_reel(c: &mut BananaCalc) {
    if let Some(ev) = c.fishing.reel_click() {
        if let crate::fishing::FishEvent::Caught = ev {
            if let Some(idx) = c.fishing.last {
                if let Some(def) = crate::fishing::CATCHES.get(idx) {
                    c.records.note_catch(def.name, rarity_rank(def.rarity));
                }
            }
        }
        if !c.sound.muted {
            fish_sound(c, ev);
        }
    }
}

/// Map a Rarity to its 0..=3 tier for Hall of Fame comparisons.
pub fn rarity_rank(r: Rarity) -> u8 {
    match r {
        Rarity::Common => 0,
        Rarity::Uncommon => 1,
        Rarity::Rare => 2,
        Rarity::Legendary => 3,
    }
}

/// Overlay painting: the rattling 8-ball and the prophecy bubble.
pub fn draw_v8(painter: &egui::Painter, panel_area: egui::Rect, c: &BananaCalc) {
    let dr = match c.display_rect {
        Some(r) if r != egui::Rect::NOTHING => r,
        _ => {
            return; // no display rect yet this frame; skip the overlay
        }
    };
    match c.ask.phase {
        PeelPhase::Idle => {}
        PeelPhase::Shaking => {
            // A riddling 8-ball wobbles just above the display.
            let wob = (c.ask.timer * 42.0).sin() * 4.0;
            let center = egui::pos2(dr.center().x + wob, dr.min.y - 20.0);
            painter.circle_filled(center, 14.0, Color32::from_rgb(28, 28, 38));
            painter.circle_stroke(
                center,
                14.0,
                egui::Stroke::new(1.5, Color32::from_rgb(95, 95, 115)),
            );
            painter.circle_filled(center, 6.5, Color32::from_rgb(242, 240, 228));
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                "8",
                egui::FontId::proportional(9.0),
                Color32::from_rgb(28, 28, 38),
            );
        }
        PeelPhase::Answer => {
            // The question the Peel heard.
            let q = format!("\u{201c}{}\u{201d}", c.ask.question);
            let q_gal = painter.layout_no_wrap(
                q,
                egui::FontId::proportional(9.5),
                Color32::from_rgb(170, 165, 150),
            );
            let q_pos = egui::pos2(panel_area.center().x, dr.min.y - 14.0);
            painter.text(
                q_pos,
                egui::Align2::CENTER_CENTER,
                q_gal.text(),
                egui::FontId::proportional(9.5),
                Color32::from_rgb(170, 165, 150),
            );
            // The prophecy bubble under the display.
            let text = c.ask.answer_text();
            let font = egui::FontId::proportional(12.0);
            let gal = painter.layout_no_wrap(
                text.to_string(),
                font.clone(),
                Color32::from_rgb(246, 241, 220),
            );
            let size = egui::vec2(gal.size().x + 22.0, gal.size().y + 14.0);
            let bg = egui::Rect::from_center_size(
                egui::pos2(panel_area.center().x, dr.max.y + 26.0),
                size,
            );
            painter.rect(
                bg,
                10.0,
                Color32::from_rgb(38, 34, 56),
                egui::Stroke::new(1.5, Color32::from_rgb(125, 112, 168)),
                egui::StrokeKind::Middle,
            );
            painter.text(
                bg.center(),
                egui::Align2::CENTER_CENTER,
                text,
                font,
                Color32::from_rgb(246, 241, 220),
            );
        }
    }
}

/// Trigger a reading from the current display (shared by key + button).
pub fn ask_trigger(c: &mut BananaCalc) {
    if c.ask.phase == PeelPhase::Idle {
        c.records.note_question();
        let q = c.display.clone();
        c.ask.ask(&q);
    }
}

/// The v8 deck: one compact row under the v7 arcade deck.
/// NOTE: `horizontal_wrapped`, not `horizontal` — the latter doesn't wrap
/// and would expand the panel's max_rect past the 360px window when the
/// buttons don't fit (the v8/v9 right-edge bleed).
pub fn v8_deck(ui: &mut egui::Ui, c: &mut BananaCalc, t_banana: Color32) {
    ui.horizontal_wrapped(|ui| {
        let ask_on = c.ask.phase != PeelPhase::Idle;
        let btn = egui::Button::new(
            egui::RichText::new("\u{1f3b1} Ask the Peel").size(10.0),
        )
        .fill(if ask_on { t_banana } else { Color32::TRANSPARENT })
        .corner_radius(9.0);
        if ui
            .add(btn)
            .on_hover_text("ask the peel (Q): a banana magic 8-ball")
            .clicked()
        {
            ask_trigger(c);
        }
        let fish_btn = egui::Button::new(egui::RichText::new("\u{1f3a3} Fish").size(10.0))
            .fill(if c.show_fishing { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
        if ui
            .add(fish_btn)
            .on_hover_text("banana fishing (F): cast into the Peel Ocean")
            .clicked()
        {
            c.show_fishing = !c.show_fishing;
        }
        let butter_btn = egui::Button::new(egui::RichText::new("\u{1f9c8} Butter").size(10.0))
            .fill(if c.show_butter { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
        if ui
            .add(butter_btn)
            .on_hover_text("butter churn (C): mash bananas into gold")
            .clicked()
        {
            butter_toggle(c);
        }
        let talk_btn = egui::Button::new(
            egui::RichText::new(if c.talkback.enabled { "\u{1f5e3} Talk" } else { "\u{1f507} Talk" })
                .size(10.0),
        )
        .fill(if c.talkback.enabled { t_banana } else { Color32::TRANSPARENT })
        .corner_radius(9.0);
        if ui
            .add(talk_btn)
            .on_hover_text("talkback (T): let Peely roast your math")
            .clicked()
        {
            c.talkback.enabled = !c.talkback.enabled;
        }
        let garden_btn = egui::Button::new(egui::RichText::new("\u{1f331} Garden").size(10.0))
            .fill(if c.show_garden { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
        if ui
            .add(garden_btn)
            .on_hover_text("banana garden: plant, water, harvest")
            .clicked()
        {
            c.show_garden = !c.show_garden;
        }
        let boss_btn = egui::Button::new(egui::RichText::new("\u{1f409} Boss").size(10.0))
            .fill(if c.show_boss { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
        if ui
            .add(boss_btn)
            .on_hover_text("boss battles: mash the giant banana bosses")
            .clicked()
        {
            c.show_boss = !c.show_boss;
        }
        let raid_btn = egui::Button::new(egui::RichText::new("\u{1f412} Raid").size(10.0))
            .fill(Color32::TRANSPARENT)
            .corner_radius(9.0);
        if ui
            .add(raid_btn)
            .on_hover_text("monkey swarm: release the banana bandits")
            .clicked()
        {
            monkey_raid(c);
        }
        let hof_btn = egui::Button::new(egui::RichText::new("\u{1f3c6} HOF").size(10.0))
            .fill(if c.show_hof { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
        if ui
            .add(hof_btn)
            .on_hover_text("hall of fame: your banana legend")
            .clicked()
        {
            c.show_hof = !c.show_hof;
        }
        // v9: let Peely out onto the desktop — or send him home.
        // v11: hidden entirely when the settings disable the desktop pet.
        if c.settings.pet_enabled {
            let pet_out = crate::peelypet::pet_running();
            let petly_btn = egui::Button::new(
                egui::RichText::new(if pet_out {
                    "\u{1f3e0} Home"
                } else {
                    "\u{1f412} Peely"
                })
                .size(10.0),
            )
            .fill(if pet_out { t_banana } else { Color32::TRANSPARENT })
            .corner_radius(9.0);
            if ui
                .add(petly_btn)
                .on_hover_text(if pet_out {
                    "send Peely back to his desktop home"
                } else {
                    "let Peely out: a desktop pet! (drag him, boop him, right-click to send him home)"
                })
                .clicked()
            {
                if pet_out {
                    crate::peelypet::send_home();
                } else {
                    crate::peelypet::let_out(&c.pet.state);
                }
            }
        }
        // v9: the daily banana puzzle — one absurd problem per day.
        let daily_btn = egui::Button::new(
            egui::RichText::new(if c.daily.solved_today {
                "\u{1f5de}\u{fe0f} Daily \u{2705}"
            } else {
                "\u{1f5de}\u{fe0f} Daily"
            })
            .size(10.0),
        )
        .fill(if c.show_daily { t_banana } else { Color32::TRANSPARENT })
        .corner_radius(9.0);
        if ui
            .add(daily_btn)
            .on_hover_text("daily banana puzzle: one absurd problem per day")
            .clicked()
        {
            c.show_daily = !c.show_daily;
            c.daily_need_focus = c.show_daily;
        }
        // v10: the ✨ hub — six fresh flavors of nonsense in one window.
        let v10_btn = egui::Button::new(
            egui::RichText::new("\u{2728} v10").size(10.0).strong(),
        )
        .fill(if c.show_v10hub { t_banana } else { Color32::TRANSPARENT })
        .corner_radius(9.0);
        if ui
            .add(v10_btn)
            .on_hover_text(
                "the v10 hub: Peely 2048, time machine, theme forge, weekly league, evolution, card studio",
            )
            .clicked()
        {
            c.show_v10hub = !c.show_v10hub;
        }
    });
}

/// Toggle wrapper (key B + deck button + demo).
pub fn butter_toggle(c: &mut BananaCalc) {
    c.show_butter = !c.show_butter;
}

/// Mash wrapper (button + demo): squish sound on every hit.
pub fn butter_mash(c: &mut BananaCalc) {
    if let Some(ev) = c.butter.mash() {
        if !c.sound.muted {
            butter_sound(ev);
        }
    }
}

/// Claim wrapper (button + demo).
pub fn butter_claim(c: &mut BananaCalc) {
    if let Some(ev) = c.butter.claim() {
        c.records.note_butter();
        // v12: pantry hook — a landed churn becomes butter.
        crate::v12fx::pantry_butter(c);
        if !c.sound.muted {
            butter_sound(ev);
        }
    }
}

fn butter_color(phase: ButterPhase, progress: f32) -> Color32 {
    match phase {
        ButterPhase::Burnt => Color32::from_rgb(96, 74, 52),
        ButterPhase::Done => Color32::from_rgb(250, 235, 170),
        _ => {
            if progress < 0.33 {
                Color32::from_rgb(245, 212, 66)
            } else if progress < 0.66 {
                Color32::from_rgb(240, 200, 80)
            } else if progress < 1.0 {
                Color32::from_rgb(247, 224, 140)
            } else {
                Color32::from_rgb(250, 235, 170)
            }
        }
    }
}

/// The Butter Churn window.
pub fn butter_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_butter;
    let win = egui::Window::new("\u{1f9c8} BUTTER CHURN")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 330.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f32())
            .unwrap_or(0.0);
        // The blob.
        let (rect, _) = ui.allocate_exact_size(egui::vec2(292.0, 120.0), egui::Sense::hover());
        draw_butter_blob(&ui.painter(), rect, c, t);
        ui.add_space(6.0);
        // Stage + progress (copy fields out; the closure below mutates c).
        let phase = c.butter.phase;
        let progress = c.butter.progress;
        let mashes = c.butter.mashes;
        let (status, col) = match phase {
            ButterPhase::Idle => ("toss bananas in the churn and start mashing.".to_string(), Color32::from_rgb(170, 165, 150)),
            ButterPhase::Churning => (format!("{}... keep churning!", crate::butter::ButterChurn::stage(progress)), Color32::from_rgb(240, 200, 80)),
            ButterPhase::Done => ("GOLDEN BUTTER! spread it on everything.".to_string(), Color32::from_rgb(140, 230, 140)),
            ButterPhase::Burnt => ("you made burnt butter. impressive.".to_string(), Color32::from_rgb(200, 130, 130)),
        };
        ui.label(egui::RichText::new(status).size(11.5).color(col));
        ui.add_space(4.0);
        let bar = egui::ProgressBar::new(progress.min(1.0))
            .text(format!("{}%", (progress * 100.0) as u32))
            .desired_width(280.0);
        ui.add(bar);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            match phase {
                ButterPhase::Idle | ButterPhase::Churning => {
                    let btn = egui::Button::new(egui::RichText::new("CHURN!").size(13.0))
                        .fill(Color32::from_rgb(245, 212, 66))
                        .corner_radius(9.0);
                    if ui.add(btn).clicked() {
                        butter_mash(c);
                    }
                    if phase == ButterPhase::Churning && progress >= 1.0 {
                        let btn2 = egui::Button::new(egui::RichText::new("Spread it!").size(12.0))
                            .fill(Color32::from_rgb(140, 230, 140))
                            .corner_radius(9.0);
                        if ui.add(btn2).clicked() {
                            butter_claim(c);
                        }
                    }
                }
                ButterPhase::Done | ButterPhase::Burnt => {
                    let btn = egui::Button::new(egui::RichText::new("Scrap it").size(12.0)).corner_radius(9.0);
                    if ui.add(btn).clicked() {
                        c.butter.reset();
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{} mashes", mashes))
                        .size(10.5)
                        .color(Color32::from_rgb(140, 135, 120)),
                );
            });
        });
    });
    c.show_butter = open;
}

/// Wobbling convex-polygon blob in the churn.
fn draw_butter_blob(painter: &egui::Painter, rect: egui::Rect, c: &BananaCalc, t: f32) {
    let b = &c.butter;
    // Churn bowl.
    painter.rect_filled(rect, 8.0, Color32::from_rgb(38, 34, 30));
    let center = rect.center() + egui::vec2(0.0, 6.0);
    let n = 10;
    let mut pts = Vec::with_capacity(n);
    let base = 40.0;
    for i in 0..n {
        let a = (i as f32) * std::f32::consts::TAU / (n as f32);
        let wob = b.wobble * 6.0 * (t * 8.0 + (i as f32) * 2.4).sin();
        let r = base + wob;
        pts.push(egui::pos2(center.x + a.cos() * r, center.y + a.sin() * r * 0.72));
    }
    painter.add(egui::Shape::convex_polygon(
        pts,
        butter_color(b.phase, b.progress),
        egui::Stroke::new(1.5, Color32::from_rgb(120, 100, 40)),
    ));
    // Burnt: wisps of smoke.
    if b.phase == ButterPhase::Burnt {
        for i in 0..3 {
            let off = (t * 20.0 + (i as f32) * 14.0) % 40.0;
            painter.circle_filled(
                egui::pos2(center.x - 14.0 + (i as f32) * 14.0, center.y - 46.0 - off),
                3.0,
                Color32::from_gray(120),
            );
        }
    }
    // Done: sparkles.
    if b.phase == ButterPhase::Done {
        for i in 0..4 {
            let a = t * 1.5 + (i as f32) * std::f32::consts::TAU / 4.0;
            painter.circle_filled(
                egui::pos2(center.x + a.cos() * 56.0, center.y + a.sin() * 40.0),
                2.5,
                Color32::from_rgb(255, 240, 170),
            );
        }
    }
}

fn rarity_name(r: Rarity) -> &'static str {
    match r {
        Rarity::Common => "common",
        Rarity::Uncommon => "uncommon",
        Rarity::Rare => "RARE",
        Rarity::Legendary => "LEGENDARY",
    }
}

fn rarity_color(r: Rarity) -> Color32 {
    match r {
        Rarity::Common => Color32::from_rgb(150, 150, 160),
        Rarity::Uncommon => Color32::from_rgb(130, 210, 130),
        Rarity::Rare => Color32::from_rgb(240, 200, 80),
        Rarity::Legendary => Color32::from_rgb(225, 130, 225),
    }
}

/// The Peel Ocean fishing window.
pub fn fishing_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_fishing;
    let win = egui::Window::new("\u{1f3a3} PEEL OCEAN")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 160.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        // The scene: sky, water, line, bobber.
        let (rect, _) = ui.allocate_exact_size(egui::vec2(292.0, 110.0), egui::Sense::hover());
        draw_scene(&ui.painter(), rect, c);
        ui.add_space(6.0);
        // Status line.
        let (status, col) = match c.fishing.phase {
            FishPhase::Idle => ("the Peel Ocean is calm. cast when ready.".to_string(), Color32::from_rgb(170, 165, 150)),
            FishPhase::Casting => ("casting...".to_string(), Color32::from_rgb(170, 165, 150)),
            FishPhase::Waiting => ("waiting for a bite...".to_string(), Color32::from_rgb(170, 165, 150)),
            FishPhase::Bite => ("BITE! hit REEL!".to_string(), Color32::from_rgb(255, 120, 90)),
            FishPhase::Reeling => (format!("REEL! {}/{}", c.fishing.reel, c.fishing.reel_needed), Color32::from_rgb(255, 200, 90)),
            FishPhase::Caught => (c.fishing.msg.clone(), Color32::from_rgb(140, 230, 140)),
            FishPhase::Escaped => (c.fishing.msg.clone(), Color32::from_rgb(200, 130, 130)),
        };
        ui.label(egui::RichText::new(status).size(11.5).color(col));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            match c.fishing.phase {
                FishPhase::Idle => {
                    let btn = egui::Button::new(egui::RichText::new("Cast line (F)").size(12.0));
                    if ui.add(btn).clicked() {
                        fish_cast(c);
                    }
                }
                FishPhase::Bite | FishPhase::Reeling => {
                    let btn = egui::Button::new(egui::RichText::new("REEL! (Space)").size(13.0))
                        .fill(Color32::from_rgb(240, 200, 90))
                        .corner_radius(9.0);
                    if ui.add(btn).clicked() {
                        fish_reel(c);
                    }
                }
                _ => {}
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let book_btn = egui::Button::new(
                    egui::RichText::new(format!(
                        "\u{1f4d6} {}/{}",
                        c.fishing.discovered(),
                        CATCHES.len()
                    ))
                    .size(11.0),
                )
                .corner_radius(9.0);
                if ui.add(book_btn).on_hover_text("collection book").clicked() {
                    c.fishing.book_open = !c.fishing.book_open;
                }
            });
        });
        if c.fishing.book_open {
            ui.add_space(4.0);
            ui.separator();
            for (i, cd) in CATCHES.iter().enumerate() {
                let n = c.fishing.book[i];
                let (label, col) = if n > 0 {
                    (
                        format!("{} \u{d7}{}  \u{2014} {}", cd.name, n, rarity_name(cd.rarity)),
                        rarity_color(cd.rarity),
                    )
                } else {
                    ("\u{2022} ???  \u{2014} undiscovered".to_string(), Color32::from_rgb(110, 110, 120))
                };
                ui.label(egui::RichText::new(label).size(10.5).color(col));
            }
        }
    });
    c.show_fishing = open;
}

/// Sky/water/line/bobber scene inside the fishing window.
fn draw_scene(painter: &egui::Painter, rect: egui::Rect, c: &BananaCalc) {
    let f = &c.fishing;
    let water_y = rect.min.y + rect.height() * 0.45;
    // Sky + water slabs.
    painter.rect_filled(
        egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, water_y)),
        6.0,
        Color32::from_rgb(44, 54, 84),
    );
    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(rect.min.x, water_y), rect.max),
        6.0,
        Color32::from_rgb(22, 44, 62),
    );
    // Surface glimmer.
    painter.line_segment(
        [
            egui::pos2(rect.min.x + 6.0, water_y),
            egui::pos2(rect.max.x - 6.0, water_y),
        ],
        egui::Stroke::new(1.0, Color32::from_rgb(96, 148, 176)),
    );
    // Bobber position by phase.
    let cx = rect.center().x;
    let jitter = match f.phase {
        FishPhase::Bite => (f.bob_t * 30.0).sin() * 4.0,
        FishPhase::Reeling => (f.bob_t * 18.0).sin() * 2.0,
        _ => (f.bob_t * 2.5).sin() * 2.0,
    };
    let bob = egui::pos2(cx, water_y + 7.0 + jitter);
    // Line from above down to the bobber (only once cast).
    if f.phase != FishPhase::Idle {
        painter.line_segment(
            [egui::pos2(cx, rect.min.y + 4.0), bob],
            egui::Stroke::new(1.0, Color32::from_rgb(200, 200, 210)),
        );
    }
    // Ripple ring while in the water.
    if matches!(f.phase, FishPhase::Waiting | FishPhase::Bite | FishPhase::Reeling) {
        painter.circle_stroke(
            bob,
            9.0 + (f.bob_t * 10.0) % 8.0,
            egui::Stroke::new(1.0, Color32::from_rgb(90, 130, 150)),
        );
    }
    // The bobber itself.
    painter.circle_filled(bob, 5.0, Color32::from_rgb(230, 90, 70));
    painter.circle_filled(
        egui::pos2(bob.x, bob.y - 4.0),
        2.0,
        Color32::from_rgb(245, 245, 235),
    );
    // Bite alert.
    if f.phase == FishPhase::Bite {
        painter.text(
            egui::pos2(cx, water_y - 18.0),
            egui::Align2::CENTER_CENTER,
            "!",
            egui::FontId::proportional(20.0),
            Color32::from_rgb(255, 220, 90),
        );
    }
    // Idle: a teaser fish shadow drifting by.
    if f.phase == FishPhase::Idle {
        let fx = rect.min.x + 40.0 + (f.bob_t * 12.0) % (rect.width() - 80.0);
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(fx, water_y + 26.0),
                egui::pos2(fx + 14.0, water_y + 20.0),
                egui::pos2(fx + 14.0, water_y + 32.0),
            ],
            Color32::from_rgb(30, 58, 78),
            egui::Stroke::NONE,
        ));
    }
}

/// The Hall of Fame trophy wall (deck button toggles it).
pub fn hof_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_hof;
    let win = egui::Window::new("\u{1f3c6} HALL OF FAME")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 330.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        ui.label(
            egui::RichText::new("your banana legend, so far")
                .size(11.0)
                .italics()
                .color(Color32::from_rgb(170, 165, 150)),
        );
        ui.add_space(4.0);
        let entries = crate::halloffame::wall(
            &c.records,
            c.stats.max_streak,
            c.stats.max_result,
            c.achievements.unlocked.iter().filter(|u| **u).count(),
            c.achievements.unlocked.len(),
        );
        for e in entries {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(e.icon).size(13.0));
                ui.label(
                    egui::RichText::new(format!("{}:", e.label))
                        .size(11.5)
                        .color(Color32::from_rgb(170, 165, 150)),
                );
                ui.label(egui::RichText::new(&e.value).size(11.5));
            });
        }
    });
    if !open {
        c.show_hof = false;
    }
}

/// Paint the Monkey Swarm troupe over the panel. Coordinates in `Swarm`
/// are normalized 0..1 across the panel rect.
pub fn draw_monkeys(painter: &egui::Painter, panel_area: egui::Rect, c: &BananaCalc) {
    if !c.swarm.active {
        return;
    }
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.0);
    for m in &c.swarm.monkeys {
        let bob = (t * 6.0 + m.seed).sin() * 3.0;
        let pos = egui::pos2(
            panel_area.min.x + m.x * panel_area.width(),
            panel_area.min.y + m.y * panel_area.height() + bob,
        );
        // Body: a round brown monkey.
        painter.circle_filled(pos, 11.0, Color32::from_rgb(122, 85, 55));
        // Ears.
        painter.circle_filled(pos + egui::vec2(-10.0, -4.0), 4.0, Color32::from_rgb(122, 85, 55));
        painter.circle_filled(pos + egui::vec2(10.0, -4.0), 4.0, Color32::from_rgb(122, 85, 55));
        // Face.
        painter.circle_filled(pos + egui::vec2(0.0, 2.0), 7.5, Color32::from_rgb(232, 205, 170));
        // Eyes.
        painter.circle_filled(pos + egui::vec2(-3.0, 0.0), 1.4, Color32::from_rgb(30, 24, 20));
        painter.circle_filled(pos + egui::vec2(3.0, 0.0), 1.4, Color32::from_rgb(30, 24, 20));
        // Loot banana while fleeing.
        if m.loot > 0 {
            painter.text(
                pos + egui::vec2(12.0, -10.0),
                egui::Align2::LEFT_TOP,
                "\u{1f34c}",
                egui::FontId::proportional(11.0),
                Color32::from_rgb(245, 212, 66),
            );
        }
        // Stealing: chewing marks at the display.
        if m.phase == MonkeyPhase::Stealing {
            painter.text(
                pos + egui::vec2(0.0, -18.0),
                egui::Align2::CENTER_CENTER,
                "nom nom",
                egui::FontId::proportional(8.5),
                Color32::from_rgb(240, 200, 80),
            );
        }
    }
    // Banner: how much the troupe is carrying off.
    let loot = c.swarm.loot_total();
    if loot > 0 {
        painter.text(
            egui::pos2(panel_area.center().x, panel_area.min.y + 8.0),
            egui::Align2::CENTER_TOP,
            format!("\u{1f412} monkey bandits! {} banana{} stolen", loot, if loot == 1 { "" } else { "s" }),
            egui::FontId::proportional(10.5),
            Color32::from_rgb(255, 140, 120),
        );
    }
}

/// Deck button: send the swarm in manually (demo + mischief).
pub fn monkey_raid(c: &mut BananaCalc) {
    c.swarm.raid(crate::monkeys::RAID_SIZE);
    if !c.sound.muted {
        crate::orchestra::play_whoosh();
    }
}

/// Step the garden (called from step_v8 via the ui layer).
pub fn step_garden(c: &mut BananaCalc, dt: f32) {
    if !c.show_garden {
        return;
    }
    let grew = c.garden.step(dt);
    if grew > 0 && !c.sound.muted {
        crate::orchestra::play_note(523.0);
    }
}

/// Garden window: a row of plots you plant, water, and harvest.
pub fn garden_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_garden;
    let win = egui::Window::new("\u{1f331} BANANA GARDEN")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 330.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        ui.label(
            egui::RichText::new("plant, water, harvest. gold bananas.")
                .size(11.0)
                .italics()
                .color(Color32::from_rgb(170, 165, 150)),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for i in 0..crate::garden::PLOTS {
                let p = c.garden.plots[i];
                let (icon, col) = match p.stage {
                    crate::garden::Stage::Empty => ("\u{1f7eb}", Color32::from_rgb(120, 100, 80)),
                    crate::garden::Stage::Sprout => ("\u{1f331}", Color32::from_rgb(140, 200, 120)),
                    crate::garden::Stage::Shoot => ("\u{1f33f}", Color32::from_rgb(120, 190, 100)),
                    crate::garden::Stage::Bloom => ("\u{1f33b}", Color32::from_rgb(240, 200, 80)),
                    crate::garden::Stage::Banana => ("\u{1f34c}", Color32::from_rgb(245, 212, 66)),
                };
                let label = format!("{}{}", icon, if p.water > 0.0 { "\u{1f4a7}" } else { "" });
                let btn = egui::Button::new(egui::RichText::new(label).size(15.0))
                    .fill(col.gamma_multiply(0.25))
                    .corner_radius(9.0);
                if ui.add(btn).clicked() {
                    let ev = match p.stage {
                        crate::garden::Stage::Empty => c.garden.plant(i),
                        crate::garden::Stage::Banana => c.garden.harvest(i),
                        _ => c.garden.water(i),
                    };
                    // v12: pantry hook — harvested bananas feed the kitchen.
                    if ev == crate::garden::GardenEvent::Harvested {
                        crate::v12fx::pantry_harvest(c, crate::garden::YIELD);
                    }
                    if !c.sound.muted {
                        match ev {
                            crate::garden::GardenEvent::Planted => {
                                crate::orchestra::play_note(392.0)
                            }
                            crate::garden::GardenEvent::Watered => {
                                crate::orchestra::play_note(660.0)
                            }
                            crate::garden::GardenEvent::Harvested => {
                                crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 90)
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(format!(
                "harvested: {} bananas \u{1f34c}",
                c.garden.harvested
            ))
            .size(11.0)
            .color(Color32::from_rgb(240, 200, 80)),
        );
    });
    if !open {
        c.show_garden = false;
    }
}

/// Step the hidden snake sim (ui layer calls every frame while active).
pub fn step_snake(c: &mut BananaCalc, dt: f32) {
    if !c.snake.active {
        return;
    }
    let ev = c.snake.step(dt);
    if !c.sound.muted {
        match ev {
            crate::snake::SnakeEvent::Ate => {
                c.snake_just_died = false;
                crate::orchestra::play_note(784.0);
            }
            crate::snake::SnakeEvent::Died => {
                c.snake_just_died = true;
                crate::orchestra::play_boom();
                crate::audio::pet_speak("the snake got you. banana shame.");
            }
            crate::snake::SnakeEvent::None => {}
        }
    }
}

/// The Peel Snake window: a 9x9 grid you steer with the arrow keys.
pub fn snake_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let cell = 26.0f32;
    let pad = 12.0f32;
    let w = crate::snake::W as f32 * cell + pad * 2.0;
    let h = crate::snake::H as f32 * cell + pad * 2.0;
    let win = egui::Window::new("\u{1f40d} PEEL SNAKE")
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 330.0));
    let mut open = true;
    win.show(ctx, |ui| {
        ui.set_width(w + 8.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
        let painter = ui.painter();
        // Board.
        painter.rect_filled(rect, 8.0, Color32::from_rgb(24, 30, 24));
        painter.rect_stroke(
            rect,
            8.0,
            egui::Stroke::new(1.5, Color32::from_rgb(90, 120, 90)),
            egui::StrokeKind::Middle,
        );
        let cell_pos = |x: usize, y: usize| -> egui::Pos2 {
            egui::pos2(
                rect.min.x + pad + x as f32 * cell + cell * 0.5,
                rect.min.y + pad + y as f32 * cell + cell * 0.5,
            )
        };
        // Food: a banana.
        painter.text(
            cell_pos(c.snake.food.0, c.snake.food.1),
            egui::Align2::CENTER_CENTER,
            "\u{1f34c}",
            egui::FontId::proportional(16.0),
            Color32::WHITE,
        );
        // Snake body.
        for (i, seg) in c.snake.body.iter().enumerate() {
            let col = if i == 0 {
                Color32::from_rgb(140, 230, 140)
            } else {
                Color32::from_rgb(90, 170, 90)
            };
            painter.circle_filled(cell_pos(seg.0, seg.1), cell * 0.42, col);
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("score: {}", c.snake.score))
                    .size(12.0)
                    .color(Color32::from_rgb(240, 200, 80)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(egui::RichText::new("quit").size(11.0))
                    .corner_radius(8.0);
                if ui.add(btn).clicked() {
                    c.snake.quit();
                    c.snake_just_died = false;
                    open = false;
                }
            });
        });
        if !c.snake.active {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("game over! type SNAKE again to replay.")
                    .size(10.5)
                    .italics()
                    .color(Color32::from_rgb(200, 130, 130)),
            );
            let btn = egui::Button::new(egui::RichText::new("play again").size(11.0))
                .fill(Color32::from_rgb(140, 230, 140))
                .corner_radius(8.0);
            if ui.add(btn).clicked() {
                c.snake.reset();
                c.snake_just_died = false;
            }
        } else {
            ui.label(
                egui::RichText::new("arrow keys steer. eat bananas. don't bite yourself.")
                    .size(10.0)
                    .italics()
                    .color(Color32::from_rgb(170, 165, 150)),
            );
        }
    });
    if !open {
        // Window closed via the X: treat as quit.
        c.snake.quit();
        c.snake_just_died = false;
    }
}

/// Step the boss fight timers (ui layer calls while a fight is live).
pub fn step_boss(c: &mut BananaCalc, dt: f32) {
    if c.boss.phase != crate::boss::BossPhase::Fighting {
        return;
    }
    let evs = c.boss.step(dt);
    if !c.sound.muted {
        for ev in evs {
            match ev {
                crate::boss::BossEvent::BossAttack => crate::orchestra::play_boom(),
                crate::boss::BossEvent::Blocked => crate::orchestra::play_note(440.0),
                crate::boss::BossEvent::Won => {
                    crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 100);
                    crate::audio::pet_speak("boss banana defeated! snack rewards unlocked.");
                }
                crate::boss::BossEvent::Lost => {
                    crate::audio::pet_speak("the boss mashed you. regroup, peely.");
                }
                _ => {}
            }
        }
    }
}

/// One mash button press: chips the boss, plays a thud.
pub fn boss_mash(c: &mut BananaCalc) {
    if c.boss.phase != crate::boss::BossPhase::Fighting {
        return;
    }
    let evs = c.boss.mash();
    if !c.sound.muted {
        for ev in evs {
            match ev {
                crate::boss::BossEvent::Hit => crate::orchestra::play_note(330.0),
                crate::boss::BossEvent::Fumbled => crate::orchestra::play_note(180.0),
                crate::boss::BossEvent::Won => {
                    crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 100);
                    crate::audio::pet_speak("boss banana defeated! snack rewards unlocked.");
                }
                _ => {}
            }
        }
    }
}

/// The boss arena: pick a boss, mash it down, collect banana rewards.
pub fn boss_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_boss;
    let win = egui::Window::new("\u{1f409} BOSS BATTLES")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(30.0, 330.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        match c.boss.phase {
            crate::boss::BossPhase::Idle => {
                ui.label(
                    egui::RichText::new("choose your opponent:")
                        .size(11.0)
                        .italics()
                        .color(Color32::from_rgb(170, 165, 150)),
                );
                ui.add_space(4.0);
                for (i, def) in crate::boss::BOSSES.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new(format!(
                                "{} {} ({} hp)",
                                def.icon, def.name, def.hp
                            ))
                            .size(12.0),
                        )
                        .fill(Color32::from_rgb(120, 60, 60))
                        .corner_radius(9.0);
                        if ui.add(btn).clicked() {
                            c.boss.start(i);
                        }
                    });
                    ui.label(
                        egui::RichText::new(format!("   \"{}\"", def.taunt))
                            .size(10.0)
                            .italics()
                            .color(Color32::from_rgb(150, 145, 130)),
                    );
                }
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "victories so far: {} \u{1f3c5}",
                        c.boss.victories
                    ))
                    .size(11.0)
                    .color(Color32::from_rgb(240, 200, 80)),
                );
            }
            crate::boss::BossPhase::Fighting => {
                let def = c.boss.def();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(def.icon).size(26.0));
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(def.name)
                                .size(13.0)
                                .color(Color32::from_rgb(255, 140, 120)),
                        );
                        ui.label(
                            egui::RichText::new(format!("\"{}\"", def.taunt))
                                .size(10.0)
                                .italics()
                                .color(Color32::from_rgb(150, 145, 130)),
                        );
                    });
                });
                ui.add_space(4.0);
                ui.add(
                    egui::ProgressBar::new(c.boss.hp_frac())
                        .text(format!("{}/{} hp", c.boss.hp, c.boss.max_hp))
                        .desired_width(280.0)
                        .fill(Color32::from_rgb(200, 80, 80)),
                );
                ui.add(
                    egui::ProgressBar::new((c.boss.stamina / 100.0).min(1.0))
                        .text(format!("grip {:.0}%", c.boss.stamina))
                        .desired_width(280.0)
                        .fill(Color32::from_rgb(120, 200, 120)),
                );
                ui.add_space(4.0);
                let mash_btn = egui::Button::new(
                    egui::RichText::new(format!("MASH! ({}/{})", c.boss.mash, crate::boss::MASH_PER_HIT))
                        .size(14.0),
                )
                .fill(Color32::from_rgb(245, 212, 66))
                .corner_radius(9.0);
                if ui.add(mash_btn).clicked() {
                    boss_mash(c);
                }
                ui.add_space(2.0);
                let flee_btn = egui::Button::new(egui::RichText::new("flee").size(11.0))
                    .corner_radius(8.0);
                if ui.add(flee_btn).clicked() {
                    c.boss.flee();
                }
            }
            crate::boss::BossPhase::Won => {
                let def = c.boss.def();
                ui.label(
                    egui::RichText::new(format!("{} DEFEATED!", def.name))
                        .size(14.0)
                        .color(Color32::from_rgb(140, 230, 140)),
                );
                ui.label(
                    egui::RichText::new(format!("reward: {} bananas \u{1f34c}", def.reward))
                        .size(12.0)
                        .color(Color32::from_rgb(240, 200, 80)),
                );
                ui.add_space(4.0);
                let btn = egui::Button::new(egui::RichText::new("collect").size(12.0))
                    .fill(Color32::from_rgb(140, 230, 140))
                    .corner_radius(9.0);
                if ui.add(btn).clicked() {
                    // Reward: straight into the banana pile economy.
                    c.set(c.display.parse::<f64>().unwrap_or(0.0) + def.reward as f64);
                    c.boss.flee();
                }
            }
            crate::boss::BossPhase::Lost => {
                ui.label(
                    egui::RichText::new("the boss mashed you into guacamole.")
                        .size(12.0)
                        .color(Color32::from_rgb(200, 130, 130)),
                );
                ui.add_space(4.0);
                let btn = egui::Button::new(egui::RichText::new("rematch").size(12.0))
                    .fill(Color32::from_rgb(245, 212, 66))
                    .corner_radius(9.0);
                if ui.add(btn).clicked() {
                    c.boss.start(c.boss.index);
                }
            }
        }
    });
    if !open {
        c.show_boss = false;
        if c.boss.phase == crate::boss::BossPhase::Fighting {
            c.boss.flee();
        }
    }
}
