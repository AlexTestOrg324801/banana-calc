// v21: Banana Bingo + Banana Match-3 hub tabs — rendering and wiring. The
// pure logic lives in bingo.rs and match3.rs; this module draws the boards,
// pays out lines/blackouts and the match-3 new-best bonus, and plays sounds.
// No file I/O here (persistence is app.rs).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::bingo::{self, GRID};
use crate::match3::{self, Special, EMPTY, W as MW, H as MH};

/// Index of the Banana Bingo tab inside the v10 hub.
pub const BINGO_TAB: usize = 28;
/// Index of the Banana Match-3 tab inside the v10 hub.
pub const MATCH3_TAB: usize = 29;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const PANEL: Color32 = Color32::from_rgb(60, 48, 22);

/// Seed for today's daily bingo card. Date-derived (same hash family as the
/// daily challenge) with an offset so the two decorrelate.
pub fn daily_seed() -> u64 {
    crate::challenge::day_seed(&crate::challenge::today_str()) ^ 0x0542_D8E5
}

fn now_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

// ---------------------------------------------------------------------------
// Tab 28: Banana Bingo
// ---------------------------------------------------------------------------

/// The Banana Bingo hub tab. Called from the v10 hub dispatch.
pub fn tab_bingo(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (closures below need exclusive access to c).
    let card = c.bingo.card; // Copy
    let marked = c.bingo.marked; // Copy
    let drawn = c.bingo.drawn;
    let bag_len = c.bingo.bag.len();
    let last_ball = if drawn > 0 { c.bingo.bag[drawn - 1] } else { 0 };
    let lines = c.bingo.lines;
    let blackout = c.bingo.blackout;
    let seed = c.bingo.seed;
    let cards_played = c.bingo.cards_played;
    let best_lines = c.bingo.best_lines;
    let blackouts = c.bingo.blackouts;
    let lifetime_lines = c.bingo.lifetime_lines;
    let is_daily = seed == daily_seed();
    let bag_empty = drawn >= bag_len;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f3b1} Banana Bingo")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(if is_daily {
                    format!("\u{1f4c5} Daily card {}", crate::challenge::today_str())
                } else {
                    "Fresh card".to_string()
                })
                .size(11.0)
                .color(if is_daily { GOOD } else { DIM }),
            );
        });
    });
    if blackout {
        ui.label(
            RichText::new("\u{1f389} BLACKOUT — every square, every line!")
                .size(12.0)
                .strong()
                .color(GOOD),
        );
    }
    ui.add_space(6.0);

    // Column letters + the 5x5 grid.
    egui::Grid::new("bingo_grid")
        .spacing(egui::vec2(4.0, 4.0))
        .show(ui, |ui| {
            for letter in ["B", "I", "N", "G", "O"] {
                ui.label(
                    RichText::new(letter)
                        .size(14.0)
                        .strong()
                        .color(BANANA),
                );
                ui.end_row();
            }
            for r in 0..GRID {
                for col in 0..GRID {
                    let is_free = card.is_free(r, col);
                    let is_marked = marked[r][col] || is_free;
                    let label = if is_free {
                        "\u{1f34c}".to_string()
                    } else {
                        card.cells[r][col].to_string()
                    };
                    let fill = if is_marked { BANANA } else { PANEL };
                    let txt = if is_marked { Color32::BLACK } else { CREAM };
                    let btn = egui::Button::new(
                        RichText::new(label).size(14.0).strong().color(txt),
                    )
                    .fill(fill)
                    .corner_radius(6.0)
                    .min_size(egui::vec2(54.0, 40.0));
                    ui.add(btn);
                }
                ui.end_row();
            }
        });
    ui.add_space(8.0);

    // Ball status + actions.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "Lines this card: {}",
                lines
            ))
            .size(12.0)
            .strong()
            .color(if lines > 0 { GOOD } else { CREAM }),
        );
        ui.add_space(10.0);
        ui.label(
            RichText::new(if bag_empty {
                "Bag empty".to_string()
            } else {
                format!("Last ball: {}", last_ball)
            })
            .size(12.0)
            .color(DIM),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{}/{}", drawn, bag_len))
                    .size(11.0)
                    .color(DIM),
            );
        });
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        let draw_btn = ui.add_enabled(
            !bag_empty,
            egui::Button::new(
                RichText::new("Draw ball \u{1f3b1}")
                    .size(13.0)
                    .strong()
                    .color(Color32::BLACK),
            )
            .fill(BANANA)
            .corner_radius(8.0),
        );
        if draw_btn.clicked() {
            if let Some(res) = c.bingo.draw_ball() {
                if !c.sound.muted {
                    if res.blackout {
                        crate::orchestra::play_melody(
                            &[523.0, 659.0, 784.0, 988.0, 1175.0],
                            80,
                        );
                    } else if res.new_lines > 0 {
                        crate::orchestra::play_melody(&[659.0, 784.0, 988.0], 65);
                    } else {
                        crate::orchestra::play_note(392.0 + res.number as f32 * 3.0);
                    }
                }
                pay_bingo_draw(c, res);
                c.maybe_save();
            }
        }
        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("New card \u{1f0cf}")
                        .size(13.0)
                        .strong()
                        .color(CREAM),
                )
                .fill(PANEL)
                .corner_radius(8.0),
            )
            .clicked()
        {
            c.bingo.new_card(now_seed());
            c.bingo.cards_played += 1;
            if !c.sound.muted {
                crate::orchestra::play_note(494.0);
            }
            c.maybe_save();
        }
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new(format!(
            "Cards played: {} \u{2022} best lines: {} \u{2022} blackouts: {} \u{2022} lifetime lines: {}",
            cards_played, best_lines, blackouts, lifetime_lines
        ))
        .size(10.5)
        .color(DIM),
    );
    ui.label(
        RichText::new(format!(
            "Every new line pays +{}c. Blackout adds +{}c.",
            crate::economy::BINGO_LINE_COINS,
            crate::economy::BINGO_BLACKOUT_COINS
        ))
        .size(10.5)
        .color(DIM),
    );
}

