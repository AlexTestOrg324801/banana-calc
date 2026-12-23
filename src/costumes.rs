// v7: Pet Costumes — Peely earns hats, shades, a cape, and a crown as your
// achievements pile up, and wears whichever you pick in his speech bubbles.
// "Thanks for the cape, human."
use eframe::egui::{self, Color32, Rect};

pub struct Costume {
    pub icon: &'static str,
    pub name: &'static str,
    /// Unlocks once this many achievements are unlocked.
    pub unlock_at: usize,
    /// Peely's one-liner when he puts it on.
    pub quip: &'static str,
}

pub const COSTUMES: &[Costume] = &[
    Costume {
        icon: "\u{1f3a9}",
        name: "Top Hat",
        unlock_at: 3,
        quip: "much obliged. I am but a banana, but a FANCY banana.",
    },
    Costume {
        icon: "\u{1f576}\u{fe0f}",
        name: "Shades",
        unlock_at: 6,
        quip: "deal with it. the sun is irrelevant to a peeled banana.",
    },
    Costume {
        icon: "\u{1f9ba}",
        name: "Cape",
        unlock_at: 10,
        quip: "thanks for the cape, human. super peely arrives friday.",
    },
    Costume {
        icon: "\u{1f451}",
        name: "Crown",
        unlock_at: 15,
        quip: "all hail... the Banana King. bow before the potassium.",
    },
];

#[derive(Default)]
pub struct CostumeState {
    /// Index into COSTUMES currently worn, if any.
    pub worn: Option<usize>,
}

impl CostumeState {
    /// Which costumes are unlocked for an achievement count.
    pub fn unlocked_count(achievement_count: usize) -> usize {
        COSTUMES.iter().filter(|c| achievement_count >= c.unlock_at).count()
    }

    pub fn is_unlocked(&self, idx: usize, achievement_count: usize) -> bool {
        idx < COSTUMES.len() && achievement_count >= COSTUMES[idx].unlock_at
    }

    /// Cycle the worn costume through the unlocked ones (None = au naturel).
    /// Returns the quip line if a new costume went on, None if it came off.
    pub fn cycle(&mut self, achievement_count: usize) -> Option<&'static str> {
        let n = Self::unlocked_count(achievement_count);
        if n == 0 {
            return None;
        }
        self.worn = match self.worn {
            None => Some(0),
            Some(i) if i + 1 < n => Some(i + 1),
            _ => None, // cycled past the end: bare again
        };
        match self.worn {
            Some(i) => Some(COSTUMES[i].quip),
            None => None,
        }
    }

    /// Draw the worn costume's icon hovering above the pet's face.
    pub fn draw(&self, painter: &egui::Painter, face_rect: Rect) {
        if let Some(i) = self.worn {
            if let Some(c) = COSTUMES.get(i) {
                painter.text(
                    egui::pos2(face_rect.center().x, face_rect.min.y - 2.0),
                    egui::Align2::CENTER_BOTTOM,
                    c.icon,
                    egui::FontId::new(14.0, egui::FontFamily::Proportional),
                    Color32::WHITE,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_gates() {
        assert_eq!(CostumeState::unlocked_count(0), 0);
        assert_eq!(CostumeState::unlocked_count(2), 0);
        assert_eq!(CostumeState::unlocked_count(3), 1);
        assert_eq!(CostumeState::unlocked_count(6), 2);
        assert_eq!(CostumeState::unlocked_count(10), 3);
        assert_eq!(CostumeState::unlocked_count(15), 4);
        assert_eq!(CostumeState::unlocked_count(99), 4);
    }

    #[test]
    fn cycle_walks_then_strips() {
        let mut cs = CostumeState::default();
        // Nothing unlocked: cycle is a no-op.
        assert!(cs.cycle(0).is_none());
        assert_eq!(cs.worn, None);
        // One costume unlocked: on -> off -> on.
        assert!(cs.cycle(3).is_some());
        assert_eq!(cs.worn, Some(0));
        assert!(cs.cycle(3).is_none());
        assert_eq!(cs.worn, None);
        assert!(cs.cycle(3).is_some());
    }

    #[test]
    fn cycle_visits_every_unlocked() {
        let mut cs = CostumeState::default();
        let mut seen = Vec::new();
        for _ in 0..4 {
            cs.cycle(99); // all four unlocked
            if let Some(i) = cs.worn {
                seen.push(i);
            }
        }
        assert_eq!(seen, vec![0, 1, 2, 3]);
        // Next cycle strips back to bare.
        cs.cycle(99);
        assert_eq!(cs.worn, None);
    }

    #[test]
    fn quips_exist_for_every_costume() {
        for c in COSTUMES {
            assert!(!c.quip.is_empty());
            assert!(!c.icon.is_empty());
        }
    }
}
