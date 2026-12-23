// v14 hub tabs: The Banana Museum, Peely's Daily Life, and the Banana News
// Network. Kept out of v10hub.rs (which is already large) — the v10 hub
// dispatch calls into these. Pure display; all state lives in museum.rs /
// peelylife.rs / bourse2.rs and is stepped by v14fx.rs.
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
        ui.label(RichText::new(format!("{} {}", icon, title)).strong().color(BANANA).size(14.0));
    });
    ui.label(RichText::new(sub).size(10.5).color(DIM));
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

// ---------------------------------------------------------------------------
// Tab: The Banana Museum
// ---------------------------------------------------------------------------
pub fn tab_museum(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let exhibits = crate::v14fx::museum_exhibits(c);
    let total = exhibits.len();
    let unlocked = exhibits.iter().filter(|e| e.unlocked).count();

    header(
        ui,
        "\u{1f3db}\u{fe0f}",
        "BANANA MUSEUM",
        "every triumph, on a pedestal — click one to read its plaque",
    );

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("\u{1f5bc}\u{fe0f} {} / {} exhibits", unlocked, total))
                .strong()
                .size(12.0),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let cur = c.museum.curator;
            let btn = egui::Button::new(
                RichText::new(if cur { "\u{1f6d2} CURATING" } else { "\u{1f6d2} CURATOR" })
                    .size(11.0)
                    .strong(),
            )
            .fill(if cur { BANANA } else { Color32::from_rgb(60, 48, 22) })
            .corner_radius(8.0);
            if ui.add(btn).clicked() {
                c.museum.curator = !c.museum.curator;
            }
        });
    });
    ui.add_space(4.0);

    // Pedestal grid inside a scroll area, so the plaque below stays visible.
    let ordered = c.museum.ordered(&exhibits);
    let cell = 68.0f32;
    let cols = 4usize;
    let rows = (ordered.len() + cols - 1) / cols;
    let grid_h = rows as f32 * (cell + 6.0);
    egui::ScrollArea::vertical()
        .max_height(238.0)
        .show(ui, |ui| {
            let (top, _id) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), grid_h), egui::Sense::hover());
            // Phase 1: allocate clickable cells (mutable ui borrow) and note clicks.
            let mut cells: Vec<(egui::Rect, usize)> = Vec::new();
            for i in 0..ordered.len() {
                let col = i % cols;
                let row = i / cols;
                let x = top.min.x + col as f32 * (cell + 6.0);
                let y = top.min.y + row as f32 * (cell + 6.0);
                let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(cell, cell));
                let resp = ui.allocate_rect(rect, egui::Sense::click());
                if resp.clicked() {
                    c.museum.selected = i;
                }
                cells.push((rect, i));
            }
            // Phase 2: paint the pedestals (painter borrow scoped away from ui).
            {
                let painter = ui.painter();
                for (rect, i) in &cells {
                    let ex = ordered[*i];
                    let selected = c.museum.selected == *i;
                    let bg = if selected { BANANA } else if ex.unlocked { PANEL } else { Color32::from_rgb(30, 26, 16) };
                    painter.rect_filled(*rect, 8.0, bg);
                    if selected {
                        painter.rect(
                            *rect,
                            8.0,
                            Color32::TRANSPARENT,
                            egui::Stroke::new(2.0, CREAM),
                            egui::StrokeKind::Middle,
                        );
                    }
                    let glyph = if ex.unlocked { ex.icon } else { "\u{2753}" };
                    painter.text(
                        rect.center() - egui::vec2(0.0, 8.0),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        egui::FontId::proportional(22.0),
                        if ex.unlocked { CREAM } else { DIM },
                    );
                    let label = if ex.unlocked { short_title(ex.title) } else { "?".into() };
                    painter.text(
                        rect.center() + egui::vec2(0.0, 16.0),
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(9.0),
                        if ex.unlocked { CREAM } else { DIM },
                    );
                }
            }
        });
    ui.add_space(6.0);

    // Curator reorder controls (act on the selected pedestal).
    if c.museum.curator {
        ui.horizontal(|ui| {
            ui.label(RichText::new("curator mode — reorder the halls:").size(10.5).color(DIM));
        });
        ui.horizontal(|ui| {
            let left = egui::Button::new(RichText::new("\u{2b05}\u{fe0f} LEFT").size(11.0));
            if ui.add(left).clicked() && c.museum.selected > 0 {
                let s = c.museum.selected;
                c.museum.swap(&exhibits, s, s - 1);
                c.museum.selected = s - 1;
            }
            let right = egui::Button::new(RichText::new("RIGHT \u{27a1}\u{fe0f}").size(11.0));
            if ui.add(right).clicked() && c.museum.selected + 1 < ordered.len() {
                let s = c.museum.selected;
                c.museum.swap(&exhibits, s, s + 1);
                c.museum.selected = s + 1;
            }
        });
        ui.add_space(4.0);
    }

    // Plaque for the selected exhibit.
    if let Some(ex) = ordered.get(c.museum.selected) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if ex.unlocked { format!("{} {}", ex.icon, ex.title) } else { "\u{2753} ???".into() })
                        .strong()
                        .size(13.0)
                        .color(if ex.unlocked { BANANA } else { DIM }),
                );
            });
            if ex.unlocked {
                ui.label(RichText::new(ex.desc).size(11.0).color(CREAM));
                ui.label(
                    RichText::new(format!("\u{1f3c5} {}", ex.value)).size(11.0).strong().color(GOOD),
                );
            } else {
                ui.label(RichText::new(ex.hint).size(11.0).color(DIM));
                ui.label(RichText::new("locked — keep playing to reveal").size(10.0).color(BAD));
            }
        });
    }
}