/// Pay a draw that completed lines or the blackout. Called right after
/// `draw_ball`, so each payout moment fires exactly once.
fn pay_bingo_draw(c: &mut BananaCalc, res: bingo::DrawResult) {
    let mut coins: i64 = 0;
    if res.new_lines > 0 {
        coins += res.new_lines as i64 * crate::economy::BINGO_LINE_COINS;
    }
    if res.blackout {
        coins += crate::economy::BINGO_BLACKOUT_COINS;
    }
    if coins > 0 {
        c.wallet.earn(coins);
        c.coin_msg = Some(if res.blackout {
            format!("BLACKOUT! +{} coins — every square on the card.", coins)
        } else if res.new_lines == 1 {
            format!("+{} coins — new line!", coins)
        } else {
            format!("+{} coins — {} new lines!", coins, res.new_lines)
        });
    }
    if res.blackout {
        c.achievements.toasts.push(crate::achv::Toast {
            title: "BLACKOUT!",
            desc: "All 25 squares. The banana is mightier than the board.",
            icon: "\u{1f3b1}",
            start: std::time::Instant::now(),
        });
    }
}

// ---------------------------------------------------------------------------
// Tab 29: Banana Match-3
// ---------------------------------------------------------------------------

thread_local! {
    /// Currently selected cell (first click of a swap). UI state only.
    static SEL: std::cell::Cell<Option<(usize, usize)>> =
        const { std::cell::Cell::new(None) };
}

/// Clear the match-3 selection (used by demo hooks and on new games).
pub fn clear_match3_selection() {
    SEL.set(None);
}

/// Fruit emoji per kind (mirrors `match3::fruit_name`).
fn fruit_emoji(kind: u8) -> &'static str {
    match kind {
        0 => "\u{1f34c}", // banana
        1 => "\u{1f34e}", // apple
        2 => "\u{1f347}", // grapes
        3 => "\u{1f348}", // melon
        4 => "\u{1f352}", // cherries
        5 => "\u{1f34b}", // lemon
        _ => "\u{2753}",  // mystery fruit
    }
}

/// Fill for a cell: specials get a tint, the selection gets a bright ring.
fn cell_fill(cell: &match3::Cell, selected: bool) -> Color32 {
    if selected {
        return Color32::from_rgb(255, 236, 130);
    }
    match cell.special {
        Special::None => PANEL,
        Special::Row => Color32::from_rgb(48, 70, 110),
        Special::Col => Color32::from_rgb(44, 92, 52),
        Special::Bomb => Color32::from_rgb(110, 44, 44),
    }
}

