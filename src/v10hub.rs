// v10: The Banana Calc v10 Hub — six fresh flavors of nonsense in one
// window: Peely 2048, the Banana Time Machine, the Theme Forge, the Weekly
// League, Peely Evolution, and Banana Card Studio. Opened from the ✨ button
// in the v8 deck.
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, FontId, RichText};

/// Tab labels (index-aligned with the tab fns below).
pub const TABS: [&str; 37] = [
    "\u{1f0cf} 2048",
    "\u{23ea} Time",
    "\u{1f3a8} Forge",
    "\u{1f3c6} League",
    "\u{1f97a} Evolve",
    "\u{1f4f8} Card",
    "\u{1fa99} Shop",
    "\u{1f324}\u{fe0f} Forecast",
    "\u{2699}\u{fe0f} Settings",
    "\u{1f3e0} Tycoon",
    "\u{1f4d6} Recipes",
    "\u{1f3b5} Jukebox",
    "\u{1f4c8} Bourse",
    "\u{1f412} Defense",
    "\u{1f3ae} Rhythm",
    "\u{1f3db}\u{fe0f} Museum",
    "\u{1f319} Peely",
    "\u{1f4f0} News",
    "\u{26cf}\u{fe0f} Caves",
    "\u{1f3b0} Casino",
    "\u{1f4d6} Codex",
    "\u{1f5fa}\u{fe0f} Quests",
    "\u{1f9ea} Lab",
    "\u{1f680} Space",
    "\u{1f34c} Stack",
    "\u{1f9e0} Match",
    "\u{1f4c5} Daily",
    "\u{26a1} Blitz",
    "\u{1f3b1} Bingo",
    "\u{1f9e9} Match3",
    "\u{1f9e8} Mines",
    "\u{1f9f1} Breakout",
    "\u{1f579} Pinball",
    "\u{1f40d} Snake",
    "\u{1f0cf} Peel-jack",
    "\u{1f5bc}\u{fe0f} Gallery",
    "\u{1f412} Den",
];

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);

/// unix seconds, for history timestamps.
fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// The v10 hub window. Called from the overlay layer when show_v10hub.
pub fn v10hub_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_v10hub;
    let win = egui::Window::new("\u{2728} BANANA CALC v10")
        .open(&mut open)
        .resizable(true)
        .collapsible(false)
        .default_size(egui::vec2(344.0, 580.0))
        .default_pos(egui::pos2(8.0, 60.0));
    win.show(ctx, |ui| {
        ui.set_width(324.0);
        if c.palette_open {
            // v24: the command palette replaces the tab bar while it's open.
            crate::palette::palette_panel(ui, c);
        } else {
            // Tab bar (wraps so all tabs stay reachable in the narrow window).
            ui.horizontal_wrapped(|ui| {
                for i in 0..TABS.len() {
                    let selected = c.v10hub_tab == i;
                    let btn = egui::Button::new(
                        RichText::new(TABS[i])
                            .size(11.0)
                            .strong()
                            .color(if selected { Color32::BLACK } else { CREAM }),
                    )
                    .fill(if selected { BANANA } else { Color32::from_rgb(60, 48, 22) })
                    .corner_radius(7.0);
                    if ui.add(btn).clicked() {
                        c.v10hub_tab = i;
                    }
                }
                // v24: command palette search button (Ctrl+K also opens it).
                let search = egui::Button::new(
                    RichText::new("\u{1f50d}").size(11.0).strong().color(CREAM),
                )
                .fill(Color32::from_rgb(60, 48, 22))
                .corner_radius(7.0);
                if ui.add(search).clicked() {
                    c.palette_open = true;
                    c.palette_query.clear();
                }
            });
        }
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);
        match c.v10hub_tab {
            0 => tab_2048(ui, c),
            1 => tab_time(ui, c),
            2 => tab_forge(ui, c),
            3 => tab_league(ui, c),
            4 => tab_evolution(ui, c),
            5 => tab_card(ui, c),
            6 => tab_shop(ui, c),
            7 => tab_forecast(ui, c),
            8 => tab_settings(ui, c),
            9 => tab_tycoon(ui, c),
            10 => tab_recipe(ui, c),
            11 => tab_jukebox(ui, c),
            12 => tab_bourse(ui, c),
            13 => tab_td(ui, c),
            14 => tab_rhythm(ui, c),
            15 => crate::v14hub::tab_museum(ui, c),
            16 => crate::v14hub::tab_peelylife(ui, c),
            17 => crate::v14hub::tab_news(ui, c),
            18 => crate::v15hub::tab_caves(ui, c),
            19 => crate::v15hub::tab_casino(ui, c),
            20 => crate::v15hub::tab_codex(ui, c),
            21 => crate::v16hub::tab_quests(ui, c),
            22 => crate::v16hub::tab_lab(ui, c),
            23 => crate::v16hub::tab_space(ui, c),
            24 => crate::v18hub::tab_stack(ui, c),
            25 => crate::v19hub::tab_match(ui, c),
            26 => crate::v20hub::tab_daily(ui, c),
            27 => crate::v20hub::tab_blitz(ui, c),
            28 => crate::v21hub::tab_bingo(ui, c),
            29 => crate::v21hub::tab_match3(ui, c),
            30 => crate::v22hub::tab_mines(ui, c),
            31 => crate::v22hub::tab_breakout(ui, c),
            32 => crate::v23hub::tab_pinball(ui, c),
            33 => crate::v23hub::tab_snake(ui, c),
            34 => crate::v24hub::tab_peeljack(ui, c),
            35 => crate::v24hub::tab_gallery(ui, c),
            _ => crate::v24hub::tab_den(ui, c),
        }
    });
    if !open {
        c.show_v10hub = false;
    }
}

// ---------------------------------------------------------------------------
// Tab 0: Peely 2048
// ---------------------------------------------------------------------------
fn move2048(c: &mut BananaCalc, d: crate::game2048::Dir) {
    if c.game2048.over {
        return;
    }
    if c.game2048.move_dir(d) && !c.sound.muted {
        crate::orchestra::play_note(330.0 + c.game2048.score.min(2000) as f32);
    }
    c.game2048.best = c.game2048.best.max(c.game2048.score);
    c.maybe_save();
}

/// v10: keyboard entry point for 2048 moves (called from handle_keys).
pub fn hub_move(c: &mut BananaCalc, d: crate::game2048::Dir) {
    move2048(c, d);
}

fn dir_btn(ui: &mut egui::Ui, label: &str) -> bool {
    let b = egui::Button::new(RichText::new(label).size(17.0).strong())
        .min_size(egui::vec2(52.0, 40.0))
        .corner_radius(9.0);
    ui.add(b).clicked()
}

/// One 52x40 D-pad button at an absolute position; returns true when clicked.
fn dpad_btn(ui: &mut egui::Ui, pos: egui::Pos2, label: &str) -> bool {
    let rect = egui::Rect::from_min_size(pos, egui::vec2(52.0, 40.0));
    let resp = ui.allocate_rect(rect, egui::Sense::click());
    let visuals = ui.visuals().widgets.noninteractive;
    let fill = if resp.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        visuals.bg_fill
    };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(9), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(17.0),
        CREAM,
    );
    resp.clicked()
}

