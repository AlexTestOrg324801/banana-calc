// v13: Peely Rhythm Game \u{1f3ae} — the Jukebox composes songs; now you
// play them. Notes slide toward the hit line; tap on the beat for Perfects,
// build combos, and chase the top of the banana leaderboard. Melody notes
// always sound (the song stays audible); your taps are the score.
use crate::jukebox::{NOTE_SECS, Song};

pub const PERFECT_WIN: f32 = 0.09;
pub const GOOD_WIN: f32 = 0.18;
/// Seconds of quiet before the first note arrives.
pub const LEAD_IN: f32 = 1.2;
pub const BOARD_MAX: usize = 5;
/// Accuracy needed to earn coins for a run.
pub const PAY_ACC: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Phase {
    #[default]
    Idle,
    Playing,
    Results,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Judge {
    Perfect,
    Good,
    Whiff,
}

/// 0 pending, 1 perfect, 2 good, 3 missed.
#[derive(Default)]
pub struct Rhythm {
    pub phase: Phase,
    pub song_name: String,
    /// Scale index per note (drives the melody frequency).
    pub note_idx: Vec<usize>,
    /// Arrival time per note.
    pub note_times: Vec<f32>,
    pub hit: Vec<u8>,
    pub t: f32,
    pub score: u64,
    pub combo: u32,
    pub max_combo: u32,
    pub perfects: u32,
    pub goods: u32,
    pub misses: u32,
}

/// One leaderboard row.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct ScoreEntry {
    pub song: String,
    pub score: u64,
    /// 0.0..=1.0 accuracy.
    pub acc: f32,
    pub day: i64,
}

/// Persisted top-5 board.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RhythmBoard {
    pub entries: Vec<ScoreEntry>,
}

impl RhythmBoard {
    /// Insert an entry, keep the board sorted and capped.
    pub fn record(&mut self, e: ScoreEntry) {
        self.entries.push(e);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        self.entries.truncate(BOARD_MAX);
    }
}

/// Events from step(): which notes just arrived, and whether the run ended.
#[derive(Default)]
pub struct RhythmEvents {
    /// Indices of notes whose arrival time passed this frame.
    pub arrived: Vec<usize>,
    /// Notes that blew past the good window (auto-missed).
    pub missed: Vec<usize>,
    pub finished: bool,
}

impl Rhythm {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total(&self) -> usize {
        self.note_times.len()
    }

    /// Begin a run with a song's notes.
    pub fn start(&mut self, song: &Song) {
        self.phase = Phase::Playing;
        self.song_name = song.name.clone();
        self.note_idx = song.notes.clone();
        self.note_times = song
            .notes
            .iter()
            .enumerate()
            .map(|(i, _)| LEAD_IN + i as f32 * NOTE_SECS)
            .collect();
        self.hit = vec![0; self.note_times.len()];
        self.t = 0.0;
        self.score = 0;
        self.combo = 0;
        self.max_combo = 0;
        self.perfects = 0;
        self.goods = 0;
        self.misses = 0;
    }

    /// Advance the song clock; auto-miss notes past the window.
    pub fn step(&mut self, dt: f32) -> RhythmEvents {
        let mut ev = RhythmEvents::default();
        if self.phase != Phase::Playing {
            return ev;
        }
        self.t += dt;
        for i in 0..self.note_times.len() {
            if self.hit[i] != 0 {
                continue;
            }
            let dt_note = self.t - self.note_times[i];
            if dt_note >= 0.0 && dt_note <= GOOD_WIN {
                ev.arrived.push(i);
            }
            if dt_note > GOOD_WIN {
                self.hit[i] = 3;
                self.misses += 1;
                self.combo = 0;
                ev.missed.push(i);
            }
        }
        let done = (0..self.note_times.len()).all(|i| self.hit[i] != 0);
        if done {
            self.phase = Phase::Results;
            ev.finished = true;
        }
        ev
    }

