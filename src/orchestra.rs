// v5: Monkey Orchestra — every keypress plays a musical note.
// Pure synth logic (WAV bytes, note map) lives here; playback shells out
// to aplay like the rest of the audio stack.

/// Pentatonic C major scale across two octaves: C D E G A C D E.
/// Calculator keys map onto these notes so any input sounds musical.
pub const SCALE: [f32; 8] = [
    261.63, 293.66, 329.63, 392.00, 440.00, 523.25, 587.33, 659.25,
];

/// Map a calculator key to a scale index (0..7), or None for no note.
/// Digits cycle through the scale; operators get distinctive low/high notes.
pub fn note_index_for_key(k: &crate::app::Key) -> Option<usize> {
    use crate::app::Key;
    let idx = match k {
        Key::Digit(d) => match d {
            '0' => 0,
            '1' => 1,
            '2' => 2,
            '3' => 3,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 7,
            '8' => 2, // echo of E, an octave flavor
            '9' => 4, // echo of A
            _ => return None,
        },
        Key::Dot => 3,
        Key::Add => 7,
        Key::Sub => 5,
        Key::Mul => 6,
        Key::Div => 1,
        Key::Eq => 0, // resolution to the tonic
        Key::Clear => 4,
        Key::Neg => 2,
        Key::Pct => 6,
        Key::Back => 1,
        // v17: scientific keys stay silent in the orchestra.
        _ => return None,
    };
    Some(idx)
}

/// Frequency for a scale index (wraps around for out-of-range indices).
pub fn scale_freq(idx: usize) -> f32 {
    SCALE[idx % SCALE.len()]
}

const RATE: u32 = 22050;

/// Unique-ish counter so concurrent play_note calls never share a temp file
/// (a shared path let overlapping melodies race and sum into clipping).
static NOTE_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Wrap a PCM buffer in a 16-bit mono WAV container.
pub fn wav(pcm: &[i16]) -> Vec<u8> {
    let mut w = Vec::with_capacity(44 + pcm.len() * 2);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&((36 + pcm.len() * 2) as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&RATE.to_le_bytes());
    w.extend_from_slice(&(RATE * 2).to_le_bytes()); // byte rate
    w.extend_from_slice(&2u16.to_le_bytes()); // block align
    w.extend_from_slice(&16u16.to_le_bytes()); // bits
    w.extend_from_slice(b"data");
    w.extend_from_slice(&((pcm.len() * 2) as u32).to_le_bytes());
    for s in pcm {
        w.extend_from_slice(&s.to_le_bytes());
    }
    w
}

/// Synthesize a short plucked note as 16-bit mono WAV bytes.
/// Sine + a quiet octave harmonic, fast attack, exponential decay.
pub fn synth_note(freq: f32, dur_secs: f32) -> Vec<u8> {
    let n = (RATE as f32 * dur_secs).max(1.0) as usize;
    let mut pcm = vec![0i16; n];
    let two_pi = std::f32::consts::TAU;
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let env = (-t * 14.0).exp() * (1.0 - (-t * 400.0).exp()); // pluck envelope
        let wave = (two_pi * freq * t).sin() + 0.3 * (two_pi * freq * 2.0 * t).sin();
        *s = (wave * env * 12000.0).clamp(-32768.0, 32767.0) as i16;
    }
    wav(&pcm)
}

/// Rocket launch: noise sweep rising in pitch and volume (whoosh).
pub fn synth_whoosh(dur_secs: f32) -> Vec<u8> {
    let n = (RATE as f32 * dur_secs).max(1.0) as usize;
    let mut pcm = vec![0i16; n];
    let two_pi = std::f32::consts::TAU;
    let mut phase = 0.0f32;
    let mut seed = 0x5eedu32;
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let p = t / dur_secs;
        // Pitch sweeps 120 -> 900 Hz with an ease-out curve.
        let freq = 120.0 + 780.0 * p * p;
        phase += two_pi * freq / RATE as f32;
        // Filtered-ish noise: white noise modulated by the sweep.
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 8) as f32 / 16777216.0) * 2.0 - 1.0;
        let env = (p * 3.0).min(1.0) * (1.0 - p).max(0.0).sqrt();
        let wave = phase.sin() * 0.6 + noise * 0.4 * p;
        *s = (wave * env * 14000.0).clamp(-32768.0, 32767.0) as i16;
    }
    wav(&pcm)
}

