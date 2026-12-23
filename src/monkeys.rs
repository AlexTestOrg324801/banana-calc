// v8: Monkey Swarm — a troupe of bananas-bandits that raid your screen.
// Pure swarm AI (spawn, wander, steal, flee); the wiring layer spawns them
// on big results / streak milestones and paints + plays them. No audio, no
// file I/O here, test-friendly.

/// How many monkeys a full raid sends.
pub const RAID_SIZE: usize = 7;
/// Seconds a monkey hangs around before giving up and fleeing.
pub const RAID_LIFETIME: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MonkeyPhase {
    /// Swinging in from off-screen.
    Arriving,
    /// Hunting for the display.
    Hunting,
    /// Chewing digits off the display.
    Stealing,
    /// Fleeing with the loot (or empty-handed).
    Fleeing,
}

#[derive(Clone, Debug)]
pub struct Monkey {
    pub id: u32,
    pub phase: MonkeyPhase,
    /// Normalized position inside the panel (0..1).
    pub x: f32,
    pub y: f32,
    /// Wander velocity.
    pub vx: f32,
    pub vy: f32,
    /// Phase countdown / animation clock.
    pub t: f32,
    /// Bananas carried on the way out.
    pub loot: u32,
    /// Bobbing seed so the troupe doesn't move in lockstep.
    pub seed: f32,
}

pub struct Swarm {
    pub active: bool,
    pub monkeys: Vec<Monkey>,
    next_id: u32,
    seed: u32,
}

impl Default for Swarm {
    fn default() -> Self {
        Self {
            active: false,
            monkeys: Vec::new(),
            next_id: 1,
            seed: 0x9e37u32 | 1,
        }
    }
}

impl Swarm {
    fn rand(&mut self) -> f32 {
        // xorshift-ish LCG for deterministic tests.
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as f32 / 16_777_216.0).clamp(0.0, 1.0)
    }

    /// Launch a raid: `n` monkeys swing in from the edges.
    pub fn raid(&mut self, n: usize) {
        let n = n.min(RAID_SIZE);
        self.active = true;
        for _ in 0..n {
            let id = self.next_id;
            self.next_id += 1;
            let from_left = self.rand() < 0.5;
            let y0 = 0.15 + self.rand() * 0.7;
            let seed = self.rand() * 100.0;
            self.monkeys.push(Monkey {
                id,
                phase: MonkeyPhase::Arriving,
                x: if from_left { -0.05 } else { 1.05 },
                y: y0,
                vx: 0.0,
                vy: 0.0,
                t: 0.0,
                loot: 0,
                seed,
            });
        }
    }

    /// Advance the whole troupe. Returns the number of monkeys that got
    /// away with loot this step (the wiring layer chews display digits).
    pub fn step(&mut self, dt: f32) -> u32 {
        if !self.active {
            return 0;
        }
        let mut stolen = 0;
        // Pre-roll the wander randomness for this frame (avoids borrowing
        // self.monkeys and self.rand at the same time).
        let n = self.monkeys.len();
        let rolls: Vec<(bool, f32, f32)> = (0..n)
            .map(|_| (self.rand() < dt * 2.0, self.rand() - 0.5, self.rand() - 0.5))
            .collect();
        for (i, m) in self.monkeys.iter_mut().enumerate() {
            m.t += dt;
            match m.phase {
                MonkeyPhase::Arriving => {
                    // Swing toward the middle of the panel.
                    let tx = 0.5 + (m.seed % 1.0) * 0.4 - 0.2;
                    let ty = 0.3 + (m.seed * 0.7) % 0.4;
                    m.x += (tx - m.x) * dt * 2.2;
                    m.y += (ty - m.y) * dt * 2.2;
                    if m.t > 1.2 {
                        m.phase = MonkeyPhase::Hunting;
                        m.t = 0.0;
                    }
                }
                MonkeyPhase::Hunting => {
                    // Drift around; after a moment, dive for the display.
                    m.x += m.vx * dt;
                    m.y += m.vy * dt;
                    let (turn, nx, ny) = rolls[i];
                    if turn {
                        m.vx = nx * 0.5;
                        m.vy = ny * 0.5;
                    }
                    m.x = m.x.clamp(0.02, 0.98);
                    m.y = m.y.clamp(0.02, 0.98);
                    if m.t > 1.0 + (m.seed % 1.5) {
                        m.phase = MonkeyPhase::Stealing;
                        m.t = 0.0;
                        m.x = 0.5;
                        m.y = 0.22; // the display row
                    }
                }
                MonkeyPhase::Stealing => {
                    // Chewing for a beat, then bail with the goods.
                    if m.t > 0.8 {
                        m.phase = MonkeyPhase::Fleeing;
                        m.t = 0.0;
                        m.loot = 1;
                        stolen += 1;
                    }
                }
                MonkeyPhase::Fleeing => {
                    m.y -= dt * 0.9;
                    m.x += (if m.id % 2 == 0 { -1.0 } else { 1.0 }) * dt * 0.35;
                    if m.y < -0.08 || m.t > RAID_LIFETIME {
                        m.phase = MonkeyPhase::Arriving; // mark for removal below
                        m.t = -1.0;
                    }
                }
            }
        }
        self.monkeys.retain(|m| m.t >= 0.0);
        if self.monkeys.is_empty() {
            self.active = false;
        }
        stolen
    }

    /// Total loot carried by the troupe right now (for the UI banner).
    pub fn loot_total(&self) -> u32 {
        self.monkeys.iter().map(|m| m.loot).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raid_spawns_monkeys() {
        let mut s = Swarm::default();
        s.raid(RAID_SIZE);
        assert!(s.active);
        assert_eq!(s.monkeys.len(), RAID_SIZE);
    }

    #[test]
    fn raid_caps_at_raid_size() {
        let mut s = Swarm::default();
        s.raid(99);
        assert_eq!(s.monkeys.len(), RAID_SIZE);
    }

    #[test]
    fn full_raid_completes_and_clears() {
        let mut s = Swarm::default();
        s.raid(RAID_SIZE);
        let mut total_stolen = 0;
        for _ in 0..2000 {
            total_stolen += s.step(0.05);
            if !s.active {
                break;
            }
        }
        assert!(!s.active);
        assert!(s.monkeys.is_empty());
        assert_eq!(total_stolen, RAID_SIZE as u32);
    }

    #[test]
    fn idle_swarm_is_inert() {
        let mut s = Swarm::default();
        assert_eq!(s.step(0.05), 0);
        assert!(!s.active);
        assert_eq!(s.loot_total(), 0);
    }

    #[test]
    fn monkeys_stay_in_bounds_while_hunting() {
        let mut s = Swarm::default();
        s.raid(3);
        for _ in 0..40 {
            s.step(0.05);
        }
        for m in &s.monkeys {
            if m.phase == MonkeyPhase::Hunting {
                assert!(m.x >= 0.0 && m.x <= 1.0);
                assert!(m.y >= 0.0 && m.y <= 1.0);
            }
        }
    }

    #[test]
    fn loot_total_counts_carried_bananas() {
        let mut s = Swarm::default();
        s.raid(2);
        // Run until at least one monkey is fleeing with loot.
        for _ in 0..200 {
            s.step(0.05);
            if s.loot_total() > 0 {
                break;
            }
        }
        assert!(s.loot_total() > 0);
    }
}
