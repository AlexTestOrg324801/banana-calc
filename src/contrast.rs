// v19: High-Contrast accessibility pass. Pure color math — no I/O, no egui
// state. `boost_contrast` takes any theme and pushes its text colors toward
// black/white until every (fill, text) pair clears a minimum WCAG-style
// contrast ratio. Used by the "High contrast keys" setting.
use crate::theme::Theme;
use eframe::egui::Color32;

const BLACK: Color32 = Color32::from_rgb(0, 0, 0);
const WHITE: Color32 = Color32::from_rgb(255, 255, 255);

/// WCAG relative luminance (sRGB linearized channels).
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio between two colors, in [1.0, 21.0].
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let (l1, l2) = (luminance(a), luminance(b));
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Return `text` if it clears `min` against `fill`; otherwise the pure
/// black/white variant with the higher ratio (always clears 4.5 on any fill).
fn readable(fill: Color32, text: Color32, min: f32) -> Color32 {
    if contrast_ratio(fill, text) >= min {
        return text;
    }
    if contrast_ratio(fill, BLACK) >= contrast_ratio(fill, WHITE) {
        BLACK
    } else {
        WHITE
    }
}

/// Boost a theme so every key/text pair is readable. Pure: the input theme is
/// untouched; pairs that already clear the threshold are kept as-is.
pub fn boost_contrast(th: &Theme) -> Theme {
    let mut t = *th;
    t.key_text = readable(t.key_fill, t.key_text, 4.5);
    t.op_text = readable(t.op_fill, t.op_text, 4.5);
    t.eq_text = readable(t.eq_fill, t.eq_text, 4.5);
    t.text = readable(t.panel, t.text, 4.5);
    // Dim text is secondary; it gets the lower 3.0 threshold.
    t.text_dim = readable(t.panel, t.text_dim, 3.0);
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    /// Every (fill, text, min) pair that must clear contrast after boost.
    fn pairs(t: &Theme) -> [(Color32, Color32, f32); 5] {
        [
            (t.key_fill, t.key_text, 4.5),
            (t.op_fill, t.op_text, 4.5),
            (t.eq_fill, t.eq_text, 4.5),
            (t.panel, t.text, 4.5),
            (t.panel, t.text_dim, 3.0),
        ]
    }

    #[test]
    fn boost_makes_every_builtin_theme_readable() {
        for t in theme::themes() {
            let b = boost_contrast(&t);
            for (fill, text, min) in pairs(&b) {
                let r = contrast_ratio(fill, text);
                assert!(
                    r >= min - 0.01,
                    "{}: ratio {:.2} < {:.1}",
                    t.name,
                    r,
                    min
                );
            }
        }
    }

    #[test]
    fn boost_never_makes_a_pair_worse() {
        for t in theme::themes() {
            let b = boost_contrast(&t);
            for ((f1, t1, _), (_, t2, _)) in pairs(&t).into_iter().zip(pairs(&b)) {
                assert!(
                    contrast_ratio(f1, t2) >= contrast_ratio(f1, t1) - 0.01,
                    "{}: boost lowered contrast",
                    t.name
                );
            }
        }
    }

    #[test]
    fn boost_is_idempotent() {
        for t in theme::themes() {
            let once = boost_contrast(&t);
            let twice = boost_contrast(&once);
            assert_eq!(once.key_text, twice.key_text);
            assert_eq!(once.op_text, twice.op_text);
            assert_eq!(once.eq_text, twice.eq_text);
            assert_eq!(once.text, twice.text);
            assert_eq!(once.text_dim, twice.text_dim);
        }
    }

    #[test]
    fn boost_leaves_good_themes_mostly_alone() {
        // Midnight Banana's text pairs are already high contrast; boost must
        // not repaint them to pure black/white.
        let midnight = theme::themes()[1];
        let b = boost_contrast(&midnight);
        assert_eq!(b.key_text, midnight.key_text);
        assert_eq!(b.op_text, midnight.op_text);
    }

    #[test]
    fn readable_picks_black_on_light_fills() {
        let light = Color32::from_rgb(255, 214, 10);
        assert_eq!(readable(light, Color32::from_rgb(250, 210, 30), 4.5), BLACK);
    }

    #[test]
    fn readable_keeps_text_that_already_passes() {
        let dark = Color32::from_rgb(30, 27, 52);
        let bright = Color32::from_rgb(245, 240, 255);
        assert_eq!(readable(dark, bright, 4.5), bright);
    }

    #[test]
    fn disco_theme_gets_boosted_too() {
        let now = std::time::Instant::now();
        let t = theme::theme_for(5, now, now); // DISCO, animated
        let b = boost_contrast(&t);
        for (fill, text, min) in pairs(&b) {
            assert!(contrast_ratio(fill, text) >= min - 0.01);
        }
    }

    #[test]
    fn luminance_orders_dark_light() {
        assert!(luminance(BLACK) < luminance(WHITE));
        assert!(luminance(Color32::from_rgb(255, 214, 10)) > luminance(BLACK));
    }
}
