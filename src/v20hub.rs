// v20: Daily Banana Challenge + Banana Blitz hub tabs — rendering and
// wiring. The pure logic lives in challenge.rs and blitz.rs; this module
// draws the boards, pays out claims and the new-best bonus, and plays
// sounds. No file I/O here (persistence is app.rs).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

use crate::blitz::{self, Submit, RUN_SECONDS};
use crate::challenge::{self, Kind};

/// Index of the Daily Challenge tab inside the v10 hub.
pub const DAILY_TAB: usize = 26;
/// Index of the Blitz tab inside the v10 hub.
pub const BLITZ_TAB: usize = 27;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const PANEL: Color32 = Color32::from_rgb(60, 48, 22);

// ---------------------------------------------------------------------------
// Tab 26: Daily Banana Challenge
// ---------------------------------------------------------------------------

/// The Daily Banana Challenge hub tab. Called from the v10 hub dispatch.
pub fn tab_daily(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let today = challenge::today_str();
    let day = c.challenge.day.clone();
    let streak = c.challenge.streak;
    let best_streak = c.challenge.best_streak;
    let claimed_total = c.challenge.total_claimed;
    let casino_wins = c.casino.wins;
    // Snapshot everything the closures below need (v19 lesson: closures want
    // an exclusive &mut c, so no borrows of c may be alive inside them).
    let infos: Vec<(Kind, u32, i64, u64, bool, u32)> = c
        .challenge
        .challenges
        .iter()
        .map(|ch| {
            let prog = c.challenge.progress_of(ch.kind, casino_wins);
            (ch.kind, ch.goal, ch.coins, ch.xp, ch.claimed, prog)
        })
        .collect();

    // Header: the day and the streak.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f4c5} Daily Challenge")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "\u{1f525} {} day streak (best {})",
                    streak, best_streak
                ))
                .size(12.0)
                .color(if streak > 0 { GOOD } else { DIM }),
            );
        });
    });
    ui.label(
        RichText::new(format!(
            "{} \u{2014} three fresh challenges, midnight rollover",
            day
        ))
        .size(11.0)
        .color(DIM),
    );
    ui.add_space(6.0);

    // One panel per challenge.
    for (i, info) in infos.iter().enumerate() {
        let (kind, goal, coins, xp, claimed, prog) = *info; // all Copy
        let done = prog >= goal;
        let frame = egui::Frame::new()
            .fill(PANEL)
            .corner_radius(10.0)
            .inner_margin(8.0);
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let icon = match kind {
                    Kind::Calcs => "\u{1f522}",
                    Kind::Peels => "\u{1f34c}",
                    Kind::StackRun => "\u{1f34c}\u{fe0f}\u{1f9f1}",
                    Kind::MatchWin => "\u{1f9e0}",
                    Kind::CasinoWins => "\u{1f3b0}",
                };
                ui.label(
                    RichText::new(format!("{} {}", icon, kind.desc(goal)))
                        .size(13.0)
                        .strong()
                        .color(CREAM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("+{}c  +{}xp", coins, xp))
                            .size(12.0)
                            .color(BANANA),
                    );
                });
            });
            ui.add_space(4.0);
            // Progress bar toward the goal.
            let frac = (prog as f32 / goal as f32).min(1.0);
            let bar = egui::ProgressBar::new(frac)
                .text(format!("{}/{}", prog.min(goal), goal))
                .desired_width(ui.available_width());
            ui.add(bar);
            ui.add_space(4.0);
            if claimed {
                ui.label(
                    RichText::new("\u{2705} Claimed \u{2014} see you tomorrow")
                        .size(12.0)
                        .color(GOOD),
                );
            } else if done {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Claim reward")
                                .size(12.0)
                                .strong()
                                .color(Color32::BLACK),
                        )
                        .fill(BANANA)
                        .corner_radius(8.0),
                    )
                    .clicked()
                {
                    claim_challenge(c, i, casino_wins, &today);
                }
            } else {
                ui.label(
                    RichText::new(format!(
                        "{} to go \u{2014} keep peeling",
                        goal - prog
                    ))
                    .size(11.0)
                    .color(DIM),
                );
            }
        });
        ui.add_space(6.0);
    }

    ui.label(
        RichText::new(format!(
            "Lifetime claims: {} \u{2022} claim on consecutive days for a +{}/day streak bonus (cap +{})",
            claimed_total,
            challenge::STREAK_BONUS_PER_DAY,
            challenge::STREAK_BONUS_CAP
        ))
        .size(10.5)
        .color(DIM),
    );
}

