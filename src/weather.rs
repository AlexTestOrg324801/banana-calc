// v11: Banana Weather — translate the live WMO weather into banana-world
// conditions: slipperiness, peel demand, Peely's mood, and forecast advice.
// Pure logic; the app feeds it crate::data::Weather.

use crate::data::Weather;

/// The banana-world translation of real weather.
#[derive(Clone, Debug, PartialEq)]
pub struct BananaForecast {
    /// Headline label, e.g. "Peely Perfect".
    pub label: &'static str,
    /// 0-100: how slippery the ground (and the peel economy) is.
    pub slipperiness: u8,
    /// 0-100: how badly the world demands bananas right now.
    pub peel_demand: u8,
    /// Peely's current mood, for the pet.
    pub peely_mood: &'static str,
    /// One line of advice.
    pub advice: &'static str,
    /// Emoji headline.
    pub emoji: &'static str,
}

/// True when the WMO code describes snow (any variant).
fn is_snow(code: i64) -> bool {
    matches!(code, 71 | 73 | 75 | 77 | 85 | 86)
}

/// True when the WMO code describes rain/drizzle.
fn is_rain(code: i64) -> bool {
    matches!(code, 51 | 53 | 55 | 56 | 57 | 61 | 63 | 65 | 66 | 67 | 80 | 81 | 82)
}

/// True when the WMO code describes fog.
fn is_fog(code: i64) -> bool {
    matches!(code, 45 | 48)
}

/// Clamp helper kept local so tests can hammer boundaries.
fn clamp100(v: f64) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 100.0 {
        100
    } else {
        v as u8
    }
}

/// Core translation. Deterministic: same weather in, same forecast out.
///
/// NOTE: `Weather.temp` is stored in **Fahrenheit** app-wide (the fetcher
/// requests `temperature_unit=fahrenheit` and the UI/voice speak °F), so we
/// convert to Celsius here — the thresholds below read naturally in °C.
pub fn forecast(w: &Weather) -> BananaForecast {
    let t = (w.temp - 32.0) * 5.0 / 9.0; // °F -> °C
    let wind = w.wind.abs();

    // Slipperiness: cold + precipitation drives it up; wind dries it down.
    let mut slip = 0.0;
    if t <= -10.0 {
        slip += 70.0;
    } else if t <= 0.0 {
        slip += 55.0;
    } else if t <= 5.0 {
        slip += 35.0;
    } else if t <= 12.0 {
        slip += 15.0;
    }
    if is_snow(w.code) {
        slip += 30.0;
    } else if is_rain(w.code) {
        slip += 25.0;
    } else if is_fog(w.code) {
        slip += 10.0;
    }
    slip -= (wind - 20.0).max(0.0) * 0.5; // strong wind dries the ground
    let slipperiness = clamp100(slip);

    // Peel demand: hot = smoothie demand, cold = baking demand, mild = snacking.
    let demand = if t >= 32.0 {
        95.0 // meltdown: smoothies only
    } else if t >= 26.0 {
        80.0
    } else if t >= 18.0 {
        65.0 // peak snacking
    } else if t >= 8.0 {
        50.0
    } else if t >= 0.0 {
        55.0 // banana bread season
    } else {
        70.0 // warm drinks + baked goods
    };
    let peel_demand = clamp100(demand);

    // Mood + label + advice by the dominant condition.
    let (label, emoji, mood, advice) = if is_snow(w.code) || t <= -10.0 {
        (
            "Deep Freeze Peel",
            "🥶",
            "shivering",
            "Peely recommends hot cocoa and zero walking.",
        )
    } else if is_rain(w.code) {
        (
            "Drizzly Peel",
            "🌧️",
            "moody",
            "Good day for banana bread. Bad day for peeling.",
        )
    } else if is_fog(w.code) {
        (
            "Mystery Peel",
            "🌫️",
            "suspicions",
            "Is that a banana? Do not approach. Probably.",
        )
    } else if t >= 32.0 {
        (
            "Meltdown",
            "🔥",
            "melting",
            "Smoothies only. Peely has dissolved into one.",
        )
    } else if t >= 26.0 {
        (
            "Toasty Peel",
            "☀️",
            "sunny",
            "Grill weather. Peely asks if he is the burger now.",
        )
    } else if t >= 18.0 && wind < 25.0 {
        (
            "Peely Perfect",
            "🌤️",
            "bouncy",
            "Ideal banana-snacking conditions. No notes.",
        )
    } else if t >= 8.0 {
        (
            "Cool Peel",
            "🍃",
            "chill",
            "Light jacket weather. Peely owns a tiny jacket.",
        )
    } else {
        (
            "Frost Peel",
            "❄️",
            "crunchy",
            "Peels are brittle today. Handle fruit with respect.",
        )
    };

    BananaForecast {
        label,
        slipperiness,
        peel_demand,
        peely_mood: mood,
        advice,
        emoji,
    }
}

