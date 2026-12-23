// v7: Achievement Band — every 5 achievements unlocks a band member that
// auto-plays over the Monkey Orchestra. The calc becomes a band the more
// you break it.
use crate::orchestra;

pub struct BandMember {
    pub icon: &'static str,
    pub name: &'static str,
    /// Unlocks once this many achievements are unlocked.
    pub unlock_at: usize,
}

/// Ordered weakest → strongest. 23 achievements exist, so all four land.
pub const MEMBERS: &[BandMember] = &[
    BandMember { icon: "\u{1f941}", name: "Drum Banana", unlock_at: 5 },
    BandMember { icon: "\u{1f3b8}", name: "Strum Peely", unlock_at: 10 },
    BandMember { icon: "\u{1f3ba}", name: "Sax Slither", unlock_at: 15 },
    BandMember { icon: "\u{1f3b9}", name: "Keys Kong", unlock_at: 20 },
];

/// How many members are unlocked for a given achievement count.
pub fn members_unlocked(achievement_count: usize) -> usize {
    MEMBERS.iter().filter(|m| achievement_count >= m.unlock_at).count()
}

/// One scheduled band sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BandHit {
    Kick,
    Snare,
    Hat,
    Chord(usize), // index into orchestra::SCALE
}

pub struct Band {
    pub enabled: bool,
    /// Seconds until the next scheduled hit.
    pub next: f32,
    /// Beat counter that drives the pattern.
    pub beat: u32,
}

impl Default for Band {
    fn default() -> Self {
        Self { enabled: false, next: 0.0, beat: 0 }
    }
}

/// Tempo: one beat every 0.30 s (200 BPM eighths).
pub const BEAT_SECS: f32 = 0.30;

impl Band {
    /// Step the sequencer. Returns the hit to play this frame, if any.
    /// `unlocked` is the number of band members currently available; a hit
    /// is only produced for instruments that are unlocked.
    pub fn step(&mut self, dt: f32, unlocked: usize) -> Option<BandHit> {
        if !self.enabled || unlocked == 0 {
            return None;
        }
        self.next -= dt;
        if self.next > 0.0 {
            return None;
        }
        self.next = BEAT_SECS;
        self.beat += 1;
        let b = self.beat;
        // Drums (member 0) lay the backbone once unlocked.
        let drums = unlocked >= 1;
        let guitar = unlocked >= 2;
        let sax = unlocked >= 3;
        let keys = unlocked >= 4;
        match b % 8 {
            0 | 4 if drums => Some(BandHit::Kick),
            2 | 6 if drums => Some(BandHit::Snare),
            _ if drums && b % 2 == 1 => Some(BandHit::Hat),
            0 if guitar => Some(BandHit::Chord(0)),
            4 if guitar => Some(BandHit::Chord(2)),
            3 if sax => Some(BandHit::Chord(4)),
            7 if sax => Some(BandHit::Chord(5)),
            1 if keys => Some(BandHit::Chord(7)),
            5 if keys => Some(BandHit::Chord(3)),
            _ => None,
        }
    }

    /// Render a hit to speaker (no-op when muted is handled by the caller).
    pub fn play(hit: BandHit) {
        match hit {
            BandHit::Kick => orchestra::play_bytes(orchestra::synth_boom(0.12), "band_kick", 200),
            BandHit::Snare => orchestra::play_bytes(noise_snap(), "band_snare", 200),
            BandHit::Hat => orchestra::play_bytes(noise_hat(), "band_hat", 120),
            BandHit::Chord(i) => {
                let f = orchestra::scale_freq(i.min(orchestra::SCALE.len() - 1));
                orchestra::play_note(f);
            }
        }
    }
}

/// A short bright noise burst — snare-ish.
fn noise_snap() -> Vec<u8> {
    const RATE: usize = 22050;
    let n = (RATE as f32 * 0.08) as usize;
    let mut pcm = Vec::with_capacity(n);
    let mut seed = 0x5ba4eu32;
    for i in 0..n {
        let env = 1.0 - i as f32 / n as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed as f32 / u32::MAX as f32 - 0.5) * 2.0;
        pcm.push((noise * env * 12000.0) as i16);
    }
    orchestra::wav(&pcm)
}

/// A quieter, shorter noise burst — hi-hat.
fn noise_hat() -> Vec<u8> {
    const RATE: usize = 22050;
    let n = (RATE as f32 * 0.04) as usize;
    let mut pcm = Vec::with_capacity(n);
    let mut seed = 0x4a7cu32 & 0x7fff_ffff;
    for i in 0..n {
        let env = 1.0 - i as f32 / n as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed as f32 / u32::MAX as f32 - 0.5) * 2.0;
        pcm.push((noise * env * 6000.0) as i16);
    }
    orchestra::wav(&pcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_thresholds() {
        assert_eq!(members_unlocked(0), 0);
        assert_eq!(members_unlocked(4), 0);
        assert_eq!(members_unlocked(5), 1);
        assert_eq!(members_unlocked(10), 2);
        assert_eq!(members_unlocked(15), 3);
        assert_eq!(members_unlocked(20), 4);
        assert_eq!(members_unlocked(99), 4);
    }

    #[test]
    fn disabled_band_is_silent() {
        let mut b = Band::default();
        assert!(b.step(1.0, 4).is_none());
        b.enabled = true;
        // No members unlocked -> still silent.
        assert!(b.step(1.0, 0).is_none());
    }

    #[test]
    fn enabled_band_produces_hits_on_beat() {
        let mut b = Band::default();
        b.enabled = true;
        // First call with enough dt should fire.
        let hit = b.step(BEAT_SECS + 0.01, 4);
        assert!(hit.is_some());
        assert_eq!(b.beat, 1);
        // Immediately after, no hit (next beat is BEAT_SECS away).
        assert!(b.step(0.01, 4).is_none());
    }

    #[test]
    fn snare_wav_is_valid() {
        let bytes = noise_snap();
        assert!(!bytes.is_empty());
        assert_eq!(&bytes[0..4], b"RIFF");
    }
}
