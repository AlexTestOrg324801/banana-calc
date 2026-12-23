// v12: Peely Jukebox — compose melodies note-by-note on the orchestra
// scale, save them to a queue, play them back with a banana-wave
// visualizer, and enjoy a "Song of the Day" generated from the date.
//
// Pure logic lives here; pixels/sound wiring lives in v12fx + v10hub.
use serde::{Deserialize, Serialize};

/// Seconds per note during playback (play_note synth is 0.16s + a gap).
pub const NOTE_SECS: f32 = 0.24;
/// Longest melody the compose pad accepts.
pub const MAX_NOTES: usize = 16;
/// Longest saved queue.
pub const MAX_SONGS: usize = 4;
/// Scale notes exposed on the compose pad (orchestra::scale_freq wraps,
/// but the UI shows 0..=7 as C D E F G A B C).
pub const PAD_NOTES: usize = 8;

/// Solfege-ish label for a scale index (C D E F G A B C).
pub fn note_label(idx: usize) -> &'static str {
    ["C", "D", "E", "F", "G", "A", "B", "C"][idx % PAD_NOTES]
}

/// A saved melody.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Song {
    pub name: String,
    /// Scale indices (see orchestra::scale_freq).
    pub notes: Vec<usize>,
}

impl Song {
    /// Frequencies for playback.
    pub fn freqs(&self) -> Vec<f32> {
        self.notes
            .iter()
            .map(|i| crate::orchestra::scale_freq(*i))
            .collect()
    }
}

/// The persisted jukebox.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Jukebox {
    /// Saved songs (max MAX_SONGS).
    pub queue: Vec<Song>,
    /// The melody currently being composed.
    pub draft: Song,
    /// Index into queue currently playing, if any.
    pub playing: Option<usize>,
    /// Seconds elapsed in the current playback.
    pub play_t: f32,
    /// Notes already fired in the current playback.
    pub played: u32,
    /// Banana-wave visualizer bars (0..=1 each), animated by step().
    pub wave: [f32; 12],
    /// Name being typed for the next saved song (UI buffer).
    pub name_buf: String,
}

impl Default for Jukebox {
    fn default() -> Self {
        Self {
            queue: Vec::new(),
            draft: Song {
                name: String::new(),
                notes: Vec::new(),
            },
            playing: None,
            play_t: 0.0,
            played: 0,
            wave: [0.0; 12],
            name_buf: String::new(),
        }
    }
}

/// LCG for the Song of the Day (same family as daily.rs / fishing).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0
    }
    fn pick(&mut self, n: u64) -> usize {
        (self.next() % n) as usize
    }
}

const SONG_NAMES: [&str; 6] = [
    "Banana Anthem",
    "Peely Serenade",
    "Smoothie Shuffle",
    "Peel Winds",
    "Golden Riff",
    "Monkey Swing",
];

/// Deterministic Song of the Day: same date in, same song out.
/// 8 notes, always resolves on the tonic (index 0).
pub fn song_of_day(day: i64) -> Song {
    let mut rng = Lcg(day as u64 ^ 0x5eed_C0DE_1BAD_F00D);
    let name = SONG_NAMES[rng.pick(SONG_NAMES.len() as u64)].to_string();
    let mut notes = Vec::with_capacity(8);
    for i in 0..7 {
        // Notes 1..=7 wander the scale; keep it melodic by limiting leaps.
        let prev = if i == 0 { 0 } else { notes[i - 1] };
        let step = rng.pick(5) as i64 - 2; // -2..=2
        let mut next = prev as i64 + step;
        if next < 0 {
            next = -next;
        }
        next = next.min(PAD_NOTES as i64 - 1);
        notes.push(next as usize);
    }
    notes.push(0); // resolve home
    Song { name, notes }
}

impl Jukebox {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a scale note to the draft. False if full.
    pub fn add_note(&mut self, idx: usize) -> bool {
        if self.draft.notes.len() >= MAX_NOTES {
            return false;
        }
        self.draft.notes.push(idx % PAD_NOTES);
        true
    }

    /// Remove the last draft note. False if empty.
    pub fn remove_note(&mut self) -> bool {
        self.draft.notes.pop().is_some()
    }

    /// Clear the draft melody.
    pub fn clear_draft(&mut self) {
        self.draft.notes.clear();
    }

