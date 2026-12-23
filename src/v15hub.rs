// v15 hub tabs: Banana Caves, Banana Casino, and the Banana Codex. Kept out
// of v10hub.rs (already large) — the v10 hub dispatch calls into these.
// Wallet banking happens here (the feature modules stay pure).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);
const PANEL: Color32 = Color32::from_rgb(48, 40, 20);

fn header(ui: &mut egui::Ui, icon: &str, title: &str, sub: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{} {}", icon, title))
                .strong()
                .color(BANANA)
                .size(14.0),
        );
    });
    ui.label(RichText::new(sub).size(10.5).color(DIM));
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

fn panel(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(PANEL)
        .corner_radius(10.0)
        .inner_margin(8.0)
        .show(ui, add);
}

/// A simple filled bar (hp, progress) without leaning on widget quirks.
fn bar(ui: &mut egui::Ui, frac: f32, fill: Color32, h: f32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 4.0, Color32::from_rgb(30, 26, 14));
    let w = (rect.width() * frac.clamp(0.0, 1.0)) as f32;
    if w > 1.0 {
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height())),
            4.0,
            fill,
        );
    }
}

fn time_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
        | 1
}

// ---------------------------------------------------------------------------
// Tab: Banana Caves
// ---------------------------------------------------------------------------
pub fn tab_caves(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{26cf}\u{fe0f}",
        "BANANA CAVES",
        "descend, plunder, perish — or cash out while you still can",
    );

    if !c.caves.in_run {
        // --- Out of the caves: stats + start button + collection ---
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "\u{2b07}\u{fe0f} deepest {}  \u{1f5b}\u{fe0f} {} runs  \u{1faa6} {} deaths",
                    c.caves.deepest, c.caves.runs, c.caves.deaths
                ))
                .size(11.0)
                .color(CREAM),
            );
        });
        ui.add_space(6.0);
        let start = egui::Button::new(
            RichText::new("\u{26cf}\u{fe0f}  START A DELVE")
                .strong()
                .size(13.0)
                .color(Color32::BLACK),
        )
        .fill(BANANA)
        .corner_radius(10.0);
        if ui.add_sized([ui.available_width(), 30.0], start).clicked() {
            c.caves.start_run(time_seed());
        }
        ui.add_space(6.0);

        // Artifact shelf.
        panel(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "\u{1f3c6} artifact shelf ({} / {})",
                    c.caves.artifacts.len(),
                    crate::caves::Caves::ARTIFACT_MAX
                ))
                .strong()
                .size(11.5)
                .color(BANANA),
            );
            if c.caves.artifacts.is_empty() {
                ui.label(RichText::new("nothing yet — the caves are full of holes").size(10.5).color(DIM));
            } else {
                let start = c.caves.artifacts.len().saturating_sub(8);
                for a in &c.caves.artifacts[start..] {
                    let rarity = crate::caves::RARITIES[a.rarity].0;
                    ui.label(
                        RichText::new(format!("  \u{2022} {} ({}, depth {})", a.name, rarity, a.depth))
                            .size(10.5)
                            .color(CREAM),
                    );
                }
            }
        });
        ui.add_space(4.0);

        // Hall of Dives.
        panel(ui, |ui| {
            ui.label(
                RichText::new("\u{1faa6} hall of dives")
                    .strong()
                    .size(11.5)
                    .color(BANANA),
            );
            if c.caves.tombstones.is_empty() {
                ui.label(RichText::new("no tombstones — stay alive out there").size(10.5).color(DIM));
            } else {
                for t in c.caves.tombstones.iter().rev().take(4) {
                    ui.label(
                        RichText::new(format!(
                            "  \u{1faa6} depth {} \u{2022} {} kills \u{2022} {} coins lost",
                            t.depth,
                            t.kills,
                            t.coins - t.coins / 2
                        ))
                        .size(10.5)
                        .color(DIM),
                    );
                }
            }
        });
        return;
    }

    // --- In a run ---
    let Some(run) = c.caves.run.clone() else { return };
    let plan = &run.plan;

    panel(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("\u{2b07}\u{fe0f} DEPTH {}", run.depth))
                    .strong()
                    .size(13.0)
                    .color(BANANA),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("\u{1fa99} {} coins", run.coins))
                        .strong()
                        .size(12.0)
                        .color(CREAM),
                );
            });
        });
        ui.add_space(2.0);
        // HP bar.
        ui.label(RichText::new(format!("hp {}/{}", run.hp.max(0), run.max_hp)).size(10.5).color(DIM));
        bar(ui, run.hp as f32 / run.max_hp as f32, if run.hp > run.max_hp / 3 { GOOD } else { BAD }, 8.0);
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{} {}  \u{2022}  hp {}  \u{2022}  atk {}",
                if plan.boss { "\u{1f451} BOSS" } else { "\u{1f96c}" },
                plan.monster,
                plan.hp,
                plan.atk
            ))
            .size(11.5)
            .color(CREAM),
        );
        ui.label(
            RichText::new(format!("buried loot: ~{} coins", plan.loot))
                .size(10.0)
                .color(DIM),
        );
    });
    ui.add_space(4.0);

    // Action buttons.
    ui.horizontal(|ui| {
        let atk = egui::Button::new(RichText::new("\u{1f5e1} Attack").size(12.0).strong())
            .fill(Color32::from_rgb(120, 60, 40))
            .corner_radius(8.0);
        if ui.add_enabled(true, atk).clicked() {
            do_cave_action(c, CaveAction::Attack);
        }
        let def = egui::Button::new(RichText::new("\u{1f6e1} Defend").size(12.0))
            .fill(Color32::from_rgb(50, 70, 110))
            .corner_radius(8.0);
        if ui.add_enabled(true, def).clicked() {
            do_cave_action(c, CaveAction::Defend);
        }
        let flee = egui::Button::new(RichText::new("\u{1f4a8} Flee").size(12.0))
            .fill(Color32::from_rgb(70, 60, 30))
            .corner_radius(8.0);
        if ui.add_enabled(true, flee).clicked() {
            do_cave_action(c, CaveAction::Flee);
        }
        let cash = egui::Button::new(
            RichText::new("\u{1f4b0} Cash Out")
                .size(12.0)
                .strong()
                .color(Color32::BLACK),
        )
        .fill(BANANA)
        .corner_radius(8.0);
        if ui.add_enabled(true, cash).clicked() {
            do_cave_action(c, CaveAction::CashOut);
        }
    });
    ui.add_space(4.0);

    // Event log.
    panel(ui, |ui| {
        for line in run.log.iter().rev().take(5) {
            ui.label(RichText::new(format!("  {}", line)).size(10.5).color(CREAM));
        }
    });
}

