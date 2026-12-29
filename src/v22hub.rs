// v22: Banana Minesweeper + Banana Breakout hub tabs — rendering and wiring.
// The pure logic lives in mines.rs and breakout.rs; this module draws the
// boards, pays out wins / new-best bonuses, plays sounds, and (for Breakout)
// ticks the physics and steers the paddle. No file I/O here (app.rs persists).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::breakout::{self, State as BState};
use crate::mines::{self, State as MState};

/// Index of the Banana Minesweeper tab inside the v10 hub.
pub const MINES_TAB: usize = 30;
/// Index of the Banana Breakout tab inside the v10 hub.
pub const BREAKOUT_TAB: usize = 31;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);
const PANEL: Color32 = Color32::from_rgb(60, 48, 22);
const COVERED: Color32 = Color32::from_rgb(45, 38, 20);

fn now_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

thread_local! {
    /// Minesweeper flag mode (UI state only): when on, taps plant flags.
    static FLAG_MODE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// ---------------------------------------------------------------------------
// Tab 30: Banana Minesweeper
// ---------------------------------------------------------------------------

/// Classic minesweeper number colors (banana-flavored).
fn num_color(n: u8) -> Color32 {
    match n {
        1 => Color32::from_rgb(90, 150, 255),
        2 => Color32::from_rgb(110, 220, 110),
        3 => Color32::from_rgb(255, 110, 90),
        4 => Color32::from_rgb(150, 120, 255),
        5 => Color32::from_rgb(255, 150, 60),
        6 => Color32::from_rgb(90, 220, 210),
        7 => Color32::from_rgb(255, 248, 220),
        _ => Color32::from_rgb(170, 165, 150),
    }
}

/// The Banana Minesweeper hub tab. Called from the v10 hub dispatch.
pub fn tab_mines(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (the grid closure below only reads this).
    let cells = c.mines.cells.clone();
    let state = c.mines.state;
    let moves = c.mines.moves;
    let flags = c.mines.flags;
    let games = c.mines.games;
    let wins = c.mines.wins;
    let best_moves = c.mines.best_moves;
    let flag_mode = FLAG_MODE.with(|f| f.get());

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f9e8} Banana Minesweeper")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(match best_moves {
                    Some(b) => format!("Best {} moves", b),
                    None => "No win yet".to_string(),
                })
                .size(11.0)
                .color(DIM),
            );
        });
    });

    // Status line.
    ui.add_space(2.0);
    let status = match state {
        MState::Playing => format!(
            "Moves {}  \u{2022}  Flags {} / {}  \u{2022}  first click is safe",
            moves,
            flags,
            mines::MINES
        ),
        MState::Won => format!("\u{1f389} Field cleared in {} moves!", moves),
        MState::Lost => "\u{1f4a5} Boom — that was a peel mine.".to_string(),
    };
    ui.label(
        RichText::new(status)
            .size(12.0)
            .strong()
            .color(match state {
                MState::Won => GOOD,
                MState::Lost => BAD,
                MState::Playing => CREAM,
            }),
    );
    ui.add_space(6.0);

    // The 9x9 field.
    let mut action: Option<(usize, bool)> = None; // (index, is_flag)
    egui::Grid::new("mines_grid")
        .spacing(egui::vec2(2.0, 2.0))
        .show(ui, |ui| {
            for r in 0..mines::H {
                for col in 0..mines::W {
                    let i = mines::Mines::idx(r, col);
                    let cell = cells[i];
                    let (label, fill, txt): (String, Color32, Color32) =
                        if cell.revealed {
                            if cell.mine {
                                ("\u{1f4a5}".into(), Color32::from_rgb(120, 40, 30), CREAM)
                            } else if cell.adjacent == 0 {
                                (String::new(), COVERED, CREAM)
                            } else {
                                (
                                    cell.adjacent.to_string(),
                                    COVERED,
                                    num_color(cell.adjacent),
                                )
                            }
                        } else if cell.flagged {
                            ("\u{1f6a9}".into(), PANEL, CREAM)
                        } else if cell.mine && state == MState::Lost {
                            ("\u{1f4a3}".into(), Color32::from_rgb(90, 35, 28), CREAM)
                        } else if cell.mine && state == MState::Won {
                            ("\u{1f34c}".into(), Color32::from_rgb(70, 60, 25), CREAM)
                        } else {
                            (String::new(), PANEL, CREAM)
                        };
                    let btn = egui::Button::new(
                        RichText::new(label).size(13.0).strong().color(txt),
                    )
                    .fill(fill)
                    .corner_radius(5.0)
                    .min_size(egui::vec2(28.0, 28.0));
                    let resp = ui.add(btn);
                    if resp.secondary_clicked() {
                        action = Some((i, true));
                    } else if resp.clicked() {
                        action = Some((i, false));
                    }
                }
                ui.end_row();
            }
        });
    ui.add_space(6.0);

    // Actions: flag-mode toggle + new field.
    ui.horizontal(|ui| {
        let flag_btn = ui.add(
            egui::Button::new(
                RichText::new(if flag_mode {
                    "\u{1f6a9} Flagging ON"
                } else {
                    "\u{1f6a9} Flag mode"
                })
                .size(13.0)
                .strong()
                .color(if flag_mode { Color32::BLACK } else { CREAM }),
            )
            .fill(if flag_mode { BANANA } else { PANEL })
            .corner_radius(8.0),
        );
        if flag_btn.clicked() {
            FLAG_MODE.set(!flag_mode);
            if !c.sound.muted {
                crate::orchestra::play_note(494.0);
            }
        }
        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("New field \u{1f34c}")
                        .size(13.0)
                        .strong()
                        .color(CREAM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.mines.new_game(now_seed());
            if !c.sound.muted {
                crate::orchestra::play_note(392.0);
            }
            c.maybe_save();
        }
    });

    // Apply the tapped cell (after the grid loop, so borrows don't clash).
    if let Some((i, is_flag)) = action {
        if is_flag || flag_mode {
            if let Some(_flags) = c.mines.toggle_flag(i) {
                if !c.sound.muted {
                    crate::orchestra::play_note(587.0);
                }
            }
        } else if let Some(res) = c.mines.reveal(i) {
            if !c.sound.muted {
                if res.hit_mine {
                    crate::orchestra::play_boom();
                } else if res.won {
                    crate::orchestra::play_melody(
                        &[523.0, 659.0, 784.0, 1047.0],
                        70,
                    );
                } else if res.flooded >= 6 {
                    crate::orchestra::play_melody(&[440.0, 554.0], 45);
                } else {
                    crate::orchestra::play_note(330.0 + res.flooded as f32 * 8.0);
                }
            }
            if res.won {
                mines_payout(c);
            }
        }
        c.maybe_save();
    }

    ui.add_space(6.0);
    ui.label(
        RichText::new(format!(
            "Games {} \u{2022} wins {} \u{2022} right-click (or flag mode) to mark a peel",
            games, wins
        ))
        .size(10.5)
        .color(DIM),
    );
    ui.label(
        RichText::new(format!(
            "Clearing the field pays +{}c; a new-best win adds +{}c.",
            crate::economy::MINES_WIN_COINS,
            crate::economy::MINES_NEW_BEST_COINS
        ))
        .size(10.5)
        .color(DIM),
    );
}