/// Trim a long achievement title to fit a pedestal cell.
fn short_title(t: &str) -> String {
    let n = t.chars().count();
    if n <= 9 {
        t.to_string()
    } else {
        let head: String = t.chars().take(8).collect();
        format!("{}.", head)
    }
}

// ---------------------------------------------------------------------------
// Tab: Peely's Daily Life
// ---------------------------------------------------------------------------
pub fn tab_peelylife(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f319}",
        "PEELY'S DAILY LIFE",
        "he sleeps, he dreams, he expects to be fed and booped",
    );

    let hour = crate::app::local_hour();
    let awake = crate::peelylife::is_awake(hour);
    ui.horizontal(|ui| {
        let (icon, state, col) = if awake {
            ("\u{1f31e}", "awake and causing trouble", GOOD)
        } else {
            ("\u{1f31c}", "asleep — do not disturb", DIM)
        };
        ui.label(RichText::new(format!("{} Peely is {} ({:02}:00)", icon, state, hour)).size(12.0).color(col));
    });
    ui.add_space(6.0);

    // Care streak.
    let care = &c.peely_life.care;
    ui.group(|ui| {
        ui.label(RichText::new("\u{1f91d} daily care").strong().size(12.0).color(BANANA));
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("streak: x{}", care.streak)).strong().size(12.0),
            );
            ui.label(RichText::new(format!("best: x{}", care.best)).size(11.0).color(DIM));
        });
        ui.horizontal(|ui| {
            let fed = if care.fed_today { "\u{2705}" } else { "\u{2b1c}" };
            let booped = if care.booped_today { "\u{2705}" } else { "\u{2b1c}" };
            ui.label(RichText::new(format!("{} fed today", fed)).size(11.0));
            ui.label(RichText::new(format!("{} booped today", booped)).size(11.0));
        });
        ui.label(
            RichText::new(format!(
                "feed + boop in one day = +{} coins (grows with the streak)",
                crate::peelylife::care_bonus(care.streak + 1)
            ))
            .size(10.0)
            .color(DIM),
        );
    });
    ui.add_space(6.0);

    // Dream journal.
    ui.label(RichText::new("\u{1f4ad} dream journal").strong().size(12.0).color(BANANA));
    ui.add_space(2.0);
    if c.peely_life.journal.dreams.is_empty() {
        ui.label(RichText::new("no dreams logged yet — check back when Peely naps").size(10.5).color(DIM));
    } else {
        for d in c.peely_life.journal.dreams.iter().rev() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("day {}", d.day)).size(9.5).color(DIM));
            });
            ui.add(egui::Label::new(RichText::new(format!("\u{1f4a4} {}", d.text)).size(11.0).color(CREAM)).wrap());
            ui.add_space(2.0);
        }
    }
}

