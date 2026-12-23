// v16: Banana Space Program — the v6 joke-rocket (hold R) gets for real. Build
// a rocket per destination, launch missions, establish colonies that pay idle
// income, and earn Golden Peels as prestige. Pure logic: a deterministic
// xorshift drives launch outcomes so it is fully testable; the wallet lives in
// the wiring layer (v16hub) which deducts costs before calling these.
use serde::{Deserialize, Serialize};

/// One destination on the campaign ladder. Legs unlock in order: you must
/// establish the previous colony before building the next rocket.
#[derive(Clone, Copy, Debug)]
pub struct Destination {
    pub name: &'static str,
    pub emoji: &'static str,
    /// Coins to build the rocket for this leg (one-time).
    pub build_cost: i64,
    /// Coins per launch attempt (each launch, established or not).
    pub launch_cost: i64,
    /// Successful launches needed to establish the colony.
    pub missions: u32,
    /// Idle coins per second once the colony is established.
    pub colony_income: i64,
    /// Golden Peels awarded on establishment (prestige currency).
    pub peel_reward: u32,
}

pub const DESTS: [Destination; 4] = [
    Destination { name: "Banana Moon", emoji: "\u{1f31a}", build_cost: 500, launch_cost: 100, missions: 3, colony_income: 2, peel_reward: 1 },
    Destination { name: "Peel Mars", emoji: "\u{1f534}", build_cost: 2000, launch_cost: 300, missions: 4, colony_income: 6, peel_reward: 2 },
    Destination { name: "Golden Belt", emoji: "\u{1f48d}", build_cost: 6000, launch_cost: 700, missions: 5, colony_income: 15, peel_reward: 3 },
    Destination { name: "Deep Fry", emoji: "\u{1f30c}", build_cost: 15000, launch_cost: 1500, missions: 6, colony_income: 40, peel_reward: 5 },
];

/// Chance (out of 100) a launch fizzles. Deterministic per seed.
const FIZZLE_PCT: u32 = 15;

// ===================== Outcome =====================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchOutcome {
    /// The rocket exploded on the pad. Cost spent, no progress.
    Fizzled,
    /// A successful launch; colony not yet established.
    Progressed,
    /// The final successful launch that established the colony.
    Established,
}

// ===================== RNG =====================

/// Tiny xorshift64* so space outcomes are deterministic and testable.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    /// Uniform in 0..n.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        self.next() % n
    }
}

// ===================== Space state =====================

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Space {
    /// Rocket built per leg.
    pub built: [bool; 4],
    /// Successful launches per leg.
    pub launched: [u32; 4],
    /// Colony established per leg.
    pub established: [bool; 4],
    /// Total launches (successful or not) — feeds the quest board.
    pub launches: u32,
    /// Golden Peels earned (prestige; shown in codex/museum).
    pub golden_peels: u32,
}

impl Space {
    /// Is leg `i` unlocked for building? Leg 0 always; leg i>0 needs the
    /// previous colony established, its rocket not yet built, and enough coins.
    pub fn can_build(&self, i: usize, coins: i64) -> bool {
        if i >= DESTS.len() || self.built[i] {
            return false;
        }
        if i > 0 && !self.established[i - 1] {
            return false;
        }
        coins >= DESTS[i].build_cost
    }

    /// Mark the rocket for leg `i` built. Caller must have verified
    /// `can_build` and deducted the coins.
    pub fn build(&mut self, i: usize) {
        if i < DESTS.len() {
            self.built[i] = true;
        }
    }

    /// Can we attempt a launch on leg `i` right now?
    pub fn can_launch(&self, i: usize, coins: i64) -> bool {
        i < DESTS.len() && self.built[i] && !self.established[i] && coins >= DESTS[i].launch_cost
    }

    /// Attempt a launch. Caller must have verified `can_launch` and deducted
    /// the launch cost. Advances the leg on success; establishes the colony on
    /// the final mission and awards Golden Peels.
    pub fn launch(&mut self, i: usize, rng: &mut Rng) -> LaunchOutcome {
        if i >= DESTS.len() || !self.built[i] || self.established[i] {
            return LaunchOutcome::Fizzled;
        }
        self.launches += 1;
        // Fizzle check (deterministic).
        if rng.below(100) < FIZZLE_PCT as u64 {
            return LaunchOutcome::Fizzled;
        }
        self.launched[i] += 1;
        let d = &DESTS[i];
        if self.launched[i] >= d.missions {
            self.established[i] = true;
            self.golden_peels += d.peel_reward;
            LaunchOutcome::Established
        } else {
            LaunchOutcome::Progressed
        }
    }

