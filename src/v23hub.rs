// v23: Banana Pinball + public Peel Snake hub tabs — rendering and wiring.
// The pure logic lives in pinball.rs and snake.rs; this module draws the
// tables, pays out finishes / new-best bonuses, and plays sounds. Pinball
// gets its own physics tick (like breakout); the snake reuses the v8 layer's
// single stepper and only banks hub-run stats here. No file I/O (app.rs saves).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::pinball::{self, State as PState};

/// Index of the Banana Pinball tab inside the v10 hub.
pub const PINBALL_TAB: usize = 32;
/// Index of the public Peel Snake tab inside the v10 hub.
pub const SNAKE_TAB: usize = 33;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);
const PANEL: Color32 = Color32::from_rgb(60, 48, 22);
const TABLE_BG: Color32 = Color32::from_rgb(26, 22, 40);
const TABLE_WALL: Color32 = Color32::from_rgb(96, 84, 140);

fn now_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

// ---------------------------------------------------------------------------
// Tab 32: Banana Pinball
// ---------------------------------------------------------------------------

/// Advance the pinball sim while its tab is open. Returns true when the hub
/// should keep repainting (game live). Pays out exactly once on game over.
pub fn pinball_tick(c: &mut BananaCalc, dt: f32) -> bool {
    if !c.show_v10hub || c.v10hub_tab != PINBALL_TAB {
        return false;
    }
    if c.demo_pinball_frozen {
        return false; // demo-capture pose: hold the frame
    }
    let st = c.pinball.state;
    if st == PState::GameOver {
        return false; // over; wait for the player to restart
    }
    let was_playing = st == PState::Playing;
    let score_before = c.pinball.score;
    let jackpots_before = c.pinball.jackpots;
    let balls_before = c.pinball.balls_left;
    c.pinball.tick(dt);
    if !c.sound.muted {
        if c.pinball.jackpots > jackpots_before {
            crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0, 1319.0], 55);
        } else if c.pinball.score > score_before {
            crate::orchestra::play_note(330.0 + ((c.pinball.score % 7) as f32) * 45.0);
        }
        if c.pinball.balls_left < balls_before && c.pinball.state != PState::GameOver {
            crate::orchestra::play_note(196.0); // the drain groan
        }
    }
    if was_playing && c.pinball.state == PState::GameOver {
        if !c.sound.muted {
            crate::orchestra::play_melody(&[392.0, 330.0, 262.0], 120);
        }
        pinball_payout(c);
    }
    true
}

/// Pay a finished pinball game: finish coins + jackpot bonus + new-best kicker.
pub fn pinball_payout(c: &mut BananaCalc) {
    c.pinball.finish(); // latched: banks games/best exactly once
    let new_best = c.pinball.new_best;
    let jackpots = c.pinball.jackpots as i64;
    let mut coins =
        crate::economy::PINBALL_FINISH_COINS + jackpots * crate::economy::PINBALL_JACKPOT_COINS;
    if new_best {
        coins += crate::economy::PINBALL_NEW_BEST_COINS;
        c.pinball.new_best = false;
    }
    c.wallet.earn(coins);
    c.pet.care_boost(); // v24: playing with Peely keeps him happy
    let mut msg = format!("+{} coins — pinball game finished ({} pts)", coins, c.pinball.score);
    if jackpots > 0 {
        msg = format!(
            "+{} coins — {} pts with {} jackpot{}!",
            coins,
            c.pinball.score,
            jackpots,
            if jackpots == 1 { "" } else { "s" }
        );
    }
    c.coin_msg = Some(msg);
    if new_best {
        c.achievements.toasts.push(crate::achv::Toast {
            title: "New high score!",
            desc: "The flippers bow. The bumpers applaud. Banana pinball royalty.",
            icon: "\u{1f579}",
            start: std::time::Instant::now(),
        });
    }
    c.maybe_save();
}

