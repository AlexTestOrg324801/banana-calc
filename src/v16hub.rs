// v16 hub tabs: Banana Quest Board, Banana Laboratory, and the Banana Space
// Program. Kept out of v10hub.rs (already large) — the v10 hub dispatch calls
// into these. Wallet banking happens here; the feature modules stay pure.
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

/// A simple filled bar (progress) without leaning on widget quirks.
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

// ---------------------------------------------------------------------------
// Tab: Banana Quest Board
// ---------------------------------------------------------------------------
pub fn tab_quests(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f5fa}\u{fe0f}",
        "QUEST BOARD",
        "three locals, three chains, one very important banana",
    );

    let facts = crate::v16fx::build_quest_facts(c);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "\u{1f3c5} {} quests turned in  \u{2022}  {} coins earned  \u{2022}  {} chains complete",
                c.quests.claimed,
                c.quests.quest_coins,
                c.quests.chains_done()
            ))
            .size(10.5)
            .color(DIM),
        );
    });
    ui.add_space(4.0);

    for giver in crate::quests::Giver::ALL {
        let done = c.quests.stage[giver as usize] >= crate::quests::CHAIN_LEN as u32;
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", giver.emoji(), giver.name()))
                        .strong()
                        .size(12.0)
                        .color(BANANA),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let stage = c.quests.stage[giver as usize];
                    let txt = if done {
                        "\u{2705} CHAIN COMPLETE".to_string()
                    } else {
                        format!("\u{1f4dc} {}/{}", stage, crate::quests::CHAIN_LEN)
                    };
                    ui.label(
                        RichText::new(txt)
                            .size(10.5)
                            .strong()
                            .color(if done { GOOD } else { DIM }),
                    );
                });
            });

            if done {
                ui.label(
                    RichText::new(format!(
                        "{} — \"You've done enough. The town believes in you.\"",
                        giver.blurb()
                    ))
                    .size(10.0)
                    .color(DIM),
                );
                return;
            }

            let Some(q) = c.quests.offered(giver).map(|q| *q) else {
                return;
            };
            ui.label(RichText::new(q.title).strong().size(11.5).color(CREAM));
            ui.label(RichText::new(q.flavor).size(10.0).color(DIM));
            ui.label(
                RichText::new(format!(
                    "goal: {} {}  \u{2022}  reward: {} coins + {} xp",
                    q.goal.label(),
                    q.goal.target(),
                    q.reward_coins,
                    q.reward_xp
                ))
                .size(10.0)
                .color(DIM),
            );

            let accepted = c.quests.accepted[giver as usize];
            if accepted {
                if let Some((cur, tgt)) = c.quests.progress(giver, &facts) {
                    bar(ui, cur as f32 / tgt.max(1) as f32, BANANA, 7.0);
                    ui.label(
                        RichText::new(format!("{}/{}", cur, tgt))
                            .size(9.5)
                            .color(DIM),
                    );
                }
                let complete = c.quests.is_complete(giver, &facts);
                let btn = egui::Button::new(
                    RichText::new(if complete {
                        "\u{1f389} TURN IN"
                    } else {
                        "\u{23f3} in progress…"
                    })
                    .size(11.5)
                    .strong()
                    .color(if complete { Color32::BLACK } else { DIM }),
                )
                .fill(if complete { BANANA } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
                if ui.add_enabled(complete, btn).clicked() {
                    if let Some((coins, xp)) = c.quests.turn_in(giver, &facts) {
                        c.wallet.earn(coins);
                        c.evolution.award_xp(xp as u64);
                        c.coin_msg = Some(format!(
                            "{} quest complete! +{} coins, +{} xp",
                            giver.name(),
                            coins,
                            xp
                        ));
                    }
                }
            } else {
                let btn = egui::Button::new(
                    RichText::new("\u{1f4dd} ACCEPT QUEST")
                        .size(11.5)
                        .strong()
                        .color(Color32::BLACK),
                )
                .fill(BANANA)
                .corner_radius(8.0);
                if ui.add(btn).clicked() {
                    c.quests.accept(giver);
                }
            }
        });
        ui.add_space(4.0);
    }
}

