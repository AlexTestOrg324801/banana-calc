// The 4x5 keypad grid, extracted from ui.rs.
use crate::app::{BananaCalc, Key};
use crate::theme::Theme;
use eframe::egui::{self, Stroke, Vec2};

pub fn draw_keypad(ui: &mut egui::Ui, c: &mut BananaCalc, th: &Theme) {
    // Buttons: 4 columns, sized to fill the panel width evenly.
    let key_w = (ui.available_width() - 30.0) / 4.0;
    egui::Grid::new("keys")
        .spacing(Vec2::splat(6.0))
        .show(ui, |ui| {
            let keys: [[(&str, Key); 4]; 5] = [
                [
                    ("C", Key::Clear),
                    ("\u{00b1}", Key::Neg),
                    ("%", Key::Pct),
                    ("\u{00f7}", Key::Div),
                ],
                [
                    ("7", Key::Digit('7')),
                    ("8", Key::Digit('8')),
                    ("9", Key::Digit('9')),
                    ("\u{00d7}", Key::Mul),
                ],
                [
                    ("4", Key::Digit('4')),
                    ("5", Key::Digit('5')),
                    ("6", Key::Digit('6')),
                    ("\u{2212}", Key::Sub),
                ],
                [
                    ("1", Key::Digit('1')),
                    ("2", Key::Digit('2')),
                    ("3", Key::Digit('3')),
                    ("+", Key::Add),
                ],
                [
                    ("0", Key::Digit('0')),
                    (".", Key::Dot),
                    ("\u{232b}", Key::Back),
                    ("=", Key::Eq),
                ],
            ];
            for row in keys {
                for (label, key) in row {
                    let is_op = matches!(
                        key,
                        Key::Add
                            | Key::Sub
                            | Key::Mul
                            | Key::Div
                            | Key::Eq
                            | Key::Clear
                            | Key::Neg
                            | Key::Pct
                            | Key::Back
                    );
                    let is_eq = matches!(key, Key::Eq);
                    let (fill, text) = if is_eq {
                        (th.eq_fill, th.eq_text)
                    } else if is_op {
                        (th.op_fill, th.op_text)
                    } else {
                        (th.key_fill, th.key_text)
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(label)
                            .size(22.0)
                            .strong()
                            .color(text),
                    )
                    .fill(fill)
                    // v19: stronger key outline for contrast.
                    .stroke(Stroke::new(1.5, th.text))
                    .corner_radius(12.0)
                    .min_size(egui::vec2(key_w, 43.0));
                    let resp = ui.add(btn);
                    if matches!(key, Key::Eq) {
                        c.eq_btn_rect = Some(resp.rect);
                    }
                    if resp.clicked() {
                        if c.peel_click_blocked {
                            c.peel_click_blocked = false;
                        } else {
                            c.press(key);
                        }
                    }
                }
                ui.end_row();
            }
        });
}