/// The Banana Pinball hub tab. Called from the v10 hub dispatch.
pub fn tab_pinball(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (the painter + input below need these without borrowing c).
    let state = c.pinball.state;
    let score = c.pinball.score;
    let balls_left = c.pinball.balls_left;
    let best = c.pinball.best;
    let games = c.pinball.games;
    let jackpots = c.pinball.jackpots;
    let lanes = c.pinball.lanes;
    let ball_x = c.pinball.ball_x;
    let ball_y = c.pinball.ball_y;
    let ((ll1, ll2), (ll3, ll4)) = (c.pinball.flipper_seg(true), c.pinball.flipper_seg(false));
    // v24: the table wears the equipped skin's palette.
    let sk = crate::skins::skin(c.skin_idx);

    // Keyboard: arrows/A-D hold the flippers, Space launches.
    let ctx = ui.ctx();
    let (kb_left, kb_right, space) = ctx.input(|i| {
        (
            i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A),
            i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D),
            i.key_pressed(egui::Key::Space),
        )
    });
    let ptr_down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f579} Banana Pinball")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Best {}", best))
                    .size(12.0)
                    .color(DIM),
            );
        });
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Score {}", score))
                .size(13.0)
                .strong()
                .color(BANANA),
        );
        ui.add_space(12.0);
        ui.label(
            RichText::new("\u{1f34c}".repeat(balls_left as usize))
                .size(13.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lane_lights: String = lanes
                .iter()
                .map(|&l| if l { "\u{2b50}" } else { "\u{26aa}" })
                .collect();
            ui.label(
                RichText::new(format!("{}  jackpots {}", lane_lights, jackpots))
                    .size(11.0)
                    .color(DIM),
            );
        });
    });
    ui.add_space(4.0);

    // The table (capped so the tall field fits the hub window).
    let width = ui.available_width().min(160.0);
    let scale = width / pinball::FIELD_W;
    let height = pinball::FIELD_H * scale;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, sk.bg);
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(2.0, sk.wall),
        egui::StrokeKind::Middle,
    );
    let tp = |x: f32, y: f32| -> egui::Pos2 {
        rect.min + egui::vec2(x * scale, y * scale)
    };

    // Jackpot rollover lanes.
    for i in 0..3 {
        let (lx, ly) = pinball::LANES[i];
        let col = if lanes[i] {
            sk.lane_on
        } else {
            sk.lane_off
        };
        painter.circle(
            tp(lx, ly),
            pinball::LANE_RADIUS * scale,
            col,
            egui::Stroke::new(1.5, sk.wall),
        );
    }
    // Bumpers.
    for &(bx, by) in pinball::BUMPERS.iter() {
        painter.circle_filled(
            tp(bx, by),
            pinball::BUMPER_R * scale,
            sk.bumper,
        );
        painter.circle(
            tp(bx, by),
            pinball::BUMPER_R * scale,
            sk.wall,
            egui::Stroke::new(1.5, sk.wall),
        );
        painter.circle_filled(tp(bx, by), 3.0 * scale, sk.bumper_core);
    }
    // Slingshots.
    let sling_stroke = egui::Stroke::new(3.0 * scale.max(1.0), sk.sling);
    for &(x1, y1, x2, y2) in pinball::SLINGS.iter() {
        painter.line_segment([tp(x1, y1), tp(x2, y2)], sling_stroke);
    }
    // Flippers (rounded caps: thick segment + end circles).
    let flip_stroke = egui::Stroke::new(pinball::FLIP_R * 2.0 * scale, sk.flipper);
    for ((x1, y1), (x2, y2)) in [(ll1, ll2), (ll3, ll4)] {
        painter.line_segment([tp(x1, y1), tp(x2, y2)], flip_stroke);
        painter.circle_filled(tp(x1, y1), pinball::FLIP_R * scale, sk.flipper);
        painter.circle_filled(tp(x2, y2), pinball::FLIP_R * scale, sk.flipper);
    }
    // Plunger (only while a ball waits).
    if state == PState::Ready {
        let p = egui::Rect::from_min_size(
            tp(pinball::PLUNGER_X - 4.0, pinball::PLUNGER_Y + 4.0),
            egui::vec2(8.0 * scale, 6.0 * scale),
        );
        painter.rect_filled(p, 2.0, sk.sling);
    }
    // Ball.
    painter.circle(
        tp(ball_x, ball_y),
        pinball::BALL_R * scale,
        sk.ball,
        egui::Stroke::new(1.0, sk.wall),
    );

    // State banner over the table.
    let banner = match state {
        PState::Ready => Some(("Launch \u{2026} space or the button".to_string(), CREAM)),
        PState::GameOver => Some((
            format!("\u{1f3b2} Game over — {} pts", score),
            BAD,
        )),
        PState::Playing => None,
    };
    if let Some((text, color)) = banner {
        painter.text(
            // Upper-middle: bumpers sit higher, lanes higher still — this
            // strip stays clear.
            egui::pos2(rect.center().x, rect.min.y + height * 0.42),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(12.0),
            color,
        );
    }

    // A plain tap on the table in Ready launches.
    if resp.clicked() && state == PState::Ready {
        c.pinball.launch();
        if !c.sound.muted {
            crate::orchestra::play_whoosh();
        }
        c.maybe_save();
    }

    ui.add_space(6.0);
    // Controls: flipper hold-buttons + launch + new game.
    let mut btn_left = false;
    let mut btn_right = false;
    ui.horizontal(|ui| {
        let l = ui.add(
            egui::Button::new(
                RichText::new("\u{25c0} flip").size(12.0).strong().color(CREAM),
            )
            .fill(PANEL)
            .corner_radius(8.0)
            .min_size(egui::vec2(64.0, 30.0)),
        );
        btn_left = l.contains_pointer() && ptr_down;
        ui.add_space(6.0);
        let launch = ui.add_enabled(
            state == PState::Ready,
            egui::Button::new(
                RichText::new("Launch \u{1f34c}")
                    .size(13.0)
                    .strong()
                    .color(if state == PState::Ready { Color32::BLACK } else { DIM }),
            )
            .fill(if state == PState::Ready { BANANA } else { PANEL })
            .corner_radius(8.0),
        );
        if launch.clicked() && state == PState::Ready {
            c.pinball.launch();
            if !c.sound.muted {
                crate::orchestra::play_whoosh();
            }
            c.maybe_save();
        }
        ui.add_space(6.0);
        let r = ui.add(
            egui::Button::new(
                RichText::new("flip \u{25b6}").size(12.0).strong().color(CREAM),
            )
            .fill(PANEL)
            .corner_radius(8.0)
            .min_size(egui::vec2(64.0, 30.0)),
        );
        btn_right = r.contains_pointer() && ptr_down;
    });
    // Apply hold state (keyboard OR on-screen button, this frame).
    c.pinball.hold_left(kb_left || btn_left);
    c.pinball.hold_right(kb_right || btn_right);

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("New game \u{1f579}")
                        .size(13.0)
                        .strong()
                        .color(CREAM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.pinball.new_game(now_seed() as u32);
            if !c.sound.muted {
                crate::orchestra::play_note(494.0);
            }
            c.maybe_save();
        }
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Games {} \u{2022} hold \u{2190}\u{2192} (or A/D) to flip",
            games
        ))
        .size(10.5)
        .color(DIM),
    );
    ui.label(
        RichText::new(format!(
            "Finishing pays +{}c; each jackpot +{}c; a new best adds +{}c.",
            crate::economy::PINBALL_FINISH_COINS,
            crate::economy::PINBALL_JACKPOT_COINS,
            crate::economy::PINBALL_NEW_BEST_COINS
        ))
        .size(10.5)
        .color(DIM),
    );
}