    /// Judge a tap against the nearest hittable note.
    pub fn tap(&mut self) -> Judge {
        if self.phase != Phase::Playing {
            return Judge::Whiff;
        }
        // Find the nearest pending note within the good window.
        let mut best: Option<(usize, f32)> = None;
        for i in 0..self.note_times.len() {
            if self.hit[i] != 0 {
                continue;
            }
            let d = (self.t - self.note_times[i]).abs();
            if d <= GOOD_WIN && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((i, d));
            }
        }
        let Some((i, d)) = best else {
            return Judge::Whiff;
        };
        if d <= PERFECT_WIN {
            self.hit[i] = 1;
            self.perfects += 1;
            self.combo += 1;
            self.score += 100 + self.combo_bonus();
        } else {
            self.hit[i] = 2;
            self.goods += 1;
            self.combo += 1;
            self.score += 50 + self.combo_bonus();
        }
        if self.combo > self.max_combo {
            self.max_combo = self.combo;
        }
        if d <= PERFECT_WIN {
            Judge::Perfect
        } else {
            Judge::Good
        }
    }

    fn combo_bonus(&self) -> u64 {
        // Bonus only kicks in after a 10-combo streak is broken/extended:
        // combos 1..=10 give nothing, 11..=20 give +10, and so on.
        ((self.combo.saturating_sub(1)) / 10) as u64 * 10
    }

    /// 0.0..=1.0 accuracy (perfects count full, goods half).
    pub fn accuracy(&self) -> f32 {
        if self.total() == 0 {
            return 0.0;
        }
        (self.perfects as f32 + self.goods as f32 * 0.5) / self.total() as f32
    }

    /// Coins earned for finishing: only at PAY_ACC or better.
    pub fn reward_coins(&self) -> i64 {
        if self.accuracy() >= PAY_ACC {
            (self.score / 10).max(10) as i64
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Song {
        Song {
            name: "Test Tune".into(),
            notes: vec![0, 2, 4, 2, 0],
        }
    }

    #[test]
    fn start_lays_out_note_times() {
        let mut r = Rhythm::new();
        r.start(&song());
        assert_eq!(r.phase, Phase::Playing);
        assert_eq!(r.total(), 5);
        assert!((r.note_times[0] - LEAD_IN).abs() < 1e-6);
        assert!((r.note_times[1] - (LEAD_IN + NOTE_SECS)).abs() < 1e-6);
    }

    #[test]
    fn perfect_tap_scores_and_combos() {
        let mut r = Rhythm::new();
        r.start(&song());
        r.t = LEAD_IN; // exactly on note 0
        assert_eq!(r.tap(), Judge::Perfect);
        assert_eq!(r.perfects, 1);
        assert_eq!(r.combo, 1);
        assert_eq!(r.score, 100);
    }

    #[test]
    fn good_tap_scores_less() {
        let mut r = Rhythm::new();
        r.start(&song());
        r.t = LEAD_IN + 0.12; // between perfect and good windows
        assert_eq!(r.tap(), Judge::Good);
        assert_eq!(r.goods, 1);
        assert_eq!(r.score, 50);
    }

    #[test]
    fn whiff_outside_window() {
        let mut r = Rhythm::new();
        r.start(&song());
        r.t = 0.0; // far from any note
        assert_eq!(r.tap(), Judge::Whiff);
        assert_eq!(r.score, 0);
        assert_eq!(r.combo, 0);
    }

    #[test]
    fn missed_notes_break_combo() {
        let mut r = Rhythm::new();
        r.start(&song());
        // Hit note 0 perfectly, then let everything else fly past.
        r.t = LEAD_IN;
        r.tap();
        assert_eq!(r.combo, 1);
        let ev = r.step(GOOD_WIN + 10.0);
        assert_eq!(r.misses, 4);
        assert_eq!(r.combo, 0);
        assert!(ev.finished);
        assert_eq!(r.phase, Phase::Results);
    }

    #[test]
    fn accuracy_counts_goods_half() {
        let mut r = Rhythm::new();
        r.start(&song());
        // 5 notes: 2 perfect + 2 good + 1 miss => (2 + 1)/5 = 0.6
        r.perfects = 2;
        r.goods = 2;
        r.misses = 1;
        assert!((r.accuracy() - 0.6).abs() < 1e-6);
    }

    #[test]
    fn reward_only_above_threshold() {
        let mut r = Rhythm::new();
        r.start(&song());
        r.perfects = 5;
        r.score = 600;
        assert!(r.reward_coins() >= 10);
        r.goods = 0;
        r.perfects = 2;
        r.goods = 3; // acc = (2+1.5)/5 = 0.7 < 0.9
        assert_eq!(r.reward_coins(), 0);
    }

    #[test]
    fn combo_bonus_grows() {
        let mut r = Rhythm::new();
        r.start(&song());
        // 10 perfect taps in a row: each adds 100 + floor(combo/10)*10.
        for i in 0..5 {
            r.t = LEAD_IN + i as f32 * NOTE_SECS;
            r.tap();
        }
        // 5 perfects, combos 1..5, no bonus yet: 500.
        assert_eq!(r.score, 500);
        // Now a 10-combo run on a fresh song.
        let mut r2 = Rhythm::new();
        r2.start(&Song {
            name: "Long".into(),
            notes: vec![0; 12],
        });
        for i in 0..12 {
            r2.t = LEAD_IN + i as f32 * NOTE_SECS;
            r2.tap();
        }
        // combos 1..10 give no bonus, combo 11 and 12 give +10 each:
        // 12*100 + 20 = 1220.
        assert_eq!(r2.score, 1220);
        assert_eq!(r2.max_combo, 12);
    }

    #[test]
    fn board_sorts_and_caps() {
        let mut b = RhythmBoard::default();
        for i in 0..8 {
            b.record(ScoreEntry {
                song: format!("song {}", i),
                score: (i * 100) as u64,
                acc: 0.9,
                day: 1,
            });
        }
        assert_eq!(b.entries.len(), BOARD_MAX);
        assert_eq!(b.entries[0].score, 700);
        assert_eq!(b.entries[4].score, 300);
        // Recording a winner puts it on top.
        b.record(ScoreEntry {
            song: "winner".into(),
            score: 9999,
            acc: 1.0,
            day: 2,
        });
        assert_eq!(b.entries[0].song, "winner");
    }

    #[test]
    fn idle_tap_is_whiff() {
        let mut r = Rhythm::new();
        assert_eq!(r.tap(), Judge::Whiff);
        let ev = r.step(1.0);
        assert!(ev.arrived.is_empty());
        assert!(!ev.finished);
    }
}