fn tab_2048(ui: &mut egui::Ui, c: &mut BananaCalc) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Score {}", c.game2048.score)).size(13.0).strong().color(BANANA));
        ui.add_space(12.0);
        ui.label(RichText::new(format!("Best {}", c.game2048.best)).size(13.0).color(CREAM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(RichText::new("New").size(12.0)).clicked() {
                c.game2048 = crate::game2048::Game2048::new();
            }
        });
    });
    ui.add_space(6.0);
    // Board.
    let (rect, _) = ui.allocate_exact_size(egui::vec2(300.0, 300.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 10.0, Color32::from_rgb(58, 44, 20));
    let cell = rect.width() / 4.0;
    let font = FontId::proportional(26.0);
    for r in 0..4 {
        for col in 0..4 {
            let v = c.game2048.tile_at(r, col);
            let x = rect.min.x + col as f32 * cell + 3.0;
            let y = rect.min.y + r as f32 * cell + 3.0;
            let cr = egui::Rect::from_min_size(
                egui::pos2(x, y),
                egui::vec2(cell - 6.0, cell - 6.0),
            );
            if v == 0 {
                ui.painter()
                    .rect_filled(cr, 8.0, Color32::from_rgb(82, 64, 32));
            } else {
                ui.painter()
                    .rect_filled(cr, 8.0, crate::game2048::tile_color(v));
                ui.painter().text(
                    cr.center(),
                    egui::Align2::CENTER_CENTER,
                    v.to_string(),
                    font.clone(),
                    crate::game2048::tile_text_color(v),
                );
            }
        }
    }
    ui.add_space(8.0);
    // D-pad: explicit geometry. Nested ui.horizontal scopes left-align
    // against the window edge inside this hub, so each button gets an
    // absolute rect inside a centered 140px column (52 + 36 + 52).
    let dpad_w = 140.0;
    let (col_rect, _) = ui.allocate_at_least(egui::vec2(dpad_w, 128.0), egui::Sense::hover());
    let col_x = col_rect.min.x + (col_rect.width() - dpad_w) / 2.0;
    let top_y = col_rect.min.y;
    let mid_y = top_y + 44.0;
    let up = dpad_btn(ui, egui::pos2(col_x + 44.0, top_y), "\u{25b2}");
    let left = dpad_btn(ui, egui::pos2(col_x, mid_y), "\u{25c0}");
    let right = dpad_btn(ui, egui::pos2(col_x + 88.0, mid_y), "\u{25b6}");
    let down = dpad_btn(ui, egui::pos2(col_x + 44.0, mid_y + 44.0), "\u{25bc}");
    if up {
        move2048(c, crate::game2048::Dir::Up);
    }
    if left {
        move2048(c, crate::game2048::Dir::Left);
    }
    if right {
        move2048(c, crate::game2048::Dir::Right);
    }
    if down {
        move2048(c, crate::game2048::Dir::Down);
    }
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        if c.game2048.over {
            ui.label(RichText::new("Game over — the peel has fallen.").size(12.0).color(BAD));
        } else if c.game2048.won {
            ui.label(RichText::new("2048! You are a Wise Peely. \u{1f451}").size(12.0).color(GOOD));
        } else {
            ui.label(
                RichText::new("arrow keys or the pad to slide. merge to 2048.")
                    .size(11.0)
                    .color(DIM),
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Tab 1: Banana Time Machine
// ---------------------------------------------------------------------------
fn tab_time(ui: &mut egui::Ui, c: &mut BananaCalc) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} calculations on record", c.history.len()))
                .size(12.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(RichText::new("Clear").size(12.0)).clicked() {
                c.history.clear();
                c.maybe_save();
            }
        });
    });
    ui.add_space(6.0);
    if c.history.is_empty() {
        ui.label(RichText::new("Nothing yet. Go press some = signs.").size(12.0).color(DIM));
        return;
    }
    let now = now_secs();
    egui::ScrollArea::vertical()
        .max_height(420.0)
        .show(ui, |ui| {
            let entries = c.history.entries.clone();
            for (i, e) in entries.iter().enumerate() {
                ui.horizontal(|ui| {
                    let kind_icon = match e.kind {
                        1 => "\u{1f4a5}",
                        2 => "\u{1f389}",
                        _ => "\u{1f5de}\u{fe0f}",
                    };
                    ui.label(RichText::new(kind_icon).size(13.0));
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("{} = {}", e.display, e.result))
                                .size(12.5)
                                .strong()
                                .color(CREAM),
                        );
                        ui.label(
                            RichText::new(crate::timemachine::History::ago_label(e.when, now))
                                .size(10.5)
                                .color(DIM),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(RichText::new("\u{21ba}").size(12.0)).clicked() {
                            // Replay: put the result back on the display.
                            c.display = e.result.clone();
                            c.error = false;
                        }
                    });
                    let _ = i;
                });
                ui.add_space(2.0);
                if i + 1 < entries.len() {
                    ui.separator();
                }
            }
        });
}

// ---------------------------------------------------------------------------
// Tab 2: Theme Forge
// ---------------------------------------------------------------------------
fn forge_color(ui: &mut egui::Ui, label: &str, rgb: &mut [u8; 3]) {
    ui.color_edit_button_srgb(rgb);
    ui.label(RichText::new(label).size(11.0).color(DIM));
}

fn apply_theme(c: &mut BananaCalc, t: &crate::forge::CustomTheme) {
    // Replace an existing theme with the same name, else append.
    if let Some(pos) = c.custom_themes.iter().position(|x| x.name == t.name) {
        c.custom_themes[pos] = t.clone();
        c.theme_idx = 6 + pos;
    } else {
        c.custom_themes.push(t.clone());
        c.theme_idx = 6 + c.custom_themes.len() - 1;
    }
    c.maybe_save();
}

fn tab_forge(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Editing buffer: a local copy seeded from saved state, written back below
    // so it survives egui's per-frame redraws without long-lived borrows.
    let mut edit = c
        .forge_edit
        .clone()
        .unwrap_or_else(crate::forge::CustomTheme::starter);

    ui.horizontal(|ui| {
        ui.label(RichText::new("name").size(12.0).color(DIM));
        ui.text_edit_singleline(&mut edit.name);
    });
    ui.add_space(4.0);
    forge_color(ui, "panel", &mut edit.panel);
    forge_color(ui, "keys", &mut edit.key);
    forge_color(ui, "display", &mut edit.display);
    forge_color(ui, "accent", &mut edit.accent);
    ui.add_space(6.0);

    // Persist the in-progress edit so it survives across frames.
    c.forge_edit = Some(edit.clone());

    ui.horizontal(|ui| {
        if ui
            .button(RichText::new("Apply").size(12.0).strong())
            .clicked()
        {
            apply_theme(c, &edit);
        }
        if ui.button(RichText::new("Reset").size(12.0)).clicked() {
            c.forge_edit = Some(crate::forge::CustomTheme::starter());
        }
    });
    ui.add_space(6.0);
    ui.separator();
    ui.label(RichText::new("saved themes").size(11.0).color(DIM));
    if c.custom_themes.is_empty() {
        ui.label(RichText::new("none yet — forge one!").size(11.5).color(DIM));
    }
    let saved: Vec<(usize, String, bool)> = c
        .custom_themes
        .iter()
        .enumerate()
        .map(|(i, t)| (i, t.name.clone(), c.theme_idx == 6 + i))
        .collect();
    for (i, name, active) in saved {
        ui.horizontal(|ui| {
            if ui.button(RichText::new(name).size(12.0).strong()).clicked() {
                c.theme_idx = 6 + i;
                c.forge_edit = c.custom_themes.get(i).cloned();
                c.maybe_save();
            }
            if active {
                ui.label(RichText::new("\u{2705}").size(12.0));
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Tab 3: Weekly League
// ---------------------------------------------------------------------------
fn tab_league(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let today = crate::daily::day_number();
    c.league.rollover(today);
    ui.label(
        RichText::new(format!(
            "Week {} — {} tier",
            c.league.week,
            crate::league::tier_name(c.league.tier)
        ))
        .size(13.0)
        .strong()
        .color(BANANA),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("Points this week: {}", c.league.points))
            .size(12.5)
            .color(CREAM),
    );
    if c.league.last_change != 0 {
        let msg = if c.league.last_change > 0 {
            "PROMOTED! You climbed a tier. \u{1f389}"
        } else {
            "Relegated... the league is cruel."
        };
        ui.label(RichText::new(msg).size(12.0).color(if c.league.last_change > 0 { GOOD } else { BAD }));
    }
    ui.add_space(6.0);
    ui.separator();
    ui.label(RichText::new("standings").size(11.0).color(DIM));
    ui.add_space(2.0);
    let standings = c.league.standings();
    let my_rank = c.league.rank();
    for (i, (name, pts)) in standings.iter().enumerate() {
        let me = i == my_rank;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{}.", i + 1))
                    .size(12.0)
                    .color(if me { BANANA } else { DIM }),
            );
            ui.label(
                RichText::new(name)
                    .size(12.5)
                    .strong()
                    .color(if me { BANANA } else { CREAM }),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("{} pts", pts)).size(12.0).color(DIM));
            });
        });
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new("solve the Daily Puzzle to score. top tiers promote weekly.")
            .size(10.5)
            .color(DIM),
    );
}

