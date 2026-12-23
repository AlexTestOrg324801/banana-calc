// v13: Monkey Tower Defense \u{1f412} — the Monkey Swarm has been raiding
// this calculator since v2. Now it has a reason: your Tycoon empire.
// Monkeys march down four lanes toward the peel base; you spend coins on
// towers (peel slingers, butter barricades, golden cannons) to stop them.
// Fail a wave and the survivors raid the Tycoon vault.
use crate::economy::Wallet;

pub const LANES: usize = 4;
pub const COLS: usize = 7;
/// Field width in cell units (monkeys spawn at COLS, walk toward 0).
pub const FIELD_W: f32 = 7.0;
pub const BASE_HP: u32 = 20;
/// Waves between golden-peel milestones.
pub const PEEL_MILESTONE: u32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TowerKind {
    Slinger = 0,
    Butter = 1,
    Cannon = 2,
}

impl TowerKind {
    pub const ALL: [TowerKind; 3] = [
        TowerKind::Slinger,
        TowerKind::Butter,
        TowerKind::Cannon,
    ];
    pub fn cost(self) -> i64 {
        match self {
            TowerKind::Slinger => 100,
            TowerKind::Butter => 150,
            TowerKind::Cannon => 400,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            TowerKind::Slinger => "Peel Slinger",
            TowerKind::Butter => "Butter Barricade",
            TowerKind::Cannon => "Golden Cannon",
        }
    }
    pub fn glyph(self) -> &'static str {
        match self {
            TowerKind::Slinger => "\u{1f35b}",
            TowerKind::Butter => "\u{1f9c8}",
            TowerKind::Cannon => "\u{1f4b0}",
        }
    }
    /// Seconds between shots.
    pub fn cooldown(self) -> f32 {
        match self {
            TowerKind::Slinger => 0.9,
            TowerKind::Butter => 1.2,
            TowerKind::Cannon => 1.6,
        }
    }
    pub fn damage(self) -> u32 {
        match self {
            TowerKind::Slinger => 1,
            TowerKind::Butter => 0,
            TowerKind::Cannon => 3,
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Monkey {
    pub lane: usize,
    /// Position in cell units; walks from FIELD_W toward 0.
    pub x: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub speed: f32,
    /// Seconds of butter-slow remaining.
    pub slow: f32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Tower {
    pub lane: usize,
    pub col: usize,
    pub kind: TowerKind,
    cd: f32,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct TD {
    /// Wave currently being played (or last completed). 0 = never played.
    pub wave: u32,
    pub base_hp: u32,
    pub towers: Vec<Tower>,
    pub monkeys: Vec<Monkey>,
    /// Monkeys still queued to spawn this wave.
    pub spawn_left: u32,
    spawn_t: f32,
    /// True while a wave is in progress.
    pub running: bool,
    pub score: u64,
    pub kills: u64,
    pub best_wave: u32,
    seed: u32,
}

/// Events emitted by step() so fx/UI can react (sound, toasts, vault raids).
#[derive(Default)]
pub struct TDEvents {
    pub shots: u32,
    pub buttered: u32,
    pub killed: u32,
    pub leaked: u32,
    pub wave_cleared: bool,
    pub base_failed: bool,
}

pub fn monkey_count(wave: u32) -> u32 {
    3 + 2 * wave
}

pub fn monkey_hp(wave: u32) -> u32 {
    1 + wave / 3
}

pub fn wave_reward(wave: u32) -> i64 {
    25 + 15 * wave as i64
}

impl Default for TD {
    fn default() -> Self {
        Self::new()
    }
}

impl TD {
    pub fn new() -> Self {
        Self {
            wave: 0,
            base_hp: BASE_HP,
            towers: Vec::new(),
            monkeys: Vec::new(),
            spawn_left: 0,
            spawn_t: 0.0,
            running: false,
            score: 0,
            kills: 0,
            best_wave: 0,
            seed: 0xdead_beef,
        }
    }

    /// Begin the next wave. False when one is already running.
    pub fn start_wave(&mut self) -> bool {
        if self.running || !self.monkeys.is_empty() {
            return false;
        }
        self.wave += 1;
        if self.wave > self.best_wave {
            self.best_wave = self.wave;
        }
        self.spawn_left = monkey_count(self.wave);
        self.spawn_t = 0.3;
        self.running = true;
        true
    }

    /// Place a tower, paying from the wallet. False when occupied/unaffordable.
    pub fn place_paid(&mut self, lane: usize, col: usize, kind: TowerKind, wallet: &mut Wallet) -> bool {
        if lane >= LANES || col >= COLS - 1 {
            return false;
        }
        if self.towers.iter().any(|t| t.lane == lane && t.col == col) {
            return false;
        }
        if !wallet.spend(kind.cost()) {
            return false;
        }
        self.towers.push(Tower {
            lane,
            col,
            kind,
            cd: 0.0,
        });
        true
    }

    /// Sell (refund half) the tower at a cell; returns coins refunded.
    pub fn sell_at(&mut self, lane: usize, col: usize, wallet: &mut Wallet) -> i64 {
        if let Some(pos) = self
            .towers
            .iter()
            .position(|t| t.lane == lane && t.col == col)
        {
            let kind = self.towers.remove(pos).kind;
            let refund = kind.cost() / 2;
            wallet.earn(refund);
            return refund;
        }
        0
    }

    fn rand_f32(&mut self) -> f32 {
        crate::ninja::next_u32(&mut self.seed) as f32 / u32::MAX as f32
    }

    /// Advance the battle. Returns events for fx/UI.
    pub fn step(&mut self, dt: f32) -> TDEvents {
        let mut ev = TDEvents::default();
        if !self.running {
            return ev;
        }

        // Spawn queued monkeys.
        if self.spawn_left > 0 {
            self.spawn_t -= dt;
            if self.spawn_t <= 0.0 {
                let hp = monkey_hp(self.wave);
                let speed = (0.55 + self.wave as f32 * 0.02).min(1.2);
                let lane = (self.rand_f32() * LANES as f32) as usize % LANES;
                self.monkeys.push(Monkey {
                    lane,
                    x: FIELD_W,
                    hp,
                    max_hp: hp,
                    speed,
                    slow: 0.0,
                });
                self.spawn_left -= 1;
                self.spawn_t = (1.2 - self.wave as f32 * 0.05).max(0.4);
            }
        }

        // Move monkeys; handle leaks and slow timers.
        let mut leaked = 0;
        let mut i = 0;
        while i < self.monkeys.len() {
            {
                let m = &mut self.monkeys[i];
                if m.slow > 0.0 {
                    m.slow -= dt;
                }
                let rate = if m.slow > 0.0 { 0.5 } else { 1.0 };
                m.x -= m.speed * rate * dt;
            }
            if self.monkeys[i].x < 0.0 {
                leaked += 1;
                self.monkeys.remove(i);
            } else {
                i += 1;
            }
        }
        ev.leaked = leaked;
        if leaked > 0 {
            self.base_hp = self.base_hp.saturating_sub(leaked);
        }

        // Towers fire at the nearest monkey in their lane.
        for ti in 0..self.towers.len() {
            self.towers[ti].cd -= dt;
            if self.towers[ti].cd > 0.0 {
                continue;
            }
            let lane = self.towers[ti].lane;
            // Nearest (lowest x) live monkey in this lane.
            let mut target: Option<usize> = None;
            let mut best_x = f32::MAX;
            for (mi, m) in self.monkeys.iter().enumerate() {
                if m.lane == lane && m.hp > 0 && m.x < best_x {
                    best_x = m.x;
                    target = Some(mi);
                }
            }
            let Some(mi) = target else { continue };
            let kind = self.towers[ti].kind;
            self.towers[ti].cd = kind.cooldown();
            ev.shots += 1;
            if kind == TowerKind::Butter {
                self.monkeys[mi].slow = 1.5;
                ev.buttered += 1;
            } else {
                let m = &mut self.monkeys[mi];
                m.hp = m.hp.saturating_sub(kind.damage());
                if m.hp == 0 {
                    ev.killed += 1;
                    self.score += 10;
                    self.kills += 1;
                }
            }
        }
        self.monkeys.retain(|m| m.hp > 0);

        // Base failure ends the wave immediately.
        if self.base_hp == 0 {
            self.running = false;
            self.monkeys.clear();
            self.spawn_left = 0;
            ev.base_failed = true;
            return ev;
        }

        // Wave cleared?
        if self.spawn_left == 0 && self.monkeys.is_empty() {
            self.running = false;
            ev.wave_cleared = true;
        }
        ev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wallet(coins: i64) -> Wallet {
        let mut w = Wallet::new();
        w.earn(coins);
        w
    }

    #[test]
    fn fresh_td_is_idle() {
        let td = TD::new();
        assert!(!td.running);
        assert_eq!(td.base_hp, BASE_HP);
        assert_eq!(td.wave, 0);
    }

    #[test]
    fn start_wave_spawns_all_over_time() {
        let mut td = TD::new();
        assert!(td.start_wave());
        assert!(!td.start_wave()); // can't double-start
        for _ in 0..2000 {
            td.step(0.05);
            if !td.running && td.monkeys.is_empty() {
                break;
            }
            // No towers: everything leaks.
        }
        assert_eq!(td.kills, 0);
        assert!(td.base_hp < BASE_HP); // leaked monkeys damaged the base
    }

    #[test]
    fn slinger_kills_monkeys() {
        let mut td = TD::new();
        let mut w = wallet(1000);
        assert!(td.place_paid(0, 3, TowerKind::Slinger, &mut w));
        assert_eq!(w.coins, 900);
        assert!(td.start_wave());
        let mut killed = 0;
        for _ in 0..4000 {
            let ev = td.step(0.05);
            killed += ev.killed;
            if !td.running {
                break;
            }
        }
        // One slinger in one lane can't stop all four lanes, but it must
        // have killed at least one monkey.
        assert!(killed >= 1);
        assert!(td.score > 0);
    }

    #[test]
    fn butter_slows_monkeys() {
        let mut td = TD::new();
        let mut w = wallet(1000);
        assert!(td.place_paid(1, 2, TowerKind::Butter, &mut w));
        assert!(td.start_wave());
        let mut buttered = 0;
        for _ in 0..4000 {
            let ev = td.step(0.05);
            buttered += ev.buttered;
            if !td.running {
                break;
            }
        }
        assert!(buttered >= 1);
    }

    #[test]
    fn placement_rules() {
        let mut td = TD::new();
        let mut w = wallet(1000);
        assert!(td.place_paid(0, 0, TowerKind::Slinger, &mut w));
        // Same cell occupied.
        assert!(!td.place_paid(0, 0, TowerKind::Slinger, &mut w));
        // Spawn column is off-limits.
        assert!(!td.place_paid(0, COLS - 1, TowerKind::Slinger, &mut w));
        // Out of lanes.
        assert!(!td.place_paid(LANES, 0, TowerKind::Slinger, &mut w));
        // Broke.
        let mut poor = wallet(0);
        assert!(!td.place_paid(2, 2, TowerKind::Cannon, &mut poor));
    }

    #[test]
    fn sell_refunds_half() {
        let mut td = TD::new();
        let mut w = wallet(1000);
        td.place_paid(0, 0, TowerKind::Cannon, &mut w);
        assert_eq!(w.coins, 600);
        let refund = td.sell_at(0, 0, &mut w);
        assert_eq!(refund, 200);
        assert_eq!(w.coins, 800);
        assert!(td.towers.is_empty());
    }

    #[test]
    fn base_failure_clears_field() {
        let mut td = TD::new();
        td.base_hp = 1;
        assert!(td.start_wave());
        let mut failed = false;
        for _ in 0..4000 {
            let ev = td.step(0.05);
            if ev.base_failed {
                failed = true;
                break;
            }
        }
        assert!(failed);
        assert!(!td.running);
        assert!(td.monkeys.is_empty());
    }

    #[test]
    fn defended_wave_clears_and_pays() {
        let mut td = TD::new();
        let mut w = wallet(10_000);
        // Wall of slingers, one per lane, early columns.
        for lane in 0..LANES {
            assert!(td.place_paid(lane, 1, TowerKind::Slinger, &mut w));
            assert!(td.place_paid(lane, 2, TowerKind::Slinger, &mut w));
        }
        assert!(td.start_wave());
        let mut cleared = false;
        for _ in 0..8000 {
            let ev = td.step(0.05);
            if ev.wave_cleared {
                cleared = true;
                break;
            }
            if ev.base_failed {
                break;
            }
        }
        assert!(cleared);
        assert_eq!(td.wave, 1);
        assert_eq!(td.kills, monkey_count(1) as u64);
        assert_eq!(wave_reward(1), 40);
    }

    #[test]
    fn deterministic_spawns() {
        let mut a = TD::new();
        let mut b = TD::new();
        a.start_wave();
        b.start_wave();
        for _ in 0..100 {
            a.step(0.05);
            b.step(0.05);
        }
        assert_eq!(a.monkeys.len(), b.monkeys.len());
        for (m1, m2) in a.monkeys.iter().zip(b.monkeys.iter()) {
            assert_eq!(m1.lane, m2.lane);
            assert!((m1.x - m2.x).abs() < 1e-6);
        }
    }

    #[test]
    fn scaling_curves_sane() {
        assert_eq!(monkey_count(1), 5);
        assert_eq!(monkey_hp(1), 1);
        assert_eq!(monkey_hp(3), 2);
        assert_eq!(monkey_hp(6), 3);
        assert_eq!(wave_reward(2), 55);
        assert_eq!(PEEL_MILESTONE, 5);
    }
}