// ---------------------------------------------------------------------------
// Tab: Banana Laboratory
// ---------------------------------------------------------------------------
pub fn tab_lab(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f9ea}",
        "BANANA LABORATORY",
        "mix reagents into hybrid bananas — each one is a permanent perk",
    );

    // Reagent inventory.
    panel(ui, |ui| {
        ui.label(
            RichText::new("\u{1f9ea} reagent shelf")
                .strong()
                .size(11.5)
                .color(BANANA),
        );
        ui.horizontal_wrapped(|ui| {
            for r in crate::lab::Reagent::ALL {
                let n = c.lab.reagents[r.index()];
                let col = if n > 0 { CREAM } else { DIM };
                ui.label(
                    RichText::new(format!("{}{} ×{}", r.emoji(), "", n))
                        .size(10.5)
                        .color(col),
                );
            }
        });
        ui.label(
            RichText::new("reagents trickle in from harvesting, fishing, delving, spinning, churning, and calculating")
                .size(9.0)
                .color(DIM),
        );
    });
    ui.add_space(4.0);

    // Perk summary.
    let perks = [
        ("⛏️", c.lab.cave_loot_bonus(), "cave loot"),
        ("🎰", c.lab.casino_bonus(), "casino"),
        ("🏝️", c.lab.tycoon_bonus(), "tycoon"),
        ("🎣", c.lab.fish_bonus(), "fishing"),
        ("🧮", c.lab.calc_bonus(), "calcs"),
        ("🛍️", c.lab.shop_discount(), "shop"),
    ];
    let any = perks.iter().any(|(_, v, _)| *v > 0);
    if any {
        ui.label(
            RichText::new(format!(
                "active perks: {}",
                perks
                    .iter()
                    .filter(|(_, v, _)| *v > 0)
                    .map(|(e, v, l)| format!("{} +{}% {}", e, v, l))
                    .collect::<Vec<_>>()
                    .join("  ")
            ))
            .size(10.0)
            .color(GOOD),
        );
        ui.add_space(2.0);
    }

    // Hybrid discovery grid.
    ui.label(
        RichText::new(format!(
            "\u{1f34c} hybrids discovered: {} / {}",
            c.lab.discovered_count(),
            crate::lab::HYBRIDS.len()
        ))
        .strong()
        .size(11.5),
    );
    ui.add_space(2.0);

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (i, h) in crate::lab::HYBRIDS.iter().enumerate() {
            let found = c.lab.discovered.contains(&i);
            panel(ui, |ui| {
                ui.horizontal(|ui| {
                    if found {
                        ui.label(RichText::new(h.emoji).size(16.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(h.name)
                                    .strong()
                                    .size(11.5)
                                    .color(CREAM),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} +{}% {}",
                                    h.a.emoji().to_string() + h.b.emoji(),
                                    h.perk.percent(),
                                    h.perk.label()
                                ))
                                .size(9.5)
                                .color(GOOD),
                            );
                        });
                    } else {
                        ui.label(RichText::new("\u{1f512}").size(16.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("???")
                                    .strong()
                                    .size(11.5)
                                    .color(DIM),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "needs {} + {}",
                                    h.a.emoji(),
                                    h.b.emoji()
                                ))
                                .size(9.5)
                                .color(DIM),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let can = c.lab.can_mix(h.a, h.b);
                            let btn = egui::Button::new(
                                RichText::new("\u{1f9ea} MIX").size(10.5).strong(),
                            )
                            .fill(if can { BANANA } else { Color32::from_rgb(60, 48, 22) })
                            .corner_radius(8.0);
                            if ui.add_enabled(can, btn).clicked() {
                                if let Some(idx) = c.lab.mix(h.a, h.b) {
                                    let h2 = &crate::lab::HYBRIDS[idx];
                                    c.coin_msg = Some(format!(
                                        "\u{1f9ea} discovered {} — {}! (+{}% {})",
                                        h2.emoji, h2.name, h2.perk.percent(), h2.perk.label()
                                    ));
                                }
                            }
                        });
                    }
                });
            });
            ui.add_space(2.0);
        }
    });
}