    /// Missions completed / required for leg `i` (clamped).
    pub fn mission_progress(&self, i: usize) -> (u32, u32) {
        if i >= DESTS.len() {
            return (0, 0);
        }
        (self.launched[i].min(DESTS[i].missions), DESTS[i].missions)
    }

    /// Total idle coins per second from established colonies.
    pub fn colony_income(&self) -> i64 {
        DESTS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.established[*i])
            .map(|(_, d)| d.colony_income)
            .sum()
    }

    /// Legs fully established.
    pub fn colonies(&self) -> usize {
        self.established.iter().filter(|&&e| e).count()
    }

    /// Is the whole campaign complete?
    pub fn complete(&self) -> bool {
        self.colonies() == DESTS.len()
    }
}

// ===================== Tests =====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dests_ladder_sane() {
        assert_eq!(DESTS.len(), 4);
        // Costs and income strictly increase up the ladder.
        for w in DESTS.windows(2) {
            assert!(w[1].build_cost > w[0].build_cost);
            assert!(w[1].launch_cost > w[0].launch_cost);
            assert!(w[1].colony_income >= w[0].colony_income);
        }
    }

    #[test]
    fn build_gating() {
        let sp = Space::default();
        // Leg 0 buildable if affordable; leg 1 locked until Moon established.
        assert!(sp.can_build(0, 500));
        assert!(!sp.can_build(0, 499));
        assert!(!sp.can_build(1, 99999)); // prev not established
        let mut sp = Space::default();
        sp.build(0);
        assert!(sp.built[0]);
        assert!(!sp.can_build(0, 99999)); // already built
    }

    #[test]
    fn launch_requires_built_and_affordable() {
        let sp = Space::default();
        assert!(!sp.can_launch(0, 99999)); // not built
        let mut sp = Space::default();
        sp.build(0);
        assert!(sp.can_launch(0, 100));
        assert!(!sp.can_launch(0, 99));
    }

    #[test]
    fn launch_progresses_and_establishes() {
        // Seed chosen so no fizzles occur below.
        let mut rng = Rng::new(12345);
        let mut sp = Space::default();
        sp.build(0);
        let moon = DESTS[0].missions; // 3
        let mut established = false;
        for _ in 0..moon {
            // Retry until a non-fizzle so the test is deterministic about
            // reaching establishment (fizzles just don't advance).
            let mut guard = 0;
            loop {
                let out = sp.launch(0, &mut rng);
                guard += 1;
                if out != LaunchOutcome::Fizzled {
                    if out == LaunchOutcome::Established {
                        established = true;
                    }
                    break;
                }
                assert!(guard < 1000, "too many fizzles");
            }
        }
        assert!(established);
        assert!(sp.established[0]);
        assert_eq!(sp.golden_peels, DESTS[0].peel_reward);
        assert_eq!(sp.colonies(), 1);
    }

    #[test]
    fn fizzle_is_possible_and_deterministic() {
        // Same seed => same outcome sequence.
        let mut a = Rng::new(777);
        let mut b = Rng::new(777);
        for _ in 0..50 {
            assert_eq!(a.below(100), b.below(100));
        }
        // Across many seeds, some launches fizzle (FIZZLE_PCT=15 > 0).
        let mut saw_fizzle = false;
        for seed in 0..200u64 {
            let mut rng = Rng::new(seed);
            let mut sp = Space::default();
            sp.build(0);
            if sp.launch(0, &mut rng) == LaunchOutcome::Fizzled {
                saw_fizzle = true;
                break;
            }
        }
        assert!(saw_fizzle, "expected at least one fizzle across seeds");
    }

    #[test]
    fn colony_income_sums_established() {
        let mut sp = Space::default();
        assert_eq!(sp.colony_income(), 0);
        sp.established[0] = true;
        sp.established[2] = true;
        assert_eq!(sp.colony_income(), DESTS[0].colony_income + DESTS[2].colony_income);
    }

    #[test]
    fn mission_progress_clamps() {
        let mut sp = Space::default();
        sp.build(0);
        sp.launched[0] = 99;
        let (cur, req) = sp.mission_progress(0);
        assert_eq!(cur, DESTS[0].missions);
        assert_eq!(req, DESTS[0].missions);
    }

    #[test]
    fn complete_when_all_colonies() {
        let mut sp = Space::default();
        assert!(!sp.complete());
        for i in 0..4 {
            sp.established[i] = true;
        }
        assert!(sp.complete());
        assert_eq!(sp.colonies(), 4);
    }

    #[test]
    fn launches_counter_increments() {
        let mut rng = Rng::new(42);
        let mut sp = Space::default();
        sp.build(0);
        let before = sp.launches;
        sp.launch(0, &mut rng);
        assert_eq!(sp.launches, before + 1);
    }
}