// ---------------------------------------------------------------------------
// Tab 4: Peely Evolution
// ---------------------------------------------------------------------------
fn tab_evolution(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let evo = &c.evolution;
    let stage = evo.stage();
    ui.horizontal(|ui| {
        ui.label(RichText::new("\u{1f34c}").size(30.0));
        ui.label(RichText::new(evo.stage_hat()).size(18.0));
        ui.vertical(|ui| {
            ui.label(
                RichText::new(evo.stage_name())
                    .size(16.0)
                    .strong()
                    .color(BANANA),
            );
            ui.label(
                RichText::new(format!("stage {} of 4", stage + 1))
                    .size(11.0)
                    .color(DIM),
            );
        });
    });
    ui.add_space(8.0);
    ui.label(
        RichText::new(if stage >= 3 {
            format!("XP: {}  (max stage — Wise Peely!)", evo.xp)
        } else {
            format!("XP: {}  ({} to next stage)", evo.xp, evo.to_next())
        })
        .size(12.5)
        .color(CREAM),
    );
    ui.add(
        egui::ProgressBar::new(evo.progress())
            .fill(BANANA)
            .desired_width(360.0),
    );
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "\u{1f446} boops: {}   \u{1f5de}\u{fe0f} puzzles: {}   \u{1f34c} feedings: {}",
            evo.boops, evo.puzzles_solved, evo.feedings
        ))
        .size(12.0)
        .color(CREAM),
    );
    ui.add_space(6.0);
    ui.label(
        RichText::new("boop desktop Peely, solve the daily, feed him — he grows.")
            .size(10.5)
            .color(DIM),
    );
    ui.add_space(4.0);
    // Stage ladder. One label per stage (name + hat in a single string) —
    // separate name/hat labels (esp. an empty hat string) break the horizontal
    // layout and make stages overlap.
    ui.horizontal(|ui| {
        for s in 0..4 {
            let reached = stage >= s;
            let hat = if reached {
                crate::evolution::STAGE_HATS[s]
            } else {
                "\u{1f512}"
            };
            let text = if hat.is_empty() {
                crate::evolution::STAGE_NAMES[s].to_string()
            } else {
                format!("{} {}", crate::evolution::STAGE_NAMES[s], hat)
            };
            ui.label(
                RichText::new(text)
                    .size(11.0)
                    .strong()
                    .color(if reached { BANANA } else { DIM }),
            );
            if s < 3 {
                ui.label(RichText::new("\u{2192}").size(12.0).color(DIM));
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Tab 5: Banana Card Studio
// ---------------------------------------------------------------------------
fn tab_card(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let day = crate::daily::day_number();
    let spec = crate::card::CardSpec::from_calc(
        &c.display.clone(),
        &c.last_expr.clone(),
        c.streak,
        day,
    );
    // egui-drawn preview (the real PNG is saved with the image crate).
    let (rect, _) = ui.allocate_exact_size(egui::vec2(300.0, 228.0), egui::Sense::hover());
    let bg = Color32::from_rgb(38, 30, 14);
    ui.painter().rect(
        rect,
        16.0,
        bg,
        egui::Stroke::new(3.0, BANANA),
        egui::StrokeKind::Middle,
    );
    ui.painter().text(
        egui::pos2(rect.min.x + 18.0, rect.min.y + 16.0),
        egui::Align2::LEFT_TOP,
        "BANANA CARD",
        FontId::proportional(12.0),
        DIM,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.min.y + 66.0),
        egui::Align2::CENTER_CENTER,
        format!("{}", spec.result),
        FontId::proportional(44.0),
        BANANA,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.min.y + 116.0),
        egui::Align2::CENTER_CENTER,
        format!("= {}   streak {}", spec.expr, spec.streak),
        FontId::proportional(14.0),
        CREAM,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.min.y + 168.0),
        egui::Align2::CENTER_CENTER,
        format!("day {} — {}", spec.day, spec.when_label),
        FontId::proportional(12.0),
        DIM,
    );
    ui.painter().text(
        egui::pos2(rect.min.x + 18.0, rect.max.y - 40.0),
        egui::Align2::LEFT_TOP,
        format!("fact: {}", spec.fact),
        FontId::proportional(10.5),
        Color32::from_rgb(200, 190, 150),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if ui
            .button(RichText::new("\u{1f4f8} Save Card PNG").size(13.0).strong())
            .clicked()
        {
            match crate::card::save_card(&spec) {
                Ok(path) => {
                    c.card_saved = Some(path.display().to_string());
                    if !c.sound.muted {
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 80);
                    }
                }
                Err(e) => {
                    c.card_saved = Some(format!("save failed: {}", e));
                }
            }
        }
    });
    if let Some(msg) = c.card_saved.clone() {
        ui.add_space(4.0);
        ui.label(RichText::new(msg).size(11.0).color(GOOD));
    }
}

// ---------------------------------------------------------------------------
// Tab 6: Banana Coin Shop (v11)
// ---------------------------------------------------------------------------
fn tab_shop(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Wallet header.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("\u{1fa99} {} coins", c.wallet.coins))
                .size(15.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("lifetime {}", c.wallet.lifetime))
                    .size(11.0)
                    .color(DIM),
            );
        });
    });
    if !c.shop.active_title.is_empty() {
        ui.label(
            RichText::new(format!("title: {}", c.shop.active_title))
                .size(11.5)
                .color(GOOD),
        );
    }
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    for item in crate::economy::shelf() {
        let owned_title = match &item.effect {
            crate::economy::ItemEffect::Title(t) => c.shop.owns_title(t),
            _ => false,
        };
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(item.name).size(12.5).strong().color(CREAM));
                ui.label(RichText::new(item.desc).size(10.5).color(DIM));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let buy = egui::Button::new(
                    RichText::new(if owned_title { "owned" } else { "buy" })
                        .size(11.5)
                        .strong(),
                )
                .fill(if owned_title || !c.wallet.can_afford(item.cost) {
                    Color32::from_rgb(60, 48, 22)
                } else {
                    BANANA
                })
                .corner_radius(8.0);
                if ui.add(buy).clicked() && !owned_title {
                    buy_item(c, &item);
                }
                ui.label(
                    RichText::new(format!("{}", item.cost))
                        .size(11.0)
                        .color(BANANA),
                );
            });
        });
        ui.add_space(2.0);
    }

    if let Some(msg) = c.coin_msg.clone() {
        ui.add_space(4.0);
        ui.separator();
        ui.label(RichText::new(msg).size(11.5).color(GOOD));
    }
}

