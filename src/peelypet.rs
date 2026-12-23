// v9: Peely desktop pet. The same binary, launched with `--pet`, becomes a
// small frameless, transparent, always-on-top banana that lives on the
// desktop. The main app syncs state through
// ~/.config/banana-calc/desktop-pet.json (polled ~1/s here, written by the
// main app's save throttle). Click Peely to boop him; drag him anywhere;
// right-click or Esc sends him home.
use crate::pet::{now_ms, paint_pet, PetMood, PetState, PET_HUNGER_SECS};
use eframe::egui::{self, Color32, FontId};
use serde::{Deserialize, Serialize};

/// Where the main app and the pet sync state.
pub fn pet_file_path() -> Option<std::path::PathBuf> {
    crate::app::save_dir().map(|d| d.join("desktop-pet.json"))
}

/// The sync file: a snapshot of Peely's mood plus the pet process's pid.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct PetFile {
    #[serde(default)]
    pub hunger: f32,
    #[serde(default)]
    pub happiness: f32,
    #[serde(default)]
    pub ripeness: f32,
    #[serde(default)]
    pub total_calcs: u64,
    /// Pid of the running pet window (0 = no pet out).
    #[serde(default)]
    pub pid: u32,
    /// unix millis of the last write; the pet polls this for changes.
    #[serde(default)]
    pub updated_ms: i64,
    /// v10: cumulative boops reported by the pet window (Evolution XP source).
    /// The main app converts these into Evolution XP idempotently.
    #[serde(default)]
    pub evo_boops: u32,
}

/// Write the sync file. `pid` 0 means "keep whatever pid is already there"
/// (the main app's periodic saves must not clobber the pet's pid).
pub fn write_pet_file(state: &PetState, pid: u32) {
    let Some(p) = pet_file_path() else { return };
    let mut pf = read_pet_file().unwrap_or_default();
    pf.hunger = state.hunger;
    pf.happiness = state.happiness;
    pf.ripeness = state.ripeness;
    pf.total_calcs = state.total_calcs;
    if pid != 0 {
        pf.pid = pid;
    }
    pf.updated_ms = now_ms();
    if let Ok(txt) = serde_json::to_string(&pf) {
        if let Some(dir) = crate::app::save_dir() {
            let _ = std::fs::create_dir_all(&dir);
        }
        let _ = std::fs::write(&p, txt);
    }
}

pub fn read_pet_file() -> Option<PetFile> {
    let txt = std::fs::read_to_string(pet_file_path()?).ok()?;
    serde_json::from_str(&txt).ok()
}

/// v10: bump the cumulative boop counter (the pet window calls this on a
/// boop). The main app converts boops into Evolution XP idempotently, so this
/// just needs to be monotonic. We deliberately do NOT touch `updated_ms`, so
/// the pet window doesn't re-absorb (and flicker on) stale hunger values.
pub fn bump_boops() {
    let Some(p) = pet_file_path() else { return };
    let mut pf = read_pet_file().unwrap_or_default();
    pf.evo_boops = pf.evo_boops.wrapping_add(1);
    if let Ok(txt) = serde_json::to_string(&pf) {
        let _ = std::fs::write(&p, txt);
    }
}

/// Is the pet window actually alive? (Stale pids in the file are ignored.)
pub fn pet_running() -> bool {
    match read_pet_file() {
        Some(pf) => {
            pf.pid != 0
                && std::path::Path::new(&format!("/proc/{}", pf.pid)).exists()
        }
        None => false,
    }
}

/// Send Peely home: terminate the pet process (if any).
pub fn send_home() {
    if let Some(pf) = read_pet_file() {
        if pf.pid != 0 {
            let _ = std::process::Command::new("kill")
                .arg(pf.pid.to_string())
                .status();
        }
    }
}

/// Let Peely out: spawn this binary with --pet, then record his pid.
pub fn let_out(state: &PetState) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Ok(child) = std::process::Command::new(exe).arg("--pet").spawn() else {
        return;
    };
    let pid = child.id();
    // Detach: we never wait on him; the OS reaps him when we exit.
    std::mem::forget(child);
    write_pet_file(state, pid);
}

/// Mood straight from hunger/happiness (mirrors Pet::mood).
fn mood_from(hunger: f32, happiness: f32) -> PetMood {
    if hunger > 0.9 {
        return PetMood::Hungry;
    }
    let score = (happiness - hunger * 0.6).clamp(0.0, 1.0);
    if score > 0.8 {
        PetMood::Ecstatic
    } else if score > 0.6 {
        PetMood::Happy
    } else if score > 0.4 {
        PetMood::Content
    } else if score > 0.2 {
        PetMood::Bored
    } else {
        PetMood::Sad
    }
}

/// Boop lines, shown when the desktop Peely is clicked.
const BOOPS: [&str; 6] = [
    "hehe, that tickles!",
    "boop!",
    "banana?",
    "you calced today?",
    "more peels please",
    "\u{1f34c} x \u{1f34c} x \u{1f34c}",
];

/// The desktop pet window app.
pub struct PeelyPet {
    hunger: f32,
    happiness: f32,
    ripeness: f32,
    total_calcs: u64,
    /// updated_ms of the sync file we last absorbed.
    synced_ms: i64,
    wobble: f32,
    last_tick: std::time::Instant,
    last_poll: std::time::Instant,
    bubble: String,
    bubble_until: std::time::Instant,
    boop_index: usize,
}

