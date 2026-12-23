// v8: Banana Fishing — cast into the Peel Ocean, fight for the catch.
// Pure state machine; the wiring layer (v8fx) turns events into sound
// and pixels. Deterministic LCG rng, no file I/O, test-friendly.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

pub struct CatchDef {
    pub name: &'static str,
    pub rarity: Rarity,
}

/// The catch pool: 5 common, 3 uncommon, 2 rare, 2 legendary.
pub const CATCHES: [CatchDef; 12] = [
    CatchDef { name: "soggy peel", rarity: Rarity::Common },
    CatchDef { name: "tin can", rarity: Rarity::Common },
    CatchDef { name: "old sneaker", rarity: Rarity::Common },
    CatchDef { name: "rubber duck", rarity: Rarity::Common },
    CatchDef { name: "banana boat", rarity: Rarity::Common },
    CatchDef { name: "cool sunglasses", rarity: Rarity::Uncommon },
    CatchDef { name: "waterproof calculator", rarity: Rarity::Uncommon },
    CatchDef { name: "kelp banana", rarity: Rarity::Uncommon },
    CatchDef { name: "golden banana", rarity: Rarity::Rare },
    CatchDef { name: "pearl of potassium", rarity: Rarity::Rare },
    CatchDef { name: "Peely Kraken", rarity: Rarity::Legendary },
    CatchDef { name: "Leviathan Peel", rarity: Rarity::Legendary },
];

/// Line-out animation before the splash (s).
pub const CAST_SECS: f32 = 0.6;
/// How long a bite stays hookable (s).
pub const BITE_WINDOW: f32 = 0.9;
/// Time to land all reel clicks once hooked (s).
pub const REEL_TIME: f32 = 3.0;
/// Reel clicks needed to land a catch.
pub const REEL_NEEDED: u32 = 8;
/// How long the result message stays up (s).
pub const RESULT_SECS: f32 = 2.6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FishPhase {
    Idle,
    Casting,
    Waiting,
    Bite,
    Reeling,
    Caught,
    Escaped,
}

/// Events for the wiring layer to turn into sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FishEvent {
    Splash,
    Bite,
    Click,
    Caught,
    Fled,
}

pub struct Fishing {
    pub phase: FishPhase,
    /// Countdown within the current phase.
    pub timer: f32,
    /// Total length of the current wait (for the bobber's mood).
    pub wait_len: f32,
    /// Bobber/line animation clock.
    pub bob_t: f32,
    pub reel: u32,
    pub reel_needed: u32,
    /// Index of the most recent catch.
    pub last: Option<usize>,
    /// Collection book: catch count per CATCHES index.
    pub book: [u32; CATCHES.len()],
    pub total: u32,
    pub msg: String,
    /// Collection book expanded in the window?
    pub book_open: bool,
    seed: u32,
}

impl Default for Fishing {
    fn default() -> Self {
        Self {
            phase: FishPhase::Idle,
            timer: 0.0,
            wait_len: 0.0,
            bob_t: 0.0,
            reel: 0,
            reel_needed: REEL_NEEDED,
            last: None,
            book: [0; CATCHES.len()],
            total: 0,
            msg: String::new(),
            book_open: false,
            seed: 0x9e5du32 | 1,
        }
    }
}

impl Fishing {
    /// Deterministic LCG.
    fn next(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed
    }

    /// Cast the line. False if not idle.
    pub fn cast(&mut self) -> bool {
        if self.phase != FishPhase::Idle {
            return false;
        }
        self.phase = FishPhase::Casting;
        self.timer = CAST_SECS;
        self.reel = 0;
        true
    }