/// Apply a shop purchase: spend, then run the effect. Sets coin_msg.
fn buy_item(c: &mut BananaCalc, item: &crate::economy::ShopItem) {
    use crate::economy::ItemEffect;
    if !c.wallet.spend(item.cost) {
        c.coin_msg = Some(format!("not enough coins for {}", item.name));
        return;
    }
    match &item.effect {
        ItemEffect::SnackXp(n) => {
            let before = c.evolution.stage();
            c.evolution.award_xp(*n as u64);
            c.coin_msg = Some(format!("Peely munched it: +{} XP", n));
            if c.evolution.stage() > before {
                c.coin_msg = Some(format!("Peely evolved to {}!", c.evolution.stage_name()));
            }
        }
        ItemEffect::Continue2048 => {
            if c.game2048.revive() {
                c.coin_msg = Some("2048 revived — the lowest peel is gone.".into());
            } else {
                // Refund: the game wasn't over, so the continue was wasted.
                c.wallet.earn(item.cost);
                c.coin_msg = Some("no lost 2048 run to revive — refund issued.".into());
            }
        }
        ItemEffect::MysteryBox => {
            c.shop.boxes_bought += 1;
            let refund = crate::economy::mystery_refund(c.shop.boxes_bought, item.cost);
            c.wallet.earn(refund);
            c.coin_msg = Some(format!("the Peel gives back {} coins", refund));
        }
        ItemEffect::Title(t) => {
            if !c.shop.owns_title(t) {
                c.shop.titles.push(t.to_string());
            }
            c.shop.active_title = t.to_string();
            c.coin_msg = Some(format!("title equipped: {t}"));
        }
    }
    if !c.sound.muted {
        crate::orchestra::play_note(880.0); // purchase blip
    }
    c.maybe_save();
}

// ---------------------------------------------------------------------------
// Tab 7: Banana Weather (v11)
// ---------------------------------------------------------------------------
fn tab_forecast(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let f = crate::weather::forecast_opt(c.weather.as_ref());
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(f.emoji).size(40.0));
        ui.label(
            RichText::new(f.label)
                .size(17.0)
                .strong()
                .color(BANANA),
        );
        ui.label(
            RichText::new(format!("Peely is feeling {}", f.peely_mood))
                .size(12.0)
                .color(CREAM),
        );
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(6.0);

    ui.label(RichText::new("Slipperiness").size(12.0).color(CREAM));
    ui.add(
        egui::ProgressBar::new(f.slipperiness as f32 / 100.0)
            .fill(BANANA)
            .desired_width(360.0)
            .text(format!("{}%", f.slipperiness)),
    );
    ui.add_space(4.0);
    ui.label(RichText::new("Peel Demand").size(12.0).color(CREAM));
    ui.add(
        egui::ProgressBar::new(f.peel_demand as f32 / 100.0)
            .fill(BANANA)
            .desired_width(360.0)
            .text(format!("{}%", f.peel_demand)),
    );
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new(f.advice).size(11.5).color(DIM));
    if c.weather.is_none() {
        ui.add_space(4.0);
        ui.label(
            RichText::new("(no live weather signal yet — the fetcher is waking up)")
                .size(10.0)
                .color(DIM),
        );
    }
}

// ---------------------------------------------------------------------------
// Tab 8: Settings (v11)
// ---------------------------------------------------------------------------

fn tab_settings(ui: &mut egui::Ui, c: &mut BananaCalc) {
    ui.label(RichText::new("Sound").size(13.0).strong().color(BANANA));
    ui.add_space(2.0);
    // Master mute.
    let mut master = c.settings.master_muted;
    if toggle_btn(ui, "Master mute", &mut master) {
        c.settings.master_muted = master;
        c.sound.muted = master;
        c.maybe_save();
    }
    let mut keys = c.settings.keys_muted;
    if toggle_btn(ui, "Keypress notes", &mut keys) {
        c.settings.keys_muted = keys;
        c.settings.apply(&mut c.sound);
        c.maybe_save();
    }
    let mut orch = c.settings.orchestra_muted;
    if toggle_btn(ui, "Effects & melodies", &mut orch) {
        c.settings.orchestra_muted = orch;
        c.settings.apply(&mut c.sound);
        c.maybe_save();
    }
    let mut voice = c.settings.voice_muted;
    if toggle_btn(ui, "Spoken voices", &mut voice) {
        c.settings.voice_muted = voice;
        c.settings.apply(&mut c.sound);
        c.maybe_save();
    }
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new("Interface").size(13.0).strong().color(BANANA));
    ui.add_space(2.0);
    let mut pet = c.settings.pet_enabled;
    if toggle_btn(ui, "Desktop pet (Peely)", &mut pet) {
        c.settings.pet_enabled = pet;
        c.maybe_save();
    }
    let mut ticker = c.settings.ticker_enabled;
    if toggle_btn(ui, "Stock/weather ticker", &mut ticker) {
        c.settings.ticker_enabled = ticker;
        c.maybe_save();
    }
    let mut hc = c.settings.high_contrast;
    if toggle_btn(ui, "High-contrast keys", &mut hc) {
        c.settings.high_contrast = hc;
        c.maybe_save();
    }
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(RichText::new("Save safety").size(13.0).strong().color(BANANA));
    ui.label(
        RichText::new("Saves are written atomically with 3 backup copies.")
            .size(10.5)
            .color(DIM),
    );
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        if ui
            .button(RichText::new("\u{1f4e4} Export save").size(12.0).strong())
            .clicked()
        {
            c.save_msg = match crate::savesafe::export_save() {
                Ok(p) => Some(format!("exported to {}", p.display())),
                Err(e) => Some(format!("export failed: {e}")),
            };
        }
        if ui
            .button(RichText::new("\u{1f4e5} Import save").size(12.0).strong())
            .clicked()
        {
            c.save_msg = match crate::savesafe::import_save() {
                Ok(_) => Some("imported — restart to load it.".into()),
                Err(e) => Some(format!("import failed: {e}")),
            };
        }
    });
    if let Some(msg) = c.save_msg.clone() {
        ui.add_space(4.0);
        ui.label(RichText::new(msg).size(11.0).color(GOOD));
    }
}

/// A labelled ON/off toggle row; returns true when flipped. `state` is the
/// current value (read) and is written back by the caller on true.
fn toggle_btn(ui: &mut egui::Ui, label: &str, state: &mut bool) -> bool {
    let mut hit = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(CREAM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = egui::Button::new(
                RichText::new(if *state { "ON" } else { "off" }).size(11.0).strong(),
            )
            .fill(if *state { GOOD } else { Color32::from_rgb(60, 48, 22) })
            .corner_radius(8.0);
            if ui.add(btn).clicked() {
                *state = !*state;
                hit = true;
            }
        });
    });
    hit
}

// ---------------------------------------------------------------------------
// Tab 9: Banana Tycoon (v12)
// ---------------------------------------------------------------------------

