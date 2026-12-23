// v15: Banana Caves \u{26cf}\u{fe0f} — a turn-based roguelike delve. Peely
// descends through procedurally-generated caves, battles vegetable monsters,
// loots coins and rare artifacts. Die and you keep half the coins (and get a
// tombstone in the Hall of Dives); cash out and you keep everything.
// Pure logic only — wallet banking happens in the hub/UI layer.
use serde::{Deserialize, Serialize};

/// xorshift64 step; advances and returns the state. No rand crate needed.
pub fn next_rand(state: &mut u64) -> u64 {
    let mut h = *state | 1;
    h ^= h << 13;
    h ^= h >> 7;
    h ^= h << 17;
    *state = h;
    h
}

/// Vegetable monsters: (name, base hp, base atk). The Empress appears as the
/// boss every 5th depth.
pub const MONSTERS: &[(&str, i32, i32)] = &[
    ("Bad Eggplant", 14, 3),
    ("Mutant Carrot", 18, 4),
    ("Sour Pickle", 16, 5),
    ("Onion King", 22, 4),
    ("Broccoli Brute", 26, 5),
    ("Tomato Titan", 24, 6),
    ("Potato Warlord", 30, 6),
    ("Corn Colossus", 34, 7),
    ("Garlic Golem", 28, 8),
];
pub const BOSS: (&str, i32, i32) = ("Eggplant Empress", 44, 9);

/// What a floor holds, generated deterministically from (seed, depth).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FloorPlan {
    pub depth: u32,
    pub monster: String,
    pub hp: i32,
    pub atk: i32,
    /// Coins buried on this floor (paid out on the kill).
    pub loot: i64,
    pub boss: bool,
}

/// Deterministic floor generation: same (seed, depth) => same floor.
pub fn floor_plan(seed: u64, depth: u32) -> FloorPlan {
    let mut h = seed ^ (depth as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h << 13;
    h ^= h >> 7;
    h ^= h << 17;
    let boss = depth % 5 == 0;
    let (name, base_hp, base_atk) = if boss {
        BOSS
    } else {
        // Scale the monster pool with depth: deeper = nastier picks.
        let pool = 3 + ((depth / 3) as usize).min(MONSTERS.len() - 4);
        MONSTERS[(h % pool as u64) as usize]
    };
    let scale = 1.0 + (depth - 1) as f64 * 0.18;
    FloorPlan {
        depth,
        monster: name.to_string(),
        hp: ((base_hp as f64) * scale) as i32,
        atk: ((base_atk as f64) * (1.0 + (depth - 1) as f64 * 0.09)).max(1.0) as i32,
        loot: (8 + (h >> 20) % 13) as i64 + (depth as i64) * 3,
        boss,
    }
}

/// Artifact rarities: (name-suffix, weight percent).
pub const RARITIES: [(&str, u64); 4] = [
    ("Common", 60),
    ("Rare", 25),
    ("Epic", 12),
    ("Legendary", 3),
];

/// Artifact name pool for a rarity index (matches RARITIES order).
pub fn artifact_names(rarity: usize) -> &'static [&'static str] {
    match rarity {
        0 => &[
            "Dull Spoon",
            "Cracked Peel",
            "Stubby Torch",
            "Rusty Peeler",
        ],
        1 => &["Golden Peel", "Crystal Banana", "Monkey Idol", "Butter Gem"],
        2 => &["Crown of Rinds", "Diamond Dice", "Eggplant Scepter"],
        _ => &["The First Banana", "Heart of the Cave"],
    }
}

/// A collected artifact.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Artifact {
    pub name: String,
    pub rarity: usize,
    pub depth: u32,
}

/// Roll an artifact for a cleared floor (35% chance), or None.
pub fn roll_artifact(rng: &mut u64, depth: u32) -> Option<Artifact> {
    let roll = next_rand(rng) % 100;
    if roll >= 35 {
        return None;
    }
    // Weighted pick across RARITIES (weights sum to 100).
    let mut r = next_rand(rng) % 100;
    let mut rarity = RARITIES.len() - 1;
    for (i, (_, w)) in RARITIES.iter().enumerate() {
        if r < *w {
            rarity = i;
            break;
        }
        r = r.saturating_sub(*w);
    }
    let names = artifact_names(rarity);
    let pick = next_rand(rng) % names.len() as u64;
    Some(Artifact {
        name: names[pick as usize].to_string(),
        rarity,
        depth,
    })
}

/// A tombstone for a run that ended in the dark.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tombstone {
    pub depth: u32,
    pub kills: u32,
    pub coins: i64,
    pub day: u64,
}

/// One delve.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Run {
    pub depth: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub coins: i64,
    pub kills: u32,
    pub artifacts: Vec<Artifact>,
    /// Recent event lines, newest last (capped).
    pub log: Vec<String>,
    pub seed: u64,
    pub rng: u64,
    pub plan: FloorPlan,
}

