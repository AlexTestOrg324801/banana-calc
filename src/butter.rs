// v8: Butter Churn — mash bananas into butter before you burn it.
// Pure state machine; wiring layer (v8fx) renders the wobbly blob and
// turns events into sound. No rng, no file I/O, test-friendly.

/// Progress gained per mash.
pub const MASH_GAIN: f32 = 0.09;
/// Mash past this and the butter burns.
pub const BURN_AT: f32 = 1.25;
/// Wobble bleed-off per second.
pub const WOBBLE_DECAY: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ButterPhase {
    Idle,
    Churning,
    Done,
    Burnt,
}

/// Events for the wiring layer to turn into sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ButterEvent {
    Squish,
    Ready,
    Fanfare,
    Burnt,
}

pub struct ButterChurn {
    pub phase: ButterPhase,
    /// 0.0 .. BURN_AT. Butter lands at >= 1.0.
    pub progress: f32,
    /// 0..1 blob wobble energy; decays in step.
    pub wobble: f32,
    /// Seconds spent in the current terminal phase (Done/Burnt).
    pub timer: f32,
    pub mashes: u32,
    /// Guard so the "it's butter!" chime fires once.
    ready_fired: bool,
}

impl Default for ButterChurn {
    fn default() -> Self {
        Self {
            phase: ButterPhase::Idle,
            progress: 0.0,
            wobble: 0.0,
            timer: 0.0,
            mashes: 0,
            ready_fired: false,
        }
    }
}

impl ButterChurn {
    /// Visual stage name for the progress bar.
    pub fn stage(progress: f32) -> &'static str {
        if progress < 0.33 {
            "banana"
        } else if progress < 0.66 {
            "smashed"
        } else if progress < 1.0 {
            "churning"
        } else {
            "butter"
        }
    }

    /// Mash! Starts the churn from idle, adds progress + wobble.
    pub fn mash(&mut self) -> Option<ButterEvent> {
        if !matches!(self.phase, ButterPhase::Idle | ButterPhase::Churning) {
            return None;
        }
        self.phase = ButterPhase::Churning;
        self.progress += MASH_GAIN;
        self.mashes += 1;
        self.wobble = 1.0;
        if self.progress > BURN_AT {
            self.phase = ButterPhase::Burnt;
            self.timer = 0.0;
            Some(ButterEvent::Burnt)
        } else {
            Some(ButterEvent::Squish)
        }
    }

    /// Advance decay + fire the ready chime once.
    pub fn step(&mut self, dt: f32) -> Option<ButterEvent> {
        self.wobble = (self.wobble - dt * WOBBLE_DECAY).max(0.0);
        match self.phase {
            ButterPhase::Churning if self.progress >= 1.0 && !self.ready_fired => {
                self.ready_fired = true;
                Some(ButterEvent::Ready)
            }
            ButterPhase::Done | ButterPhase::Burnt => {
                self.timer += dt;
                None
            }
            _ => None,
        }
    }

    /// Spread it! Only lands at full progress.
    pub fn claim(&mut self) -> Option<ButterEvent> {
        if self.phase == ButterPhase::Churning && self.progress >= 1.0 {
            self.phase = ButterPhase::Done;
            self.timer = 0.0;
            Some(ButterEvent::Fanfare)
        } else {
            None
        }
    }

    /// Scrap the batch and start fresh.
    pub fn reset(&mut self) {
        self.phase = ButterPhase::Idle;
        self.progress = 0.0;
        self.wobble = 0.0;
        self.timer = 0.0;
        self.mashes = 0;
        self.ready_fired = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mash_n(f: &mut ButterChurn, n: u32) -> Vec<ButterEvent> {
        (0..n).map(|_| f.mash().unwrap()).collect()
    }

    #[test]
    fn first_mash_starts_churning() {
        let mut f = ButterChurn::default();
        assert_eq!(f.mash(), Some(ButterEvent::Squish));
        assert_eq!(f.phase, ButterPhase::Churning);
        assert!((f.progress - MASH_GAIN).abs() < 1e-6);
        assert_eq!(f.wobble, 1.0);
    }

    #[test]
    fn twelve_mashes_reach_butter() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 12); // 12 * 0.09 = 1.08
        assert_eq!(f.phase, ButterPhase::Churning);
        assert!(f.progress >= 1.0);
        assert_eq!(ButterChurn::stage(f.progress), "butter");
    }

    #[test]
    fn overmash_burns() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 14); // 14 * 0.09 = 1.26 > 1.25
        assert_eq!(f.phase, ButterPhase::Burnt);
        assert_eq!(f.mash(), None); // no mashing a burnt batch
    }

    #[test]
    fn ready_chime_fires_once() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 12);
        assert_eq!(f.step(0.1), Some(ButterEvent::Ready));
        assert_eq!(f.step(0.1), None);
        assert_eq!(f.step(0.1), None);
    }

    #[test]
    fn claim_lands_the_fanfare() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 12);
        f.step(0.1);
        assert_eq!(f.claim(), Some(ButterEvent::Fanfare));
        assert_eq!(f.phase, ButterPhase::Done);
        assert_eq!(f.claim(), None); // already claimed
    }

    #[test]
    fn claim_refuses_half_churn() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 5);
        assert_eq!(f.claim(), None);
        assert_eq!(f.phase, ButterPhase::Churning);
    }

    #[test]
    fn wobble_decays_and_clamps() {
        let mut f = ButterChurn::default();
        f.mash();
        f.step(0.2); // 1.0 - 0.2*2.5 = 0.5
        assert!((f.wobble - 0.5).abs() < 1e-6);
        f.step(2.0); // decays past zero, clamps
        assert_eq!(f.wobble, 0.0);
    }

    #[test]
    fn burnt_reset_restores_idle() {
        let mut f = ButterChurn::default();
        mash_n(&mut f, 14);
        assert_eq!(f.phase, ButterPhase::Burnt);
        f.step(0.5); // timer ticks in burnt phase
        assert!(f.timer > 0.0);
        f.reset();
        assert_eq!(f.phase, ButterPhase::Idle);
        assert_eq!(f.progress, 0.0);
        assert_eq!(f.mashes, 0);
        assert_eq!(f.mash(), Some(ButterEvent::Squish));
    }

    #[test]
    fn stage_names_line_up() {
        assert_eq!(ButterChurn::stage(0.0), "banana");
        assert_eq!(ButterChurn::stage(0.5), "smashed");
        assert_eq!(ButterChurn::stage(0.8), "churning");
        assert_eq!(ButterChurn::stage(1.0), "butter");
    }
}
