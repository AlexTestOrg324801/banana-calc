// v10: Theme Forge — players build their own color schemes and share them
// as copy-paste hex codes. A CustomTheme is four colors (panel, keys,
// display, accent) plus a name; `to_theme` expands it into the full Theme
// the painter functions consume.
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomTheme {
    pub name: String,
    pub panel: [u8; 3],
    pub key: [u8; 3],
    pub display: [u8; 3],
    pub accent: [u8; 3],
}

impl CustomTheme {
    /// A pleasant starter ("Sunset Peel") for the editor's first open.
    pub fn starter() -> Self {
        Self {
            name: "Sunset Peel".into(),
            panel: [58, 36, 54],
            key: [255, 150, 90],
            display: [40, 24, 38],
            accent: [255, 214, 10],
        }
    }

    /// Perceptual luminance 0..1.
    pub fn luma(&self, c: [u8; 3]) -> f32 {
        (0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32) / 255.0
    }

    fn darken(c: [u8; 3], f: f32) -> [u8; 3] {
        [
            (c[0] as f32 * f) as u8,
            (c[1] as f32 * f) as u8,
            (c[2] as f32 * f) as u8,
        ]
    }

    /// Expand into the full UI theme. Base colors (banana art, cream) come
    /// from the classic theme; chrome follows the player's picks. Text color
    /// is chosen for contrast against each fill.
    pub fn to_theme(&self) -> crate::theme::Theme {
        let base = crate::theme::themes()[0];
        let dark_text = Color32::from_rgb(60, 40, 10);
        let light_text = Color32::from_rgb(255, 248, 220);
        let key_text = if self.luma(self.key) > 0.55 {
            dark_text
        } else {
            light_text
        };
        let panel_text = if self.luma(self.panel) > 0.55 {
            dark_text
        } else {
            light_text
        };
        let eq_text = if self.luma(self.accent) > 0.55 {
            dark_text
        } else {
            light_text
        };
        crate::theme::Theme {
            name: "Custom",
            panel: Color32::from_rgb(
                self.panel[0], self.panel[1], self.panel[2],
            ),
            ripe: Color32::from_rgb(
                Self::darken(self.panel, 0.72)[0],
                Self::darken(self.panel, 0.72)[1],
                Self::darken(self.panel, 0.72)[2],
            ),
            banana: base.banana,
            banana_dark: base.banana_dark,
            text: panel_text,
            text_dim: Color32::from_rgb(
                (panel_text[0] as f32 * 0.6) as u8,
                (panel_text[1] as f32 * 0.6) as u8,
                (panel_text[2] as f32 * 0.6) as u8,
            ),
            cream: base.cream,
            display_bg: Color32::from_rgb(
                self.display[0], self.display[1], self.display[2],
            ),
            tip: panel_text,
            key_fill: Color32::from_rgb(self.key[0], self.key[1], self.key[2]),
            key_text,
            op_fill: Color32::from_rgb(
                Self::darken(self.key, 0.8)[0],
                Self::darken(self.key, 0.8)[1],
                Self::darken(self.key, 0.8)[2],
            ),
            op_text: key_text,
            eq_fill: Color32::from_rgb(
                self.accent[0], self.accent[1], self.accent[2],
            ),
            eq_text,
        }
    }
}

/// Share code: hex of the JSON bytes. Copy-pasteable, no external deps.
pub fn encode_code(t: &CustomTheme) -> String {
    let json = serde_json::to_string(t).unwrap_or_default();
    let mut s = String::with_capacity(json.len() * 2);
    for b in json.as_bytes() {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn decode_code(code: &str) -> Option<CustomTheme> {
    if code.is_empty() || code.len() % 2 != 0 || code.len() > 4096 {
        return None;
    }
    let mut bytes = Vec::with_capacity(code.len() / 2);
    let b = code.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16)? as u8;
        let lo = (b[i + 1] as char).to_digit(16)? as u8;
        bytes.push(hi << 4 | lo);
        i += 2;
    }
    let json = String::from_utf8(bytes).ok()?;
    serde_json::from_str(&json).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_roundtrip() {
        let t = CustomTheme::starter();
        let code = encode_code(&t);
        let back = decode_code(&code).unwrap();
        assert_eq!(back.name, t.name);
        assert_eq!(back.panel, t.panel);
        assert_eq!(back.key, t.key);
        assert_eq!(back.display, t.display);
        assert_eq!(back.accent, t.accent);
    }

    #[test]
    fn decode_rejects_garbage() {
        assert!(decode_code("").is_none());
        assert!(decode_code("zzzz").is_none()); // invalid hex digits
        assert!(decode_code("abc").is_none()); // odd length
        assert!(decode_code(&"f".repeat(5000)).is_none()); // too long
    }

    #[test]
    fn to_theme_uses_picks() {
        let t = CustomTheme::starter();
        let th = t.to_theme();
        assert_eq!(th.key_fill, Color32::from_rgb(255, 150, 90));
        assert_eq!(th.display_bg, Color32::from_rgb(40, 24, 38));
        assert_eq!(th.eq_fill, Color32::from_rgb(255, 214, 10));
        assert_eq!(th.name, "Custom");
        // Banana art stays classic yellow.
        assert_eq!(th.banana, crate::theme::themes()[0].banana);
    }

    #[test]
    fn text_contrast_switches_on_luma() {
        let mut t = CustomTheme::starter();
        // Dark keys -> light key text.
        t.key = [20, 20, 20];
        let th = t.to_theme();
        assert_eq!(th.key_text, Color32::from_rgb(255, 248, 220));
        // Light keys -> dark key text.
        t.key = [250, 250, 240];
        let th = t.to_theme();
        assert_eq!(th.key_text, Color32::from_rgb(60, 40, 10));
    }

    #[test]
    fn luma_sanity() {
        let t = CustomTheme::starter();
        assert!((t.luma([0, 0, 0])).abs() < 1e-6);
        assert!((t.luma([255, 255, 255]) - 1.0).abs() < 1e-6);
    }
}