    /// Save the draft into the queue with the given name.
    /// False if the queue is full or the melody is empty.
    pub fn save_song(&mut self, name: &str) -> bool {
        if self.queue.len() >= MAX_SONGS || self.draft.notes.is_empty() {
            return false;
        }
        let trimmed = name.trim();
        let name = if trimmed.is_empty() {
            format!("Song #{}", self.queue.len() + 1)
        } else {
            trimmed.to_string()
        };
        self.queue.push(Song {
            name,
            notes: self.draft.notes.clone(),
        });
        self.clear_draft();
        true
    }

    /// Delete a saved song. Stops playback if it was playing that one.
    pub fn delete_song(&mut self, i: usize) -> bool {
        if i >= self.queue.len() {
            return false;
        }
        if self.playing == Some(i) {
            self.stop();
        } else if let Some(p) = self.playing {
            // keep the playing index pointing at the same song
            if p > i {
                self.playing = Some(p - 1);
            }
        }
        self.queue.remove(i);
        true
    }

    /// Start playing queue song `i`. False if out of range/empty.
    pub fn play(&mut self, i: usize) -> bool {
        match self.queue.get(i) {
            Some(s) if !s.notes.is_empty() => {
                self.playing = Some(i);
                self.play_t = 0.0;
                self.played = 0;
                true
            }
            _ => false,
        }
    }

    /// Stop playback (keeps the queue).
    pub fn stop(&mut self) {
        self.playing = None;
        self.play_t = 0.0;
        self.played = 0;
    }

    /// Is playback finished?
    pub fn playing_done(&self) -> bool {
        match self.playing {
            Some(i) => match self.queue.get(i) {
                Some(s) => self.played >= s.notes.len() as u32,
                None => true,
            },
            None => true,
        }
    }

    /// Advance playback + the visualizer.
    ///
    /// Returns the scale indices of notes that STARTED this step (the
    /// caller turns them into orchestra notes). Stops automatically at the
    /// end of the song.
    pub fn step(&mut self, dt: f32) -> Vec<usize> {
        let mut fired = Vec::new();
        if let Some(i) = self.playing {
            let len = match self.queue.get(i) {
                Some(s) => s.notes.len(),
                None => 0,
            };
            if len == 0 {
                self.stop();
                return fired;
            }
            self.play_t += dt;
            while (self.played as usize) < len
                && self.play_t >= (self.played as f32 + 1.0) * NOTE_SECS
            {
                fired.push(self.queue[i].notes[self.played as usize]);
                self.played += 1;
            }
            if self.played as usize >= len {
                // let the last note ring out, then stop
                self.playing = None;
                self.play_t = 0.0;
                self.played = 0;
            }
        }
        // Animate the banana-wave: bars ride a travelling sine whose
        // amplitude follows playback energy.
        let energy = if self.playing.is_some() { 1.0 } else { 0.15 };
        for b in self.wave.iter_mut() {
            *b = (*b * 0.82) + 0.18 * energy;
        }
        fired
    }