fn tab_tycoon(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let f = crate::weather::forecast_opt(c.weather.as_ref());
    let rate = crate::tycoon::eff_rate(
        &c.tycoon.owned,
        f.peel_demand,
        f.slipperiness,
        c.tycoon.golden_peels,
    );
    let mult = crate::tycoon::income_mult(f.peel_demand, f.slipperiness, c.tycoon.golden_peels);

    // Wallet + vault row.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("\u{1fa99} {} coins", c.wallet.coins))
                .size(13.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = egui::Button::new(
                RichText::new(format!("\u{1f4b0} collect {} ", c.tycoon.bank)).size(11.5).strong(),
            )
            .fill(if c.tycoon.bank > 0 { GOOD } else { Color32::from_rgb(60, 48, 22) })
            .corner_radius(8.0);
            if ui.add(btn).clicked() {
                crate::v12fx::tycoon_collect(c);
            }
        });
    });
    ui.label(
        RichText::new(format!(
            "empire earns {} coins/sec  (x{:.2} weather+peels)",
            rate, mult
        ))
        .size(11.0)
        .color(DIM),
    );
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    // Buildings.
    for i in 0..crate::tycoon::BUILDINGS.len() {
        let def = &crate::tycoon::BUILDINGS[i];
        let cost = crate::tycoon::cost(i, c.tycoon.owned[i]);
        let afford = c.wallet.can_afford(cost);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {} \u{00d7}{}",
                    def.emoji,
                    def.name,
                    c.tycoon.owned[i]
                ))
                .size(12.0)
                .color(CREAM),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(
                    RichText::new(format!("\u{1fa99}{}", cost)).size(11.0).strong(),
                )
                .fill(if afford { GOOD } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
                if ui.add(btn).clicked() {
                    crate::v12fx::tycoon_buy(c, i);
                }
            });
        });
    }
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    // Prestige row.
    let gain = crate::tycoon::prestige_gain(c.tycoon.empire_lifetime);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "\u{1f31f} {} golden peels (+{}% income)",
                c.tycoon.golden_peels,
                (c.tycoon.golden_peels as f64 * 10.0) as i64
            ))
            .size(12.0)
            .color(CREAM),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = egui::Button::new(
                RichText::new(if gain > 0 {
                    format!("PRESTIGE +{}", gain)
                } else {
                    "PRESTIGE".into()
                })
                .size(11.0)
                .strong(),
            )
            .fill(if gain > 0 {
                Color32::from_rgb(255, 180, 40)
            } else {
                Color32::from_rgb(60, 48, 22)
            })
            .corner_radius(8.0);
            if ui.add_enabled(gain > 0, btn).clicked() {
                crate::v12fx::tycoon_prestige(c);
            }
        });
    });
    if let Some(msg) = &c.coin_msg {
        ui.add_space(2.0);
        ui.label(RichText::new(msg).size(11.0).color(GOOD));
    }
}

// ---------------------------------------------------------------------------
// Tab 10: Banana Recipe Book (v12)
// ---------------------------------------------------------------------------

fn tab_recipe(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Pantry shelf.
    ui.label(RichText::new("\u{1f9fa} pantry").size(13.0).strong().color(BANANA));
    ui.horizontal_wrapped(|ui| {
        for ing in [
            crate::recipe::Ingredient::Banana,
            crate::recipe::Ingredient::Butter,
            crate::recipe::Ingredient::Kelp,
            crate::recipe::Ingredient::Golden,
            crate::recipe::Ingredient::Pearl,
            crate::recipe::Ingredient::Sneaker,
            crate::recipe::Ingredient::Duck,
        ] {
            let n = c.recipe.pantry.get(ing);
            ui.label(
                RichText::new(format!("{}{}", ing.emoji(), n))
                    .size(12.0)
                    .color(if n > 0 { CREAM } else { DIM }),
            );
        }
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    // Cookbook.
    ui.label(
        RichText::new(format!(
            "\u{1f4d6} cookbook  {}/{} discovered",
            c.recipe.discovered_count(),
            crate::recipe::RECIPES.len()
        ))
        .size(13.0)
        .strong()
        .color(BANANA),
    );
    for i in 0..crate::recipe::RECIPES.len() {
        let def = &crate::recipe::RECIPES[i];
        let can = c.recipe.can_cook(i);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                let head = if c.recipe.discovered[i] {
                    format!("{} {}", def.emoji, def.name)
                } else {
                    format!("{} {}", def.emoji, def.name)
                };
                ui.label(
                    RichText::new(head)
                        .size(12.5)
                        .strong()
                        .color(if c.recipe.discovered[i] { BANANA } else { CREAM }),
                );
                let mut ing = String::new();
                for (ing_t, n) in def.needs {
                    let have = c.recipe.pantry.get(*ing_t);
                    let mark = if have >= *n { "\u{2705}" } else { "\u{274c}" };
                    ing.push_str(&format!("{}{}{}/{}  ", mark, ing_t.emoji(), have, n));
                }
                ui.label(RichText::new(ing.trim_end()).size(10.5).color(DIM));
                let mut reward = format!("+{} coins \u{00b7} +{} xp", def.coins, def.xp);
                if let Some(t) = def.title {
                    reward.push_str(&format!(" \u{00b7} \u{1f3f7} {t}"));
                }
                ui.label(RichText::new(reward).size(10.5).color(GOOD));
                if c.recipe.cooked[i] > 1 {
                    ui.label(
                        RichText::new(format!("cooked \u{00d7}{}", c.recipe.cooked[i]))
                            .size(9.5)
                            .color(DIM),
                    );
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = egui::Button::new(
                    RichText::new("COOK").size(11.5).strong(),
                )
                .fill(if can { GOOD } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
                if ui.add_enabled(can, btn).clicked() {
                    if let Some(res) = c.recipe.cook(i) {
                        crate::v12fx::pay_cook(c, res);
                        if !c.sound.muted {
                            crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 90);
                        }
                    }
                }
            });
        });
        ui.add_space(3.0);
        ui.separator();
    }
    if let Some(msg) = &c.coin_msg {
        ui.label(RichText::new(msg).size(11.0).color(GOOD));
    }
}

// ---------------------------------------------------------------------------
// Tab 11: Peely Jukebox (v12)
// ---------------------------------------------------------------------------