// ---------------------------------------------------------------------------
// Tab 33: Peel Snake (public)
// ---------------------------------------------------------------------------

/// v23: bank a hub-run snake death exactly once. The sim itself is stepped
/// by the v8 layer (the single global stepper); this only handles the hub's
/// stats and payout, so hidden keypad runs never touch them.
pub fn snake_bank(c: &mut BananaCalc) {
    if c.snake_hub && !c.snake.active && c.snake_just_died {
        c.snake.note_death();
        snake_payout(c);
        c.snake_hub = false;
        c.snake_just_died = false;
    }
}

/// Pay a finished snake run: base + per-banana (capped) + new-best kicker.
pub fn snake_payout(c: &mut BananaCalc) {
    let new_best = c.snake.new_best;
    let food = (c.snake.score as i64).min(crate::economy::SNAKE_FOOD_CAP);
    let mut coins = crate::economy::SNAKE_RUN_COINS + food * crate::economy::SNAKE_FOOD_COINS;
    if new_best {
        coins += crate::economy::SNAKE_NEW_BEST_COINS;
        c.snake.new_best = false;
    }
    c.wallet.earn(coins);
    c.pet.care_boost(); // v24: playing with Peely keeps him happy
    c.coin_msg = Some(if new_best {
        format!(
            "+{} coins — new-best snake run ({} bananas)!",
            coins, c.snake.score
        )
    } else {
        format!("+{} coins — snake run finished ({} bananas)", coins, c.snake.score)
    });
    if new_best {
        c.achievements.toasts.push(crate::achv::Toast {
            title: "Longest peel!",
            desc: "A new personal-best snake run. The garden murmurs in awe.",
            icon: "\u{1f40d}",
            start: std::time::Instant::now(),
        });
    }
    c.maybe_save();
}