/// Pay a Minesweeper win (plus the once-per-record fewest-moves bonus).
pub fn mines_payout(c: &mut BananaCalc) {
    let new_best = c.mines.new_best;
    let mut coins = crate::economy::MINES_WIN_COINS;
    if new_best {
        coins += crate::economy::MINES_NEW_BEST_COINS;
        c.mines.new_best = false;
    }
    c.wallet.earn(coins);
    c.pet.care_boost(); // v24: playing with Peely keeps him happy
    c.coin_msg = Some(if new_best {
        format!(
            "+{} coins \u{2014} field cleared in a new-best {} moves!",
            coins, c.mines.moves
        )
    } else {
        format!("+{} coins \u{2014} field cleared!", coins)
    });
    c.achievements.toasts.push(crate::achv::Toast {
        title: "Field cleared!",
        desc: "Every safe square, no peels touched. The banana is safe.",
        icon: "\u{1f34c}",
        start: std::time::Instant::now(),
    });
    c.maybe_save();
}

// ---------------------------------------------------------------------------
// Tab 31: Banana Breakout
// ---------------------------------------------------------------------------

/// Brick color by row (top rows are worth more, so they glow hotter).
fn brick_color(row: usize) -> Color32 {
    match row {
        0 => Color32::from_rgb(255, 100, 100),
        1 => Color32::from_rgb(255, 160, 80),
        2 => Color32::from_rgb(255, 214, 10),
        3 => Color32::from_rgb(140, 210, 90),
        _ => Color32::from_rgb(90, 170, 230),
    }
}