fn tab_jukebox(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // --- Song of the Day ---
    let song = crate::jukebox::song_of_day(crate::daily::day_number());
    ui.label(RichText::new("\u{1f31e} song of the day").size(13.0).strong().color(BANANA));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(song.name.clone()).size(12.5).strong().color(CREAM));
            let preview: Vec<&str> = song.notes.iter().map(|n| crate::jukebox::note_label(*n)).collect();
            ui.label(RichText::new(preview.join(" ")).size(11.0).color(DIM));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn = egui::Button::new(RichText::new("\u{25b6} play").size(11.5).strong())
                .fill(GOOD)
                .corner_radius(8.0);
            if ui.add(btn).clicked() {
                c.jukebox.queue.clear();
                c.jukebox.queue.push(song.clone());
                let _ = c.jukebox.play(0);
                if !c.sound.muted {
                    crate::orchestra::play_note(523.0);
                }
            }
        });
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    // --- Now playing + visualizer ---
    if let Some(pi) = c.jukebox.playing {
        // Copy the name out so the queue borrow ends before the closure.
        let now_name = c.jukebox.queue.get(pi).map(|s| s.name.clone());
        if let Some(name) = now_name {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("\u{1f3b6} now playing: {}", name))
                        .size(12.0)
                        .strong()
                        .color(BANANA),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(RichText::new("\u{23f9} stop").size(11.0).strong())
                        .fill(BAD)
                        .corner_radius(8.0);
                    if ui.add(btn).clicked() {
                        c.jukebox.stop();
                    }
                });
            });
        }
    }
    // Banana-wave visualizer.
    let (rect, _) = ui.allocate_exact_size(egui::vec2(300.0, 44.0), egui::Sense::hover());
    let bw = rect.width() / 12.0;
    for i in 0..12 {
        let h = (c.jukebox.wave[i] * 40.0).max(2.0);
        let bar = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + i as f32 * bw + 1.0, rect.max.y - h),
            egui::vec2(bw - 2.0, h),
        );
        ui.painter().rect_filled(bar, egui::CornerRadius::same(3), BANANA);
    }
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);

    // --- Compose pad ---
    ui.label(RichText::new("\u{1f3b9} compose").size(13.0).strong().color(BANANA));
    ui.horizontal_wrapped(|ui| {
        for i in 0..crate::jukebox::PAD_NOTES {
            let btn = egui::Button::new(
                RichText::new(crate::jukebox::note_label(i)).size(12.0).strong(),
            )
            .min_size(egui::vec2(30.0, 26.0))
            .corner_radius(7.0);
            if ui.add(btn).clicked() {
                if c.jukebox.add_note(i) && !c.sound.muted {
                    crate::orchestra::play_note(crate::orchestra::scale_freq(i));
                }
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("draft: {} notes", c.jukebox.draft.notes.len()))
                .size(11.0)
                .color(DIM),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // right_to_left: first added sits rightmost -> clear, then undo.
            let clr = egui::Button::new(RichText::new("clear").size(10.5).strong())
                .fill(Color32::from_rgb(60, 48, 22))
                .corner_radius(7.0);
            if ui.add(clr).clicked() {
                c.jukebox.clear_draft();
            }
            let undo = egui::Button::new(RichText::new("undo").size(10.5).strong())
                .fill(Color32::from_rgb(60, 48, 22))
                .corner_radius(7.0);
            if ui.add(undo).clicked() {
                c.jukebox.remove_note();
            }
        });
    });
    ui.horizontal(|ui| {
        let tb = egui::TextEdit::singleline(&mut c.jukebox.name_buf)
            .hint_text("name your tune")
            .desired_width(150.0);
        ui.add(tb);
        let save = egui::Button::new(
            RichText::new("save").size(11.0).strong(),
        )
        .fill(if c.jukebox.draft.notes.is_empty() {
            Color32::from_rgb(60, 48, 22)
        } else {
            GOOD
        })
        .corner_radius(8.0);
        if ui.add_enabled(!c.jukebox.draft.notes.is_empty() && c.jukebox.queue.len() < crate::jukebox::MAX_SONGS, save).clicked() {
            let name = std::mem::take(&mut c.jukebox.name_buf);
            if c.jukebox.save_song(&name) {
                if !c.sound.muted {
                    crate::orchestra::play_melody(&[659.0, 880.0], 90);
                }
            }
        }
    });
    ui.add_space(2.0);
    ui.separator();
    ui.add_space(4.0);

    // --- Queue ---
    ui.label(
        RichText::new(format!(
            "\u{1f4be} queue  {}/{}",
            c.jukebox.queue.len(),
            crate::jukebox::MAX_SONGS
        ))
        .size(13.0)
        .strong()
        .color(BANANA),
    );
    let mut del: Option<usize> = None;
    let mut play_i: Option<usize> = None;
    for i in 0..c.jukebox.queue.len() {
        let s = &c.jukebox.queue[i];
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{}  ({} notes)",
                    s.name,
                    s.notes.len()
                ))
                .size(12.0)
                .color(CREAM),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // right_to_left: first added sits rightmost -> X, then play.
                let x = egui::Button::new(RichText::new("\u{2715}").size(11.0).strong())
                    .fill(BAD)
                    .corner_radius(7.0);
                if ui.add(x).clicked() {
                    del = Some(i);
                }
                let p = egui::Button::new(RichText::new("\u{25b6}").size(11.0).strong())
                    .fill(GOOD)
                    .corner_radius(7.0);
                if ui.add(p).clicked() {
                    play_i = Some(i);
                }
            });
        });
    }
    if let Some(i) = del {
        c.jukebox.delete_song(i);
        if !c.sound.muted {
            crate::orchestra::play_note(330.0);
        }
        c.maybe_save();
    }
    if let Some(i) = play_i {
        let _ = c.jukebox.play(i);
        c.maybe_save();
    }
}

// ---------------------------------------------------------------------------
// Tab 12: Banana Bourse (v13)
// ---------------------------------------------------------------------------

/// Draw one asset's price history as a sparkline inside `rect`.
fn draw_sparkline(painter: &egui::Painter, rect: egui::Rect, hist: &[f64]) {
    if hist.len() < 2 {
        return;
    }
    let mut lo = f64::MAX;
    let mut hi = f64::MIN;
    for p in hist {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let span = if hi - lo < 1e-9 { 1.0 } else { hi - lo };
    let n = hist.len() as f32 - 1.0;
    let up = hist.last().unwrap_or(&0.0) >= hist.first().unwrap_or(&0.0);
    let col = if up { GOOD } else { BAD };
    let pts: Vec<egui::Pos2> = hist
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let x = rect.min.x + (k as f32 / n) * rect.width();
            let y = rect.max.y - 2.0 - ((p - lo) / span) as f32 * (rect.height() - 4.0);
            egui::pos2(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(pts, egui::Stroke::new(1.5, col)));
}

fn tab_bourse(ui: &mut egui::Ui, c: &mut BananaCalc) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f4c8} BANANA BOURSE")
                .strong()
                .color(BANANA)
                .size(14.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("\u{1fa99} {}", c.wallet.coins))
                    .strong()
                    .size(13.0),
            );
        });
    });
    ui.label(
        RichText::new("the live stock feed fights back — prices tick every second")
            .size(10.5)
            .color(DIM),
    );
    ui.add_space(4.0);
    let bonus_pct = (c.bourse.income_bonus() - 1.0) * 100.0;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("\u{1f4bc} portfolio: {} coins", c.bourse.portfolio_value()))
                .size(12.0),
        );
        ui.label(
            RichText::new(format!("\u{1f3e0} tycoon income +{:.0}%", bonus_pct))
                .size(12.0)
                .color(GOOD),
        );
    });
    ui.add_space(2.0);
    ui.separator();
    ui.add_space(4.0);

    for i in 0..crate::bourse::N_ASSETS {
        let a = &crate::bourse::ASSETS[i];
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(a.sym).strong().color(BANANA).size(13.0));
                ui.label(RichText::new(a.name).size(9.5).color(DIM));
            });
            let (spark_rect, _) =
                ui.allocate_exact_size(egui::vec2(84.0, 30.0), egui::Sense::hover());
            draw_sparkline(ui.painter(), spark_rect, &c.bourse.history[i]);
            ui.vertical(|ui| {
                let chg = c.bourse.change_pct(i);
                let col = if chg >= 0.0 { GOOD } else { BAD };
                ui.label(
                    RichText::new(format!("{:.2}", c.bourse.prices[i]))
                        .strong()
                        .size(12.0),
                );
                ui.label(RichText::new(format!("{:+.1}%", chg)).size(10.0).color(col));
            });
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("hold: {}", c.bourse.holdings[i]))
                    .size(11.0)
                    .color(CREAM),
            );
            ui.add_space(10.0);
            let afford = c.wallet.coins >= c.bourse.buy_price(i);
            let buy_b = egui::Button::new(
                RichText::new("BUY").size(12.0).strong().color(if afford {
                    Color32::BLACK
                } else {
                    DIM
                }),
            )
            .fill(if afford {
                BANANA
            } else {
                Color32::from_rgb(60, 48, 22)
            })
            .corner_radius(7.0);
            if ui.add(buy_b).clicked() {
                crate::v13fx::bourse_buy(c, i);
            }
            let can_sell = c.bourse.holdings[i] > 0;
            let sell_b = egui::Button::new(
                RichText::new("SELL").size(12.0).strong().color(if can_sell {
                    Color32::BLACK
                } else {
                    DIM
                }),
            )
            .fill(if can_sell {
                GOOD
            } else {
                Color32::from_rgb(60, 48, 22)
            })
            .corner_radius(7.0);
            if ui.add(sell_b).clicked() {
                crate::v13fx::bourse_sell(c, i);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("\u{00b1}{}", c.bourse.buy_price(i)))
                        .size(10.0)
                        .color(DIM),
                );
            });
        });
        ui.add_space(4.0);
    }
    ui.separator();
    ui.label(
        RichText::new(format!(
            "trades: {} · lifetime profit: {} coins · best flip: {} coins",
            c.bourse.trades, c.bourse.lifetime_profit, c.bourse.best_profit
        ))
        .size(10.5)
        .color(DIM),
    );
}

