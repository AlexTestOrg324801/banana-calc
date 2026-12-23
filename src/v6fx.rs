// v6 feature wiring, extracted from ui.rs to keep it under the size budget:
// weather/haunted/slots frame stepping, the pet-row v6 buttons, the
// Talk-to-Peely chat row, and the v6 overlay drawing.
use crate::app::{commas, BananaCalc};
use crate::audio::{pet_speak, whisper_speak};
use crate::fx::Rain;
use eframe::egui::{self, Color32};

/// Per-frame v6 simulation: weather, haunting, and slot resolution.
pub fn step_v6(c: &mut BananaCalc, ctx: &egui::Context, dt: f32) {
    // Weather Wars — wind pushes the pile, snow falls, storms flash.
    {
        let wt = c.started.elapsed().as_secs_f32();
        if c.demo_flash {
            // Demo mode: hold the synthetic storm so the live fetcher
            // can't overwrite it mid-screenshot.
            c.weather = Some(crate::data::Weather {
                temp: 28.0,
                feels: 20.0,
                wind: 34.0,
                code: 95,
            });
        }
        let weather_active = match &c.weather {
            Some(w) => {
                // Wind: gusts shove the banana pile sideways.
                let force = crate::weatherfx::wind_force(w.wind, wt);
                c.pile.wind = force;
                c.snow.wind = force * 0.4; // flakes drift with the gusts
                // Snow: fall while it's snowing or below freezing.
                if crate::weatherfx::snow_active(w.code, w.temp) {
                    let b = egui::Rect::from_min_size(
                        egui::pos2(0.0, 0.0),
                        egui::vec2(360.0, 640.0),
                    );
                    c.snow.top_up(70, b);
                    c.snow.step(dt, wt, b);
                    ctx.request_repaint_after(std::time::Duration::from_millis(33));
                } else {
                    // Let lingering flakes finish falling, then stop.
                    if !c.snow.flakes.is_empty() {
                        let b =
                            egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                        c.snow.step(dt, wt, b);
                        c.snow.flakes.retain(|f| f.y < 650.0);
                        ctx.request_repaint_after(std::time::Duration::from_millis(33));
                    }
                }
                // Lightning: flash + thunder during thunderstorms.
                if crate::weatherfx::is_stormy(w.code) {
                    if c.lightning.tick(dt) && !c.sound.muted {
                        crate::orchestra::play_thunder();
                    }
                    if c.demo_flash {
                        // Demo mode: keep a pulsing flash alive for screenshots.
                        c.lightning.flash = 0.5 + 0.5 * (wt * 5.0).sin().abs();
                    }
                    if c.lightning.flash > 0.0 {
                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                    }
                    true
                } else {
                    false
                }
            }
            None => false,
        };
        let _ = weather_active;
    }
    // Haunted Calc — ghosts drift + whispers after dark (or on toggle).
    if c.haunted || c.haunted_auto {
        let b = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
        let wt = c.started.elapsed().as_secs_f32();
        c.ghosts.top_up(5, b);
        if c.ghosts.step(dt, wt, b) && !c.sound.muted {
            let mut seed = c.ghosts.seed;
            whisper_speak(&crate::ghost::whisper(&mut seed));
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    } else if !c.ghosts.list.is_empty() {
        c.ghosts.list.clear();
    }
    // Banana Slots — resolve a spin that just finished.
    if c.slots.spinning {
        if let Some(reels) = c.slots.step(dt) {
            let m = crate::slots::matches(&reels);
            c.slots.result = Some((crate::slots::outcome_msg(m), std::time::Instant::now()));
            if m == 3 {
                c.rain = Some(Rain::burst());
                if let Ok(v) = c.display.parse::<f64>() {
                    let d = v * crate::slots::payout_mult(m) as f64;
                    c.display = if d.fract() == 0.0 {
                        commas(d as i64)
                    } else {
                        format!("{d:.2}")
                    };
                }
                c.pet.say("JACKPOT!!!", std::time::Instant::now());
                if !c.sound.muted {
                    pet_speak("jackpot! double bananas for you!");
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}

/// The v6 buttons on the pet row: slots lever, ghost toggle, talk toggle.
pub fn v6_buttons(ui: &mut egui::Ui, c: &mut BananaCalc, t_banana: Color32) {
    // Banana Slots lever.
    let slot_btn = egui::Button::new(egui::RichText::new("\u{1f3b0}").size(15.0))
        .fill(if c.slots.spinning {
            t_banana
        } else {
            Color32::TRANSPARENT
        })
        .corner_radius(10.0);
    if ui
        .add(slot_btn)
        .on_hover_text("banana slots: three of a kind pays x2")
        .clicked()
        && !c.slots.spinning
    {
        c.slots.spin();
        c.sound.play();
    }
    // Haunted Calc toggle.
    let ghost_btn = egui::Button::new(egui::RichText::new("\u{1f47b}").size(15.0))
        .fill(if c.haunted || c.haunted_auto {
            t_banana
        } else {
            Color32::TRANSPARENT
        })
        .corner_radius(10.0);
    if ui
        .add(ghost_btn)
        .on_hover_text("haunted calc: summon the peeled ones")
        .clicked()
    {
        c.haunted = !c.haunted;
        if c.haunted && !c.sound.muted {
            let mut seed = c.ghosts.seed;
            whisper_speak(&crate::ghost::whisper(&mut seed));
            c.ghosts.next_whisper = 8.0;
        }
    }
    // Talk to Peely toggle.
    let talk_btn = egui::Button::new(egui::RichText::new("\u{1f4ac}").size(15.0))
        .fill(if c.chat_open {
            t_banana
        } else {
            Color32::TRANSPARENT
        })
        .corner_radius(10.0);
    if ui
        .add(talk_btn)
        .on_hover_text("talk to Peely: ask him anything")
        .clicked()
    {
        c.chat_open = !c.chat_open;
        c.chat_need_focus = c.chat_open;
    }
}

/// The Talk-to-Peely question box + 5-second reply bubble, in the flow
/// layout right below the pet row.
pub fn chat_row(ui: &mut egui::Ui, c: &mut BananaCalc, pet_now: std::time::Instant, t_cream: Color32) {
    if c.chat_open {
        let chat_frame = egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(62, 42, 15, 140))
            .inner_margin(egui::Margin::same(4))
            .corner_radius(12.0);
        chat_frame.show(ui, |ui| {
            ui.push_id("peely_chat", |ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut c.chat_input)
                        .hint_text("ask Peely anything... (Enter = ask)")
                        .text_color(t_cream)
                        .desired_width(f32::INFINITY),
                );
                c.chat_focused = resp.has_focus();
                if c.chat_need_focus {
                    resp.request_focus();
                    c.chat_need_focus = false;
                }
                let esc = ui.input(|i| i.key_pressed(egui::Key::Escape)) && resp.has_focus();
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter)) && resp.has_focus();
                if esc {
                    c.chat_open = false;
                    c.chat_focused = false;
                } else if enter && !c.chat_input.trim().is_empty() {
                    let q = c.chat_input.trim().to_string();
                    c.chat_input.clear();
                    // Seed varies per ask so fallback wisdom rotates.
                    let mut seed = 0x5eedu32 ^ (c.stats.pets as u32).wrapping_mul(2654435761);
                    let a = crate::peely::answer(&q, &mut seed);
                    c.chat_answer = Some((a, pet_now));
                    if !c.sound.muted {
                        pet_speak(&c.chat_answer.as_ref().unwrap().0);
                    }
                }
            });
        });
    }
    // Peely's reply bubble, fresh for 5 seconds.
    let fresh = c
        .chat_answer
        .as_ref()
        .map(|(_, at)| pet_now.duration_since(*at).as_secs_f32() < 5.0)
        .unwrap_or(false);
    if !fresh {
        c.chat_answer = None;
    }
    if let Some((ans, _)) = c.chat_answer.clone() {
        let bubble_frame = egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(255, 248, 220, 235))
            .inner_margin(egui::Margin::same(6))
            .corner_radius(12.0);
        bubble_frame.show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("\u{1f34c} Peely: {ans}"))
                        .size(12.0)
                        .color(Color32::from_rgb(62, 42, 15))
                        .strong(),
                )
                .wrap(),
            );
        });
    }
}

/// v6 overlay painting: haunted glow + ghosts, snowfall, lightning flash.
pub fn draw_v6(painter: &egui::Painter, panel_area: egui::Rect, c: &BananaCalc) {
    if c.haunted || c.haunted_auto {
        if !c.ghosts.list.is_empty() {
            c.ghosts.draw(painter, panel_area.min);
        }
        let pulse = 0.5 + 0.5 * (c.started.elapsed().as_secs_f32() * 1.5).sin();
        let a = (30.0 + 30.0 * pulse) as u8;
        painter.rect_filled(
            panel_area,
            0.0,
            Color32::from_rgba_unmultiplied(60, 255, 110, a),
        );
        painter.rect_stroke(
            panel_area,
            0.0,
            egui::Stroke::new(3.0, Color32::from_rgba_unmultiplied(120, 255, 150, 200)),
            egui::StrokeKind::Middle,
        );
    }
    if !c.snow.flakes.is_empty() {
        c.snow.draw(painter, panel_area.min);
    }
    if c.lightning.flash > 0.0 {
        let a = (c.lightning.flash * 160.0) as u8;
        painter.rect_filled(
            panel_area,
            0.0,
            Color32::from_rgba_unmultiplied(255, 255, 240, a),
        );
    }
}
