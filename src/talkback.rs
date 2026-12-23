// v8: Talkback mode — Peely comments on your math. Pure selection logic
// (line pools + deterministic LCG); the wiring layer turns a returned line
// into a pet_speak voice read. No audio, no file I/O, test-friendly.

/// Occasional-praise cadence: fire on every Nth plain calc (on top of the
/// always-on milestone roasts/cheers).
pub const CHATTER_EVERY: u32 = 7;

/// Generic praise for a plain correct answer.
pub static PRAISE: [&str; 6] = [
    "smooth. basically a banana einstein.",
    "the numbers align. the peel approves.",
    "you cracked it. snack time?",
    "clean math. my sticky hero.",
    "that's how you peel an equation.",
    "the calculator is impressed. quietly.",
];

/// Big-number congratulations (result magnitude >= 1e6).
pub static MILLION: [&str; 4] = [
    "a million?! you're officially banana-rich.",
    "big numbers! the potassium is flowing.",
    "millions! should i invest in bananas?",
    "wow. that's a lot of banana money.",
];

/// Streak-milestone hype (every 10 in a row).
pub static STREAK: [&str; 4] = [
    "streak alert! you're on fire, peely.",
    "ten in a row! the monkey orchestra is jealous.",
    "unstoppable. the calculator fears you.",
    "you're a streak machine. keep going.",
];

/// Div-by-zero roasts.
pub static ROAST_ZERO: [&str; 5] = [
    "divide by zero? bold. wrong, but bold.",
    "you can't split a banana into zero pieces, buddy.",
    "math error! even my peel is embarrassed.",
    "zero division. the universe says no.",
    "oopsie. the calculator needs a nap.",
];

/// Generic error roasts (any other failed op).
pub static ROAST: [&str; 4] = [
    "that math? spicy. and wrong.",
    "the banana gods reject that answer.",
    "error! did you even chew before typing?",
    "nope. the peel says try again.",
];

pub struct Talkback {
    pub enabled: bool,
    /// The most recent line spoken (for the UI / hysteresis).
    pub last: String,
    /// Plain-calc counter for the occasional chatter cadence.
    plain_count: u32,
    seed: u32,
}

impl Default for Talkback {
    fn default() -> Self {
        Self {
            enabled: true,
            last: String::new(),
            plain_count: 0,
            seed: 0x7a1cu32 | 1,
        }
    }
}

impl Talkback {
    /// Deterministic pick from a pool.
    fn pick<'a>(&mut self, pool: &'a [&'a str]) -> &'a str {
        if pool.is_empty() {
            return "";
        }
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let idx = (self.seed >> 8) as usize % pool.len();
        pool[idx]
    }

    fn note<'a>(&mut self, line: &'a str) -> Option<&'a str> {
        self.last = line.to_string();
        Some(line)
    }

    /// A correct result. Returns a line only when Peely has something to say
    /// (big number, streak milestone, or the occasional plain calc).
    pub fn on_result(&mut self, r: f64, streak: u32) -> Option<&'static str> {
        if !self.enabled {
            return None;
        }
        if r.abs() >= 1_000_000.0 {
            let line = self.pick(&MILLION);
            return self.note(line);
        }
        if streak > 0 && streak % 10 == 0 {
            let line = self.pick(&STREAK);
            return self.note(line);
        }
        self.plain_count += 1;
        if self.plain_count % CHATTER_EVERY == 0 {
            let line = self.pick(&PRAISE);
            return self.note(line);
        }
        None
    }

    /// A divide-by-zero failure. Always roasts.
    pub fn on_div_zero(&mut self) -> Option<&'static str> {
        if !self.enabled {
            return None;
        }
        let line = self.pick(&ROAST_ZERO);
        self.note(line)
    }

    /// Any other failure. Always roasts.
    pub fn on_error(&mut self) -> Option<&'static str> {
        if !self.enabled {
            return None;
        }
        let line = self.pick(&ROAST);
        self.note(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_is_silent() {
        let mut t = Talkback::default();
        t.enabled = false;
        assert!(t.on_result(5.0, 1).is_none());
        assert!(t.on_div_zero().is_none());
        assert!(t.on_error().is_none());
    }

    #[test]
    fn million_always_fires() {
        let mut t = Talkback::default();
        for _ in 0..5 {
            assert!(t.on_result(2_000_000.0, 1).is_some());
        }
    }

    #[test]
    fn streak_milestone_fires() {
        let mut t = Talkback::default();
        assert!(t.on_result(5.0, 10).is_some());
        assert!(t.on_result(5.0, 20).is_some());
        assert!(t.on_result(5.0, 1).is_none()); // not a milestone
    }

    #[test]
    fn plain_chatter_cadence() {
        let mut t = Talkback::default();
        // Plain calcs: silent until the CHATTER_EVERY-th one.
        let mut fires = 0;
        for i in 1..=(CHATTER_EVERY * 3) {
            if t.on_result(5.0, 1).is_some() {
                fires += 1;
            }
        }
        assert_eq!(fires, 3);
    }

    #[test]
    fn errors_always_roast() {
        let mut t = Talkback::default();
        assert!(t.on_div_zero().is_some());
        assert!(t.on_error().is_some());
        assert!(!t.last.is_empty());
    }

    #[test]
    fn picks_stay_in_pool() {
        let mut t = Talkback::default();
        for _ in 0..200 {
            let line = t.on_div_zero().unwrap();
            assert!(ROAST_ZERO.contains(&line));
        }
    }

    #[test]
    fn same_seed_same_picks() {
        let mut a = Talkback::default();
        let mut b = Talkback::default();
        for _ in 0..20 {
            assert_eq!(a.on_div_zero(), b.on_div_zero());
        }
    }
}
