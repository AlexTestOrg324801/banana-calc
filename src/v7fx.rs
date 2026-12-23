// v7 feature wiring: frame stepping, pointer input, overlay painting, the
// arcade deck buttons, and the market/mini-calc windows. Kept out of ui.rs
// to stay under the size budget.
use crate::app::BananaCalc;
use crate::ufo::{UfoEvent, UfoPhase};
use eframe::egui::{self, Color32};

const PANEL: (f32, f32) = (360.0, 640.0);

fn bounds() -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(PANEL.0, PANEL.1))
}

/// Per-frame v7 simulation: volcano, ninja, UFO, market, band, radio, micro.
pub fn step_v7(c: &mut BananaCalc, ctx: &egui::Context, dt: f32) {
    let b = bounds();
    // --- Volcano Equals ---
    if c.volcano.armed {
        if let Some(dr) = c.display_rect {
            c.volcano.erupt(dr);
            c.pet.say("ERUPTION!!! \u{1f30b}", std::time::Instant::now());
            if !c.sound.muted {
                crate::orchestra::play_boom();
            }
        }
    }
    if c.volcano.active {
        let done = c.volcano.step(dt, b);
        if !done {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
    // --- Ninja Peel ---
    if c.ninja.active {
        c.ninja.step(dt, b);
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
    // --- UFO Abduction ---
    match c.ufo.step(dt, b) {
        UfoEvent::Beam => {
            // The saucer tractor-beams one pile banana away.
            c.pile.pop_top();
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        UfoEvent::Zapped => {
            c.rain = Some(crate::fx::Rain::burst());
            c.stats.ufo_zaps += 1;
            c.check_achievements();
            c.pet.say("SALUTE! \u{1fae} bananas saved!", std::time::Instant::now());
            if !c.sound.muted {
                crate::orchestra::play_whoosh();
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        UfoEvent::Escaped => {
            c.pet.say("my bananas!! \u{1f62d}", std::time::Instant::now());
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        UfoEvent::None => {
            if c.ufo.phase != UfoPhase::Idle {
                ctx.request_repaint_after(std::time::Duration::from_millis(33));
            }
        }
    }
    // --- Banana Futures ---
    if c.market.tick(dt).is_some() {
        c.stats.market_best = c.stats.market_best.max(c.market.best_profit);
        if c.show_market {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
    // --- Achievement Band ---
    if c.band.enabled {
        let unlocked = c.achievements.unlocked_count();
        if let Some(hit) = c.band.step(dt, unlocked) {
            if !c.sound.muted {
                crate::band::Band::play(hit);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
    // --- Lo-fi Banana Radio ---
    if c.radio.on {
        if let Some(ev) = c.radio.step(dt) {
            if !c.sound.muted {
                c.radio.play(ev);
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        c.radio_secs += dt;
        if c.radio_secs >= 60.0 {
            c.radio_secs -= 60.0;
            c.stats.radio_minutes += 1;
            c.check_achievements();
        }
    }
    // --- Calc-in-Calc ---
    if c.micro.open {
        c.micro.step(dt);
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    // --- Demo sound suite (BANANA_CALC_DEMO=v7sound): fires the v7 one-shot
    // sounds in sequence so a single mic recording showcases them. ---
    if c.demo_suite {
        let start = *c
            .demo_suite_start
            .get_or_insert_with(std::time::Instant::now);
        let t = start.elapsed().as_secs_f32();
        // Cue times (s) for boom / ninja combo / UFO / lo-fi / note / voice.
        let cues = [0.6f32, 1.8, 2.05, 2.3, 3.6, 5.0, 6.2, 7.2];
        while (c.demo_suite_step as usize) < cues.len()
            && t >= cues[c.demo_suite_step as usize]
        {
            if !c.sound.muted {
                match c.demo_suite_step {
                    0 => crate::orchestra::play_boom(),
                    1 => crate::orchestra::play_note(660.0),
                    2 => crate::orchestra::play_note(715.0),
                    3 => crate::orchestra::play_note(770.0),
                    4 => crate::orchestra::play_whoosh(),
                    5 => c.radio.play(crate::radio::RadioEvent::Chord),
                    6 => crate::orchestra::play_note(880.0),
                    7 => crate::audio::pet_speak("wall street peely approves. sold high!"),
                    _ => {}
                }
            }
            c.demo_suite_step += 1;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

/// Ninja slicing: drag the pointer across the panel to slash bananas.
pub fn ninja_input(c: &mut BananaCalc, ctx: &egui::Context, panel_area: egui::Rect) {
    if !c.ninja.active {
        return;
    }
    let down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
    if !down {
        return;
    }
    let cur = ctx.input(|i| i.pointer.latest_pos());
    if let Some(cur) = cur {
        let p = egui::pos2(cur.x - panel_area.min.x, cur.y - panel_area.min.y);
        // Feed the trail; slice the previous swipe segment against bananas.
        let a = c.ninja.last_pos.unwrap_or(p);
        c.ninja.swipe(p);
        let sliced = c.ninja.slice(a, p);
        c.ninja.last_pos = Some(p);
        if sliced > 0 {
            c.stats.ninja_slices += sliced as u64;
            c.check_achievements();
            if !c.sound.muted {
                // Rising slice pitch with combo size.
                let f = 660.0 + (c.ninja.combo.min(12) as f32) * 55.0;
                crate::orchestra::play_note(f);
            }
        }
    }
}

/// Overlay painting: ninja bananas + splats, the UFO, volcano lava/ash.
pub fn draw_v7(painter: &egui::Painter, panel_area: egui::Rect, c: &BananaCalc) {
    if c.ninja.active || !c.ninja.splats.is_empty() {
        c.ninja.draw(painter, panel_area);
    }
    if c.ufo.phase != UfoPhase::Idle {
        c.ufo.draw(painter, panel_area);
    }
    if c.volcano.active {
        if let Some(dr) = c.display_rect {
            c.volcano.draw(painter, panel_area, dr);
        }
    }
}

/// The arcade deck: one compact row of v7 toggles under the pet row.
/// `horizontal_wrapped` so a future button can never bleed past the window.
pub fn v7_deck(ui: &mut egui::Ui, c: &mut BananaCalc, t_banana: Color32, t_cream: Color32) {
    ui.horizontal_wrapped(|ui| {
        let deck_btn = |ui: &mut egui::Ui, icon: &str, on: bool, tip: &str| {
            let btn = egui::Button::new(egui::RichText::new(icon).size(14.0))
                .fill(if on { t_banana } else { Color32::TRANSPARENT })
                .corner_radius(9.0);
            ui.add(btn).on_hover_text(tip)
        };
        if deck_btn(ui, "\u{1f977}", c.ninja.active, "ninja peel (N): slash the bananas!").clicked() {
            c.ninja.active = !c.ninja.active;
            if c.ninja.active {
                c.ninja.bananas.clear();
                c.ninja.combo = 0;
                c.ninja.next_spawn = 0.2;
            }
        }
        if deck_btn(ui, "\u{1f4c8}", c.show_market, "banana futures: trade BANANA with peel coins").clicked() {
            c.show_market = !c.show_market;
        }
        if deck_btn(ui, "\u{1f3ba}", c.band.enabled, "achievement band: unlocks as you earn trophies").clicked() {
            c.band.enabled = !c.band.enabled;
        }
        if deck_btn(ui, "\u{1f579}\u{fe0f}", c.micro.open, "calc-in-calc: solve the mini puzzle").clicked() {
            c.micro.open = !c.micro.open;
        }
        if deck_btn(ui, "\u{1f4fb}", c.radio.on, "lo-fi banana radio: chill beats + key hits").clicked() {
            c.radio.on = !c.radio.on;
            if c.radio.on && !c.sound.muted {
                c.radio.next_track();
            }
        }
        let unlocked = crate::costumes::CostumeState::unlocked_count(c.achievements.unlocked_count());
        let costume_tip = if unlocked == 0 {
            "pet costumes: unlock with achievements"
        } else {
            "pet costumes: cycle Peely's wardrobe"
        };
        if deck_btn(ui, "\u{1f3ad}", c.costume.worn.is_some(), costume_tip).clicked() && unlocked > 0 {
            if let Some(quip) = c.costume.cycle(c.achievements.unlocked_count()) {
                c.pet.say(quip, std::time::Instant::now());
                if !c.sound.muted {
                    crate::audio::pet_speak(quip);
                }
            }
        }
        // Now-playing ticker when the radio is on.
        if c.radio.on {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "\u{1f4fb} {}",
                            crate::radio::TRACKS[c.radio.track % crate::radio::TRACKS.len()]
                        ))
                        .size(10.0)
                        .italics()
                        .color(t_cream),
                    ),
                );
            });
        }
    });
}

/// The Banana Futures trading window.
pub fn market_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_market;
    let win = egui::Window::new("\u{1f4c8} BANANA FUTURES")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .title_bar(true)
        .default_pos(egui::pos2(30.0, 200.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        // Chart.
        let (rect, _) = ui.allocate_exact_size(egui::vec2(292.0, 110.0), egui::Sense::hover());
        c.market.draw_chart(&ui.painter(), rect);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let buy = egui::Button::new(
                egui::RichText::new(format!("BUY 1 \u{1f34c} @ {:.2}", c.market.price)).size(13.0),
            );
            if ui.add(buy).clicked() {
                if c.market.buy() {
                    c.sound.play();
                    if !c.sound.muted {
                        crate::audio::pet_speak("bought the dip! or the peak. one of those.");
                    }
                }
            }
            let sell = egui::Button::new(
                egui::RichText::new(format!("SELL 1 \u{1f34c} @ {:.2}", c.market.price)).size(13.0),
            );
            if ui.add(sell).clicked() && c.market.sell() {
                c.sound.play();
                c.stats.market_best = c.stats.market_best.max(c.market.best_profit);
                c.check_achievements();
                if !c.sound.muted {
                    crate::audio::pet_speak("sold high! wall street peely approves.");
                }
                c.maybe_save();
            }
        });
        ui.label(
            egui::RichText::new(format!(
                "holdings: {:.0} shares \u{b7} P&L {:+.2} \u{b7} best trade {:+.2}",
                c.market.shares,
                c.market.pnl(),
                c.market.best_profit
            ))
            .size(11.0)
            .color(Color32::from_rgb(180, 180, 190)),
        );
    });
    c.show_market = open;
}

/// The mini calculator window (calc-in-calc).
pub fn micro_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.micro.open;
    let win = egui::Window::new("\u{1f579}\u{fe0f} mini-peely")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(200.0, 320.0));
    let mut solved = false;
    win.show(ctx, |ui| {
        ui.set_width(130.0);
        solved = c.micro.draw(ui);
    });
    c.micro.open = open;
    if solved {
        c.stats.micro_solves += 1;
        c.check_achievements();
        c.pet.say("calc-ception! \u{1f92f}", std::time::Instant::now());
        if !c.sound.muted {
            crate::orchestra::play_note(880.0);
        }
        c.maybe_save();
    }
}
