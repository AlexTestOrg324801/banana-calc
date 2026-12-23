// v11: Settings — master mute plus per-sound-family toggles and the pet
// switch. The audio stack checks the atomic flags below; the settings panel
// (hub tab) writes them. Pure logic + cheap atomics, no audio deps.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

/// Sound families the player can mute independently.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Keypress notes (the monkey orchestra typing sounds).
    Keys,
    /// Melodies, chimes, fanfares, and effect one-shots.
    Orchestra,
    /// Spoken lines (espeak): results, talkback, Peely's voice.
    Voice,
}

/// Global mute flags, synced from the persisted Settings on load and on
/// every change. Audio code checks these instead of threading settings
/// through every call site.
pub static KEYS_MUTED: AtomicBool = AtomicBool::new(false);
pub static ORCH_MUTED: AtomicBool = AtomicBool::new(false);
pub static VOICE_MUTED: AtomicBool = AtomicBool::new(false);

/// Is this family currently muted (master or family-level)?
pub fn family_muted(f: Family) -> bool {
    match f {
        Family::Keys => KEYS_MUTED.load(Ordering::Relaxed),
        Family::Orchestra => ORCH_MUTED.load(Ordering::Relaxed),
        Family::Voice => VOICE_MUTED.load(Ordering::Relaxed),
    }
}

/// Persisted settings. Old saves default everything to permissive.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Kills ALL sound (wires to SoundPlayer.muted).
    pub master_muted: bool,
    pub keys_muted: bool,
    pub orchestra_muted: bool,
    pub voice_muted: bool,
    /// Desktop pet (Peely) enabled.
    pub pet_enabled: bool,
    /// Show the live stock/weather ticker strip.
    pub ticker_enabled: bool,
    /// v19: high-contrast accessibility mode — boosts every theme's text
    /// colors to clear WCAG-style contrast ratios. Old saves default off.
    #[serde(default)]
    pub high_contrast: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master_muted: false,
            keys_muted: false,
            orchestra_muted: false,
            voice_muted: false,
            pet_enabled: true,
            ticker_enabled: true,
            high_contrast: false,
        }
    }
}

impl Settings {
    /// Push the persisted flags into the atomic gates + SoundPlayer.
    pub fn apply(&self, sound: &mut crate::audio::SoundPlayer) {
        KEYS_MUTED.store(self.keys_muted, Ordering::Relaxed);
        ORCH_MUTED.store(self.orchestra_muted, Ordering::Relaxed);
        VOICE_MUTED.store(self.voice_muted, Ordering::Relaxed);
        sound.muted = self.master_muted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_permissive() {
        let s = Settings::default();
        assert!(!s.master_muted);
        assert!(!s.keys_muted);
        assert!(!s.orchestra_muted);
        assert!(!s.voice_muted);
        assert!(s.pet_enabled);
        assert!(s.ticker_enabled);
        assert!(!s.high_contrast);
    }

    #[test]
    fn flags_start_unmuted() {
        // Reset to a known state first (tests may run in any order).
        KEYS_MUTED.store(false, Ordering::Relaxed);
        ORCH_MUTED.store(false, Ordering::Relaxed);
        VOICE_MUTED.store(false, Ordering::Relaxed);
        assert!(!family_muted(Family::Keys));
        assert!(!family_muted(Family::Orchestra));
        assert!(!family_muted(Family::Voice));
    }

    #[test]
    fn apply_syncs_gates() {
        let mut sound = crate::audio::SoundPlayer::new();
        let s = Settings {
            master_muted: true,
            keys_muted: true,
            orchestra_muted: false,
            voice_muted: true,
            pet_enabled: false,
            ticker_enabled: false,
            high_contrast: true,
        };
        s.apply(&mut sound);
        assert!(sound.muted);
        assert!(family_muted(Family::Keys));
        assert!(!family_muted(Family::Orchestra));
        assert!(family_muted(Family::Voice));
        // Reset so other tests see clean state.
        Settings::default().apply(&mut sound);
        assert!(!sound.muted);
        assert!(!family_muted(Family::Keys));
        assert!(!family_muted(Family::Voice));
    }

    #[test]
    fn serde_roundtrip() {
        let s = Settings {
            master_muted: false,
            keys_muted: true,
            orchestra_muted: false,
            voice_muted: false,
            pet_enabled: false,
            ticker_enabled: true,
            high_contrast: true,
        };
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.keys_muted, true);
        assert_eq!(back.pet_enabled, false);
        assert!(back.high_contrast);
    }

    #[test]
    fn old_saves_default_high_contrast_off() {
        // A save written before v19 has no `high_contrast` key at all.
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            s: Settings,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert!(!h.s.high_contrast);
        assert!(h.s.pet_enabled);
    }
}