/// The public Peel Snake hub tab. Called from the v10 hub dispatch.
pub fn tab_snake(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot.
    let active = c.snake.active;
    let body = c.snake.body.clone();
    let food = c.snake.food;
    let score = c.snake.score;
    let games = c.snake.games;
    let best = c.snake.best;
    let speed = c.snake.step_secs();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f40d} Peel Snake")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(match best {
                    Some(b) => format!("Best {}", b),
                    None => "No runs yet".to_string(),
                })
                .size(11.0)
                .color(DIM),
            );
        });
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Score {}", score))
                .size(13.0)
                .strong()
                .color(BANANA),
        );
        ui.add_space(12.0);
        ui.label(
            RichText::new(format!(
                "speed {}%",
                (crate::snake::STEP_SECS / speed * 100.0).round() as u32
            ))
            .size(11.0)
            .color(DIM),
        );
    });
    ui.add_space(4.0);

    // The 9x9 board.
    let cell = 24.0f32;
    let pad = 8.0f32;
    let w = crate::snake::W as f32 * cell + pad * 2.0;
    let h = crate::snake::H as f32 * cell + pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let painter = ui.painter();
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
        cell_pos(food.0, food.1),
        egui::Align2::CENTER_CENTER,
        "\u{1f34c}",
        egui::FontId::proportional(16.0),
        Color32::WHITE,
    );
    // Snake body (head brighter).
    for (i, seg) in body.iter().enumerate() {
        let col = if i == 0 {
            Color32::from_rgb(140, 230, 140)
        } else {
            Color32::from_rgb(90, 170, 90)
        };
        painter.circle_filled(cell_pos(seg.0, seg.1), cell * 0.42, col);
    }
    // Status overlay when not live.
    if !active {
        let text = if body.is_empty() {
            "Press New run to start \u{1f34c}"
        } else {
            "Game over — the peel got you"
        };
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(13.0),
            if body.is_empty() { CREAM } else { BAD },
        );
    }

    ui.add_space(6.0);
    // Controls: D-pad (only meaningful while live) + new run + quit.
    ui.horizontal(|ui| {
        let mut dpad = |ui: &mut egui::Ui, label: &str, dir: crate::snake::Dir| {
            if ui
                .add(
                    egui::Button::new(RichText::new(label).size(14.0).strong().color(CREAM))
                        .fill(PANEL)
                        .corner_radius(8.0)
                        .min_size(egui::vec2(40.0, 30.0)),
                )
                .clicked()
                && active
            {
                c.snake.turn(dir);
                if !c.sound.muted {
                    crate::orchestra::play_note(440.0);
                }
            }
        };
        dpad(ui, "\u{2b06}\u{fe0f}", crate::snake::Dir::Up);
        ui.add_space(4.0);
        dpad(ui, "\u{2b05}\u{fe0f}", crate::snake::Dir::Left);
        ui.add_space(4.0);
        dpad(ui, "\u{2b07}\u{fe0f}", crate::snake::Dir::Down);
        ui.add_space(4.0);
        dpad(ui, "\u{27a1}\u{fe0f}", crate::snake::Dir::Right);
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new(if active {
                        "Restart \u{1f34c}"
                    } else {
                        "New run \u{1f34c}"
                    })
                    .size(13.0)
                    .strong()
                    .color(CREAM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.snake.new_game(now_seed() as u32);
            c.snake_hub = true;
            c.snake_just_died = false;
            if !c.sound.muted {
                crate::orchestra::play_note(523.0);
            }
            c.maybe_save();
        }
        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("Quit")
                        .size(13.0)
                        .strong()
                        .color(DIM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.snake.quit();
            c.snake_hub = false;
            c.snake_just_died = false;
        }
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Games {} \u{2022} arrow keys steer \u{2022} it speeds up as you eat",
            games
        ))
        .size(10.5)
        .color(DIM),
    );
    ui.label(
        RichText::new(format!(
            "Finishing pays +{}c (+{}c per banana, capped); a new best adds +{}c.",
            crate::economy::SNAKE_RUN_COINS,
            crate::economy::SNAKE_FOOD_COINS,
            crate::economy::SNAKE_NEW_BEST_COINS
        ))
        .size(10.5)
        .color(DIM),
    );
}
