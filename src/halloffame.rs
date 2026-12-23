// v8: Hall of Fame — a trophy wall of your greatest banana moments.
// Records persist to save.json; the wall view merges them with live stats.
// Pure data + formatting; no audio, no file I/O here (persistence is the
// wiring layer's job), test-friendly.

use serde::{Deserialize, Serialize};

/// Rarity ordering used to decide a "best catch". Higher wins.
pub const RARITY_ORDER: [&str; 4] = ["common", "uncommon", "rare", "legendary"];

/// Persistent best-of records. `#[serde(default)]` keeps old saves valid.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Records {
    /// Name of the most impressive catch landed so far.
    pub best_catch: String,
    /// Rarity tier of that catch (index into RARITY_ORDER).
    pub best_catch_rarity: u8,
    /// Total fish landed.
    pub fish_caught: u32,
    /// Total batches of butter spread.
    pub butter_made: u32,
    /// Total questions asked to the Peel.
    pub questions_asked: u32,
}

impl Records {
    /// Record a catch. Keeps the higher-rarity one; the first catch seeds it.
    pub fn note_catch(&mut self, name: &str, rarity: u8) {
        self.fish_caught += 1;
        if self.best_catch.is_empty() || rarity > self.best_catch_rarity {
            self.best_catch = name.to_string();
            self.best_catch_rarity = rarity;
        }
    }

    /// A batch of butter was spread.
    pub fn note_butter(&mut self) {
        self.butter_made += 1;
    }

    /// The Peel was asked a question.
    pub fn note_question(&mut self) {
        self.questions_asked += 1;
    }
}

/// One trophy-wall line.
pub struct Entry {
    pub icon: &'static str,
    pub label: &'static str,
    pub value: String,
}

/// Format a result magnitude compactly (e.g. 1.2M, 45.0k).
fn fmt_big(v: f64) -> String {
    let a = v.abs();
    if a >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if a >= 1_000.0 {
        format!("{:.1}k", v / 1_000.0)
    } else if a == a.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{:.2}", v)
    }
}

/// Build the trophy wall from persistent records + live stats.
pub fn wall(
    records: &Records,
    max_streak: u32,
    max_result: f64,
    achievements: usize,
    achievement_total: usize,
) -> Vec<Entry> {
    let mut v = Vec::new();
    v.push(Entry {
        icon: "\u{1f947}",
        label: "longest streak",
        value: format!("{} in a row", max_streak),
    });
    v.push(Entry {
        icon: "\u{1f4b0}",
        label: "biggest number",
        value: fmt_big(max_result),
    });
    let catch = if records.best_catch.is_empty() {
        "still fishing...".to_string()
    } else {
        format!(
            "{} ({})",
            records.best_catch,
            RARITY_ORDER
                .get(records.best_catch_rarity as usize)
                .unwrap_or(&"?")
        )
    };
    v.push(Entry {
        icon: "\u{1f3a3}",
        label: "best catch",
        value: catch,
    });
    v.push(Entry {
        icon: "\u{1f41f}",
        label: "fish landed",
        value: format!("{}", records.fish_caught),
    });
    v.push(Entry {
        icon: "\u{1f9c8}",
        label: "butter spread",
        value: format!("{}", records.butter_made),
    });
    v.push(Entry {
        icon: "\u{1f52e}",
        label: "questions asked",
        value: format!("{}", records.questions_asked),
    });
    v.push(Entry {
        icon: "\u{1f3c6}",
        label: "achievements",
        value: format!("{}/{}", achievements, achievement_total),
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_records_are_empty() {
        let r = Records::default();
        assert_eq!(r.best_catch, "");
        assert_eq!(r.fish_caught, 0);
        assert_eq!(r.butter_made, 0);
        assert_eq!(r.questions_asked, 0);
    }

    #[test]
    fn first_catch_is_recorded() {
        let mut r = Records::default();
        r.note_catch("soggy peel", 0);
        assert_eq!(r.best_catch, "soggy peel");
        assert_eq!(r.best_catch_rarity, 0);
        assert_eq!(r.fish_caught, 1);
    }

    #[test]
    fn higher_rarity_upgrades_best() {
        let mut r = Records::default();
        r.note_catch("tin can", 0);
        r.note_catch("golden banana", 2);
        assert_eq!(r.best_catch, "golden banana");
        assert_eq!(r.best_catch_rarity, 2);
        // A common catch does NOT downgrade.
        r.note_catch("old sneaker", 0);
        assert_eq!(r.best_catch, "golden banana");
        assert_eq!(r.fish_caught, 3);
    }

    #[test]
    fn counters_increment() {
        let mut r = Records::default();
        r.note_butter();
        r.note_butter();
        r.note_question();
        assert_eq!(r.butter_made, 2);
        assert_eq!(r.questions_asked, 1);
    }

    #[test]
    fn wall_has_all_entries() {
        let mut r = Records::default();
        r.note_catch("Peely Kraken", 3);
        let w = wall(&r, 42, 2_500_000.0, 10, 28);
        assert_eq!(w.len(), 7);
        assert!(w.iter().any(|e| e.label == "best catch"));
        assert!(w.iter().any(|e| e.value.contains("Peely Kraken")));
    }

    #[test]
    fn wall_empty_catch_shows_placeholder() {
        let r = Records::default();
        let w = wall(&r, 0, 0.0, 0, 28);
        assert!(w.iter().any(|e| e.value == "still fishing..."));
    }

    #[test]
    fn fmt_big_compacts() {
        assert_eq!(fmt_big(2_500_000.0), "2.5M");
        assert_eq!(fmt_big(45_000.0), "45.0k");
        assert_eq!(fmt_big(7.0), "7");
        assert_eq!(fmt_big(7.5), "7.50");
    }

    #[test]
    fn records_roundtrip_serde() {
        let mut r = Records::default();
        r.note_catch("Leviathan Peel", 3);
        r.note_butter();
        let json = serde_json::to_string(&r).unwrap();
        let back: Records = serde_json::from_str(&json).unwrap();
        assert_eq!(back, r);
    }
}