enum CaveAction {
    Attack,
    Defend,
    Flee,
    CashOut,
}

fn do_cave_action(c: &mut BananaCalc, action: CaveAction) {
    match action {
        CaveAction::CashOut => {
            if let Some((coins, arts)) = c.caves.cash_out() {
                c.wallet.earn(coins);
                c.caves.collect(arts);
                c.coin_msg = Some(format!(
                    "\u{1fa99} cashed out {} coins with {} artifacts!",
                    coins,
                    c.caves.artifacts.len()
                ));
            }
        }
        _ => {
            // Mutate the run, then check for death.
            let fled = {
                let run = c.caves.run.as_mut();
                match run {
                    None => return,
                    Some(r) => match action {
                        CaveAction::Attack => {
                            r.attack();
                            false
                        }
                        CaveAction::Defend => {
                            r.defend();
                            false
                        }
                        _ => r.flee(),
                    },
                }
            };
            if fled {
                // Escaped with the loot in hand.
                if let Some((coins, arts)) = c.caves.cash_out() {
                    c.wallet.earn(coins);
                    c.caves.collect(arts);
                    c.coin_msg = Some(format!("\u{1f4a8} you fled with {} coins!", coins));
                }
                return;
            }
            if let Some(run) = c.caves.run.as_ref() {
                if run.dead() {
                    let day = crate::daily::day_number() as u64;
                    if let Some((banked, dropped)) = c.caves.die(day) {
                        c.wallet.earn(banked);
                        c.coin_msg = Some(format!(
                            "\u{1faa6} the caves claimed you — {} coins salvaged, {} artifacts lost",
                            banked, dropped
                        ));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tab: Banana Casino
// ---------------------------------------------------------------------------
pub const BETS: [i64; 5] = [10, 25, 50, 100, 250];

pub fn tab_casino(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f3b0}",
        "BANANA CASINO",
        "the pot grows with every spin — three bananas take it all",
    );

    // Jackpot pot.
    panel(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("\u{1f4b0} JACKPOT POT").strong().size(11.5).color(DIM));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("\u{1fa99} {}", c.casino.pot))
                        .strong()
                        .size(16.0)
                        .color(BANANA),
                );
            });
        });
        let tier = c.casino.vip();
        let (name, _, bonus) = crate::casino::VIP_TIERS[tier];
        ui.label(
            RichText::new(format!(
                "VIP {} \u{2022} +{}% on wins \u{2022} wagered {} lifetime",
                name, bonus, c.casino.wagered
            ))
            .size(10.0)
            .color(DIM),
        );
    });
    ui.add_space(4.0);

    // Bet selector.
    ui.horizontal(|ui| {
        ui.label(RichText::new("bet:").size(11.0).color(DIM));
        for b in BETS {
            let sel = c.casino_bet == b;
            let btn = egui::Button::new(RichText::new(format!("{}", b)).size(11.0).strong())
                .fill(if sel { BANANA } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
            if ui.add(btn).clicked() {
                c.casino_bet = b;
            }
        }
    });
    ui.add_space(4.0);

    // Spin.
    let spin = egui::Button::new(
        RichText::new("\u{1f3b0}  SPIN THE REELS")
            .strong()
            .size(13.0)
            .color(Color32::BLACK),
    )
    .fill(BANANA)
    .corner_radius(10.0);
    let can_spin = c.wallet.can_afford(c.casino_bet);
    if ui.add_enabled(can_spin, spin).clicked() {
        do_spin(c);
    } else if !can_spin {
        ui.label(RichText::new("not enough coins — go calculate something").size(10.0).color(BAD));
    }

    // Last spin result.
    if let Some(res) = c.casino_last.clone() {
        ui.add_space(4.0);
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                for r in res.reels {
                    let (emoji, _, _) = crate::casino::SYMS[r.min(crate::casino::SYMS.len() - 1)];
                    ui.label(RichText::new(emoji).size(20.0));
                }
            });
            ui.label(
                RichText::new(if res.win > 0 {
                    format!("{}  (+{} coins)", res.label, res.win)
                } else {
                    res.label.clone()
                })
                .size(11.0)
                .color(if res.win > 0 { GOOD } else { DIM }),
            );
        });
    }
    ui.add_space(6.0);

    // Dice den.
    panel(ui, |ui| {
        ui.label(
            RichText::new("\u{1f3b2} the dice den")
                .strong()
                .size(11.5)
                .color(BANANA),
        );
        ui.horizontal(|ui| {
            for (i, (name, per10)) in crate::casino::DICE_BETS.iter().enumerate() {
                let sel = c.dice_bet_kind == i;
                let label = format!("{} ({}.{:01}x)", name, per10 / 10, per10 % 10);
                let btn = egui::Button::new(RichText::new(label).size(10.0))
                    .fill(if sel { BANANA } else { Color32::from_rgb(60, 48, 22) })
                    .corner_radius(8.0);
                if ui.add(btn).clicked() {
                    c.dice_bet_kind = i;
                }
            }
        });
        ui.add_space(2.0);
        let roll = egui::Button::new(
            RichText::new(format!("\u{1f3b2} ROLL ({} coins)", c.casino_bet))
                .size(11.0)
                .strong(),
        )
        .fill(Color32::from_rgb(90, 50, 120))
        .corner_radius(8.0);
        if ui.add_enabled(can_roll(c), roll).clicked() {
            do_dice(c);
        }
        if let Some((d1, d2, win)) = c.dice_last {
            let pips = ["\u{2680}", "\u{2681}", "\u{2682}", "\u{2683}", "\u{2684}", "\u{2685}"];
            ui.label(
                RichText::new(format!(
                    "{} {}  \u{2022}  {}",
                    pips[(d1 - 1) as usize],
                    pips[(d2 - 1) as usize],
                    if win > 0 {
                        format!("+{} coins!", win)
                    } else {
                        "the house cackles".to_string()
                    }
                ))
                .size(11.0)
                .color(if win > 0 { GOOD } else { DIM }),
            );
        }
    });
    ui.add_space(4.0);

    // Stats line.
    ui.label(
        RichText::new(format!(
            "spins {} \u{2022} wins {} \u{2022} jackpots {} \u{2022} best +{}",
            c.casino.spins, c.casino.wins, c.casino.jackpots, c.casino.best_win
        ))
        .size(10.0)
        .color(DIM),
    );
}