// ---------------------------------------------------------------------------
// Tab 13: Monkey Tower Defense (v13)
// ---------------------------------------------------------------------------

fn tab_td(ui: &mut egui::Ui, c: &mut BananaCalc) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f412} MONKEY TOWER DEFENSE")
                .strong()
                .color(BANANA)
                .size(14.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("\u{1fa99} {}", c.wallet.coins))
                    .strong()
                    .size(13.0),
            );
        });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("wave {}", c.td.wave)).size(12.0).strong());
        let frac = c.td.base_hp as f32 / crate::td::BASE_HP as f32;
        ui.add(
            egui::ProgressBar::new(frac)
                .fill(if frac > 0.5 { GOOD } else { BAD })
                .desired_width(96.0)
                .text(format!("base {}", c.td.base_hp)),
        );
        ui.label(RichText::new(format!("score {}", c.td.score)).size(12.0));
    });
    ui.add_space(2.0);
    // Tower shop.
    ui.horizontal(|ui| {
        for (k, kind) in crate::td::TowerKind::ALL.iter().enumerate() {
            let sel = c.td_selected == k;
            let afford = c.wallet.coins >= kind.cost();
            let b = egui::Button::new(
                RichText::new(format!("{} {}", kind.glyph(), kind.cost()))
                    .size(13.0)
                    .strong()
                    .color(if afford { CREAM } else { DIM }),
            )
            .fill(if sel {
                BANANA
            } else {
                Color32::from_rgb(60, 48, 22)
            })
            .corner_radius(8.0);
            if ui.add(b).clicked() {
                c.td_selected = k;
                if !c.sound.muted {
                    crate::orchestra::play_note(440.0 + k as f32 * 110.0);
                }
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(crate::td::TowerKind::ALL
                    .get(c.td_selected.min(2))
                    .map(|k| k.name())
                    .unwrap_or("?"))
                .size(10.0)
                .color(DIM),
            );
        });
    });
    ui.add_space(4.0);

    // The field: 4 lanes x 7 cols.
    let cell_w = 40.0;
    let cell_h = 30.0;
    let field_w = cell_w * crate::td::COLS as f32;
    let field_h = cell_h * crate::td::LANES as f32;
    let (field_rect, _) =
        ui.allocate_exact_size(egui::vec2(field_w, field_h + 4.0), egui::Sense::hover());
    let origin = egui::pos2(field_rect.min.x, field_rect.min.y + 2.0);
    {
        let painter = ui.painter();
    for lane in 0..crate::td::LANES {
        let r = egui::Rect::from_min_size(
            egui::pos2(origin.x, origin.y + lane as f32 * cell_h),
            egui::vec2(field_w, cell_h - 2.0),
        );
        painter.rect_filled(
            r,
            4.0,
            if lane % 2 == 0 {
                Color32::from_rgb(54, 46, 26)
            } else {
                Color32::from_rgb(46, 39, 22)
            },
        );
    }
    // Towers.
    for t in &c.td.towers {
        let center = egui::pos2(
            origin.x + (t.col as f32 + 0.5) * cell_w,
            origin.y + (t.lane as f32 + 0.5) * cell_h,
        );
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            t.kind.glyph(),
            FontId::proportional(16.0),
            CREAM,
        );
    }
    // Monkeys with mini HP bars.
    for m in &c.td.monkeys {
        let x = origin.x + (m.x / crate::td::FIELD_W) * field_w;
        let y = origin.y + (m.lane as f32 + 0.5) * cell_h;
        painter.text(
            egui::pos2(x, y),
            egui::Align2::CENTER_CENTER,
            "\u{1f412}",
            FontId::proportional(14.0),
            CREAM,
        );
        let frac = m.hp as f32 / m.max_hp.max(1) as f32;
        let bar = egui::Rect::from_min_size(
            egui::pos2(x - 10.0, y - 13.0),
            egui::vec2(20.0, 3.0),
        );
        painter.rect_filled(bar, 1.0, Color32::from_rgb(80, 40, 40));
        painter.rect_filled(
            egui::Rect::from_min_size(bar.min, egui::vec2(20.0 * frac, 3.0)),
            1.0,
            GOOD,
        );
    }
    }
    // Click handling: empty cell places, tower cell sells.
    let mut click_cell: Option<(usize, usize)> = None;
    let mut hover_cell: Option<egui::Rect> = None;
    for lane in 0..crate::td::LANES {
        for col in 0..crate::td::COLS {
            let r = egui::Rect::from_min_size(
                egui::pos2(origin.x + col as f32 * cell_w, origin.y + lane as f32 * cell_h),
                egui::vec2(cell_w, cell_h),
            );
            let resp = ui.allocate_rect(r, egui::Sense::click());
            if resp.hovered() {
                hover_cell = Some(r);
            }
            if resp.clicked() {
                click_cell = Some((lane, col));
            }
        }
    }
    if let Some(r) = hover_cell {
        ui.painter().rect_stroke(
            r,
            4.0,
            egui::Stroke::new(1.0, BANANA),
            egui::StrokeKind::Middle,
        );
    }
    if let Some((lane, col)) = click_cell {
        if c.td.towers.iter().any(|t| t.lane == lane && t.col == col) {
            let refund = c.td.sell_at(lane, col, &mut c.wallet);
            if refund > 0 {
                c.coin_msg = Some(format!("\u{1f9fa} tower sold, +{} coins back", refund));
                if !c.sound.muted {
                    crate::orchestra::play_note(330.0);
                }
                c.maybe_save();
            }
        } else if col < crate::td::COLS - 1 {
            let kind = crate::td::TowerKind::ALL[c.td_selected.min(2)];
            if c.td.place_paid(lane, col, kind, &mut c.wallet) {
                if !c.sound.muted {
                    crate::orchestra::play_note(523.0);
                    crate::orchestra::play_note(659.0);
                }
                c.maybe_save();
            } else {
                c.coin_msg = Some(format!(
                    "\u{1fa99} need {} coins for a {}",
                    kind.cost(),
                    kind.name()
                ));
            }
        }
    }
    ui.add_space(4.0);
    let start_b = egui::Button::new(
        RichText::new(if c.td.running {
            format!(
                "\u{1f412} wave {} — {} monkeys left",
                c.td.wave,
                c.td.monkeys.len() + c.td.spawn_left as usize
            )
        } else {
            "\u{25b6}\u{fe0f} START WAVE".to_string()
        })
        .size(13.0)
        .strong()
        .color(if c.td.running { DIM } else { Color32::BLACK }),
    )
    .min_size(egui::vec2(240.0, 36.0))
    .corner_radius(9.0)
    .fill(if c.td.running {
        Color32::from_rgb(60, 48, 22)
    } else {
        BANANA
    });
    if !c.td.running && ui.add(start_b).clicked() {
        crate::v13fx::td_start_wave(c);
    }
    ui.add_space(2.0);
    ui.label(
        RichText::new(format!(
            "kills: {} · best wave: {} · click a cell to place, a tower to sell",
            c.td.kills, c.td.best_wave
        ))
        .size(10.0)
        .color(DIM),
    );
}