impl Default for PeelyPet {
    fn default() -> Self {
        // Start from the sync file if it's there.
        let pf = read_pet_file().unwrap_or_default();
        Self {
            hunger: pf.hunger,
            happiness: pf.happiness,
            ripeness: pf.ripeness,
            total_calcs: pf.total_calcs,
            synced_ms: pf.updated_ms,
            wobble: 0.0,
            last_tick: std::time::Instant::now(),
            last_poll: std::time::Instant::now(),
            bubble: String::new(),
            bubble_until: std::time::Instant::now(),
            boop_index: 0,
        }
    }
}

impl eframe::App for PeelyPet {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = std::time::Instant::now();
        let dt = self.last_tick.elapsed().as_secs_f32();
        self.last_tick = now;
        self.wobble += dt * 2.0;
        // Hunger creeps up between syncs (visual only; the main app owns the
        // real state and will overwrite on its next save).
        self.hunger = (self.hunger + dt / PET_HUNGER_SECS).clamp(0.0, 1.0);

        // Poll the sync file ~1/s.
        if self.last_poll.elapsed().as_secs_f32() >= 1.0 {
            self.last_poll = now;
            if let Some(pf) = read_pet_file() {
                if pf.updated_ms != self.synced_ms {
                    self.synced_ms = pf.updated_ms;
                    self.hunger = pf.hunger;
                    self.happiness = pf.happiness;
                    self.ripeness = pf.ripeness;
                    self.total_calcs = pf.total_calcs;
                }
            }
        }

        let mood = mood_from(self.hunger, self.happiness);

        // Esc sends him home.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        // Keep the wobble + polling alive.
        ctx.request_repaint_after(std::time::Duration::from_millis(50));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let full = ui.available_rect_before_wrap();
                let (body, resp) =
                    ui.allocate_exact_size(full.size(), egui::Sense::click());
                // Peely himself.
                paint_pet(&ui.painter(), body, mood, self.wobble, self.ripeness);
                // Speech bubble (galley only for measurement; text does the drawing).
                if !self.bubble.is_empty() && now < self.bubble_until {
                    let font = FontId::proportional(10.5);
                    let galley =
                        ui.painter().layout_no_wrap(self.bubble.clone(), font.clone(), Color32::WHITE);
                    let pad = egui::vec2(6.0, 3.0);
                    let size = galley.size() + pad * 2.0;
                    let top = egui::pos2(
                        (body.center().x - size.x / 2.0).max(2.0),
                        (body.min.y + 2.0).max(2.0),
                    );
                    let bg = egui::Rect::from_min_size(top, size);
                    ui.painter().rect(
                        bg,
                        8.0,
                        Color32::from_rgb(255, 248, 220),
                        egui::Stroke::new(1.0, Color32::from_rgb(94, 63, 22)),
                        egui::epaint::StrokeKind::Middle,
                    );
                    ui.painter().text(
                        bg.center(),
                        egui::Align2::CENTER_CENTER,
                        &self.bubble,
                        font,
                        Color32::from_rgb(62, 42, 15),
                    );
                }
                // Interactions.
                if resp.clicked() {
                    // Boop: bubble + a little happiness wiggle.
                    self.bubble = BOOPS[self.boop_index % BOOPS.len()].to_string();
                    self.boop_index += 1;
                    self.bubble_until = now + std::time::Duration::from_secs(3);
                    self.happiness = (self.happiness + 0.02).clamp(0.0, 1.0);
                    // v10: feed Peely's Evolution (XP via the sync file).
                    bump_boops();
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if resp.secondary_clicked() {
                    // Right-click: home he goes.
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mood_mirrors_pet_rules() {
        assert_eq!(mood_from(0.95, 0.9), PetMood::Hungry);
        assert_eq!(mood_from(0.1, 0.95), PetMood::Ecstatic);
        assert_eq!(mood_from(0.5, 0.1), PetMood::Sad);
    }

    #[test]
    fn pet_file_defaults_are_safe() {
        let pf = PetFile::default();
        assert_eq!(pf.pid, 0);
        assert_eq!(pf.updated_ms, 0);
        // A zero pid must never count as running.
        assert!(!std::path::Path::new(&format!("/proc/0")).exists());
    }

    #[test]
    fn pet_file_roundtrips() {
        let pf = PetFile {
            hunger: 0.4,
            happiness: 0.7,
            ripeness: 0.2,
            total_calcs: 12,
            pid: 4242,
            updated_ms: 999,
            evo_boops: 7,
        };
        let json = serde_json::to_string(&pf).unwrap();
        let back: PetFile = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pid, 4242);
        assert_eq!(back.total_calcs, 12);
        assert_eq!(back.evo_boops, 7);
        assert!((back.hunger - 0.4).abs() < 1e-6);
    }

    #[test]
    fn old_file_missing_fields_deserializes() {
        let pf: PetFile = serde_json::from_str(r#"{"hunger":0.5}"#).unwrap();
        assert!((pf.hunger - 0.5).abs() < 1e-6);
        assert_eq!(pf.pid, 0);
        assert_eq!(pf.updated_ms, 0);
    }
}