// ---------------------------------------------------------------------------
// Tab: Banana News Network (Bourse 2.0)
// ---------------------------------------------------------------------------
pub fn tab_news(ui: &mut egui::Ui, c: &mut BananaCalc) {
    header(
        ui,
        "\u{1f4f0}",
        "BANANA NEWS NETWORK",
        "the market has a news desk now — and it lies for a living",
    );

    // Portfolio value + sparkline.
    let pv = c.bourse.portfolio_value();
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("\u{1f4bc} portfolio: {} coins", pv)).strong().size(12.0));
    });
    let pts: Vec<f64> = c.bourse2.portfolio.points.iter().map(|v| *v as f64).collect();
    if pts.len() >= 2 {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
        draw_portfolio_spark(ui.painter(), rect, &pts);
    } else {
        ui.label(RichText::new("collecting portfolio history...").size(10.0).color(DIM));
    }
    ui.add_space(6.0);

    // The insider ape tip.
    ui.group(|ui| {
        ui.label(RichText::new("\u{1f98d} insider ape tip").strong().size(12.0).color(BANANA));
        match &c.bourse2.tip {
            Some(tip) => {
                let sym = crate::bourse::ASSETS[tip.asset].sym;
                let arrow = if tip.direction > 0 { "\u{1f680} TO THE MOON" } else { "\u{1f480} SHE'S COOKED" };
                ui.label(RichText::new(format!("{} — {}", sym, arrow)).size(12.0).strong());
                match tip.resolved {
                    Some(true) => {
                        ui.label(RichText::new("\u{2705} the ape called it").size(11.0).color(GOOD));
                    }
                    Some(false) => {
                        ui.label(RichText::new("\u{274c} the ape is a fraud").size(11.0).color(BAD));
                    }
                    None => {
                        ui.label(RichText::new("\u{23f3} pending — resolves tomorrow").size(11.0).color(DIM));
                    }
                }
                let acc = c.bourse2.accuracy();
                ui.label(
                    RichText::new(format!(
                        "ape lifetime accuracy: {:.0}% ({} hits / {} misses)",
                        acc * 100.0,
                        c.bourse2.ape_hits,
                        c.bourse2.ape_misses
                    ))
                    .size(10.0)
                    .color(DIM),
                );
            }
            None => {
                ui.label(RichText::new("no tip posted yet").size(11.0).color(DIM));
            }
        }
    });
    ui.add_space(6.0);

    // News ticker.
    ui.label(RichText::new("\u{1f4fa} latest headlines").strong().size(12.0).color(BANANA));
    ui.add_space(2.0);
    if c.bourse2.ticker.items.is_empty() {
        ui.label(RichText::new("the newsroom is quiet... for now").size(10.5).color(DIM));
    } else {
        for item in c.bourse2.ticker.items.iter().rev() {
            let arrow = if item.direction > 0 { "\u{1f4c8}" } else { "\u{1f4c9}" };
            let col = if item.direction > 0 { GOOD } else { BAD };
            ui.add(
                egui::Label::new(RichText::new(format!("{} {}", arrow, item.headline)).size(11.0).color(col)).wrap(),
            );
            ui.add_space(2.0);
        }
    }
}

/// Simple line sparkline for portfolio history (i64 points as f64).
fn draw_portfolio_spark(painter: &egui::Painter, rect: egui::Rect, pts: &[f64]) {
    if pts.len() < 2 {
        return;
    }
    let min = pts.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = pts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(1.0);
    let n = pts.len();
    let mut prev: Option<egui::Pos2> = None;
    for (i, v) in pts.iter().enumerate() {
        let x = rect.min.x + (i as f32 / (n - 1) as f32) * rect.width();
        let y = rect.max.y - ((v - min) / span) as f32 * rect.height();
        let p = egui::pos2(x, y);
        if let Some(pp) = prev {
            painter.line_segment([pp, p], egui::Stroke::new(1.5, BANANA));
        }
        prev = Some(p);
    }
}
