// v17: the scientific keypad — a 5x8 grid shown when scientific mode is on.
// Adds parentheses, constants, trig/log/sqrt functions, powers, factorial,
// ANS, the memory keys, and the DEG/RAD toggle around the standard digits.
use crate::app::{BananaCalc, Key};
use crate::theme::Theme;
use eframe::egui::{self, Stroke, Vec2};

pub fn draw_sci_keypad(ui: &mut egui::Ui, c: &mut BananaCalc, th: &Theme) {
    let key_w = (ui.available_width() - 24.0) / 5.0;
    egui::Grid::new("sci_keys")
        .spacing(Vec2::splat(4.0))
        .show(ui, |ui| {
            let rows: [[(&str, Key, Kind); 5]; 8] = [
                [
                    ("MC", Key::MemClear, Kind::Fn),
                    ("MR", Key::MemRecall, Kind::Fn),
                    ("M+", Key::MemAdd, Kind::Fn),
                    ("M\u{2212}", Key::MemSub, Kind::Fn),
                    ("\u{232b}", Key::Back, Kind::Op),
                ],
                [
                    ("(", Key::LParen, Kind::Fn),
                    (")", Key::RParen, Kind::Fn),
                    ("\u{03c0}", Key::Pi, Kind::Fn),
                    ("e", Key::Euler, Kind::Fn),
                    ("ANS", Key::Ans, Kind::Fn),
                ],
                [
                    ("sin", Key::Sin, Kind::Fn),
                    ("cos", Key::Cos, Kind::Fn),
                    ("tan", Key::Tan, Kind::Fn),
                    ("\u{221a}", Key::Sqrt, Kind::Fn),
                    ("x\u{00b2}", Key::Sq, Kind::Fn),
                ],
                [
                    ("ln", Key::Ln, Kind::Fn),
                    ("log", Key::Log, Kind::Fn),
                    ("x\u{02b8}", Key::Pow, Kind::Fn),
                    ("n!", Key::Fact, Kind::Fn),
                    ("%", Key::Pct, Kind::Op),
                ],
                [
                    ("7", Key::Digit('7'), Kind::Num),
                    ("8", Key::Digit('8'), Kind::Num),
                    ("9", Key::Digit('9'), Kind::Num),
                    ("\u{00f7}", Key::Div, Kind::Op),
                    ("C", Key::Clear, Kind::Op),
                ],
                [
                    ("4", Key::Digit('4'), Kind::Num),
                    ("5", Key::Digit('5'), Kind::Num),
                    ("6", Key::Digit('6'), Kind::Num),
                    ("\u{00d7}", Key::Mul, Kind::Op),
                    ("\u{00b1}", Key::Neg, Kind::Op),
                ],
                [
                    ("1", Key::Digit('1'), Kind::Num),
                    ("2", Key::Digit('2'), Kind::Num),
                    ("3", Key::Digit('3'), Kind::Num),
                    ("\u{2212}", Key::Sub, Kind::Op),
                    ("+", Key::Add, Kind::Op),
                ],
                [
                    ("0", Key::Digit('0'), Kind::Num),
                    (".", Key::Dot, Kind::Num),
                    (
                        if c.deg_mode { "DEG" } else { "RAD" },
                        Key::Deg,
                        Kind::Fn,
                    ),
                    ("=", Key::Eq, Kind::Eq),
                    ("", Key::Digit('0'), Kind::Empty),
                ],
            ];
            for row in rows {
                for (label, key, kind) in row {
                    if matches!(kind, Kind::Empty) {
                        ui.allocate_exact_size(egui::vec2(key_w, 30.0), egui::Sense::hover());
                        continue;
                    }
                    let (fill, text) = match kind {
                        Kind::Eq => (th.eq_fill, th.eq_text),
                        Kind::Op => (th.op_fill, th.op_text),
                        // v19: dark text on the op fill — the old `th.banana`
                        // text was yellow-on-yellow (unreadable) on every
                        // theme whose op fill is light.
                        Kind::Fn => (th.op_fill, th.op_text),
                        Kind::Num => (th.key_fill, th.key_text),
                        Kind::Empty => (th.key_fill, th.key_text),
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(label)
                            .size(15.0)
                            .strong()
                            .color(text),
                    )
                    .fill(fill)
                    // v19: stronger key outline for contrast.
                    .stroke(Stroke::new(1.5, th.text))
                    .corner_radius(9.0)
                    .min_size(egui::vec2(key_w, 30.0));
                    let resp = ui.add(btn);
                    if matches!(key, Key::Eq) {
                        c.eq_btn_rect = Some(resp.rect);
                    }
                    if resp.clicked() {
                        c.press(key);
                    }
                }
                ui.end_row();
            }
        });
}

/// Visual kind of a sci key: drives fill/text colors.
#[derive(PartialEq, Clone, Copy)]
enum Kind {
    Num,
    Op,
    Fn,
    Eq,
    Empty,
}