/// Rocket explosion: low boom with decaying noise rumble.
pub fn synth_boom(dur_secs: f32) -> Vec<u8> {
    let n = (RATE as f32 * dur_secs).max(1.0) as usize;
    let mut pcm = vec![0i16; n];
    let two_pi = std::f32::consts::TAU;
    let mut seed = 0xb00du32;
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let env = (-t * 5.0).exp();
        // Sub-bass thump + rumbling noise.
        let thump = (two_pi * 55.0 * t * (1.0 - t * 0.4)).sin();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 8) as f32 / 16777216.0) * 2.0 - 1.0;
        let wave = thump * 0.8 + noise * 0.5 * (-t * 3.0).exp();
        *s = (wave * env * 15000.0).clamp(-32768.0, 32767.0) as i16;
    }
    wav(&pcm)
}

/// Write `bytes` to a temp wav and play it fire-and-forget.
pub fn play_bytes(bytes: Vec<u8>, name: &str, cleanup_ms: u64) {
    let path = std::env::temp_dir().join(format!("banana-calc-{}-{}.wav", std::process::id(), name));
    if std::fs::write(&path, bytes).is_err() {
        return;
    }
    let s = path.to_string_lossy().to_string();
    std::thread::spawn(move || {
        crate::audio::play_file(&s);
        std::thread::sleep(std::time::Duration::from_millis(cleanup_ms));
        let _ = std::fs::remove_file(&s);
    });
}

/// Rocket launch whoosh.
pub fn play_whoosh() {
    play_bytes(synth_whoosh(0.7), "whoosh", 900);
}

/// Rocket explosion boom.
pub fn play_boom() {
    play_bytes(synth_boom(1.0), "boom", 1300);
}

/// Thunder: a low rolling rumble (filtered noise with a slow decay).
pub fn synth_thunder(dur_secs: f32) -> Vec<u8> {
    let n = (RATE as f32 * dur_secs).max(1.0) as usize;
    let mut pcm = vec![0i16; n];
    let mut seed = 0x7a4deu32;
    let mut lp = 0.0f32; // one-pole low-pass for the rumble
    for (i, s) in pcm.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let p = t / dur_secs;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 8) as f32 / 16777216.0) * 2.0 - 1.0;
        // Low-pass the noise so it rumbles instead of hissing.
        lp += (noise - lp) * 0.02;
        // Envelope: quick crack then a long fade.
        let env = (p * 8.0).min(1.0) * (1.0 - p).powf(1.5);
        *s = (lp * env * 20000.0).clamp(-32768.0, 32767.0) as i16;
    }
    wav(&pcm)
}

/// Play a thunder rumble.
pub fn play_thunder() {
    play_bytes(synth_thunder(1.6), "thunder", 1900);
}

/// Play a note through aplay on a background thread (fire and forget).
pub fn play_note(freq: f32) {
    // v11: settings can mute the whole orchestra/effects family.
    if crate::settings::family_muted(crate::settings::Family::Orchestra) {
        return;
    }
    let pid = std::env::temp_dir();
    let seq = NOTE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path =
        pid.join(format!("banana-calc-note-{}-{}.wav", std::process::id(), seq));
    let bytes = synth_note(freq, 0.16);
    if std::fs::write(&path, bytes).is_err() {
        return;
    }
    let s = path.to_string_lossy().to_string();
    std::thread::spawn(move || {
        crate::audio::play_file(&s);
        std::thread::sleep(std::time::Duration::from_millis(220));
        let _ = std::fs::remove_file(&s);
    });
}

/// A little melody the orchestra can demo: "banana song" (C C G G A A G).
pub fn melody() -> Vec<f32> {
    [0, 0, 4, 4, 5, 5, 4]
        .iter()
        .map(|i| scale_freq(*i))
        .collect()
}

/// Play a melody note-by-note on a background thread.
pub fn play_melody(notes: &[f32], gap_ms: u64) {
    let owned: Vec<f32> = notes.to_vec();
    std::thread::spawn(move || {
        for f in owned {
            play_note(f);
            std::thread::sleep(std::time::Duration::from_millis(gap_ms));
        }
    });
}