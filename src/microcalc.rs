// v7: Calc-in-Calc — a tiny draggable calculator INSIDE the main window.
// Solve its 3-digit secret puzzle without touching the big one and a hidden
// achievement lands. A calculator-ception reward.
use eframe::egui::{self, Color32};

/// A tiny standalone calculator with a running puzzle.
pub struct MicroCalc {
    pub open: bool,
    pub display: String,
    /// Puzzle operands (both 2-digit, sum guaranteed 3-digit).
    pub a: u32,
    pub b: u32,
    pub solved: bool,
    /// Wrong-answer shake timer.
    pub shake: f32,
    /// Win celebration countdown; a new puzzle rolls when it hits 0.
    pub win_t: f32,
    pub solved_count: u32,
    pub seed: u32,
}

impl Default for MicroCalc {
    fn default() -> Self {
        let mut m = Self {
            open: false,
            display: String::new(),
            a: 0,
            b: 0,
            solved: false,
            shake: 0.0,
            win_t: 0.0,
            solved_count: 0,
            seed: 0x91ca1cu32,
        };
        m.new_puzzle();
        m
    }
}

impl MicroCalc {
    /// Roll a fresh puzzle: two 2-digit numbers whose sum is 3-digit.
    pub fn new_puzzle(&mut self) {
        let mut s = self.seed;
        // a, b in 30..=89 with a + b in 60..=178. Only accept pairs that
        // actually sum to 3 digits (>= 100); otherwise reroll from a
        // different seed. Deterministic and test-friendly.
        let (mut a, mut b) = (30u32, 30u32);
        for _ in 0..64 {
            s = crate::ninja::next_u32(&mut s);
            a = 30 + s % 60;
            s = crate::ninja::next_u32(&mut s);
            b = 30 + s % 60;
            if a + b >= 100 {
                break;
            }
        }
        if a + b < 100 {
            // Pathological seed: force a valid pair.
            a = 89;
            b = 89;
        }
        self.a = a;
        self.b = b;
        self.display.clear();
        self.solved = false;
        self.seed = s;
    }

    /// Feed a keypress: '0'..='9', '=' or 'C'.
    pub fn press(&mut self, c: char) {
        match c {
            '0'..='9' => {
                if self.display.len() < 4 {
                    self.display.push(c);
                }
            }
            'C' => self.display.clear(),
            '=' => {
                if let Ok(v) = self.display.parse::<u32>() {
                    if v == self.a + self.b {
                        self.solved = true;
                        self.win_t = 1.4;
                        self.solved_count += 1;
                    } else {
                        self.shake = 0.5;
                        self.display.clear();
                    }
                }
            }
            _ => {}
        }
    }

    pub fn step(&mut self, dt: f32) {
        if self.shake > 0.0 {
            self.shake = (self.shake - dt).max(0.0);
        }
        if self.win_t > 0.0 {
            self.win_t -= dt;
            if self.win_t <= 0.0 && self.solved {
                self.new_puzzle();
            }
        }
    }

    /// The puzzle prompt shown above the mini display.
    pub fn prompt(&self) -> String {
        format!("{} + {} = ?", self.a, self.b)
    }

    /// Draw the mini window's contents. Returns true if the player solved
    /// it this call (the app layer then awards the achievement).
    pub fn draw(&mut self, ui: &mut egui::Ui) -> bool {
        let mut solved_now = false;
        let wobble = (self.shake * 30.0).sin() * self.shake * 8.0;
        ui.push_id("microcalc", |ui| {
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(self.prompt())
                    .size(13.0)
                    .monospace()
                    .color(Color32::from_rgb(255, 224, 130)),
            );
            let disp = egui::Rect::from_min_size(
                ui.cursor().min + egui::vec2(wobble, 0.0),
                egui::vec2(ui.available_width(), 26.0),
            );
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
            ui.painter().rect_filled(disp, 6.0, Color32::from_rgb(20, 24, 18));
            ui.painter().text(
                egui::pos2(disp.max.x - 8.0, disp.center().y),
                egui::Align2::RIGHT_CENTER,
                if self.display.is_empty() { "_".into() } else { self.display.clone() },
                egui::FontId::monospace(16.0),
                Color32::from_rgb(140, 255, 150),
            );
            ui.add_space(4.0);
            // 3x4 mini keypad.
            let keys = [
                ['7', '8', '9'],
                ['4', '5', '6'],
                ['1', '2', '3'],
                ['C', '0', '='],
            ];
            egui::Grid::new("micro_keys")
                .spacing(egui::vec2(4.0, 4.0))
                .show(ui, |ui| {
                    for row in keys {
                        for k in row {
                            let btn = egui::Button::new(
                                egui::RichText::new(k).size(13.0).monospace(),
                            )
                            .min_size(egui::vec2(34.0, 26.0));
                            if ui.add(btn).clicked() {
                                self.press(k);
                                if k == '=' && self.solved {
                                    solved_now = true;
                                }
                            }
                        }
                        ui.end_row();
                    }
                });
            if self.solved {
                ui.label(
                    egui::RichText::new("\u{1f389} solved! new puzzle incoming...")
                        .size(11.0)
                        .color(Color32::from_rgb(140, 255, 150)),
                );
            }
        });
        solved_now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzle_sum_is_three_digits() {
        let mut m = MicroCalc::default();
        for _ in 0..200 {
            assert!(m.a + m.b >= 100 && m.a + m.b <= 999, "sum {} out of range", m.a + m.b);
            assert!(m.a >= 10 && m.a <= 99 && m.b >= 10 && m.b <= 99);
            m.new_puzzle();
        }
    }

    #[test]
    fn digits_cap_at_four() {
        let mut m = MicroCalc::default();
        for c in "12345678".chars() {
            m.press(c);
        }
        assert_eq!(m.display, "1234");
    }

    #[test]
    fn correct_answer_solves() {
        let mut m = MicroCalc::default();
        let sum = (m.a + m.b).to_string();
        for c in sum.chars() {
            m.press(c);
        }
        m.press('=');
        assert!(m.solved);
        assert_eq!(m.solved_count, 1);
    }

    #[test]
    fn wrong_answer_shakes_and_clears() {
        let mut m = MicroCalc::default();
        m.press('1');
        m.press('=');
        assert!(!m.solved);
        assert!(m.shake > 0.0);
        assert!(m.display.is_empty());
    }

    #[test]
    fn clear_wipes() {
        let mut m = MicroCalc::default();
        m.press('9');
        m.press('C');
        assert!(m.display.is_empty());
    }

    #[test]
    fn prompt_shows_operands() {
        let m = MicroCalc::default();
        assert_eq!(m.prompt(), format!("{} + {} = ?", m.a, m.b));
    }
}
