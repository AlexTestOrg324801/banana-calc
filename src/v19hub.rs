// v19: Banana Memory Match hub tab — rendering + wiring for the card-matching
// mini-game. The pure logic lives in matchgame.rs; this module draws the 4x4
// grid, plays sounds, schedules the mismatch hide-beat, and awards the
// new-best coin bonus. No file I/O here (persistence is app.rs).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::matchgame::{self, Card, Flip, CARDS};

/// Index of the Memory Match tab inside the v10 hub.
pub const MATCH_TAB: usize = 25;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);
const CARD_BACK: Color32 = Color32::from_rgb(60, 48, 22);
const CARD_FACE: Color32 = Color32::from_rgb(255, 232, 70);
const CARD_MATCHED: Color32 = Color32::from_rgb(120, 200, 110);

/// How long mismatched cards stay face-up before hiding (ms).
const HIDE_BEAT_MS: u64 = 750;

/// The Banana Memory Match hub tab. Called from the v10 hub dispatch.
pub fn tab_match(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot the state up front: the UI closures below need exclusive
    // access to `c` for flips and new runs.
    let moves = c.match_game.moves;
    let best = c.match_game.best_moves;
    let won = c.match_game.won;
    let started = c.match_game.started;
    let new_best = c.match_game.is_new_best();
    let cards = c.match_game.cards.clone();
    // Header: moves / best / new-run button.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Moves {}", moves))
                .size(13.0)
                .strong()
                .color(BANANA),
        );
        ui.add_space(12.0);
        ui.label(
            RichText::new(match best {
                Some(b) => format!("Best {}", b),
                None => "Best —".to_string(),
            })
            .size(13.0)
            .color(CREAM),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(RichText::new("New").size(12.0)).clicked() {
                new_run(c);
            }
        });
    });
    ui.add_space(6.0);

    // 4x4 card grid.
    let card_w = (ui.available_width() - 18.0) / 4.0;
    egui::Grid::new("match_cards")
        .spacing(egui::vec2(6.0, 6.0))
        .show(ui, |ui| {
            for (i, card) in cards.iter().enumerate() {
                let (fill, face) = card_style(card);
                let btn = egui::Button::new(
                    RichText::new(face)
                        .size(22.0)
                        .color(if card.matched { GOOD } else { Color32::from_rgb(40, 30, 10) }),
                )
                .fill(fill)
                .stroke(egui::Stroke::new(1.5, Color32::from_rgb(94, 63, 22)))
                .corner_radius(8.0)
                .min_size(egui::vec2(card_w, 52.0));
                if ui.add(btn).clicked() {
                    match_flip(c, i);
                }
                if (i + 1) % 4 == 0 {
                    ui.end_row();
                }
            }
        });
    ui.add_space(8.0);

    // Status line.
    ui.vertical_centered(|ui| {
        if won {
            ui.label(
                RichText::new(format!(
                    "Cleared in {} moves! \u{1f389}",
                    moves
                ))
                .size(13.0)
                .strong()
                .color(GOOD),
            );
            if new_best {
                ui.label(RichText::new("new personal best! \u{1f3c6}").size(12.0).color(GOOD));
            }
            if ui
                .button(RichText::new("\u{1f9e0} Play again").size(14.0).strong())
                .clicked()
            {
                new_run(c);
            }
        } else if !started {
            ui.label(
                RichText::new("flip two cards — find all eight banana pairs")
                    .size(11.0)
                    .color(DIM),
            );
        } else {
            ui.label(
                RichText::new("match the pairs — mismatches hide again")
                    .size(11.0)
                    .color(DIM),
            );
        }
    });
    if let Some(msg) = &c.coin_msg {
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(msg).size(11.5).color(GOOD));
        });
    }
}

/// Fill + face for a card, based on its state.
fn card_style(card: &Card) -> (Color32, &'static str) {
    if card.matched {
        (CARD_MATCHED, matchgame::FACES[card.pair as usize])
    } else if card.up {
        (CARD_FACE, matchgame::FACES[card.pair as usize])
    } else {
        (CARD_BACK, "\u{1f34c}")
    }
}

/// Deal a fresh run (keeps the personal best inside `reset`).
pub fn new_run(c: &mut BananaCalc) {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    c.match_game.reset(seed);
    c.match_hide_at = None;
    c.coin_msg = None;
    c.maybe_save();
}

/// Flip a card: wires sound, the mismatch hide-beat, the win toast, and the
/// new-best coin bonus.
pub fn match_flip(c: &mut BananaCalc, i: usize) {
    let best_before = c.match_game.best_moves;
    let res = c.match_game.flip(i);
    if !c.sound.muted {
        match res {
            Flip::Reveal => crate::orchestra::play_note(523.0),
            Flip::Matched | Flip::Won => {
                crate::orchestra::play_melody(&[659.0, 880.0], 80)
            }
            Flip::Mismatched => crate::orchestra::play_note(196.0),
            Flip::Ignored => {}
        }
    }
    if res == Flip::Mismatched {
        // Hide the pair again after a beat (match_tick resolves it).
        c.match_hide_at = Some(
            std::time::Instant::now() + std::time::Duration::from_millis(HIDE_BEAT_MS),
        );
    }
    if res == Flip::Won {
        // v20: daily challenge progress.
        c.challenge.today.match_wins += 1;
        if c.match_game.best_moves != best_before {
            // New personal best: a small, bounded coin bonus + toast.
            c.wallet.earn(matchgame::NEW_BEST_COINS);
            c.coin_msg = Some(format!(
                "+{} coins — best clear in {} moves!",
                matchgame::NEW_BEST_COINS,
                c.match_game.best_moves.unwrap_or(c.match_game.moves)
            ));
            c.achievements.toasts.push(crate::achv::Toast {
                title: "Memory master!",
                desc: "All eight pairs, remembered. Peely is taking notes.",
                icon: "\u{1f9e0}",
                start: std::time::Instant::now(),
            });
        } else {
            c.coin_msg = None;
        }
        c.maybe_save();
    }
}

/// Resolve the mismatch hide-beat when it elapses. Call from the ui tick;
/// returns true while a beat is pending (keeps the UI repainting).
pub fn match_tick(c: &mut BananaCalc) -> bool {
    if let Some(at) = c.match_hide_at {
        if std::time::Instant::now() >= at {
            c.match_hide_at = None;
            c.match_game.resolve_pending();
        }
        return true;
    }
    false
}

/// Total cards on the board (re-exported for tests/demo hooks).
pub const BOARD: usize = CARDS;