    /// Advance the state machine. Returns an event due this frame, if any.
    pub fn step(&mut self, dt: f32) -> Option<FishEvent> {
        self.bob_t += dt;
        match self.phase {
            FishPhase::Idle => None,
            FishPhase::Casting => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.wait_len = 1.5 + (self.next() % 36) as f32 / 10.0;
                    self.timer = self.wait_len;
                    self.phase = FishPhase::Waiting;
                    Some(FishEvent::Splash)
                } else {
                    None
                }
            }
            FishPhase::Waiting => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.timer = BITE_WINDOW;
                    self.phase = FishPhase::Bite;
                    Some(FishEvent::Bite)
                } else {
                    None
                }
            }
            FishPhase::Bite => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.fail("too slow... it got away");
                    Some(FishEvent::Fled)
                } else {
                    None
                }
            }
            FishPhase::Reeling => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.fail("it escaped with your bait");
                    Some(FishEvent::Fled)
                } else {
                    None
                }
            }
            FishPhase::Caught | FishPhase::Escaped => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.phase = FishPhase::Idle;
                    self.timer = 0.0;
                }
                None
            }
        }
    }

    fn fail(&mut self, m: &str) {
        self.phase = FishPhase::Escaped;
        self.timer = RESULT_SECS;
        self.msg = m.to_string();
    }

    /// Reel click: hooks a bite, or lands a strike while reeling.
    pub fn reel_click(&mut self) -> Option<FishEvent> {
        match self.phase {
            FishPhase::Bite => {
                self.phase = FishPhase::Reeling;
                self.reel = 1;
                self.reel_needed = REEL_NEEDED;
                self.timer = REEL_TIME;
                Some(FishEvent::Click)
            }
            FishPhase::Reeling => {
                self.reel += 1;
                if self.reel >= self.reel_needed {
                    let idx = self.pick();
                    self.book[idx] += 1;
                    self.total += 1;
                    self.last = Some(idx);
                    self.msg = format!("you caught: {}!", CATCHES[idx].name);
                    self.phase = FishPhase::Caught;
                    self.timer = RESULT_SECS;
                    Some(FishEvent::Caught)
                } else {
                    Some(FishEvent::Click)
                }
            }
            _ => None,
        }
    }

    /// Weighted rarity roll: 60% common, 25% uncommon, 10% rare, 5% legend.
    pub fn pick(&mut self) -> usize {
        let r = self.next() % 100;
        let want = if r < 60 {
            Rarity::Common
        } else if r < 85 {
            Rarity::Uncommon
        } else if r < 95 {
            Rarity::Rare
        } else {
            Rarity::Legendary
        };
        // Pools are never empty, but stay safe anyway.
        let mut pool = [0usize; CATCHES.len()];
        let mut n = 0;
        for (i, c) in CATCHES.iter().enumerate() {
            if c.rarity == want {
                pool[n] = i;
                n += 1;
            }
        }
        if n == 0 {
            return 0;
        }
        pool[(self.next() % n as u32) as usize]
    }

    /// How many distinct catches have been landed at least once.
    pub fn discovered(&self) -> usize {
        self.book.iter().filter(|&&c| c > 0).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cast and burn through the line-out + splash.
    fn to_waiting(f: &mut Fishing) {
        assert!(f.cast());
        assert_eq!(f.step(CAST_SECS + 0.1), Some(FishEvent::Splash));
        assert_eq!(f.phase, FishPhase::Waiting);
    }

    /// Waiting -> Bite (poke the timer so tests stay fast).
    fn to_bite(f: &mut Fishing) {
        f.timer = 0.01;
        assert_eq!(f.step(0.02), Some(FishEvent::Bite));
        assert_eq!(f.phase, FishPhase::Bite);
    }

    #[test]
    fn cast_is_idle_only() {
        let mut f = Fishing::default();
        assert!(f.cast());
        assert_eq!(f.phase, FishPhase::Casting);
        assert!(!f.cast()); // already out
    }

    #[test]
    fn full_catch_cycle() {
        let mut f = Fishing::default();
        to_waiting(&mut f);
        to_bite(&mut f);
        assert_eq!(f.reel_click(), Some(FishEvent::Click)); // hook it
        assert_eq!(f.phase, FishPhase::Reeling);
        for _ in 0..6 {
            assert_eq!(f.reel_click(), Some(FishEvent::Click));
        }
        assert_eq!(f.reel_click(), Some(FishEvent::Caught)); // 8th lands it
        assert_eq!(f.phase, FishPhase::Caught);
        assert_eq!(f.total, 1);
        assert!(f.msg.starts_with("you caught:"));
        assert!(f.last.is_some());
    }

    #[test]
    fn missed_bite_flees() {
        let mut f = Fishing::default();
        to_waiting(&mut f);
        to_bite(&mut f);
        assert_eq!(f.step(BITE_WINDOW + 0.1), Some(FishEvent::Fled));
        assert_eq!(f.phase, FishPhase::Escaped);
        assert!(f.msg.contains("too slow"));
    }

    #[test]
    fn reel_timeout_flees() {
        let mut f = Fishing::default();
        to_waiting(&mut f);
        to_bite(&mut f);
        f.reel_click();
        assert_eq!(f.step(REEL_TIME + 0.1), Some(FishEvent::Fled));
        assert_eq!(f.phase, FishPhase::Escaped);
        assert!(f.msg.contains("escaped with your bait"));
    }

    #[test]
    fn result_phase_returns_to_idle() {
        let mut f = Fishing::default();
        to_waiting(&mut f);
        to_bite(&mut f);
        f.reel_click();
        for _ in 0..7 {
            f.reel_click();
        }
        assert_eq!(f.phase, FishPhase::Caught);
        f.step(RESULT_SECS + 0.1);
        assert_eq!(f.phase, FishPhase::Idle);
    }

    #[test]
    fn book_tracks_discovery() {
        let mut f = Fishing::default();
        assert_eq!(f.discovered(), 0);
        to_waiting(&mut f);
        to_bite(&mut f);
        f.reel_click();
        for _ in 0..7 {
            f.reel_click();
        }
        assert_eq!(f.discovered(), 1);
        assert_eq!(f.book[f.last.unwrap()], 1);
    }

    #[test]
    fn pick_stays_in_range_and_hits_every_rarity() {
        let mut f = Fishing::default();
        let mut saw_legend = false;
        let mut common = 0;
        for _ in 0..3000 {
            let i = f.pick();
            assert!(i < CATCHES.len());
            if CATCHES[i].rarity == Rarity::Legendary {
                saw_legend = true;
            }
            if CATCHES[i].rarity == Rarity::Common {
                common += 1;
            }
        }
        assert!(saw_legend);
        assert!(common > 1000); // 60% of 3000
    }

    #[test]
    fn same_seed_gives_same_catches() {
        let mut a = Fishing::default();
        let mut b = Fishing::default();
        for _ in 0..20 {
            assert_eq!(a.pick(), b.pick());
        }
    }
}