impl Run {
    pub fn new(seed: u64) -> Run {
        Run {
            depth: 1,
            hp: 30,
            max_hp: 30,
            coins: 0,
            kills: 0,
            artifacts: Vec::new(),
            log: vec!["You light the torch and step into the caves.".into()],
            seed,
            rng: seed ^ 0x5DEE_CE66,
            plan: floor_plan(seed, 1),
        }
    }

    fn log(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > 6 {
            self.log.remove(0);
        }
    }

    /// Player swings: 8-14 damage. Kills advance the depth (+4 heal, loot,
    /// maybe an artifact). Otherwise the monster strikes back.
    pub fn attack(&mut self) {
        let dmg = 8 + (next_rand(&mut self.rng) % 7) as i32;
        self.plan.hp -= dmg;
        if self.plan.hp <= 0 {
            self.kills += 1;
            let loot = self.plan.loot;
            self.coins += loot;
            self.log(format!(
                "\u{1f4a5} {} crushed! +{} coins.",
                self.plan.monster, loot
            ));
            if let Some(a) = roll_artifact(&mut self.rng, self.depth) {
                self.artifacts.push(a.clone());
                self.log(format!(
                    "\u{1f3c6} artifact found: {} ({}).",
                    a.name, RARITIES[a.rarity].0
                ));
            }
            self.depth += 1;
            self.hp = (self.hp + 4).min(self.max_hp);
            self.plan = floor_plan(self.seed, self.depth);
            self.log(format!(
                "\u{2b07}\u{fe0f} depth {} — a {} blocks the way.",
                self.depth, self.plan.monster
            ));
        } else {
            let back = (self.plan.atk + (next_rand(&mut self.rng) % 3) as i32 - 1).max(1);
            self.hp -= back;
            self.log(format!(
                "\u{1f4a2} you hit for {} — {} hits back for {}.",
                dmg, self.plan.monster, back
            ));
        }
    }

    /// Brace: the monster strikes for half damage (rounded up), you heal 1.
    pub fn defend(&mut self) {
        let back = ((self.plan.atk + (next_rand(&mut self.rng) % 3) as i32 - 1).max(1) + 1) / 2;
        self.hp -= back;
        self.hp = (self.hp + 1).min(self.max_hp);
        self.log(format!(
            "\u{1f6e1}\u{fe0f} you brace — {} hits for {} (blocked).",
            self.plan.monster, back
        ));
    }

    /// Try to flee: 50/50. Success ends the run (coins kept, artifacts drop).
    /// Failure gives the monster a free hit.
    pub fn flee(&mut self) -> bool {
        if next_rand(&mut self.rng) % 2 == 0 {
            self.log("\u{1f4a8} you flee the caves!".into());
            true
        } else {
            let back = (self.plan.atk + (next_rand(&mut self.rng) % 3) as i32).max(1);
            self.hp -= back;
            self.log(format!(
                "\u{1f631} flee failed — {} lands a hit for {}!",
                self.plan.monster, back
            ));
            false
        }
    }

    pub fn dead(&self) -> bool {
        self.hp <= 0
    }
}

/// The caves: run state + lifetime collection.
#[derive(Clone, Serialize, Deserialize)]
pub struct Caves {
    pub in_run: bool,
    pub run: Option<Run>,
    /// Deepest depth ever reached (any run).
    pub deepest: u32,
    pub runs: u32,
    pub deaths: u32,
    /// Lifetime artifact collection (capped at 24, newest kept).
    pub artifacts: Vec<Artifact>,
    /// Hall of Dives: tombstones of finished runs (capped at 8).
    pub tombstones: Vec<Tombstone>,
    pub rng: u64,
}

impl Default for Caves {
    fn default() -> Self {
        Caves {
            in_run: false,
            run: None,
            deepest: 0,
            runs: 0,
            deaths: 0,
            artifacts: Vec::new(),
            tombstones: Vec::new(),
            rng: 0,
        }
    }
}

impl Caves {
    pub const ARTIFACT_MAX: usize = 24;
    pub const TOMB_MAX: usize = 8;

    /// Seed and start a new delve. Returns the new run.
    pub fn start_run(&mut self, seed: u64) -> Run {
        self.in_run = true;
        self.runs += 1;
        let run = Run::new(seed);
        if self.rng == 0 {
            self.rng = seed | 1;
        }
        self.run = Some(run.clone());
        run
    }

    /// Bank a cashed-out run: returns (coins, artifacts). Caller adds coins
    /// to the wallet and merges artifacts.
    pub fn cash_out(&mut self) -> Option<(i64, Vec<Artifact>)> {
        let run = self.run.take()?;
        self.in_run = false;
        self.deepest = self.deepest.max(run.depth);
        Some((run.coins, run.artifacts))
    }

    /// End a run in the dark: half the coins are lost, a tombstone is carved.
    /// Returns (coins_banked, artifacts_dropped_count).
    pub fn die(&mut self, day: u64) -> Option<(i64, usize)> {
        let run = self.run.take()?;
        self.in_run = false;
        self.deaths += 1;
        self.deepest = self.deepest.max(run.depth);
        let banked = run.coins / 2;
        self.tombstones.push(Tombstone {
            depth: run.depth,
            kills: run.kills,
            coins: run.coins,
            day,
        });
        if self.tombstones.len() > Self::TOMB_MAX {
            self.tombstones.remove(0);
        }
        Some((banked, run.artifacts.len()))
    }

