// v10: Banana Time Machine — the calculator remembers every calculation.
// A scrubber window lets you rewind, re-run any past result (with the full
// animation suite), or branch a "what-if" from it. Pure state here; the
// window lives in timemachine_window.
use serde::{Deserialize, Serialize};

pub const MAX_ENTRIES: usize = 64;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// What was on the display when equals fired (the expression so far).
    pub display: String,
    /// The result it produced.
    pub result: String,
    /// Unix seconds when it happened.
    pub when: i64,
    /// 0 = normal, 1 = divide-by-zero explosion, 2 = streak milestone.
    pub kind: u8,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct History {
    /// Newest first.
    pub entries: Vec<HistoryEntry>,
}

impl History {
    /// Record a calculation. Newest lands at index 0; oldest falls off.
    pub fn record(&mut self, display: &str, result: &str, when: i64, kind: u8) {
        self.entries.insert(
            0,
            HistoryEntry {
                display: display.to_string(),
                result: result.to_string(),
                when,
                kind,
            },
        );
        if self.entries.len() > MAX_ENTRIES {
            self.entries.truncate(MAX_ENTRIES);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// "3m ago" / "2h ago" / "5d ago" style label from unix seconds.
    pub fn ago_label(when: i64, now: i64) -> String {
        let s = (now - when).max(0);
        if s < 60 {
            format!("{s}s ago")
        } else if s < 3600 {
            format!("{}m ago", s / 60)
        } else if s < 86400 {
            format!("{}h ago", s / 3600)
        } else {
            format!("{}d ago", s / 86400)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_newest_first() {
        let mut h = History::default();
        h.record("1+1", "2", 100, 0);
        h.record("2+2", "4", 200, 0);
        assert_eq!(h.len(), 2);
        assert_eq!(h.entries[0].result, "4");
        assert_eq!(h.entries[1].result, "2");
    }

    #[test]
    fn cap_at_64() {
        let mut h = History::default();
        for i in 0..100 {
            h.record(&format!("a{i}"), &format!("r{i}"), i as i64, 0);
        }
        assert_eq!(h.len(), MAX_ENTRIES);
        // Newest survives, oldest dropped.
        assert_eq!(h.entries[0].result, "r99");
        assert_eq!(h.entries[MAX_ENTRIES - 1].result, "r36");
    }

    #[test]
    fn clear_empties() {
        let mut h = History::default();
        h.record("1", "1", 0, 0);
        h.clear();
        assert!(h.is_empty());
    }

    #[test]
    fn ago_labels() {
        assert_eq!(History::ago_label(95, 100), "5s ago");
        assert_eq!(History::ago_label(300, 360), "1m ago");
        assert_eq!(History::ago_label(0, 7200), "2h ago");
        assert_eq!(History::ago_label(0, 3 * 86400), "3d ago");
        // Clock skew (future timestamp) clamps to 0s.
        assert_eq!(History::ago_label(200, 100), "0s ago");
    }

    #[test]
    fn serde_roundtrip() {
        let mut h = History::default();
        h.record("7x7", "49", 12345, 2);
        let json = serde_json::to_string(&h).unwrap();
        let h2: History = serde_json::from_str(&json).unwrap();
        assert_eq!(h2.entries[0].display, "7x7");
        assert_eq!(h2.entries[0].kind, 2);
    }
}