/// Advance the Breakout sim while its tab is open. Returns true when the hub
/// should keep repainting (run live). Pays out exactly once on run end.
pub fn breakout_tick(c: &mut BananaCalc, dt: f32) -> bool {
    if !c.show_v10hub || c.v10hub_tab != BREAKOUT_TAB {
        return false;
    }
    let st = c.breakout.state;
    if st == BState::Won || st == BState::Lost {
        return false; // over; wait for the player to restart
    }
    let was_playing = st == BState::Playing;
    let score_before = c.breakout.score;
    c.breakout.tick(dt);
    // Brick-break blip (score only moves when a brick dies).
    if c.breakout.score > score_before && !c.sound.muted {
        crate::orchestra::play_note(440.0 + ((c.breakout.score % 5) as f32) * 55.0);
    }
    if was_playing && matches!(c.breakout.state, BState::Won | BState::Lost) {
        if !c.sound.muted {
            if c.breakout.state == BState::Won {
                crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 70);
            } else {
                crate::orchestra::play_melody(&[392.0, 330.0, 262.0], 120);
            }
        }
        breakout_payout(c);
    }
    true
}

/// Pay a finished Breakout run: win coins on a clear, new-best bonus once.
pub fn breakout_payout(c: &mut BananaCalc) {
    let won = c.breakout.state == BState::Won;
    let new_best = c.breakout.new_best;
    let mut coins: i64 = 0;
    if won {
        coins += crate::economy::BREAKOUT_WIN_COINS;
    }
    if new_best {
        coins += crate::economy::BREAKOUT_NEW_BEST_COINS;
        c.breakout.new_best = false;
    }
    if coins > 0 {
        c.wallet.earn(coins);
        c.pet.care_boost(); // v24: playing with Peely keeps him happy
        c.coin_msg = Some(if won && new_best {
            format!(
                "+{} coins \u{2014} wall cleared with a new best ({} pts)!",
                coins, c.breakout.score
            )
        } else if won {
            format!("+{} coins \u{2014} wall cleared!", coins)
        } else {
            format!(
                "+{} coins \u{2014} new best score ({} pts)!",
                coins, c.breakout.score
            )
        });
    }
    if won {
        c.achievements.toasts.push(crate::achv::Toast {
            title: "Wall smashed!",
            desc: "Every brick a banana biscuit. The paddle prevails.",
            icon: "\u{1f9f1}",
            start: std::time::Instant::now(),
        });
    }
    c.maybe_save();
}