/// Claim challenge `i` and pay out coins + XP.
fn claim_challenge(c: &mut BananaCalc, i: usize, casino_wins: u32, today: &str) {
    if let Some((coins, xp, streak_after)) = c.challenge.claim(i, casino_wins, today) {
        c.wallet.earn(coins);
        c.evolution.award_xp(xp);
        c.coin_msg = Some(format!(
            "+{} coins, +{} XP \u{2014} challenge complete! Streak day {}.",
            coins, xp, streak_after
        ));
        c.achievements.toasts.push(crate::achv::Toast {
            title: "Challenge complete!",
            desc: "The board respects you.",
            icon: "\u{1f4c5}",
            start: std::time::Instant::now(),
        });
        if !c.sound.muted {
            crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 988.0], 70);
        }
        c.maybe_save();
    }
}

// ---------------------------------------------------------------------------
// Tab 27: Banana Blitz
// ---------------------------------------------------------------------------

/// Pay the new-best coin bonus if the just-finished run earned one. Called
/// from the ui tick (time-out endings) and from the hub (wrong-answer
/// endings), so neither path pays twice.
pub fn blitz_payout(c: &mut BananaCalc) {
    if !c.blitz.new_best {
        return;
    }
    c.blitz.new_best = false;
    c.wallet.earn(crate::economy::BLITZ_NEW_BEST_COINS);
    c.coin_msg = Some(format!(
        "+{} coins \u{2014} new blitz best ({} points)!",
        crate::economy::BLITZ_NEW_BEST_COINS,
        c.blitz.score
    ));
    c.achievements.toasts.push(crate::achv::Toast {
        title: "Blitz record!",
        desc: "Thirty seconds of pure banana arithmetic.",
        icon: "\u{26a1}",
        start: std::time::Instant::now(),
    });
    c.maybe_save();
}