fn can_roll(c: &BananaCalc) -> bool {
    c.wallet.can_afford(c.casino_bet)
}

fn do_spin(c: &mut BananaCalc) {
    let bet = c.casino_bet;
    if !c.wallet.spend(bet) {
        return;
    }
    let res = c.casino.spin(bet);
    if res.win > 0 {
        c.wallet.earn(res.win);
    }
    c.casino_last = Some(res);
}

fn do_dice(c: &mut BananaCalc) {
    let bet = c.casino_bet;
    if !c.wallet.spend(bet) {
        return;
    }
    let kind = c.dice_bet_kind;
    let (d1, d2, win) = c.casino.roll_dice(bet, kind);
    if win > 0 {
        c.wallet.earn(win);
    }
    c.dice_last = Some((d1, d2, win));
}

// ---------------------------------------------------------------------------
// Tab: Banana Codex
// ---------------------------------------------------------------------------
pub fn tab_codex(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f4d6}",
        "BANANA CODEX",
        "every creature, place, and secret — one page at a time",
    );

    let total = crate::codex::ENTRIES.len();
    let unlocked = c.codex.unlocked_count();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("\u{1f4d6} {} / {} pages", unlocked, total))
                .strong()
                .size(12.0),
        );
    });
    bar(ui, unlocked as f32 / total as f32, BANANA, 8.0);
    ui.add_space(4.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        for cat in crate::codex::CATEGORIES {
            ui.label(
                RichText::new(*cat)
                    .strong()
                    .size(11.5)
                    .color(BANANA),
            );
            ui.add_space(2.0);
            for (i, e) in crate::codex::ENTRIES.iter().enumerate() {
                if e.category != *cat {
                    continue;
                }
                panel(ui, |ui| {
                    if c.codex.is_unlocked(i) {
                        ui.label(
                            RichText::new(format!("{} {}", e.emoji, e.title))
                                .strong()
                                .size(11.5)
                                .color(CREAM),
                        );
                        ui.label(RichText::new(format!("   {}", e.flavor)).size(10.0).color(DIM));
                    } else {
                        ui.label(
                            RichText::new(format!("\u{1f512} ???"))
                                .strong()
                                .size(11.5)
                                .color(DIM),
                        );
                        ui.label(RichText::new(format!("   hint: {}", e.hint)).size(10.0).color(DIM));
                    }
                });
                ui.add_space(2.0);
            }
            ui.add_space(4.0);
        }
    });
}
