// v7: Lo-fi Banana Radio — generated chill beats while you calculate. Every
// keypress/equals lands as a percussive hit on top. Now-playing ticker,
// volume knob, study-to-banana-beats energy.
use crate::orchestra;

pub const TRACKS: &[&str] = &[
    "lo-fi banana beats \u{2014} peel side",
    "midnight potassium \u{2014} slow ripen",
    "monsoon in the peel market",
    "stale bread & banana air",
];

/// One scheduled radio sound.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RadioEvent {
    /// Soft chord pad (every 2 beats).
    Chord,
    /// Vinyl dust tick (every beat).
    Tick,
    /// Bass thump (downbeat).
    Bass,
}

pub struct Radio {
    pub on: bool,
    /// 0.0 .. 1.0 volume.
    pub volume: f32,
    pub track: usize,
    pub beat: f32,
    pub beat_count: u32,
}

impl Default for Radio {
    fn default() -> Self {
        Self { on: false, volume: 0.6, track: 0, beat: 0.0, beat_count: 0 }
    }
}

/// Lo-fi tempo: one beat every 0.65 s (~92 BPM).
pub const BEAT_SECS: f32 = 0.65;

/// Am7-ish lo-fi voicing (frequencies), shifted per track for variety.
fn chord_freqs(track: usize) -> [f32; 4] {
    let roots = [110.0, 98.0, 123.47, 87.31];
    let r = roots[track % roots.len()];
    [r, r * 1.1892, r * 1.4983, r * 1.7818] // root, m3, 5, b7 (approx)
}

impl Radio {
    /// Step the beat clock. Returns the event due this frame, if any.
    pub fn step(&mut self, dt: f32) -> Option<RadioEvent> {
        if !self.on {
            return None;
        }
        self.beat += dt;
        if self.beat < BEAT_SECS {
            return None;
        }
        self.beat -= BEAT_SECS;
        self.beat_count += 1;
        let b = self.beat_count;
        if b % 8 == 0 {
            Some(RadioEvent::Bass)
        } else if b % 2 == 0 {
            Some(RadioEvent::Chord)
        } else {
            Some(RadioEvent::Tick)
        }
    }

    /// Play a scheduled radio event, scaled by volume.
    pub fn play(&self, ev: RadioEvent) {
        let v = self.volume.clamp(0.0, 1.0);
        if v <= 0.01 {
            return;
        }
        match ev {
            RadioEvent::Chord => {
                // Four notes overlap as four separate aplay processes, so
                // scale each down; the sum would otherwise exceed 16-bit
                // range and clip at the source.
                let f = v * 0.28;
                for freq in chord_freqs(self.track) {
                    let wav = orchestra::synth_note(freq, 1.1);
                    orchestra::play_bytes(scale_wav(&wav, f), "radio_chord", 1200);
                }
            }
            RadioEvent::Tick => {
                let wav = synth_dust();
                orchestra::play_bytes(scale_wav(&wav, v), "radio_tick", 120);
            }
            RadioEvent::Bass => {
                let f = chord_freqs(self.track)[0] / 2.0;
                let wav = orchestra::synth_note(f, 0.9);
                orchestra::play_bytes(scale_wav(&wav, v * 0.7), "radio_bass", 1000);
            }
        }
    }

    /// A keypress/equals percussive hit layered on top of the beat.
    /// Only sounds when the radio is on.
    pub fn hit(&self, accent: bool) {
        if !self.on || self.volume <= 0.01 {
            return;
        }
        let f = if accent { 660.0 } else { 440.0 };
        let wav = orchestra::synth_note(f, if accent { 0.18 } else { 0.09 });
        orchestra::play_bytes(
            scale_wav(&wav, self.volume.clamp(0.0, 1.0)),
            "radio_hit",
            250,
        );
    }

    /// Cycle the now-playing track.
    pub fn next_track(&mut self) {
        self.track = (self.track + 1) % TRACKS.len();
        self.beat_count = 0;
    }
}

