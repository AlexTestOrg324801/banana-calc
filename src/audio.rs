// Audio: monkey keypress sound, slide whistle, espeak announcer + pet voice.
// No audio deps: everything shells out to aplay/pw-play/espeak-ng.
use crate::app::fmt;
use crate::data::{Quote, Weather, location};

// Monkey keypress sound: trimmed from "Dusky-leaf-monkey-call-kaeng-krachan.ogg"
// by Rushenb, Wikimedia Commons, licensed CC BY-SA 4.0.
// https://commons.wikimedia.org/wiki/File:Dusky-leaf-monkey-call-kaeng-krachan.ogg
pub const MONKEY_WAV: &[u8] = include_bytes!("../assets/monkey.wav");
// Slide whistle for divide-by-zero: synthesized 650->2000 Hz sine sweep.
pub const SLIDE_WAV: &[u8] = include_bytes!("../assets/slide.wav");
/// Plays the monkey sound on keypresses. No audio deps: pipes the embedded
/// WAV through `aplay` (falls back to `pw-play`), so it works on any ALSA or
/// PipeWire desktop without linking audio libraries.
pub struct SoundPlayer {
    pub muted: bool,
    pub last_play: Option<std::time::Instant>,
    pub tmp: Option<std::path::PathBuf>,
    pub slide_tmp: Option<std::path::PathBuf>,
}