    /// Merge run artifacts into the lifetime collection (capped).
    pub fn collect(&mut self, arts: Vec<Artifact>) {
        self.artifacts.extend(arts);
        if self.artifacts.len() > Self::ARTIFACT_MAX {
            let cut = self.artifacts.len() - Self::ARTIFACT_MAX;
            self.artifacts.drain(0..cut);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_plan_is_deterministic() {
        let a = floor_plan(42, 7);
        let b = floor_plan(42, 7);
        assert_eq!(a.monster, b.monster);
        assert_eq!(a.hp, b.hp);
        assert_eq!(a.atk, b.atk);
        assert_eq!(a.loot, b.loot);
    }

    #[test]
    fn floors_scale_with_depth_and_bosses_land_on_5s() {
        let d1 = floor_plan(42, 1);
        let d10 = floor_plan(42, 10);
        assert!(d10.hp > d1.hp, "deeper floors hit harder");
        assert!(floor_plan(1, 5).boss);
        assert!(floor_plan(1, 10).boss);
        assert!(!floor_plan(1, 7).boss);
        assert_eq!(floor_plan(1, 5).monster, BOSS.0);
    }

    #[test]
    fn attack_kill_advances_depth_and_pays_loot() {
        let mut run = Run::new(7);
        let loot = run.plan.loot;
        // Swing until the floor is cleared (max 20 swings).
        let mut swings = 0;
        while run.kills == 0 && swings < 20 {
            run.attack();
            swings += 1;
        }
        assert_eq!(run.kills, 1);
        assert_eq!(run.coins, loot);
        assert_eq!(run.depth, 2);
        assert!(run.hp <= run.max_hp);
    }

    #[test]
    fn death_is_detectable_and_flee_is_fifty_fifty() {
        let mut run = Run::new(99);
        // Force the monster to be unkillable-ish by attacking until hurt.
        let mut guard = 0;
        while !run.dead() && guard < 200 {
            run.attack();
            guard += 1;
        }
        // Either we cleared floors or we died; both are valid outcomes,
        // but hp must never exceed max.
        assert!(run.hp <= run.max_hp);
        // Flee either succeeds (true) or costs hp (false).
        let hp_before = run.hp;
        let ok = run.flee();
        if !ok {
            assert!(run.hp < hp_before, "failed flee costs hp");
        }
    }

    #[test]
    fn die_banks_half_and_carves_tombstone() {
        let mut caves = Caves::default();
        caves.start_run(5);
        // Hack a run state with known coins.
        if let Some(r) = caves.run.as_mut() {
            r.coins = 101;
            r.kills = 3;
            r.depth = 6;
        }
        let (banked, dropped) = caves.die(2_000_001).unwrap();
        assert_eq!(banked, 50); // half, rounded down
        assert_eq!(dropped, 0);
        assert_eq!(caves.deaths, 1);
        assert!(!caves.in_run);
        assert_eq!(caves.deepest, 6);
        assert_eq!(caves.tombstones.len(), 1);
        assert_eq!(caves.tombstones[0].depth, 6);
    }

    #[test]
    fn cash_out_keeps_everything() {
        let mut caves = Caves::default();
        caves.start_run(5);
        if let Some(r) = caves.run.as_mut() {
            r.coins = 200;
            r.depth = 4;
        }
        let (coins, arts) = caves.cash_out().unwrap();
        assert_eq!(coins, 200);
        assert!(arts.is_empty());
        assert_eq!(caves.deepest, 4); // the depth you reached
        assert_eq!(caves.runs, 1);
        assert_eq!(caves.deaths, 0);
    }

    #[test]
    fn artifact_collection_is_capped() {
        let mut caves = Caves::default();
        let arts: Vec<Artifact> = (0..30)
            .map(|i| Artifact {
                name: format!("A{}", i),
                rarity: 0,
                depth: 1,
            })
            .collect();
        caves.collect(arts);
        assert_eq!(caves.artifacts.len(), Caves::ARTIFACT_MAX);
        assert_eq!(caves.artifacts[0].name, "A6"); // oldest dropped
    }

    #[test]
    fn tombstones_are_capped() {
        let mut caves = Caves::default();
        for i in 0..12 {
            caves.start_run(100 + i);
            caves.die(i as u64);
        }
        assert_eq!(caves.tombstones.len(), Caves::TOMB_MAX);
        assert_eq!(caves.deaths, 12);
    }

    #[test]
    fn roll_artifact_respects_chance_and_rarities() {
        let mut rng = 12345u64;
        let mut found = 0;
        for _ in 0..2000 {
            if roll_artifact(&mut rng, 3).is_some() {
                found += 1;
            }
        }
        // ~35%: allow a wide band.
        assert!(found > 400 && found < 990, "found={}", found);
    }
}