// ---------------------------------------------------------------------------
// Tab 14: Peely Rhythm Game (v13)
// ---------------------------------------------------------------------------

fn rhythm_song_rows(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let day = crate::daily::day_number();
    let today = crate::jukebox::song_of_day(day);
    let yday = crate::jukebox::song_of_day(day - 1);
    let mut songs: Vec<crate::jukebox::Song> = vec![today, yday];
    for s in c.jukebox.queue.iter().take(2) {
        songs.push(s.clone());
    }
    for (k, song) in songs.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if k == 0 {
                        format!("\u{1f31f} {}", song.name)
                    } else {
                        song.name.clone()
                    })
                    .strong()
                    .size(12.5),
                );
                ui.label(
                    RichText::new(format!("{} notes", song.notes.len()))
                        .size(9.5)
                        .color(DIM),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = egui::Button::new(
                    RichText::new(if k == 0 { "PLAY TODAY" } else { "PLAY" })
                        .size(11.0)
                        .strong(),
                )
                .fill(BANANA)
                .corner_radius(7.0);
                if ui.add(b).clicked() {
                    c.rhythm.start(song);
                    if !c.sound.muted {
                        crate::orchestra::play_note(523.0);
                    }
                }
            });
        });
    }
}

fn rhythm_board_ui(ui: &mut egui::Ui, c: &BananaCalc) {
    ui.add_space(4.0);
    ui.separator();
    ui.label(
        RichText::new("\u{1f3c6} top peels")
            .strong()
            .size(12.0)
            .color(BANANA),
    );
    if c.rhythm_board.entries.is_empty() {
        ui.label(RichText::new("no scores yet — go peel!").size(10.5).color(DIM));
    }
    for (k, e) in c.rhythm_board.entries.iter().enumerate() {
        ui.label(
            RichText::new(format!(
                "{}. {} — {} pts ({:.0}%)",
                k + 1,
                e.song,
                e.score,
                e.acc * 100.0
            ))
            .size(11.0),
        );
    }
}

fn tab_rhythm(ui: &mut egui::Ui, c: &mut BananaCalc) {
    use crate::rhythm::Phase;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f3ae} PEELY RHYTHM GAME")
                .strong()
                .color(BANANA)
                .size(14.0),
        );
    });
    match c.rhythm.phase {
        Phase::Playing => {
            let (track_rect, _) =
                ui.allocate_exact_size(egui::vec2(308.0, 64.0), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(track_rect, 8.0, Color32::from_rgb(30, 26, 18));
            let hit_x = track_rect.min.x + 44.0;
            // Hit line.
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(hit_x - 1.5, track_rect.min.y + 6.0),
                    egui::vec2(3.0, track_rect.height() - 12.0),
                ),
                2.0,
                BANANA,
            );
            // Notes scrolling right to left.
            let px_per_s = 110.0;
            for i in 0..c.rhythm.total() {
                let dt = c.rhythm.note_times[i] - c.rhythm.t;
                if dt > 2.6 || dt < -0.5 {
                    continue;
                }
                let x = hit_x + dt * px_per_s;
                if x > track_rect.max.x - 4.0 {
                    continue;
                }
                let (col, radius) = match c.rhythm.hit[i] {
                    1 => (GOOD, 9.0),
                    2 => (Color32::from_rgb(255, 200, 90), 9.0),
                    3 => (BAD, 7.0),
                    _ => (CREAM, 10.0),
                };
                painter.circle_filled(
                    egui::pos2(x, track_rect.center().y),
                    radius,
                    col,
                );
            }
            if c.rhythm.t < crate::rhythm::LEAD_IN {
                painter.text(
                    track_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "get ready...",
                    FontId::proportional(13.0),
                    DIM,
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("score {}", c.rhythm.score))
                        .size(12.0)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!("combo x{}", c.rhythm.combo))
                        .size(12.0)
                        .strong()
                        .color(BANANA),
                );
                let done = c.rhythm.perfects + c.rhythm.goods + c.rhythm.misses;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}/{}", done, c.rhythm.total()))
                            .size(11.0)
                            .color(DIM),
                    );
                });
            });
            ui.add_space(6.0);
            let tap_b = egui::Button::new(
                RichText::new("\u{1f34c} TAP").size(22.0).strong().color(Color32::BLACK),
            )
            .min_size(egui::vec2(280.0, 58.0))
            .corner_radius(14.0)
            .fill(BANANA);
            if ui.add(tap_b).clicked() {
                crate::v13fx::rhythm_tap(c);
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new("tap when a note crosses the line — the melody plays itself")
                    .size(10.0)
                    .color(DIM),
            );
        }
        Phase::Results => {
            let acc = c.rhythm.accuracy();
            let coins = c.rhythm.reward_coins();
            ui.label(
                RichText::new(format!("\u{1f3b5} {} — results", c.rhythm.song_name))
                    .strong()
                    .size(13.0),
            );
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "score {} · max combo x{}",
                    c.rhythm.score, c.rhythm.max_combo
                ))
                .size(12.0),
            );
            ui.label(
                RichText::new(format!(
                    "perfect {} · good {} · miss {}",
                    c.rhythm.perfects, c.rhythm.goods, c.rhythm.misses
                ))
                .size(11.0)
                .color(CREAM),
            );
            ui.label(
                RichText::new(format!(
                    "accuracy {:.0}%{}",
                    acc * 100.0,
                    if coins > 0 {
                        format!(" — +{} coins!", coins)
                    } else {
                        " — under 90%, no coins".to_string()
                    }
                ))
                .size(12.0)
                .strong()
                .color(if coins > 0 { GOOD } else { DIM }),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let b = egui::Button::new(
                    RichText::new("\u{1f501} PLAY AGAIN").size(12.0).strong(),
                )
                .fill(BANANA)
                .corner_radius(8.0);
                if ui.add(b).clicked() {
                    let day = crate::daily::day_number();
                    let song = crate::jukebox::song_of_day(day);
                    c.rhythm.start(&song);
                    if !c.sound.muted {
                        crate::orchestra::play_note(523.0);
                    }
                }
                let b2 = egui::Button::new(
                    RichText::new("\u{1f3b6} SONG LIST").size(12.0).strong(),
                )
                .fill(Color32::from_rgb(60, 48, 22))
                .corner_radius(8.0);
                if ui.add(b2).clicked() {
                    c.rhythm.phase = Phase::Idle;
                }
            });
            rhythm_board_ui(ui, c);
        }
        Phase::Idle => {
            ui.label(
                RichText::new("pick a song, then tap along — 90%+ accuracy pays coins")
                    .size(10.5)
                    .color(DIM),
            );
            ui.add_space(4.0);
            rhythm_song_rows(ui, c);
            rhythm_board_ui(ui, c);
        }
    }
}
