// Overlays: theme shop, trophy shelf, and achievement toasts.
use crate::achv::*;
use crate::app::*;
use crate::theme::*;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke};

/// Draw the theme shop + trophy shelf + toasts. Called at the end of the
/// main UI closure so overlays paint on top of everything.
pub fn draw_overlays(
    ctx: &egui::Context,
    c: &mut BananaCalc,
    panel_area: egui::Rect,
    t_text: Color32,
    t_text_dim: Color32,
    t_banana: Color32,
    t_cream: Color32,
) {
                    // v5: Theme shop overlay.
                    if c.show_themes {
                        let mut open = true;
                        egui::Window::new("\u{1f3a8} Theme Shop")
                            .open(&mut open)
                            .resizable(false)
                            .collapsible(false)
                            .default_width(320.0)
                            .default_height(340.0)
                            .default_pos(egui::pos2(20.0, 60.0))
                            .show(&ctx, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new("pick your banana flavor")
                                            .size(13.0)
                                            .strong()
                                            .color(t_text),
                                    ),
                                );
                                ui.add_space(6.0);
                                    // Theme 0: Classic
                                    {
                                        let unlocked = true;
                                        let selected = c.theme_idx == 0;
                                        let label = if unlocked { themes()[0].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 0;
                                            if 0 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: always available");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // Theme 1: Midnight Banana
                                    {
                                        let unlocked = theme_unlocked(1, &c.stats);
                                        let selected = c.theme_idx == 1;
                                        let label = if unlocked { themes()[1].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 1;
                                            if 1 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: do 100 calculations");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // Theme 2: Unripe Green
                                    {
                                        let unlocked = theme_unlocked(2, &c.stats);
                                        let selected = c.theme_idx == 2;
                                        let label = if unlocked { themes()[2].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 2;
                                            if 2 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: use peel mode 5 times");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // Theme 3: Frozen
                                    {
                                        let unlocked = theme_unlocked(3, &c.stats);
                                        let selected = c.theme_idx == 3;
                                        let label = if unlocked { themes()[3].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 3;
                                            if 3 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: hit divide-by-zero 5 times");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // Theme 4: Golden
                                    {
                                        let unlocked = theme_unlocked(4, &c.stats);
                                        let selected = c.theme_idx == 4;
                                        let label = if unlocked { themes()[4].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 4;
                                            if 4 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: get a result of 1,000,000+");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // Theme 5: DISCO 🪩
                                    {
                                        let unlocked = false;
                                        let selected = c.theme_idx == 5;
                                        let label = if unlocked { themes()[5].name } else { "\u{1f512} ???" };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if unlocked && resp.clicked() {
                                            c.theme_idx = 5;
                                            if 5 == 5 {
                                                c.disco_start = std::time::Instant::now();
                                            }
                                            c.maybe_save();
                                        }
                                        if !unlocked {
                                            resp.on_hover_text("unlock: enter the secret konami code");
                                        } else if selected {
                                            resp.on_hover_text("active!");
                                        }
                                    }
                                    // v10: custom themes forged in the Theme Forge.
                                    let saved: Vec<(usize, String, bool)> = c
                                        .custom_themes
                                        .iter()
                                        .enumerate()
                                        .map(|(i, t)| (i, t.name.clone(), c.theme_idx == 6 + i))
                                        .collect();
                                    for (i, name, active) in saved {
                                        let selected = active;
                                        let btn = egui::Button::new(
                                            egui::RichText::new(format!("\u{1f3a8} {}", name))
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(if selected { t_banana } else { t_cream })
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        if ui.add(btn).clicked() {
                                            c.theme_idx = 6 + i;
                                            c.maybe_save();
                                        }
                                    }
                                    // v23: coin-shop themes (buy once, equip forever).
                                    let shop: Vec<(usize, &'static str, i64, bool, bool)> = crate::theme::shop_themes()
                                        .iter()
                                        .enumerate()
                                        .map(|(i, t)| {
                                            (
                                                i,
                                                t.name,
                                                crate::theme::shop_theme_price(i),
                                                c.shop_themes.get(i).copied().unwrap_or(false),
                                                c.theme_idx == crate::theme::SHOP_THEME_BASE + i,
                                            )
                                        })
                                        .collect();
                                    for (i, name, price, owned, selected) in shop {
                                        let affordable = c.wallet.can_afford(price);
                                        let label = if selected {
                                            format!("\u{1fa99} {} (active)", name)
                                        } else if owned {
                                            format!("\u{1fa99} {}", name)
                                        } else if affordable {
                                            format!("\u{1fa99} {} — buy {}", name, price)
                                        } else {
                                            format!("\u{1fa99} {} — {}", name, price)
                                        };
                                        let fill = if selected {
                                            t_banana
                                        } else if owned || affordable {
                                            t_cream
                                        } else {
                                            // Dimmed when unaffordable and unowned.
                                            egui::Color32::from_rgb(120, 116, 104)
                                        };
                                        let btn = egui::Button::new(
                                            egui::RichText::new(label)
                                                .size(13.0)
                                                .strong()
                                                .color(if selected { t_text } else { t_text_dim }),
                                        )
                                        .fill(fill)
                                        .corner_radius(10.0)
                                        .min_size(egui::vec2(280.0, 34.0));
                                        let resp = ui.add(btn);
                                        if resp.clicked() && (owned || affordable) {
                                            c.buy_shop_theme(i);
                                        }
                                        if !owned && !affordable {
                                            resp.on_hover_text(format!(
                                                "need {} more coins",
                                                price - c.wallet.coins
                                            ));
                                        }
                                    }
                            });
                        if !open {
                            c.show_themes = false;
                        }
                    }

                    // Trophy shelf overlay (achievement list).
                    if c.show_trophies {
                        let mut open = true;
                        egui::Window::new("\u{1f3c6} Trophy Shelf")
                            .open(&mut open)
                            .resizable(false)
                            .collapsible(false)
                            .default_width(320.0)
                            .default_height(540.0)
                            .default_pos(egui::pos2(20.0, 40.0))
                            .show(&ctx, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!(
                                            "Unlocked {}/{}",
                                            c.achievements.unlocked_count(),
                                            ACHIEVEMENTS.len()
                                        ))
                                        .size(14.0)
                                        .strong()
                                        .color(t_banana),
                                    ),
                                );
                                ui.add_space(6.0);
                                for (i, a) in ACHIEVEMENTS.iter().enumerate() {
                                    let unlocked = c.achievements.unlocked[i];
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(if unlocked {
                                                "\u{1f3c6}"
                                            } else {
                                                "\u{1f512}"
                                            })
                                            .size(15.0),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(if unlocked {
                                                    a.title
                                                } else {
                                                    "???"
                                                })
                                                .size(12.0)
                                                .strong()
                                                .color(if unlocked {
                                                    t_banana
                                                } else {
                                                    t_text_dim
                                                }),
                                            );
                                            ui.label(
                                                egui::RichText::new(if unlocked {
                                                    a.desc
                                                } else {
                                                    "Keep calculating to unlock..."
                                                })
                                                .size(10.0)
                                                .color(t_text_dim),
                                            );
                                        });
                                    });
                                    ui.add_space(2.0);
                                }
                            });
                        if !open {
                            c.show_trophies = false;
                        }
                    }

                    // Achievement toasts slide in at the top of the panel.
                    let toast_now = std::time::Instant::now();
                    let toast_painter = ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Middle,
                        egui::Id::unique("toasts"),
                    ));
                    for (ti, t) in c.achievements.toasts.iter().enumerate() {
                        let age = toast_now.saturating_duration_since(t.start).as_secs_f32();
                        let alpha = if age < 0.3 {
                            age / 0.3
                        } else if age > TOAST_SECS - 0.5 {
                            ((TOAST_SECS - age) / 0.5).max(0.0)
                        } else {
                            1.0
                        };
                        let slide = (1.0 - (age / 0.3).min(1.0)) * 26.0;
                        let w = 290.0;
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(
                                panel_area.center().x - w / 2.0,
                                panel_area.min.y + 6.0 + slide + ti as f32 * 56.0,
                            ),
                            egui::vec2(w, 50.0),
                        );
                        toast_painter.rect(
                            rect,
                            10.0,
                            Color32::from_rgba_unmultiplied(62, 42, 15, (alpha * 235.0) as u8),
                            Stroke::new(
                                1.5,
                                Color32::from_rgba_unmultiplied(
                                    255,
                                    214,
                                    10,
                                    (alpha * 255.0) as u8,
                                ),
                            ),
                            egui::epaint::StrokeKind::Middle,
                        );
                        toast_painter.text(
                            egui::pos2(rect.center().x, rect.min.y + 15.0),
                            egui::Align2::CENTER_CENTER,
                            format!("{} {}", t.icon, t.title),
                            FontId {
                                size: 13.0,
                                family: FontFamily::Proportional,
                            },
                            Color32::from_rgba_unmultiplied(255, 214, 10, (alpha * 255.0) as u8),
                        );
                        toast_painter.text(
                            egui::pos2(rect.center().x, rect.min.y + 34.0),
                            egui::Align2::CENTER_CENTER,
                            t.desc,
                            FontId {
                                size: 10.5,
                                family: FontFamily::Proportional,
                            },
                            Color32::from_rgba_unmultiplied(255, 248, 220, (alpha * 255.0) as u8),
                        );
                    }

        // v6: Banana Slots overlay — reels + outcome banner.
        {
            let fresh = c
                .slots
                .result
                .as_ref()
                .map(|(_, at)| {
                    std::time::Instant::now().duration_since(*at).as_secs_f32() < 5.0
                })
                .unwrap_or(false);
            if c.slots.spinning || fresh {
                let mut open = true;
                egui::Window::new("\u{1f3b0} Banana Slots")
                    .open(&mut open)
                    .resizable(false)
                    .collapsible(false)
                    .default_width(270.0)
                    .default_height(140.0)
                    .default_pos(egui::pos2(45.0, 170.0))
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            for i in 0..3 {
                                let sym = if c.slots.spinning {
                                    crate::slots::SYMBOLS[c.slots.face(i, c.slots.t)]
                                } else {
                                    crate::slots::SYMBOLS[c.slots.final_reels[i] as usize]
                                };
                                ui.add(egui::Label::new(egui::RichText::new(sym).size(34.0)));
                                ui.add_space(12.0);
                            }
                        });
                        ui.add_space(4.0);
                        if c.slots.spinning {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new("the reels are peeling...").size(13.0),
                                ),
                            );
                        } else if let Some((msg, _)) = &c.slots.result {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(msg).size(13.0).strong().color(t_banana),
                                )
                                .wrap(),
                            );
                        }
                    });
            }
        }
}