/// The Banana Breakout hub tab. Called from the v10 hub dispatch.
pub fn tab_breakout(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (the painter + input below need these without borrowing c).
    let bricks = c.breakout.bricks.clone();
    let state = c.breakout.state;
    let score = c.breakout.score;
    let lives = c.breakout.lives;
    let best = c.breakout.best;
    let games = c.breakout.games;
    let wins = c.breakout.wins;
    let ball_x = c.breakout.ball_x;
    let ball_y = c.breakout.ball_y;
    let paddle_x = c.breakout.paddle_x;
    let bricks_left = bricks.iter().filter(|&&b| b).count();

    // Keyboard steering (hold an arrow to glide; Space launches).
    let ctx = ui.ctx();
    ctx.input(|i| {
        if i.key_down(egui::Key::ArrowLeft) {
            c.breakout.move_paddle(-9.0);
        }
        if i.key_down(egui::Key::ArrowRight) {
            c.breakout.move_paddle(9.0);
        }
        if i.key_pressed(egui::Key::Space) && c.breakout.state == BState::Ready {
            c.breakout.launch();
            if !c.sound.muted {
                crate::orchestra::play_whoosh();
            }
        }
    });

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f9f1} Banana Breakout")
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
            RichText::new("\u{1f34c}".repeat(lives as usize))
                .size(13.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Bricks {}", bricks_left))
                    .size(11.0)
                    .color(DIM),
            );
        });
    });
    ui.add_space(4.0);

    // The playfield (capped so the tall field still fits the hub window).
    let width = ui.available_width().min(280.0);
    let scale = width / breakout::FIELD_W;
    let height = breakout::FIELD_H * scale;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::drag());
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, Color32::from_rgb(28, 24, 14));

    // Bricks.
    for i in 0..bricks.len() {
        if bricks[i] {
            let (bx, by) = breakout::Breakout::brick_rect(i);
            let row = i / breakout::BRICK_COLS;
            let r = egui::Rect::from_min_size(
                rect.min + egui::vec2(bx * scale, by * scale),
                egui::vec2(breakout::BRICK_W * scale, breakout::BRICK_H * scale),
            );
            painter.rect_filled(r, 2.0, brick_color(row));
        }
    }
    // Paddle.
    let paddle_rect = egui::Rect::from_min_size(
        rect.min
            + egui::vec2(
                (paddle_x - breakout::PADDLE_W / 2.0) * scale,
                breakout::PADDLE_Y * scale,
            ),
        egui::vec2(breakout::PADDLE_W * scale, breakout::PADDLE_H * scale),
    );
    painter.rect_filled(paddle_rect, 3.0, BANANA);
    // Ball.
    let center = rect.min + egui::vec2(ball_x * scale, ball_y * scale);
    painter.circle(
        center,
        breakout::BALL_R * scale,
        Color32::from_rgb(255, 236, 130),
        egui::Stroke::new(1.0, Color32::from_rgb(200, 170, 20)),
    );

    // State banner over the field.
    let banner = match state {
        BState::Ready => Some(("Tap to launch \u{2022} drag or \u{2190}\u{2192} to steer", CREAM)),
        BState::Won => Some(("\u{1f389} Wall cleared!", GOOD)),
        BState::Lost => Some(("\u{1f494} Out of bananas", BAD)),
        BState::Playing => None,
    };
    if let Some((text, color)) = banner {
        painter.text(
            // Mid-field: bricks only fill the top rows, so the center is clear.
            egui::pos2(rect.center().x, rect.center().y),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(13.0),
            color,
        );
    }

    // Mouse: drag steers the paddle; a plain tap in Ready launches.
    if resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let lx = ((pos.x - rect.min.x) / scale)
                .clamp(breakout::PADDLE_W / 2.0, breakout::FIELD_W - breakout::PADDLE_W / 2.0);
            c.breakout.set_paddle(lx);
        }
    } else if resp.clicked() && c.breakout.state == BState::Ready {
        c.breakout.launch();
        if !c.sound.muted {
            crate::orchestra::play_whoosh();
        }
        c.maybe_save();
    }

    ui.add_space(6.0);
    // Controls.
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("\u{25c0}").size(15.0).strong().color(CREAM))
                    .fill(PANEL)
                    .corner_radius(8.0)
                    .min_size(egui::vec2(44.0, 30.0)),
            )
            .clicked()
        {
            c.breakout.move_paddle(-12.0);
        }
        ui.add_space(6.0);
        let launch = ui.add_enabled(
            state == BState::Ready,
            egui::Button::new(
                RichText::new("Launch \u{1f34c}")
                    .size(13.0)
                    .strong()
                    .color(Color32::BLACK),
            )
            .fill(if state == BState::Ready { BANANA } else { PANEL })
            .corner_radius(8.0),
        );
        if launch.clicked() && c.breakout.state == BState::Ready {
            c.breakout.launch();
            if !c.sound.muted {
                crate::orchestra::play_whoosh();
            }
            c.maybe_save();
        }
        ui.add_space(6.0);
        if ui
            .add(
                egui::Button::new(RichText::new("\u{25b6}").size(15.0).strong().color(CREAM))
                    .fill(PANEL)
                    .corner_radius(8.0)
                    .min_size(egui::vec2(44.0, 30.0)),
            )
            .clicked()
        {
            c.breakout.move_paddle(12.0);
        }
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("New run \u{1f9f1}")
                        .size(13.0)
                        .strong()
                        .color(CREAM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.breakout.new_game(now_seed());
            if !c.sound.muted {
                crate::orchestra::play_note(494.0);
            }
            c.maybe_save();
        }
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Games {} \u{2022} wins {} \u{2022} top rows pay more",
            games, wins
        ))
        .size(10.5)
        .color(DIM),
    );
    ui.label(
        RichText::new(format!(
            "Clearing the wall pays +{}c; a new-best score adds +{}c.",
            crate::economy::BREAKOUT_WIN_COINS,
            crate::economy::BREAKOUT_NEW_BEST_COINS
        ))
        .size(10.5)
        .color(DIM),
    );
}