/// The Banana Match-3 hub tab. Called from the v10 hub dispatch.
pub fn tab_match3(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (closures below need exclusive access to c).
    let playing = c.match3.playing;
    let score = c.match3.score;
    let moves_left = c.match3.moves_left;
    let best = c.match3.best;
    let games = c.match3.games;
    let best_cascade = c.match3.best_cascade;
    let cells = c.match3.board.cells.clone();
    let sel = SEL.with(|s| s.get());

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f9e9} Banana Match-3")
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

    if playing {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Score {}", score))
                    .size(13.0)
                    .strong()
                    .color(BANANA),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("Moves {}", moves_left))
                    .size(13.0)
                    .color(if moves_left <= 5 { GOOD } else { CREAM }),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Best cascade \u{00d7}{}", best_cascade))
                        .size(11.0)
                        .color(DIM),
                );
            });
        });
        ui.add_space(6.0);

        // The 8x8 board.
        let mut clicked: Option<(usize, usize)> = None;
        egui::Grid::new("match3_grid")
            .spacing(egui::vec2(3.0, 3.0))
            .show(ui, |ui| {
                for r in 0..MH {
                    for col in 0..MW {
                        let cell = cells[match3::idx(r, col)];
                        let selected = sel == Some((r, col));
                        let label = if cell.kind == EMPTY {
                            "\u{2753}".to_string()
                        } else {
                            fruit_emoji(cell.kind).to_string()
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).size(15.0),
                        )
                        .fill(cell_fill(&cell, selected))
                        .corner_radius(6.0)
                        .min_size(egui::vec2(35.0, 35.0));
                        if ui.add(btn).clicked() {
                            clicked = Some((r, col));
                        }
                    }
                    ui.end_row();
                }
            });
        if let Some(cell) = clicked {
            match3_click(c, cell);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Tap two adjacent fruits to swap. 4-in-a-row forges a stripe, \
                 5+ a bomb. Stripes clear rows/columns when caught.",
            )
            .size(10.5)
            .color(DIM),
        );
    } else {
        // --- Game-over screen. ---
        ui.add_space(4.0);
        let won = score >= best && score > 0;
        ui.label(
            RichText::new(if won {
                format!("\u{1f389} {} points — new best!", score)
            } else {
                format!("Game over — {} points", score)
            })
            .size(14.0)
            .strong()
            .color(if won { GOOD } else { CREAM }),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Best: {}", best))
                    .size(12.0)
                    .color(DIM),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("Games: {}", games))
                    .size(12.0)
                    .color(DIM),
            );
        });
        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("Play again \u{1f9e9}")
                        .size(14.0)
                        .strong()
                        .color(Color32::BLACK),
                )
                .fill(BANANA)
                .corner_radius(10.0),
            )
            .clicked()
        {
            clear_match3_selection();
            c.match3.start(now_seed());
            if !c.sound.muted {
                crate::orchestra::play_note(523.0);
            }
            c.maybe_save();
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "A new personal best pays +{} coins.",
                crate::economy::MATCH3_NEW_BEST_COINS
            ))
            .size(10.5)
            .color(DIM),
        );
    }
}

/// Handle a board tap: first tap selects, second adjacent tap swaps.
fn match3_click(c: &mut BananaCalc, cell: (usize, usize)) {
    let sel = SEL.with(|s| s.get());
    match sel {
        None => SEL.set(Some(cell)),
        Some(prev) => {
            if prev == cell {
                SEL.set(None); // tap again to deselect
            } else if prev.0.abs_diff(cell.0) + prev.1.abs_diff(cell.1) == 1 {
                SEL.set(None);
                if let Some(res) = c.match3.swap(prev, cell) {
                    if !c.sound.muted {
                        if res.max_combo >= 2 {
                            crate::orchestra::play_melody(
                                &[523.0, 659.0, 784.0],
                                55,
                            );
                        } else {
                            crate::orchestra::play_note(
                                330.0 + res.cascades as f32 * 110.0,
                            );
                        }
                    }
                    if !c.match3.playing {
                        match3_payout(c);
                    }
                    c.maybe_save();
                }
            } else {
                SEL.set(Some(cell)); // not adjacent: move the selection
            }
        }
    }
}

/// Pay the new-best coin bonus once per record. Called when a game finishes.
pub fn match3_payout(c: &mut BananaCalc) {
    if !c.match3.new_best {
        return;
    }
    c.match3.new_best = false;
    c.wallet.earn(crate::economy::MATCH3_NEW_BEST_COINS);
    c.coin_msg = Some(format!(
        "+{} coins \u{2014} new match-3 best ({} points)!",
        crate::economy::MATCH3_NEW_BEST_COINS,
        c.match3.score
    ));
    c.achievements.toasts.push(crate::achv::Toast {
        title: "Match-3 record!",
        desc: "The fruits aligned. The banana approves.",
        icon: "\u{1f9e9}",
        start: std::time::Instant::now(),
    });
    c.maybe_save();
}