/// Scale the 16-bit PCM samples of a WAV in place by `factor`, clamping to
/// the i16 range. Used to apply the radio volume knob (which was previously
/// computed but discarded) without touching the 44-byte WAV header.
fn scale_wav(bytes: &[u8], factor: f32) -> Vec<u8> {
    let mut out = bytes.to_vec();
    if out.len() > 44 {
        for chunk in out[44..].chunks_mut(2) {
            let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f32 * factor;
            let s = s.clamp(-32768.0, 32767.0);
            chunk.copy_from_slice(&(s as i16).to_le_bytes());
        }
    }
    out
}

/// A very quiet filtered noise burst — vinyl dust.
fn synth_dust() -> Vec<u8> {
    const RATE: usize = 22050;
    let n = (RATE as f32 * 0.03) as usize;
    let mut pcm = Vec::with_capacity(n);
    let mut seed = 0xd7u32 | 1;
    let mut last = 0.0f32;
    for i in 0..n {
        let env = 1.0 - i as f32 / n as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = (seed as f32 / u32::MAX as f32 - 0.5) * 2.0;
        // One-pole low-pass for a muffled tick.
        last = last * 0.82 + white * 0.18;
        pcm.push((last * env * 5200.0) as i16);
    }
    orchestra::wav(&pcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_radio_is_silent() {
        let mut r = Radio::default();
        assert!(r.step(10.0).is_none());
    }

    #[test]
    fn beats_fire_on_schedule() {
        let mut r = Radio::default();
        r.on = true;
        assert!(r.step(BEAT_SECS - 0.01).is_none());
        assert!(r.step(0.02).is_some());
        assert_eq!(r.beat_count, 1);
    }

    #[test]
    fn downbeat_is_bass_then_chords_and_ticks() {
        let mut r = Radio::default();
        r.on = true;
        let mut seen = Vec::new();
        for _ in 0..9 {
            r.beat = BEAT_SECS + 0.01; // force a beat
            seen.push(r.step(0.0).unwrap());
        }
        assert_eq!(seen[7], RadioEvent::Bass); // beat 8 % 8 == 0
        assert!(seen.contains(&RadioEvent::Chord)); // even beats
        assert!(seen.contains(&RadioEvent::Tick));
    }

    #[test]
    fn tracks_cycle() {
        let mut r = Radio::default();
        let n = TRACKS.len();
        for i in 1..=n {
            r.next_track();
            assert_eq!(r.track, i % n);
        }
    }

    #[test]
    fn dust_wav_is_valid() {
        let bytes = synth_dust();
        assert!(!bytes.is_empty());
        assert_eq!(&bytes[0..4], b"RIFF");
    }

    #[test]
    fn chord_voicing_is_ascending() {
        for t in 0..4 {
            let f = chord_freqs(t);
            assert!(f[0] < f[1] && f[1] < f[2] && f[2] < f[3]);
        }
    }

    #[test]
    fn scale_wav_attenuates_and_preserves_header() {
        let bytes = orchestra::synth_note(440.0, 0.2);
        let quiet = scale_wav(&bytes, 0.25);
        assert_eq!(&quiet[0..4], b"RIFF");
        assert_eq!(quiet.len(), bytes.len());
        // Peak amplitude must drop by roughly the factor.
        let peak = |b: &[u8]| -> i32 {
            b[44..]
                .chunks(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]).abs() as i32)
                .max()
                .unwrap_or(0)
        };
        assert!(peak(&quiet) < peak(&bytes));
    }

    #[test]
    fn scale_wav_zero_is_silence() {
        let bytes = orchestra::synth_note(440.0, 0.1);
        let muted = scale_wav(&bytes, 0.0);
        assert!(muted[44..].chunks(2).all(|c| i16::from_le_bytes([c[0], c[1]]) == 0));
    }
}