// ---------------------------------------------------------------------------
// Tab: Banana Space Program
// ---------------------------------------------------------------------------
pub fn tab_space(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f680}",
        "SPACE PROGRAM",
        "the hold-R rocket was a prototype. This is the real thing.",
    );

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "\u{1f7e1} {} golden peels  \u{2022}  \u{1f3e0} {} coins/sec from colonies  \u{2022}  {} launches",
                c.space.golden_peels,
                c.space.colony_income(),
                c.space.launches
            ))
            .size(10.5)
            .color(DIM),
        );
    });
    ui.add_space(4.0);

    for (i, d) in crate::space::DESTS.iter().enumerate() {
        let built = c.space.built[i];
        let est = c.space.established[i];
        let locked = i > 0 && !c.space.established[i - 1];

        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", d.emoji, d.name))
                        .strong()
                        .size(12.0)
                        .color(if est { BANANA } else { CREAM }),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let status = if est {
                        RichText::new("\u{2705} COLONY")
                            .strong()
                            .size(10.5)
                            .color(GOOD)
                    } else if locked {
                        RichText::new("\u{1f512} LOCKED")
                            .strong()
                            .size(10.5)
                            .color(DIM)
                    } else if built {
                        RichText::new("\u{1f6df}")
                            .strong()
                            .size(10.5)
                            .color(CREAM)
                    } else {
                        RichText::new(format!("\u{1f4b0} {}", d.build_cost))
                            .strong()
                            .size(10.5)
                            .color(DIM)
                    };
                    ui.label(status);
                });
            });

            if est {
                ui.label(
                    RichText::new(format!(
                        "colony established — paying {} coins/sec  \u{2022}  +{} \u{1f7e1}",
                        d.colony_income, d.peel_reward
                    ))
                    .size(10.0)
                    .color(GOOD),
                );
                return;
            }
            if locked {
                ui.label(
                    RichText::new(format!(
                        "establish {} {} first",
                        crate::space::DESTS[i - 1].emoji,
                        crate::space::DESTS[i - 1].name
                    ))
                    .size(10.0)
                    .color(DIM),
                );
                return;
            }

            if !built {
                ui.label(
                    RichText::new(format!(
                        "{} missions  \u{2022}  {} coins/launch  \u{2022}  colony pays {} coins/sec",
                        d.missions, d.launch_cost, d.colony_income
                    ))
                    .size(10.0)
                    .color(DIM),
                );
                let can = c.space.can_build(i, c.wallet.coins);
                let btn = egui::Button::new(
                    RichText::new(format!("\u{1f527} BUILD ROCKET ({} coins)", d.build_cost))
                        .size(11.5)
                        .strong()
                        .color(if can { Color32::BLACK } else { DIM }),
                )
                .fill(if can { BANANA } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
                if ui.add_enabled(can, btn).clicked() {
                    if c.wallet.spend(d.build_cost) {
                        c.space.build(i);
                        c.coin_msg = Some(format!(
                            "{} rocket built! Time to launch.",
                            d.emoji
                        ));
                    }
                }
            } else {
                let (cur, req) = c.space.mission_progress(i);
                bar(ui, cur as f32 / req.max(1) as f32, BANANA, 7.0);
                ui.label(
                    RichText::new(format!("mission {}/{}", cur, req))
                        .size(9.5)
                        .color(DIM),
                );
                let can = c.space.can_launch(i, c.wallet.coins);
                let btn = egui::Button::new(
                    RichText::new(format!("\u{1f680} LAUNCH ({} coins)", d.launch_cost))
                        .size(11.5)
                        .strong()
                        .color(if can { Color32::BLACK } else { DIM }),
                )
                .fill(if can { BANANA } else { Color32::from_rgb(60, 48, 22) })
                .corner_radius(8.0);
                if ui.add_enabled(can, btn).clicked() {
                    if c.wallet.spend(d.launch_cost) {
                        let mut rng = crate::space::Rng::new(
                            std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .map(|x| x.as_nanos() as u64)
                                .unwrap_or(1)
                                | 1,
                        );
                        match c.space.launch(i, &mut rng) {
                            crate::space::LaunchOutcome::Fizzled => {
                                c.coin_msg =
                                    Some("\u{1f4a5} the rocket fizzled on the pad…".into());
                            }
                            crate::space::LaunchOutcome::Progressed => {
                                c.coin_msg = Some(format!(
                                    "{} launch successful! Mission {}/{}.",
                                    d.emoji,
                                    cur + 1,
                                    req
                                ));
                            }
                            crate::space::LaunchOutcome::Established => {
                                c.coin_msg = Some(format!(
                                    "{} colony ESTABLISHED! +{} coins/sec and +{} golden peels!",
                                    d.emoji, d.colony_income, d.peel_reward
                                ));
                            }
                        }
                    }
                }
            }
        });
        ui.add_space(4.0);
    }

    if c.space.complete() {
        ui.label(
            RichText::new("\u{1f30c} CAMPAIGN COMPLETE — the banana-verse is yours. \u{1f30c}")
                .strong()
                .size(12.0)
                .color(BANANA),
        );
    }
}
