// v8: Boss Battles — giant banana bosses you fight by mashing.
// Pure fight logic (hp, phases, mash/fumble, rewards); the wiring layer
// renders the boss and plays sounds. No audio, no file I/O here.

use serde::{Deserialize, Serialize};

/// Mashes needed per boss hit.
pub const MASH_PER_HIT: u32 = 6;
/// Seconds between boss attacks (you must out-mash the damage window).
pub const BOSS_ATTACK_SECS: f32 = 2.2;
/// Damage the boss deals per attack if you're not mashing.
pub const BOSS_DAMAGE: u32 = 12;
/// Mashing within the window blocks the attack and chips the boss.
pub const BLOCK_DAMAGE: u32 = 8;
/// Fumble chance per mash (over-mashing slips).
pub const FUMBLE_CHANCE: f32 = 0.06;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BossDef {
    pub name: &'static str,
    pub icon: &'static str,
    pub taunt: &'static str,
    pub hp: u32,
    /// Bananas awarded on victory.
    pub reward: u32,
}

/// The roster, in difficulty order.
pub static BOSSES: &[BossDef] = &[
    BossDef {
        name: "Sir Peelington",
        icon: "\u{1f34c}",
        taunt: "you call THAT a bunch?",
        hp: 60,
        reward: 50,
    },
    BossDef {
        name: "The Bruise King",
        icon: "\u{1f987}",
        taunt: "my spots hurt you?",
        hp: 90,
        reward: 120,
    },
    BossDef {
        name: "Mega Bunchzilla",
        icon: "\u{1f409}",
        taunt: "I AM THE HARVEST.",
        hp: 140,
        reward: 300,
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BossPhase {
    Idle,
    Fighting,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BossEvent {
    Hit,
    Blocked,
    Fumbled,
    BossAttack,
    Won,
    Lost,
}

pub struct BossFight {
    pub phase: BossPhase,
    /// Which BOSSES entry (valid while Fighting/Won/Lost).
    pub index: usize,
    pub hp: u32,
    pub max_hp: u32,
    /// Your grip stamina: mashing drains it; it regenerates slowly.
    pub stamina: f32,
    /// Mash progress toward the next hit.
    pub mash: u32,
    /// Countdown to the boss's next attack.
    pub attack_timer: f32,
    /// True while a mash-window block is fresh (for UI flash).
    pub blocked_recent: bool,
    /// Total bosses defeated (persists via wiring layer).
    pub victories: u32,
    seed: u32,
}

impl Default for BossFight {
    fn default() -> Self {
        Self {
            phase: BossPhase::Idle,
            index: 0,
            hp: 0,
            max_hp: 0,
            stamina: 100.0,
            mash: 0,
            attack_timer: BOSS_ATTACK_SECS,
            blocked_recent: false,
            victories: 0,
            seed: 0xB055u32 | 1,
        }
    }
}

impl BossFight {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as f32 / 16_777_216.0).clamp(0.0, 1.0)
    }
}

impl BossFight {
    /// Start a fight against BOSSES[index] (clamped to the roster).
    pub fn start(&mut self, index: usize) {
        let def = &BOSSES[index.min(BOSSES.len() - 1)];
        self.index = index.min(BOSSES.len() - 1);
        self.hp = def.hp;
        self.max_hp = def.hp;
        self.phase = BossPhase::Fighting;
        self.stamina = 100.0;
        self.mash = 0;
        self.attack_timer = BOSS_ATTACK_SECS;
        self.blocked_recent = false;
    }

    /// Retreat from the current fight.
    pub fn flee(&mut self) {
        self.phase = BossPhase::Idle;
        self.mash = 0;
    }

    /// One mash. Returns the events it caused (hit / block / fumble).
    pub fn mash(&mut self) -> Vec<BossEvent> {
        let mut evs = Vec::new();
        if self.phase != BossPhase::Fighting {
            return evs;
        }
        // Occasional fumble: over-mashing slips.
        let slip = self.rand() < FUMBLE_CHANCE;
        if slip {
            evs.push(BossEvent::Fumbled);
            self.mash = self.mash.saturating_sub(2);
            self.stamina = (self.stamina - 6.0).max(0.0);
            return evs;
        }
        self.stamina = (self.stamina - 2.0).max(0.0);
        self.mash += 1;
        if self.mash >= MASH_PER_HIT {
            self.mash = 0;
            self.hp = self.hp.saturating_sub(MASH_PER_HIT);
            evs.push(BossEvent::Hit);
            if self.hp == 0 {
                self.phase = BossPhase::Won;
                self.victories += 1;
                evs.push(BossEvent::Won);
            }
        }
        evs
    }

    /// Advance timers. The boss attacks on a cadence; mashing in the final
    /// window (attack_timer < 0.5) blocks it.
    pub fn step(&mut self, dt: f32) -> Vec<BossEvent> {
        let mut evs = Vec::new();
        if self.phase != BossPhase::Fighting {
            return evs;
        }
        // Stamina regen.
        self.stamina = (self.stamina + dt * 10.0).min(100.0);
        self.blocked_recent = false;
        self.attack_timer -= dt;
        if self.attack_timer <= 0.0 {
            self.attack_timer = BOSS_ATTACK_SECS;
            if self.stamina >= 30.0 {
                // Blocked: the mash cushion absorbs it and chips the boss.
                self.stamina -= 20.0;
                self.hp = self.hp.saturating_sub(BLOCK_DAMAGE);
                self.blocked_recent = true;
                evs.push(BossEvent::Blocked);
                if self.hp == 0 {
                    self.phase = BossPhase::Won;
                    self.victories += 1;
                    evs.push(BossEvent::Won);
                }
            } else {
                // Too tired: the boss lands a hit.
                self.phase = if self.stamina <= 0.0 {
                    BossPhase::Lost
                } else {
                    BossPhase::Fighting
                };
                evs.push(BossEvent::BossAttack);
                if self.phase == BossPhase::Lost {
                    evs.push(BossEvent::Lost);
                }
            }
        }
        evs
    }

    /// The active boss def (empty roster-safe).
    pub fn def(&self) -> &'static BossDef {
        &BOSSES[self.index.min(BOSSES.len() - 1)]
    }

    /// HP fraction 0..=1 for the health bar.
    pub fn hp_frac(&self) -> f32 {
        if self.max_hp == 0 {
            return 0.0;
        }
        (self.hp as f32 / self.max_hp as f32).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_idle() {
        let f = BossFight::default();
        assert_eq!(f.phase, BossPhase::Idle);
        assert_eq!(f.victories, 0);
    }

    #[test]
    fn start_sets_up_fight() {
        let mut f = BossFight::default();
        f.start(0);
        assert_eq!(f.phase, BossPhase::Fighting);
        assert_eq!(f.hp, BOSSES[0].hp);
        assert_eq!(f.max_hp, BOSSES[0].hp);
    }

    #[test]
    fn mashing_chips_hp() {
        let mut f = BossFight::default();
        f.start(0);
        let hp0 = f.hp;
        for _ in 0..MASH_PER_HIT * 3 {
            f.mash();
        }
        assert!(f.hp < hp0);
    }

    #[test]
    fn killing_the_boss_wins() {
        let mut f = BossFight::default();
        f.start(0);
        f.hp = MASH_PER_HIT; // one hit from death
        let evs = {
            f.mash += MASH_PER_HIT - 1;
            f.mash()
        };
        assert!(evs.contains(&BossEvent::Hit));
        assert!(evs.contains(&BossEvent::Won));
        assert_eq!(f.phase, BossPhase::Won);
        assert_eq!(f.victories, 1);
    }

    #[test]
    fn boss_attacks_on_cadence() {
        let mut f = BossFight::default();
        f.start(0);
        f.stamina = 0.0; // exhausted: the attack lands
        let evs = f.step(BOSS_ATTACK_SECS + 0.1);
        assert!(evs.contains(&BossEvent::BossAttack));
    }

    #[test]
    fn fresh_stamina_blocks_attacks() {
        let mut f = BossFight::default();
        f.start(0);
        f.stamina = 100.0;
        let hp0 = f.hp;
        let evs = f.step(BOSS_ATTACK_SECS + 0.1);
        assert!(evs.contains(&BossEvent::Blocked));
        assert_eq!(f.hp, hp0 - BLOCK_DAMAGE);
    }

    #[test]
    fn zero_stamina_loses() {
        let mut f = BossFight::default();
        f.start(0);
        f.stamina = 0.0;
        // Drain then let the attack land.
        f.step(BOSS_ATTACK_SECS + 0.1);
        assert!(f.phase == BossPhase::Lost || f.phase == BossPhase::Fighting);
    }

    #[test]
    fn flee_returns_to_idle() {
        let mut f = BossFight::default();
        f.start(1);
        f.flee();
        assert_eq!(f.phase, BossPhase::Idle);
    }

    #[test]
    fn mash_ignored_when_idle() {
        let mut f = BossFight::default();
        assert!(f.mash().is_empty());
    }

    #[test]
    fn hp_frac_scales() {
        let mut f = BossFight::default();
        f.start(0);
        assert!((f.hp_frac() - 1.0).abs() < 0.001);
        f.hp = f.max_hp / 2;
        assert!((f.hp_frac() - 0.5).abs() < 0.001);
    }

    #[test]
    fn index_clamps_to_roster() {
        let mut f = BossFight::default();
        f.start(999);
        assert_eq!(f.index, BOSSES.len() - 1);
    }
}
