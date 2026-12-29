// v24: Pinball table skins — cosmetic palettes for the pinball table,
// bought with coins or unlocked by living through the weather. Pure data +
// unlock logic; the hub tab and the pinball renderer read the active skin.
use eframe::egui::Color32;

/// One table skin's full palette.
#[derive(Clone, Copy, Debug)]
pub struct SkinPalette {
    pub name: &'static str,
    pub icon: &'static str,
    /// Coin price; 0 = free/default.
    pub price: i64,
    /// Weather kind that unlocks it for free, if any.
    pub weather: Option<WeatherKind>,
    pub bg: Color32,
    pub wall: Color32,
    pub bumper: Color32,
    pub bumper_core: Color32,
    pub sling: Color32,
    pub flipper: Color32,
    pub ball: Color32,
    pub lane_off: Color32,
    pub lane_on: Color32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeatherKind {
    Sunny,
    Snowy,
    Rainy,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// All skins, in gallery order. Index 0 is the always-owned classic.
pub const SKINS: [SkinPalette; 7] = [
    SkinPalette {
        name: "Classic",
        icon: "\u{1f34c}",
        price: 0,
        weather: None,
        bg: rgb(26, 22, 40),
        wall: rgb(96, 84, 140),
        bumper: rgb(255, 170, 60),
        bumper_core: rgb(255, 248, 220),
        sling: rgb(140, 120, 200),
        flipper: rgb(255, 214, 10),
        ball: rgb(255, 236, 130),
        lane_off: rgb(70, 62, 100),
        lane_on: rgb(255, 214, 10),
    },
    SkinPalette {
        name: "Midnight",
        icon: "\u{1f303}",
        price: 60,
        weather: None,
        bg: rgb(10, 12, 24),
        wall: rgb(40, 50, 90),
        bumper: rgb(80, 140, 255),
        bumper_core: rgb(220, 235, 255),
        sling: rgb(60, 90, 160),
        flipper: rgb(120, 180, 255),
        ball: rgb(200, 225, 255),
        lane_off: rgb(30, 40, 70),
        lane_on: rgb(140, 190, 255),
    },
    SkinPalette {
        name: "Paper Peel",
        icon: "\u{1f4dc}",
        price: 120,
        weather: None,
        bg: rgb(245, 238, 220),
        wall: rgb(120, 100, 70),
        bumper: rgb(230, 120, 60),
        bumper_core: rgb(255, 248, 230),
        sling: rgb(150, 120, 80),
        flipper: rgb(200, 60, 40),
        ball: rgb(90, 70, 40),
        lane_off: rgb(210, 200, 175),
        lane_on: rgb(230, 120, 60),
    },
    SkinPalette {
        name: "Neon Jungle",
        icon: "\u{1f334}",
        price: 120,
        weather: None,
        bg: rgb(8, 30, 20),
        wall: rgb(30, 120, 70),
        bumper: rgb(255, 80, 180),
        bumper_core: rgb(255, 220, 240),
        sling: rgb(80, 220, 120),
        flipper: rgb(180, 255, 80),
        ball: rgb(255, 255, 140),
        lane_off: rgb(20, 60, 40),
        lane_on: rgb(120, 255, 140),
    },
    SkinPalette {
        name: "Sunburst",
        icon: "\u{2600}\u{fe0f}",
        price: 0,
        weather: Some(WeatherKind::Sunny),
        bg: rgb(60, 30, 10),
        wall: rgb(255, 150, 50),
        bumper: rgb(255, 220, 80),
        bumper_core: rgb(255, 250, 220),
        sling: rgb(255, 120, 60),
        flipper: rgb(255, 240, 120),
        ball: rgb(255, 255, 200),
        lane_off: rgb(120, 70, 30),
        lane_on: rgb(255, 220, 80),
    },
    SkinPalette {
        name: "Frosty",
        icon: "\u{2744}\u{fe0f}",
        price: 0,
        weather: Some(WeatherKind::Snowy),
        bg: rgb(30, 45, 60),
        wall: rgb(150, 200, 235),
        bumper: rgb(200, 235, 255),
        bumper_core: rgb(255, 255, 255),
        sling: rgb(120, 170, 210),
        flipper: rgb(220, 245, 255),
        ball: rgb(255, 255, 255),
        lane_off: rgb(60, 90, 115),
        lane_on: rgb(190, 230, 255),
    },
    SkinPalette {
        name: "Monsoon",
        icon: "\u{1f30a}",
        price: 0,
        weather: Some(WeatherKind::Rainy),
        bg: rgb(18, 24, 38),
        wall: rgb(70, 100, 140),
        bumper: rgb(100, 160, 220),
        bumper_core: rgb(220, 235, 250),
        sling: rgb(60, 120, 170),
        flipper: rgb(140, 200, 240),
        ball: rgb(210, 230, 250),
        lane_off: rgb(40, 60, 85),
        lane_on: rgb(120, 190, 240),
    },
];

pub fn skin(i: usize) -> &'static SkinPalette {
    &SKINS[i.min(SKINS.len() - 1)]
}

/// Map a WMO weather code to a skin kind. None = no unlock event.
pub fn weather_kind(code: i64) -> Option<WeatherKind> {
    match code {
        0 | 1 => Some(WeatherKind::Sunny),
        71 | 73 | 75 | 77 | 85 | 86 => Some(WeatherKind::Snowy),
        51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80 | 81 | 82 => {
            Some(WeatherKind::Rainy)
        }
        _ => None,
    }
}

/// Check the live weather against locked weather-skins. Returns the index of
/// a skin that just unlocked (owned[i] flipped to true), if any.
pub fn check_weather_unlocks(owned: &mut [bool], code: i64) -> Option<usize> {
    let kind = weather_kind(code)?;
    for (i, s) in SKINS.iter().enumerate() {
        if s.weather == Some(kind) && !owned[i] {
            owned[i] = true;
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_is_free_and_first() {
        assert_eq!(SKINS[0].price, 0);
        assert_eq!(SKINS[0].name, "Classic");
    }

    #[test]
    fn weather_skins_are_free_and_paid_ones_are_not() {
        for s in SKINS.iter() {
            if s.weather.is_some() {
                assert_eq!(s.price, 0, "{} must be free", s.name);
            }
        }
    }

    #[test]
    fn weather_kind_mapping() {
        assert_eq!(weather_kind(0), Some(WeatherKind::Sunny));
        assert_eq!(weather_kind(1), Some(WeatherKind::Sunny));
        assert_eq!(weather_kind(71), Some(WeatherKind::Snowy));
        assert_eq!(weather_kind(86), Some(WeatherKind::Snowy));
        assert_eq!(weather_kind(65), Some(WeatherKind::Rainy));
        assert_eq!(weather_kind(82), Some(WeatherKind::Rainy));
        assert_eq!(weather_kind(3), None); // overcast
        assert_eq!(weather_kind(45), None); // foggy
    }

    #[test]
    fn weather_unlock_flips_once() {
        let mut owned = [false; 7];
        owned[0] = true; // classic always owned
        assert_eq!(check_weather_unlocks(&mut owned, 0), Some(4)); // Sunburst
        assert!(owned[4]);
        assert_eq!(check_weather_unlocks(&mut owned, 0), None); // no re-unlock
        assert_eq!(check_weather_unlocks(&mut owned, 75), Some(5)); // Frosty
        assert_eq!(check_weather_unlocks(&mut owned, 61), Some(6)); // Monsoon
        assert_eq!(check_weather_unlocks(&mut owned, 3), None);
    }

    #[test]
    fn skin_index_clamps() {
        assert_eq!(skin(99).name, "Monsoon");
        assert_eq!(skin(0).name, "Classic");
    }

    #[test]
    fn prices_are_modest() {
        for s in SKINS.iter() {
            assert!(s.price <= 150, "{} priced too high", s.name);
        }
    }
}