/// Play a wav file through aplay, falling back to pw-play.
pub fn play_file(path: &str) {
    for player in ["aplay", "pw-play"] {
        let spawned = std::process::Command::new(player)
            .arg(path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok();
        if spawned {
            break;
        }
    }
}

impl SoundPlayer {
    pub fn new() -> Self {
        Self {
            muted: false,
            last_play: None,
            tmp: None,
            slide_tmp: None,
        }
    }

    /// Divide-by-zero celebration: slide whistle, then a monkey call.
    pub fn play_div_zero(&self) {
        if self.muted {
            return;
        }
        let pid = std::process::id();
        let slide = std::env::temp_dir().join(format!("banana-calc-slide-{}.wav", pid));
        let monkey = std::env::temp_dir().join(format!("banana-calc-mz-{}.wav", pid));
        if std::fs::write(&slide, SLIDE_WAV).is_err() || std::fs::write(&monkey, MONKEY_WAV).is_err()
        {
            return;
        }
        let slide_s = slide.to_string_lossy().to_string();
        let monkey_s = monkey.to_string_lossy().to_string();
        std::thread::spawn(move || {
            play_file(&slide_s);
            std::thread::sleep(std::time::Duration::from_millis(350));
            play_file(&monkey_s);
            std::thread::sleep(std::time::Duration::from_millis(900));
            let _ = std::fs::remove_file(&slide_s);
            let _ = std::fs::remove_file(&monkey_s);
        });
    }

    pub fn play(&mut self) {
        if self.muted {
            return;
        }
        // Debounce rapid key mashing so calls don't stack into noise.
        if let Some(t) = self.last_play {
            if t.elapsed().as_millis() < 60 {
                return;
            }
        }
        self.last_play = Some(std::time::Instant::now());

        // Materialize the embedded WAV once, lazily.
        let path = match self.tmp.clone() {
            Some(p) => p,
            None => {
                let p = std::env::temp_dir()
                    .join(format!("banana-calc-monkey-{}.wav", std::process::id()));
                if std::fs::write(&p, MONKEY_WAV).is_err() {
                    return;
                }
                self.tmp = Some(p.clone());
                p
            }
        };
        let name = match path.to_str() {
            Some(n) => n,
            None => return,
        };

        let ok = std::process::Command::new("aplay")
            .args(["-q", name])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok();
        if !ok {
            let _ = std::process::Command::new("pw-play")
                .arg(name)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
    }
}

impl Drop for SoundPlayer {
    fn drop(&mut self) {
        if let Some(p) = &self.tmp {
            let _ = std::fs::remove_file(p);
        }
        if let Some(p) = &self.slide_tmp {
            let _ = std::fs::remove_file(p);
        }
    }
}
/// Build the announcer script from the latest quotes (and weather, if any).
pub fn voice_text(quotes: &[Quote], weather: Option<&Weather>) -> String {
    let mut s = String::from("Banana news. ");
    if let Some(w) = weather {
        s.push_str(&format!(
            "The weather in {}: {} degrees, feels like {} degrees, {}, wind {} miles per hour. ",
            location().city,
            w.temp.round() as i64,
            w.feels.round() as i64,
            w.desc(),
            w.wind.round() as i64
        ));
    }
    s.push_str("Banana stock update. ");
    for q in quotes {
        let (dir, pct) = if q.change_pct >= 0.0 {
            ("up", q.change_pct)
        } else {
            ("down", -q.change_pct)
        };
        s.push_str(&format!(
            "{} {} dollars, {} {} percent. ",
            q.name,
            q.price.round() as i64,
            dir,
            (pct * 10.0).round() / 10.0
        ));
    }
    s
}

pub fn espeak_bin() -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let local = std::path::PathBuf::from(home).join(".local/bin/espeak-ng");
    if local.exists() {
        return Some(local);
    }
    Some(std::path::PathBuf::from("espeak-ng"))
}

/// Speak the quotes in a monkey voice: espeak-ng -> pitch-shift -> aplay.
pub fn announce_monkey(quotes: &[Quote], weather: Option<&Weather>) {
    let text = voice_text(quotes, weather);
    std::thread::spawn(move || {
        let Some(espeak) = espeak_bin() else { return };
        let pid = std::process::id();
        let raw = std::env::temp_dir().join(format!("banana-voice-{pid}.wav"));
        let monkey = std::env::temp_dir().join(format!("banana-voice-monkey-{pid}.wav"));
        let (Some(raw_s), Some(monkey_s)) = (raw.to_str(), monkey.to_str()) else {
            return;
        };
        let raw_s = raw_s.to_string();
        let monkey_s = monkey_s.to_string();

        let ok = std::process::Command::new(&espeak)
            .args(["-v", "en-us", "-s", "155", "-w", &raw_s, &text])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return;
        }
        // Chipmunk the speech into monkey territory.
        let ok = std::process::Command::new("ffmpeg")
            .args([
                "-y",
                "-v",
                "error",
                "-i",
                &raw_s,
                "-af",
                "asetrate=22050*1.55,aresample=22050,atempo=1.02,volume=1.6",
                &monkey_s,
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        let _ = std::fs::remove_file(&raw);
        if !ok {
            return;
        }
        for player in ["aplay", "pw-play"] {
            let spawned = std::process::Command::new(player)
                .arg(&monkey_s)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok();
            if spawned {
                break;
            }
        }
        // Let playback finish, then clean up.
        std::thread::sleep(std::time::Duration::from_secs(30));
        let _ = std::fs::remove_file(&monkey);
    });
}

/// Voice mode: read a result aloud with escalating excitement.
pub fn speak_result(v: f64, level: u32) {
    // v11: settings can mute the spoken-voice family.
    if crate::settings::family_muted(crate::settings::Family::Voice) {
        return;
    }
    let num = fmt(v);
    let text = match level {
        0..=2 => num,
        3..=5 => format!("{num}!"),
        6..=9 => format!("{num}! bananas!"),
        _ => format!("BANANAS! {num}! bananas!"),
    };
    let speed = (150 + level * 18).min(330);
    let pitch = (50 + level * 4).min(92);
    std::thread::spawn(move || {
        let Some(espeak) = espeak_bin() else { return };
        let pid = std::process::id();
        let raw = std::env::temp_dir().join(format!("banana-speak-{pid}-{level}.wav"));
        let Some(raw_s) = raw.to_str() else { return };
        let raw_s = raw_s.to_string();
        let ok = std::process::Command::new(&espeak)
            .args([
                "-v",
                "en-us",
                "-s",
                &speed.to_string(),
                "-p",
                &pitch.to_string(),
                "-w",
                &raw_s,
                &text,
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return;
        }
        for player in ["aplay", "pw-play"] {
            let spawned = std::process::Command::new(player)
                .arg(&raw_s)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok();
            if spawned {
                break;
            }
        }
        // Let playback finish, then clean up.
        std::thread::sleep(std::time::Duration::from_secs(6));
        let _ = std::fs::remove_file(&raw);
    });
}
/// Speak arbitrary text with espeak (pet chatter). Fire-and-forget thread.
/// Speak `text` with espeak at the given speed/pitch, play it, clean up.
pub fn speak_file(text: &str, speed: u32, pitch: u32, prefix: &str) {
    // v11: settings can mute the spoken-voice family.
    if crate::settings::family_muted(crate::settings::Family::Voice) {
        return;
    }
    let text = text.to_string();
    let prefix = prefix.to_string();
    std::thread::spawn(move || {
        let Some(espeak) = espeak_bin() else { return };
        let pid = std::process::id();
        let raw = std::env::temp_dir().join(format!("{prefix}-{pid}.wav"));
        let Some(raw_s) = raw.to_str() else { return };
        let raw_s = raw_s.to_string();
        let ok = std::process::Command::new(&espeak)
            .args([
                "-v",
                "en-us",
                "-s",
                &speed.to_string(),
                "-p",
                &pitch.to_string(),
                "-w",
                &raw_s,
                &text,
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            return;
        }
        for player in ["aplay", "pw-play"] {
            let spawned = std::process::Command::new(player)
                .arg(&raw_s)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .is_ok();
            if spawned {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(4));
        let _ = std::fs::remove_file(&raw);
    });
}

/// The pet's happy voice.
pub fn pet_speak(text: &str) {
    speak_file(text, 175, 72, "banana-pet");
}

/// v6: Haunted Calc — a low, slow whisper from beyond the peel.
pub fn whisper_speak(text: &str) {
    speak_file(text, 110, 25, "banana-whisper");
}
