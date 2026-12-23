// v8: Banana Garden — plant banana seeds, water them, harvest gold.
// Pure growth state machine (deterministic, test-friendly); the wiring
// layer renders the bed and plays sounds. No audio, no file I/O here.

use serde::{Deserialize, Serialize};

/// Seconds between growth ticks while watered.
pub const GROW_TICK: f32 = 1.0;
/// How long water keeps a plant growing (s).
pub const WATER_DURATION: f32 = 6.0;
/// Growth needed to advance one stage (0..1 scale per stage).
pub const STAGES: usize = 4; // Sprout -> Shoot -> Bloom -> Banana
/// Harvest yield per fully grown plant.
pub const YIELD: u32 = 3;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Empty,
    Sprout,
    Shoot,
    Bloom,
    Banana,
}

impl Stage {
    pub fn next(self) -> Stage {
        match self {
            Stage::Empty => Stage::Sprout,
            Stage::Sprout => Stage::Shoot,
            Stage::Shoot => Stage::Bloom,
            Stage::Bloom => Stage::Banana,
            Stage::Banana => Stage::Banana,
        }
    }
    pub fn idx(self) -> u8 {
        match self {
            Stage::Empty => 0,
            Stage::Sprout => 1,
            Stage::Shoot => 2,
            Stage::Bloom => 3,
            Stage::Banana => 4,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Plant {
    pub stage: Stage,
    /// Progress within the current stage, 0..=1.
    pub progress: f32,
    /// Remaining water seconds; >0 means actively growing.
    pub water: f32,
}

impl Default for Plant {
    fn default() -> Self {
        Self {
            stage: Stage::Empty,
            progress: 0.0,
            water: 0.0,
        }
    }
}

pub struct Garden {
    /// PLOTS plants in a row.
    pub plots: Vec<Plant>,
    /// Total bananas harvested (persists via wiring layer if desired).
    pub harvested: u32,
}

pub const PLOTS: usize = 5;

impl Default for Garden {
    fn default() -> Self {
        Self {
            plots: vec![Plant::default(); PLOTS],
            harvested: 0,
        }
    }
}

/// What happened on the last interaction (for sounds/toasts).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GardenEvent {
    Planted,
    Watered,
    Grew,
    Harvested,
    Nothing,
}

impl Garden {
    /// Plant a seed in an empty plot.
    pub fn plant(&mut self, i: usize) -> GardenEvent {
        match self.plots.get_mut(i) {
            Some(p) if p.stage == Stage::Empty => {
                *p = Plant {
                    stage: Stage::Sprout,
                    progress: 0.0,
                    water: 0.0,
                };
                GardenEvent::Planted
            }
            _ => GardenEvent::Nothing,
        }
    }

    /// Water a planted (not yet harvestable) plot.
    pub fn water(&mut self, i: usize) -> GardenEvent {
        match self.plots.get_mut(i) {
            Some(p) if p.stage != Stage::Empty && p.stage != Stage::Banana => {
                p.water = WATER_DURATION;
                GardenEvent::Watered
            }
            _ => GardenEvent::Nothing,
        }
    }

    /// Harvest a fully grown plant.
    pub fn harvest(&mut self, i: usize) -> GardenEvent {
        match self.plots.get_mut(i) {
            Some(p) if p.stage == Stage::Banana => {
                *p = Plant::default();
                self.harvested += YIELD;
                GardenEvent::Harvested
            }
            _ => GardenEvent::Nothing,
        }
    }

    /// Advance growth. Watered, non-harvest plants grow; returns how many
    /// plants reached a new stage this tick (for fanfares).
    pub fn step(&mut self, dt: f32) -> u32 {
        let mut grew = 0;
        for p in self.plots.iter_mut() {
            if p.water <= 0.0 || p.stage == Stage::Empty || p.stage == Stage::Banana {
                continue;
            }
            p.water -= dt;
            p.progress += dt / (GROW_TICK * 4.0); // ~4s per stage when watered
            if p.progress >= 1.0 {
                p.progress = 0.0;
                p.stage = p.stage.next();
                grew += 1;
                if p.stage == Stage::Banana {
                    // Fully grown: keep a little water so it doesn't dry mid-celebration.
                    p.water = 0.0;
                }
            }
        }
        grew
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garden_starts_empty() {
        let g = Garden::default();
        assert_eq!(g.plots.len(), PLOTS);
        assert!(g.plots.iter().all(|p| p.stage == Stage::Empty));
        assert_eq!(g.harvested, 0);
    }

    #[test]
    fn plant_only_in_empty() {
        let mut g = Garden::default();
        assert_eq!(g.plant(0), GardenEvent::Planted);
        assert_eq!(g.plant(0), GardenEvent::Nothing);
        assert_eq!(g.plant(99), GardenEvent::Nothing);
    }

    #[test]
    fn water_needs_a_plant() {
        let mut g = Garden::default();
        assert_eq!(g.water(0), GardenEvent::Nothing);
        g.plant(0);
        assert_eq!(g.water(0), GardenEvent::Watered);
    }

    #[test]
    fn watered_plants_grow_to_banana() {
        let mut g = Garden::default();
        g.plant(0);
        let mut grew = 0;
        // Water repeatedly until harvestable.
        for _ in 0..40 {
            g.water(0);
            grew += g.step(0.5);
            if g.plots[0].stage == Stage::Banana {
                break;
            }
        }
        assert_eq!(g.plots[0].stage, Stage::Banana);
        assert!(grew >= 3);
    }

    #[test]
    fn dry_plants_do_not_grow() {
        let mut g = Garden::default();
        g.plant(0);
        for _ in 0..20 {
            g.step(1.0);
        }
        assert_eq!(g.plots[0].stage, Stage::Sprout);
        assert_eq!(g.plots[0].progress, 0.0);
    }

    #[test]
    fn harvest_clears_and_counts() {
        let mut g = Garden::default();
        g.plant(1);
        g.plots[1].stage = Stage::Banana;
        assert_eq!(g.harvest(1), GardenEvent::Harvested);
        assert_eq!(g.harvested, YIELD);
        assert_eq!(g.plots[1].stage, Stage::Empty);
        assert_eq!(g.harvest(1), GardenEvent::Nothing);
    }

    #[test]
    fn stage_order() {
        assert_eq!(Stage::Empty.next(), Stage::Sprout);
        assert_eq!(Stage::Sprout.next(), Stage::Shoot);
        assert_eq!(Stage::Shoot.next(), Stage::Bloom);
        assert_eq!(Stage::Bloom.next(), Stage::Banana);
        assert_eq!(Stage::Banana.next(), Stage::Banana);
    }
}
