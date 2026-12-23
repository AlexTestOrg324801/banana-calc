// Shared banana palette + banana-unit conversion constants.
use eframe::egui::Color32;

// Banana conversion constants: a medium banana and a bunch ("hand") of them.
pub const BANANA_CALORIES: f64 = 105.0;
pub const BANANAS_PER_BUNCH: f64 = 4.0;
pub const BANANA: Color32 = Color32::from_rgb(255, 214, 10); // banana yellow
pub const BANANA_DARK: Color32 = Color32::from_rgb(240, 190, 0); // deeper yellow
pub const PEEL: Color32 = Color32::from_rgb(94, 63, 22); // peel brown
pub const PEEL_LIGHT: Color32 = Color32::from_rgb(139, 94, 34);
pub const CREAM: Color32 = Color32::from_rgb(255, 248, 220); // cream
pub const DISPLAY_BG: Color32 = Color32::from_rgb(62, 42, 15); // dark roast
pub const TIP: Color32 = Color32::from_rgb(74, 50, 18); // banana tip brown
/// The color of a fully ripe (i.e. overripe) banana calc.
pub const RIPE_BROWN: Color32 = Color32::from_rgb(168, 122, 50);