    /// Total notes saved across the queue (UI flair).
    pub fn queue_notes(&self) -> usize {
        self.queue.iter().map(|s| s.notes.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_of_day_is_deterministic() {
        let a = song_of_day(20341);
        let b = song_of_day(20341);
        assert_eq!(a.name, b.name);
        assert_eq!(a.notes, b.notes);
    }

    #[test]
    fn song_of_day_differs_across_days() {
        // Over 30 days at least one note/name difference must appear.
        let first = song_of_day(0);
        let mut differs = false;
        for d in 1..30 {
            let s = song_of_day(d);
            if s.name != first.name || s.notes != first.notes {
                differs = true;
                break;
            }
        }
        assert!(differs, "song of day never changes?");
    }

    #[test]
    fn song_of_day_shape() {
        for d in [0i64, 1, 12345, -7] {
            let s = song_of_day(d);
            assert_eq!(s.notes.len(), 8);
            assert_eq!(*s.notes.last().unwrap(), 0, "must resolve home");
            assert!(s.notes.iter().all(|n| *n < PAD_NOTES));
            assert!(!s.name.is_empty());
        }
    }

    #[test]
    fn freqs_use_orchestra_scale() {
        let s = Song { name: "x".into(), notes: vec![0, 4] };
        let f = s.freqs();
        assert_eq!(f.len(), 2);
        assert!((f[0] - crate::orchestra::scale_freq(0)).abs() < 1e-6);
        assert!((f[1] - crate::orchestra::scale_freq(4)).abs() < 1e-6);
    }

    #[test]
    fn draft_add_remove_clear() {
        let mut j = Jukebox::new();
        assert!(j.add_note(3));
        assert!(j.add_note(5));
        assert_eq!(j.draft.notes, vec![3, 5]);
        assert!(j.remove_note());
        assert_eq!(j.draft.notes, vec![3]);
        assert!(j.remove_note());
        assert!(!j.remove_note()); // now empty
        j.add_note(1);
        j.clear_draft();
        assert!(j.draft.notes.is_empty());
    }

    #[test]
    fn draft_caps_at_max_notes() {
        let mut j = Jukebox::new();
        for i in 0..MAX_NOTES {
            assert!(j.add_note(i % PAD_NOTES));
        }
        assert!(!j.add_note(0));
        assert_eq!(j.draft.notes.len(), MAX_NOTES);
    }

    #[test]
    fn add_note_wraps_to_pad() {
        let mut j = Jukebox::new();
        assert!(j.add_note(99));
        assert_eq!(j.draft.notes[0], 99 % PAD_NOTES);
    }

    #[test]
    fn save_requires_melody_and_space() {
        let mut j = Jukebox::new();
        assert!(!j.save_song("empty")); // no notes
        j.add_note(0);
        assert!(j.save_song("")); // unnamed -> auto name
        assert_eq!(j.queue[0].name, "Song #1");
        assert!(j.draft.notes.is_empty()); // draft cleared after save
        for i in 1..MAX_SONGS {
            j.add_note(i);
            assert!(j.save_song(""));
        }
        assert_eq!(j.queue.len(), MAX_SONGS);
        j.add_note(0);
        assert!(!j.save_song("overflow")); // queue full
    }

    #[test]
    fn delete_stops_playback_and_keeps_index() {
        let mut j = Jukebox::new();
        for name in ["a", "b", "c"] {
            j.add_note(0);
            j.save_song(name);
        }
        assert!(j.play(1));
        assert!(j.delete_song(0)); // deleting before playing shifts index
        assert_eq!(j.playing, Some(0));
        assert_eq!(j.queue[0].name, "b");
        assert!(j.delete_song(0)); // deleting the playing song stops it
        assert_eq!(j.playing, None);
        assert!(!j.delete_song(5));
    }

    #[test]
    fn play_rejects_bad_or_empty() {
        let mut j = Jukebox::new();
        assert!(!j.play(0));
        j.queue.push(Song { name: "e".into(), notes: vec![] });
        assert!(!j.play(0));
        j.queue.push(Song { name: "f".into(), notes: vec![0, 4] });
        assert!(j.play(1));
        assert_eq!(j.playing, Some(1));
    }

    #[test]
    fn playback_fires_each_note_once() {
        let mut j = Jukebox::new();
        j.queue.push(Song { name: "t".into(), notes: vec![0, 2, 4] });
        assert!(j.play(0));
        // Fire notes one NOTE_SECS apart.
        let f1 = j.step(NOTE_SECS + 0.01);
        assert_eq!(f1, vec![0]);
        let f2 = j.step(NOTE_SECS);
        assert_eq!(f2, vec![2]);
        let f3 = j.step(NOTE_SECS);
        assert_eq!(f3, vec![4]);
        assert_eq!(j.playing, None, "auto-stops at end");
        assert!(j.playing_done());
    }

    #[test]
    fn playback_can_skip_ahead_in_one_step() {
        let mut j = Jukebox::new();
        j.queue.push(Song { name: "t".into(), notes: vec![0, 2, 4] });
        assert!(j.play(0));
        let f = j.step(NOTE_SECS * 2.5); // should fire notes 0 and 1
        assert_eq!(f, vec![0, 2]);
        assert_eq!(j.played, 2);
    }

    #[test]
    fn stop_resets_playback() {
        let mut j = Jukebox::new();
        j.queue.push(Song { name: "t".into(), notes: vec![0, 2] });
        assert!(j.play(0));
        j.step(0.1);
        j.stop();
        assert_eq!(j.playing, None);
        assert!((j.play_t).abs() < 1e-6);
        assert_eq!(j.played, 0);
    }

    #[test]
    fn step_without_playback_is_quiet() {
        let mut j = Jukebox::new();
        let f = j.step(0.5);
        assert!(f.is_empty());
    }

    #[test]
    fn queue_notes_sums() {
        let mut j = Jukebox::new();
        j.add_note(0);
        j.add_note(1);
        j.save_song("a");
        j.add_note(2);
        j.save_song("b");
        assert_eq!(j.queue_notes(), 3);
    }
}
