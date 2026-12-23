// Serious Mode: the calculator's dual personality. A 🎩 button switches the
// whole UI to a minimal slate theme — no badges, no ripeness spots, no
// nonsense. Exit by holding the display for EXIT_HOLD_SECS; a progress bar
// fills while you hold, and the banana storm returns when you let go.
use crate::app::BananaCalc;
use crate::fx::Rain;
use crate::theme::Theme;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke};

/// How long the display must be held to exit Serious Mode.
pub const EXIT_HOLD_SECS: f32 = 3.0;

/// The Serious Mode palette: cool slate chrome with a single banana-yellow
/// accent on the equals key. The painter functions stay classic yellow.
pub fn theme() -> Theme {
    Theme {
        name: "Serious",
        panel: Color32::from_rgb(38, 42, 52),
        ripe: Color32::from_rgb(38, 42, 52), // no browning in serious mode
        banana: Color32::from_rgb(255, 214, 10),
        banana_dark: Color32::from_rgb(222, 186, 0),
        text: Color32::from_rgb(226, 230, 238),
        text_dim: Color32::from_rgb(146, 154, 168),
        cream: Color32::from_rgb(240, 242, 246),
        display_bg: Color32::from_rgb(24, 27, 34),
        tip: Color32::from_rgb(92, 100, 114),
        key_fill: Color32::from_rgb(52, 58, 70),
        key_text: Color32::from_rgb(226, 230, 238),
        op_fill: Color32::from_rgb(66, 74, 90),
        op_text: Color32::from_rgb(226, 230, 238),
        eq_fill: Color32::from_rgb(255, 214, 10),
        eq_text: Color32::from_rgb(38, 42, 52),
    }
}

/// Leave Serious Mode: back to the chaos, with a banana storm for the exit.
pub fn exit_serious(c: &mut BananaCalc) {
    c.serious = false;
    c.serious_hold = None;
    c.rain = Some(Rain::burst());
    c.sound.play();
    c.achievements.toasts.push(crate::achv::Toast {
        title: "Not so serious anymore",
        desc: "Serious Mode exited. Back to banana business.",
        icon: "\u{1f34c}",
        start: std::time::Instant::now(),
    });
}

/// Draw the Serious Mode UI inside the CentralPanel: minimal header, display
/// with hold-to-exit, then the standard keypad in slate colors.
pub fn draw_serious_ui(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let th = theme();
    let now = std::time::Instant::now();

    // --- Header: name + serious badge (no banana, no tagline) ---
    // v17: capture the header geometry first so the ƒx toggle can be placed
    // with a deterministic rect (with_layout inside a row would swallow the
    // rest of the panel and push the display/keypad off-screen).
    let header_top = ui.cursor().min.y;
    let content_right = ui.available_rect_before_wrap().max.x;
    ui.horizontal_top(|ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new("Banana Calc")
                    .size(18.0)
                    .color(th.text)
                    .strong(),
            )
            .extend(),
        );
        let badge = egui::Frame::new()
            .fill(th.op_fill)
            .corner_radius(6.0)
            .inner_margin(egui::Margin::symmetric(7, 2));
        badge.show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("serious")
                        .size(11.0)
                        .color(th.banana)
                        .strong(),
                )
                .extend(),
            );
        });
    });
    // v17: scientific toggle, far right of the header row.
    {
        let label = if c.sci { "\u{0192}x \u{25cf}" } else { "\u{0192}x" };
        let btn = egui::Button::new(
            egui::RichText::new(label)
                .size(12.0)
                .strong()
                .color(if c.sci { th.banana } else { th.text_dim }),
        )
        .frame(false);
        let sci_rect = egui::Rect::from_min_size(
            egui::pos2(content_right - 52.0, header_top),
            egui::vec2(52.0, 24.0),
        );
        if ui.put(sci_rect, btn).clicked() {
            c.sci = !c.sci;
            c.expr_buf.clear();
            c.display = "0".into();
            c.fresh = true;
            c.error = false;
            c.maybe_save();
        }
    }
    ui.add_space(10.0);

    // --- Display with hold-to-exit ---
    let desired = egui::vec2(ui.available_width(), 66.0);
    let (disp, disp_resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    c.display_rect = Some(disp);
    ui.painter().rect(
        disp,
        10.0,
        th.display_bg,
        Stroke::new(1.5, th.tip),
        egui::epaint::StrokeKind::Middle,
    );

    let display_text = if c.error || c.sci {
        // v17: scientific mode shows the live expression on the display.
        c.display.clone()
    } else {
        match (c.stored, c.op) {
            (Some(a), Some(op)) if c.fresh => format!("{} {}", crate::app::fmt(a), op.symbol()),
            _ => c.display.clone(),
        }
    };
    let text_color = if c.error {
        Color32::from_rgb(255, 120, 90)
    } else {
        th.cream
    };
    // v17: shrink the font so long expressions stay readable.
    let nchars = display_text.chars().count() as f32;
    let disp_size = if nchars > 24.0 {
        14.0
    } else if nchars > 16.0 {
        20.0
    } else {
        28.0
    };
    ui.painter().text(
        disp.center(),
        egui::Align2::CENTER_CENTER,
        &display_text,
        FontId {
            size: disp_size,
            family: FontFamily::Monospace,
        },
        text_color,
    );

    // Hold detection: primary button down while the pointer is over the
    // display. Progress bar fills over EXIT_HOLD_SECS; reaching it exits.
    let held = ui.input(|i| {
        i.pointer.button_down(egui::PointerButton::Primary)
            && i
                .pointer
                .interact_pos()
                .map(|p| disp.contains(p))
                .unwrap_or(false)
    });
    if held {
        let start = *c.serious_hold.get_or_insert(now);
        let frac = ((now - start).as_secs_f32() / EXIT_HOLD_SECS).clamp(0.0, 1.0);
        let bar_w = (disp.width() - 16.0) * frac;
        let bar = egui::Rect::from_min_size(
            egui::pos2(disp.min.x + 8.0, disp.max.y - 10.0),
            egui::vec2(bar_w, 4.0),
        );
        ui.painter().rect_filled(bar, 2.0, th.banana);
        if frac >= 1.0 {
            exit_serious(c);
        }
    } else {
        c.serious_hold = None;
        // Subtle discoverability hint: only while hovering, never in the way.
        if disp_resp.hovered() {
            ui.painter().text(
                egui::pos2(disp.max.x - 10.0, disp.min.y + 10.0),
                egui::Align2::RIGHT_TOP,
                "hold to exit",
                FontId {
                    size: 10.0,
                    family: FontFamily::Proportional,
                },
                Color32::from_rgba_unmultiplied(146, 154, 168, 120),
            );
        }
    }

    ui.add_space(8.0);

    // --- Keypad in slate colors (v17: expression keypad in sci mode) ---
    if c.sci {
        crate::scikeys::draw_sci_keypad(ui, c, &th);
    } else {
        crate::keypad::draw_keypad(ui, c, &th);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serious_theme_is_self_consistent() {
        let th = theme();
        assert_eq!(th.name, "Serious");
        // The equals key keeps the banana accent; the panel stays cool.
        assert_eq!(th.eq_fill, Color32::from_rgb(255, 214, 10));
        assert_eq!(th.panel, Color32::from_rgb(38, 42, 52));
        // No ripening drift in serious mode.
        assert_eq!(th.ripe, th.panel);
    }

    #[test]
    fn exit_hold_duration_is_sane() {
        assert!(EXIT_HOLD_SECS >= 1.0 && EXIT_HOLD_SECS <= 10.0);
    }
}