/// The Banana Blitz hub tab. Called from the v10 hub dispatch.
pub fn tab_blitz(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot (closures below need exclusive access to c).
    let running = c.blitz.running;
    let best = c.blitz.best;
    let runs = c.blitz.runs;
    let score = c.blitz.score;
    let streak = c.blitz.streak;
    let answered = c.blitz.answered;
    let correct = c.blitz.correct;
    let time_left = c.blitz.time_left;
    let question = c.blitz.question;
    let buffer = c.blitz.buffer.clone();
    let best_streak = c.blitz.best_streak;

    ui.label(
        RichText::new("\u{26a1} Banana Blitz")
            .size(14.0)
            .strong()
            .color(BANANA),
    );

    if running {
        // --- Live run: timer, question, answer pad. ---
        let frac = (time_left / RUN_SECONDS).clamp(0.0, 1.0);
        let bar = egui::ProgressBar::new(frac)
            .text(format!("{:.1}s", time_left))
            .desired_width(ui.available_width());
        ui.add(bar);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Score {}", score))
                    .size(13.0)
                    .strong()
                    .color(BANANA),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("Streak {}", streak))
                    .size(13.0)
                    .color(if streak > 0 { GOOD } else { CREAM }),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Best {}", best))
                        .size(12.0)
                        .color(DIM),
                );
            });
        });
        ui.add_space(8.0);

        // The question, big and centered (reserve the space, then paint).
        let qrect = ui
            .allocate_exact_size(
                egui::vec2(ui.available_width(), 56.0),
                egui::Sense::hover(),
            )
            .0;
        let painter = ui.painter();
        painter.rect_filled(qrect, 10.0, PANEL);
        painter.text(
            qrect.center(),
            egui::Align2::CENTER_CENTER,
            format!("{} = ?", question.text()),
            egui::FontId::proportional(26.0),
            CREAM,
        );
        ui.add_space(8.0);

        // Typed answer so far.
        ui.horizontal(|ui| {
            ui.label(RichText::new("Answer:").size(12.0).color(DIM));
            ui.label(
                RichText::new(if buffer.is_empty() {
                    "_".to_string()
                } else {
                    buffer.clone()
                })
                .size(16.0)
                .strong()
                .color(BANANA),
            );
        });
        ui.add_space(4.0);

        // The answer pad: its own 3x4 grid, never the main keypad.
        egui::Grid::new("blitz_pad")
            .spacing(egui::vec2(6.0, 6.0))
            .show(ui, |ui| {
                for row in [["7", "8", "9"], ["4", "5", "6"], ["1", "2", "3"]] {
                    for d in row {
                        if pad_button(ui, d, 16.0) {
                            c.blitz.push_digit(d.chars().next().unwrap());
                            if !c.sound.muted {
                                crate::orchestra::play_note(440.0);
                            }
                        }
                    }
                    ui.end_row();
                }
                if pad_button(ui, "\u{232b}", 14.0) {
                    // Backspace.
                    c.blitz.backspace();
                    if !c.sound.muted {
                        crate::orchestra::play_note(330.0);
                    }
                }
                if pad_button(ui, "0", 16.0) {
                    c.blitz.push_digit('0');
                    if !c.sound.muted {
                        crate::orchestra::play_note(440.0);
                    }
                }
                // Submit.
                let submit = ui
                    .add(
                        egui::Button::new(
                            RichText::new("\u{2713}")
                                .size(16.0)
                                .strong()
                                .color(Color32::BLACK),
                        )
                        .fill(if streak >= 3 { GOOD } else { BANANA })
                        .corner_radius(8.0)
                        .min_size(egui::vec2(64.0, 40.0)),
                    )
                    .clicked();
                ui.end_row();
                if submit {
                    let res = c.blitz.submit();
                    if !c.sound.muted {
                        match res {
                            Submit::Correct => {
                                crate::orchestra::play_melody(&[659.0, 880.0], 60)
                            }
                            Submit::Wrong | Submit::WrongOver => {
                                crate::orchestra::play_note(196.0)
                            }
                            Submit::Ignored => {}
                        }
                    }
                    if res == Submit::Wrong {
                        c.coin_msg = Some(
                            format!(
                                "\u{23f1} -{}s and the streak is gone",
                                blitz::TIME_PENALTY as i32
                            ),
                        );
                    }
                    if res == Submit::WrongOver {
                        blitz_payout(c);
                    }
                }
            });
        ui.add_space(6.0);
        ui.label(
            RichText::new("Wrong answer: -2 seconds, streak reset. Difficulty ramps as the clock runs down.")
                .size(10.5)
                .color(DIM),
        );
    } else {
        // --- Idle / game-over screen. ---
        ui.add_space(4.0);
        ui.label(
            RichText::new("Thirty seconds. As many questions as your banana brain can handle.")
                .size(12.0)
                .color(CREAM),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Best score: {}", best))
                    .size(13.0)
                    .strong()
                    .color(BANANA),
            );
            ui.add_space(12.0);
            ui.label(
                RichText::new(format!("Runs: {}", runs))
                    .size(12.0)
                    .color(DIM),
            );
        });
        if runs > 0 {
            ui.label(
                RichText::new(format!(
                    "Last run: {} points \u{2022} {} of {} correct \u{2022} best streak {}",
                    score, correct, answered, best_streak
                ))
                .size(11.5)
                .color(CREAM),
            );
        }
        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    RichText::new("Start the blitz \u{26a1}")
                        .size(14.0)
                        .strong()
                        .color(Color32::BLACK),
                )
                .fill(BANANA)
                .corner_radius(10.0),
            )
            .clicked()
        {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1);
            c.blitz.start(seed);
            if !c.sound.muted {
                crate::orchestra::play_note(523.0);
            }
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "A new personal best pays +{} coins.",
                crate::economy::BLITZ_NEW_BEST_COINS
            ))
            .size(10.5)
            .color(DIM),
        );
    }
}

/// A pad button with a fixed footprint. Returns true when clicked.
fn pad_button(ui: &mut egui::Ui, label: &str, size: f32) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).size(size).strong().color(CREAM))
            .fill(PANEL)
            .corner_radius(8.0)
            .min_size(egui::vec2(64.0, 40.0)),
    )
    .clicked()
}
