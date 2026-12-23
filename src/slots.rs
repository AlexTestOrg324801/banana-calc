// v6: Banana Slots — pull the lever, three reels spin, and three of a kind
// pays a x2 jackpot on whatever number you're sitting on. Pure logic here;
// the ui.rs frame loop resolves spins and fires confetti.

/// The reel symbols (emoji indices into this list).
pub const SYMBOLS: [&str; 5] = [
    "\u{1f34c}", // banana
    "\u{1f412}", // monkey
    "\u{1f3a9}", // tophat
    "\u{1f680}", // rocket
    "\u{1f308}", // rainbow
];

/// Seconds into a spin when each reel locks (staggered for drama).
pub const STOP_AT: [f32; 3] = [0.6, 1.1, 1.6];

fn lcg(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*seed >> 8) as f32) / 16777216.0
}

pub struct Slots {
    pub spinning: bool,
    /// Seconds since the current spin started.
    pub t: f32,
    /// The locked-in result, revealed reel by reel.
    pub final_reels: [u8; 3],
    pub seed: u32,
    /// Last outcome message + when it was produced (for the 5s banner).
    pub result: Option<(String, std::time::Instant)>,
}

impl Default for Slots {
    fn default() -> Self {
        Self {
            spinning: false,
            t: 0.0,
            final_reels: [0, 0, 0],
            seed: 0x510755u32,
            result: None,
        }
    }
}

impl Slots {
    /// Start a fresh spin.
    pub fn spin(&mut self) {
        self.spinning = true;
        self.t = 0.0;
        self.final_reels = [sym(&mut self.seed), sym(&mut self.seed), sym(&mut self.seed)];
        self.result = None;
    }

    /// Advance the spin. Returns the locked reels on the frame it ends.
    pub fn step(&mut self, dt: f32) -> Option<[u8; 3]> {
        if !self.spinning {
            return None;
        }
        self.t += dt;
        if self.t >= STOP_AT[2] {
            self.spinning = false;
            return Some(self.final_reels);
        }
        None
    }

    /// Symbol index currently shown on reel `i` at spin-time `t`.
    pub fn face(&self, i: usize, t: f32) -> usize {
        if t >= STOP_AT[i] {
            self.final_reels[i] as usize
        } else {
            // Cycle fast while spinning, offset per reel so they differ.
            ((t * 18.0 + i as f32 * 2.0) as usize) % SYMBOLS.len()
        }
    }
}

fn sym(seed: &mut u32) -> u8 {
    (lcg(seed) * SYMBOLS.len() as f32) as u8 % SYMBOLS.len() as u8
}

/// How many reels match (3 = all, 2 = a pair, else 0-ish).
pub fn matches(reels: &[u8; 3]) -> usize {
    if reels[0] == reels[1] && reels[1] == reels[2] {
        3
    } else if reels[0] == reels[1] || reels[1] == reels[2] || reels[0] == reels[2] {
        2
    } else {
        0
    }
}

/// Payout multiplier for the current display number.
pub fn payout_mult(match_count: usize) -> f32 {
    match match_count {
        3 => 2.0,
        _ => 1.0,
    }
}

/// The banner message for a spin outcome.
pub fn outcome_msg(match_count: usize) -> String {
    match match_count {
        3 => "JACKPOT! x2 — the banana gods smile upon you".to_string(),
        2 => "a pair... the gods are merely amused".to_string(),
        _ => "no luck. the peel is silent".to_string(),
    }
}
