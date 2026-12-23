// v18: Banana Stack hub tab — rendering + wiring for the stacking mini-game.
// The pure game logic lives in stacker.rs; this module draws the tower, handles
// the drop input (button / play-area click / Space), plays sounds, and awards
// the new-best coin bonus. No file I/O here (persistence is app.rs).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::stacker::{self, DropResult, LAYER_H, PLAY_W};

/// Index of the Banana Stack tab inside the v10 hub.
pub const STACK_TAB: usize = 24;

/// Vertical space reserved at the top of the play area for the sliding banana.
const TOP_MARGIN: f32 = 90.0;
/// Height of the play area drawn in the tab.
const PLAY_H: f32 = 340.0;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);

/// The Banana Stack hub tab. Called from the v10 hub dispatch.
pub fn tab_stack(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Header: score / best / new-run button.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Score {}", c.stack.score))
                .size(13.0)
                .strong()
                .color(BANANA),
        );
        ui.add_space(12.0);
        ui.label(RichText::new(format!("Best {}", c.stack.best)).size(13.0).color(CREAM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(RichText::new("New").size(12.0)).clicked() {
                c.stack.reset();
                c.maybe_save();
            }
        });
    });
    ui.add_space(6.0);

    // Play area.
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(PLAY_W, PLAY_H), egui::Sense::click());
    ui.painter()
        .rect_filled(rect, 10.0, Color32::from_rgb(38, 30, 16));

    let n = c.stack.layers.len();
    if n == 0 {
        // Not started yet: a centered hint.
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "\u{1f34c} press Play to start stacking",
            egui::FontId::proportional(14.0),
            DIM,
        );
    } else {
        // Tower: the top layer is anchored near the top; lower layers run off
        // the bottom as the tower grows (a camera effect).
        let anchor = rect.min.y + TOP_MARGIN;
        for (i, layer) in c.stack.layers.iter().enumerate() {
            let top_y = anchor + (n - 1 - i) as f32 * LAYER_H;
            let bottom_y = top_y + LAYER_H;
            if bottom_y < rect.min.y || top_y > rect.max.y {
                continue; // off-screen
            }
            let x0 = rect.min.x + layer.center - layer.width / 2.0;
            let r = egui::Rect::from_min_max(
                egui::pos2(x0, top_y + 1.0),
                egui::pos2(x0 + layer.width, bottom_y - 1.0),
            );
            let fill = if i % 2 == 0 {
                Color32::from_rgb(255, 214, 10)
            } else {
                Color32::from_rgb(236, 196, 18)
            };
            ui.painter().rect_filled(r, egui::CornerRadius::same(7), fill);
        }
        // The sliding banana, one layer above the top.
        if c.stack.active && !c.stack.over {
            let top_y = anchor - LAYER_H;
            let x0 = rect.min.x + c.stack.active_x - c.stack.active_w / 2.0;
            let r = egui::Rect::from_min_max(
                egui::pos2(x0, top_y + 1.0),
                egui::pos2(x0 + c.stack.active_w, top_y + LAYER_H - 1.0),
            );
            ui.painter().rect_filled(r, egui::CornerRadius::same(7), Color32::from_rgb(255, 232, 70));
        }
    }

    // Clicking the play area drops the banana.
    if resp.clicked() && c.stack.active && !c.stack.over {
        stack_drop(c);
    }

    ui.add_space(8.0);
    // Controls + status.
    ui.vertical_centered(|ui| {
        if !c.stack.active && !c.stack.over {
            if ui
                .button(RichText::new("\u{1f34c} Play").size(15.0).strong())
                .clicked()
            {
                c.stack.reset();
            }
            ui.label(
                RichText::new("stack the bananas as high as you can — clip the edge and it gets cut!")
                    .size(11.0)
                    .color(DIM),
            );
        } else if c.stack.over {
            ui.label(
                RichText::new(format!(
                    "Game over — {} layers. Best {}.",
                    c.stack.score, c.stack.best
                ))
                .size(12.5)
                .strong()
                .color(BAD),
            );
            if c.stack.is_new_best() {
                ui.label(RichText::new("new personal record! \u{1f3c6}").size(12.0).color(GOOD));
            }
            if ui
                .button(RichText::new("\u{1f34c} Play again").size(15.0).strong())
                .clicked()
            {
                c.stack.reset();
                c.maybe_save();
            }
        } else {
            if ui
                .button(RichText::new("DROP \u{1f34c}").size(16.0).strong())
                .clicked()
            {
                stack_drop(c);
            }
            ui.label(
                RichText::new("space or DROP to drop — land it clean for a perfect peel")
                    .size(11.0)
                    .color(DIM),
            );
        }
    });
    if let Some(msg) = &c.coin_msg {
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(msg).size(11.5).color(GOOD));
        });
    }
}

/// Advance the simulation one frame. Call from the ui tick; returns true when
/// the game is animating and needs another repaint.
pub fn stack_tick(c: &mut BananaCalc, dt: f32) -> bool {
    if c.show_v10hub && c.v10hub_tab == STACK_TAB && c.stack.active && !c.stack.over {
        c.stack.step(dt);
        return true;
    }
    false
}

/// Drop the active banana. Wires sound, the new-best coin bonus, and toasts.
pub fn stack_drop(c: &mut BananaCalc) {
    if !c.stack.active || c.stack.over {
        return;
    }
    let best_before = c.stack.best;
    let res = c.stack.drop();
    if !c.sound.muted {
        match res {
            DropResult::Perfect => crate::orchestra::play_melody(&[659.0, 784.0, 988.0], 70),
            DropResult::Stacked => crate::orchestra::play_note(440.0),
            DropResult::Missed => crate::orchestra::play_note(150.0),
        }
    }
    match res {
        DropResult::Missed => {
            // The run ended; best is already recorded inside drop().
            // v20: the run's layers count toward today's challenge board.
            c.challenge.today.stack_best = c.challenge.today.stack_best.max(c.stack.score);
            c.maybe_save();
        }
        _ => {
            if c.stack.best > best_before {
                // New personal best: a small, bounded coin bonus + toast.
                c.wallet.earn(stacker::NEW_BEST_COINS);
                c.coin_msg = Some(format!(
                    "+{} coins — new best ({} layers)!",
                    stacker::NEW_BEST_COINS, c.stack.best
                ));
                c.achievements.toasts.push(crate::achv::Toast {
                    title: "Banana Stack record!",
                    desc: "A new tower records. The peel is impressed.",
                    icon: "\u{1f34c}",
                    start: std::time::Instant::now(),
                });
            } else {
                c.coin_msg = None;
            }
            if res == DropResult::Perfect
                && c.stack.perfect_streak >= stacker::STREAK_TOAST_AT
                && c.stack.perfect_streak % stacker::STREAK_TOAST_AT == 0
            {
                c.achievements.toasts.push(crate::achv::Toast {
                    title: "Perfect peel streak!",
                    desc: "Precision. The tower doesn't even wobble.",
                    icon: "\u{2728}",
                    start: std::time::Instant::now(),
                });
            }
            c.maybe_save();
        }
    }
}
