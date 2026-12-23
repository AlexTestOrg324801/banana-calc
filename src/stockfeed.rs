// Live stock ticker strip, extracted from ui.rs: header row with freshness,
// weather one-liner, and the 2-column quote grid.
use crate::app::BananaCalc;
use crate::data::location;
use crate::fx::paint_banana;
use eframe::egui::{self, Color32, FontFamily, FontId, Vec2};

pub fn draw_stock_strip(
    ui: &mut egui::Ui,
    c: &BananaCalc,
    t_display_bg: Color32,
    t_banana: Color32,
    t_cream: Color32,
    t_text_dim: Color32,
) {
    let up = Color32::from_rgb(124, 217, 124);
    let down = Color32::from_rgb(255, 122, 92);
    let strip = egui::Frame::new()
        .fill(t_display_bg)
        .inner_margin(egui::Margin::same(8))
        .corner_radius(14.0);
    let fetched_at = c.fetched_at;
    // The strip's frame is sized to its content (the ticker grid), which is
    // narrower than the panel. Painting the freshness label against the
    // *available* rect put it past the frame's right edge, where the rounded
    // corner clipped the last characters. Capture the header row's y here and
    // paint the label after the frame closes, anchored to the frame's real
    // right edge.
    let mut header_y = None;
    let strip_frame = strip.show(ui, |ui| {
        // Header row: title on the left, freshness pinned right.
        let header_resp = ui.horizontal(|ui| {
            let (b_rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            paint_banana(&ui.painter(), b_rect);
            ui.add(
                egui::Label::new(
                    egui::RichText::new("LIVE STOCK FEED")
                        .size(12.0)
                        .color(t_banana)
                        .strong(),
                ),
            );
        });
        header_y = Some(header_resp.response.rect.center().y);
        ui.add_space(5.0);
        if let Some(w) = &c.weather {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("{}: {}", location().city, w.short()))
                        .size(11.0)
                        .color(t_cream),
                ),
            );
            ui.add_space(3.0);
        }
        if c.quotes.is_empty() {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Waiting for bananas... fetching market data")
                        .size(12.0)
                        .color(t_cream),
                ),
            );
        } else {
            // Even 2-column grid: symbol | price | change per row.
            egui::Grid::new("tickers")
                .num_columns(2)
                .spacing(Vec2::new(10.0, 6.0))
                .show(ui, |ui| {
                    for (i, q) in c.quotes.iter().enumerate() {
                        ui.horizontal(|ui| {
                            // No inter-item spacing: cells must fit
                            // the grid column exactly or the strip
                            // overflows its rounded edge.
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let row_h = 18.0;
                            let (r_sym, _) = ui.allocate_exact_size(
                                egui::vec2(38.0, row_h),
                                egui::Sense::hover(),
                            );
                            ui.painter().text(
                                r_sym.left_center() + egui::vec2(1.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                &q.symbol,
                                FontId {
                                    size: 12.0,
                                    family: FontFamily::Monospace,
                                },
                                t_banana,
                            );
                            let (r_px, _) = ui.allocate_exact_size(
                                egui::vec2(64.0, row_h),
                                egui::Sense::hover(),
                            );
                            ui.painter().text(
                                egui::pos2(r_px.max.x - 1.0, r_px.center().y),
                                egui::Align2::RIGHT_CENTER,
                                format!("{:.2}", q.price),
                                FontId {
                                    size: 13.0,
                                    family: FontFamily::Monospace,
                                },
                                t_cream,
                            );
                            let is_up = q.change_pct >= 0.0;
                            let arrow = if is_up { "\u{25b2}" } else { "\u{25bc}" };
                            let (r_ch, _) = ui.allocate_exact_size(
                                egui::vec2(46.0, row_h),
                                egui::Sense::hover(),
                            );
                            ui.painter().text(
                                r_ch.left_center() + egui::vec2(5.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                format!("{}{:.1}%", arrow, q.change_pct.abs()),
                                FontId {
                                    size: 11.0,
                                    family: FontFamily::Monospace,
                                },
                                if is_up { up } else { down },
                            );
                        });
                        if (i + 1) % 2 == 0 {
                            ui.end_row();
                        }
                    }
                });
        }
    });
    if let (Some(t), Some(y)) = (fetched_at, header_y) {
        ui.painter().text(
            egui::pos2(strip_frame.response.rect.right() - 14.0, y),
            egui::Align2::RIGHT_CENTER,
            format!("updated {}s ago", t.elapsed().as_secs()),
            FontId {
                size: 10.0,
                family: FontFamily::Monospace,
            },
            t_text_dim,
        );
    }
}