/// Forecast when the fetcher has no data yet: the Peel meditates.
pub fn no_signal() -> BananaForecast {
    BananaForecast {
        label: "Peel Meditation",
        emoji: "🧘",
        slipperiness: 0,
        peel_demand: 0,
        peely_mood: "centered",
        advice: "No weather signal. Peely is inward-bananaing.",
    }
}

/// Convenience: forecast from an Option (None -> no_signal).
pub fn forecast_opt(w: Option<&Weather>) -> BananaForecast {
    match w {
        Some(w) => forecast(w),
        None => no_signal(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Weather with `temp` in **Fahrenheit** (the app's stored unit).
    fn w(temp_f: f64, wind: f64, code: i64) -> Weather {
        Weather {
            temp: temp_f,
            feels: temp_f,
            wind,
            code,
        }
    }

    #[test]
    fn peely_perfect_mild_calm() {
        // 69.8°F = 21°C.
        let f = forecast(&w(69.8, 5.0, 0));
        assert_eq!(f.label, "Peely Perfect");
        assert_eq!(f.slipperiness, 0);
        assert_eq!(f.peel_demand, 65);
    }

    #[test]
    fn snow_is_slippery_and_freezy() {
        // 17.6°F = -8°C.
        let f = forecast(&w(17.6, 10.0, 73));
        assert_eq!(f.label, "Deep Freeze Peel");
        assert!(f.slipperiness >= 80);
        assert_eq!(f.peely_mood, "shivering");
    }

    #[test]
    fn rain_is_drizzly() {
        // 53.6°F = 12°C.
        let f = forecast(&w(53.6, 8.0, 63));
        assert_eq!(f.label, "Drizzly Peel");
        assert!(f.slipperiness > 0);
    }

    #[test]
    fn heat_is_meltdown() {
        // 95°F = 35°C.
        let f = forecast(&w(95.0, 5.0, 0));
        assert_eq!(f.label, "Meltdown");
        assert_eq!(f.peel_demand, 95);
        assert_eq!(f.peely_mood, "melting");
    }

    #[test]
    fn freezing_fahrenheit_is_not_meltdown() {
        // Regression: the fetcher stores °F. A near-freezing 34°F day must NOT
        // trip the °C-scale meltdown threshold (32) — that bug showed "Meltdown"
        // on a freezing day. 34°F = 1.1°C -> Frost Peel.
        let f = forecast(&w(34.0, 7.0, 1));
        assert_ne!(f.label, "Meltdown");
        assert_eq!(f.label, "Frost Peel");
        assert_eq!(f.peely_mood, "crunchy");
    }

    #[test]
    fn wind_dries_slipperiness() {
        // 23°F = -5°C.
        let calm = forecast(&w(23.0, 0.0, 71));
        let windy = forecast(&w(23.0, 60.0, 71));
        assert!(windy.slipperiness < calm.slipperiness);
    }

    #[test]
    fn meters_stay_in_range() {
        // Hammer boundaries in °F: extreme cold, extreme heat, storms, calm.
        let cases = [
            w(-40.0, 0.0, 75),   // -40°F = -40°C
            w(113.0, 0.0, 0),    // 113°F = 45°C
            w(5.0, 120.0, 86),   // 5°F = -15°C
            w(77.0, 200.0, 2),   // 77°F = 25°C
            w(32.0, 0.0, 48),    // 32°F = 0°C
            w(64.4, 24.0, 1),    // 64.4°F = 18°C
        ];
        for c in cases {
            let f = forecast(&c);
            assert!(f.slipperiness <= 100);
            assert!(f.peel_demand <= 100);
            assert!(!f.label.is_empty());
            assert!(!f.advice.is_empty());
        }
    }

    #[test]
    fn no_signal_is_zeroed() {
        let f = no_signal();
        assert_eq!(f.slipperiness, 0);
        assert_eq!(f.peel_demand, 0);
        assert_eq!(f.label, "Peel Meditation");
    }

    #[test]
    fn forecast_opt_handles_none() {
        assert_eq!(forecast_opt(None).label, "Peel Meditation");
        let f = forecast_opt(Some(&w(69.8, 5.0, 0)));
        assert_eq!(f.label, "Peely Perfect");
    }

    #[test]
    fn deterministic() {
        // 37.4°F = 3°C.
        let a = forecast(&w(37.4, 12.0, 71));
        let b = forecast(&w(37.4, 12.0, 71));
        assert_eq!(a, b);
    }
}
