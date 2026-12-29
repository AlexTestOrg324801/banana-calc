// v9: Daily Banana Puzzle — one absurd math word problem per day, Wordle
// style. The puzzle is seeded from the calendar day, so everyone gets the
// same banana and it stays the same all day. Four guesses; a shared streak
// rewards coming back. Pure logic + a modal window; persistence lives in
// app.rs (DailyState is part of SaveFile).
use serde::{Deserialize, Serialize};

use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

/// Guesses allowed per day.
pub const MAX_ATTEMPTS: u8 = 4;

/// The current calendar day as a whole number of days since the Unix epoch.
/// Deterministic per local day; the seed for the day's puzzle.
pub fn day_number() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or(0)
}

/// Tiny xorshift64 PRNG. Seeded from the day so the puzzle is reproducible.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // A zero state would stall xorshift; nudge it off zero.
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// Uniform integer in `[lo, hi]`, inclusive.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next() % span) as i64
    }
}

/// A generated puzzle: the word problem and its integer answer.
pub struct Puzzle {
    pub text: String,
    pub answer: i64,
}

/// Build the day's puzzle. Deterministic: same day -> same puzzle.
pub fn puzzle_for_day(day: i64) -> Puzzle {
    // Mix the day a little so consecutive days don't share early RNG state.
    let mut rng = Rng::new((day as u64).wrapping_mul(0x51ed_1234) ^ 0x9e37_79b9);
    // Warm up a few steps.
    for _ in 0..4 {
        rng.next();
    }
    gen_puzzle(&mut rng)
}

/// One of eight absurd-but-exact templates. Every answer is an integer.
fn gen_puzzle(rng: &mut Rng) -> Puzzle {
    match rng.range(0, 7) {
        0 => {
            // Subtraction: Peely eats some of his stash.
            let have = rng.range(12, 40);
            let eaten = rng.range(3, have - 1);
            Puzzle {
                text: format!(
                    "Peely starts with {} bananas and gets so caught up in peeling that he eats {}. How many bananas are left?",
                    have, eaten
                ),
                answer: have - eaten,
            }
        }
        1 => {
            // Multiplication: hands of four.
            let hands = rng.range(2, 9);
            Puzzle {
                text: format!(
                    "A 'hand' of bananas holds exactly 4 bananas. How many bananas are in {} hands?",
                    hands
                ),
                answer: hands * 4,
            }
        }
        2 => {
            // Multiplication: calorie math (even count keeps it whole).
            let n = rng.range(2, 12) * 2;
            Puzzle {
                text: format!(
                    "One medium banana has 105 calories. How many calories are in {} bananas?",
                    n
                ),
                answer: (n / 2) * 105,
            }
        }
        3 => {
            // Multiplication: peeling rate over days.
            let rate = rng.range(5, 20);
            let days = rng.range(2, 7);
            Puzzle {
                text: format!(
                    "Peely peels {} bananas a day. At that rate, how many bananas does he peel in {} days?",
                    rate, days
                ),
                answer: rate * days,
            }
        }
        4 => {
            // Division: fair share among monkeys.
            let monkeys = rng.range(2, 5);
            let each = rng.range(3, 9);
            let total = monkeys * each;
            Puzzle {
                text: format!(
                    "{} monkeys share {} bananas evenly, with nobody getting peel-ings of envy. How many bananas does each monkey get?",
                    monkeys, total
                ),
                answer: each,
            }
        }
        5 => {
            // Addition: two hands.
            let a = rng.range(10, 50);
            let b = rng.range(10, 50);
            Puzzle {
                text: format!(
                    "Peely holds {} bananas in one hand and {} in the other. How many bananas is that in total?",
                    a, b
                ),
                answer: a + b,
            }
        }
        6 => {
            // Two-step: multiply then add.
            let bags = rng.range(2, 9);
            let loose = rng.range(1, 9);
            Puzzle {
                text: format!(
                    "Peely buys {} bags of bananas with 6 bananas in each bag, plus {} loose bananas for the road. How many bananas does he have?",
                    bags, loose
                ),
                answer: bags * 6 + loose,
            }
        }
        _ => {
            // Two-step: give some away, then split the rest.
            let friends = rng.range(2, 4);
            let each = rng.range(3, 8);
            let leftover = friends * each;
            let gave = rng.range(2, 10);
            let had = leftover + gave;
            Puzzle {
                text: format!(
                    "Peely had {} bananas, gave {} to a passing pelican, then split the rest evenly among {} friends. How many bananas did each friend get?",
                    had, gave, friends
                ),
                answer: each,
            }
        }
    }
}

/// Persisted daily-puzzle state. `#[serde(default)]` keeps old saves valid.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DailyState {
    /// Day number the current attempts belong to (-1 = never played).
    pub last_day: i64,
    /// Guesses used on the current day's puzzle.
    pub attempts: u8,
    /// Whether today's puzzle is solved.
    pub solved_today: bool,
    /// Consecutive days solved (current streak).
    pub streak: u32,
    /// Longest streak ever.
    pub best_streak: u32,
    /// Total puzzles solved all-time.
    pub total_solved: u32,
    /// The most recent guess, for display.
    pub last_guess: String,
}

impl Default for DailyState {
    fn default() -> Self {
        Self {
            last_day: -1,
            attempts: 0,
            solved_today: false,
            streak: 0,
            best_streak: 0,
            total_solved: 0,
            last_guess: String::new(),
        }
    }
}

/// Move state onto `today`, resetting attempts and breaking the streak if the
/// previous active day wasn't solved. Idempotent within a day.
pub fn rollover(s: &mut DailyState, today: i64) {
    if s.last_day == today {
        return;
    }
    // The streak only survives a solve on the immediately preceding day.
    if s.last_day != today - 1 || !s.solved_today {
        s.streak = 0;
    }
    s.last_day = today;
    s.attempts = 0;
    s.solved_today = false;
    s.last_guess.clear();
}

/// Record a guess. Returns true if it was correct. Only a numeric guess that
/// isn't already solved / out-of-attempts consumes an attempt.
pub fn submit_guess(s: &mut DailyState, guess: i64, answer: i64, today: i64) -> bool {
    rollover(s, today);
    if s.solved_today || s.attempts >= MAX_ATTEMPTS {
        return s.solved_today;
    }
    s.attempts += 1;
    s.last_guess = guess.to_string();
    if guess == answer {
        s.solved_today = true;
        s.streak += 1;
        if s.streak > s.best_streak {
            s.best_streak = s.streak;
        }
        s.total_solved += 1;
        return true;
    }
    false
}

/// Wordle-style share text. Green squares for guesses used, black for the
/// rest; all red if the day was lost.
pub fn share_text(day: i64, attempts_used: u8, streak: u32, solved: bool) -> String {
    let total = MAX_ATTEMPTS as usize;
    let used = (attempts_used as usize).min(total);
    let marks = if solved {
        format!(
            "{}{}",
            "\u{1f7e9}".repeat(used), // 🟩
            "\u{2b1b}".repeat(total - used) // ⬛
        )
    } else {
        "\u{1f7e5}".repeat(total) // 🟥
    };
    let tail = if solved {
        format!("\u{1f525} daily streak: {}", streak) // 🔥
    } else {
        "\u{1f34c} better luck tomorrow".to_string()
    };
    format!("Banana Calc Daily #{}\n{}\n{}", day, marks, tail)
}

/// The Daily Puzzle modal window. Called from the ui layer when show_daily.
pub fn daily_window(ctx: &egui::Context, c: &mut BananaCalc) {
    let mut open = c.show_daily;
    let today = day_number();
    rollover(&mut c.daily, today);
    let puzzle = puzzle_for_day(today);

    let cream = Color32::from_rgb(255, 248, 220);
    let dim = Color32::from_rgb(170, 165, 150);
    let banana = Color32::from_rgb(255, 214, 10);
    let good = Color32::from_rgb(120, 220, 120);
    let bad = Color32::from_rgb(255, 120, 90);

    let win = egui::Window::new("\u{1f5de}\u{fe0f} DAILY BANANA PUZZLE")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .default_pos(egui::pos2(24.0, 150.0));
    win.show(ctx, |ui| {
        ui.set_width(300.0);
        ui.label(
            RichText::new(format!("Puzzle #{} — one per day", today))
                .size(12.0)
                .strong()
                .color(banana),
        );
        ui.add_space(4.0);
        ui.label(RichText::new(&puzzle.text).size(12.5).color(cream));
        ui.add_space(8.0);

        if c.daily.solved_today {
            ui.label(
                RichText::new(format!(
                    "\u{1f389} Solved in {} {}!",
                    c.daily.attempts,
                    if c.daily.attempts == 1 { "guess" } else { "guesses" }
                ))
                .size(13.0)
                .strong()
                .color(good),
            );
            ui.add_space(4.0);
            if ui
                .button(RichText::new("copy share text").size(12.0))
                .on_hover_text("copy a Wordle-style result to share")
                .clicked()
            {
                ctx.copy_text(share_text(
                    today,
                    c.daily.attempts,
                    c.daily.streak,
                    true,
                ));
            }
        } else if c.daily.attempts >= MAX_ATTEMPTS {
            ui.label(
                RichText::new(format!(
                    "\u{1f34c} Out of guesses — it was {}.",
                    puzzle.answer
                ))
                .size(13.0)
                .strong()
                .color(bad),
            );
            ui.label(RichText::new("come back tomorrow for a new banana").size(11.0).color(dim));
        } else {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut c.daily_input)
                    .hint_text("your answer... (Enter = submit)")
                    .text_color(cream)
                    .desired_width(f32::INFINITY),
            );
            c.daily_focused = resp.has_focus();
            if c.daily_need_focus {
                resp.request_focus();
                c.daily_need_focus = false;
            }
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter)) && resp.has_focus();
            let submit = ui
                .button(RichText::new("submit").size(12.0).strong())
                .clicked()
                || enter;
            if submit && !c.daily_input.trim().is_empty() {
                match c.daily_input.trim().parse::<i64>() {
                    Ok(g) => {
                        let correct = submit_guess(&mut c.daily, g, puzzle.answer, today);
                        c.daily_input.clear();
                        if !c.sound.muted {
                            if correct {
                                crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 90);
                            } else {
                                crate::orchestra::play_note(196.0);
                            }
                        }
                        if correct {
                            // v10: evolution XP + weekly league points.
                            c.evolution.award_puzzle();
                            c.league.award_solve(c.daily.streak);
                            // v11: Banana Coins for the solve (fewer attempts,
                            // more coins; streak bonus).
                            let coins = crate::economy::daily_reward(
                                true,
                                c.daily.attempts,
                                c.daily.streak,
                            );
                            c.wallet.earn(coins);
                            c.pet.care_boost(); // v24: solving keeps Peely happy
                            c.coin_msg = Some(format!("+{coins} coins for the daily!"));
                            c.achievements.toasts.push(crate::achv::Toast {
                                title: "Daily Banana solved",
                                desc: "The daily puzzle is cracked. The streak grows.",
                                icon: "\u{1f5de}\u{fe0f}",
                                start: std::time::Instant::now(),
                            });
                        }
                        c.maybe_save();
                    }
                    Err(_) => {
                        // Non-numeric: nudge, but don't burn an attempt.
                        c.daily_input.clear();
                    }
                }
            }
            let left = MAX_ATTEMPTS - c.daily.attempts;
            ui.label(
                RichText::new(format!("{} guesses left", left))
                    .size(11.0)
                    .color(dim),
            );
        }

        ui.add_space(6.0);
        ui.separator();
        ui.label(
            RichText::new(format!(
                "\u{1f525} streak {}  •  best {}  •  solved {}",
                c.daily.streak, c.daily.best_streak, c.daily.total_solved
            ))
            .size(11.0)
            .color(dim),
        );
    });
    if !open {
        c.show_daily = false;
        c.daily_focused = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzle_is_deterministic_per_day() {
        let a = puzzle_for_day(19_000);
        let b = puzzle_for_day(19_000);
        assert_eq!(a.text, b.text);
        assert_eq!(a.answer, b.answer);
    }

    #[test]
    fn different_days_give_different_puzzles() {
        // Not guaranteed unique, but across a spread they should differ.
        let a = puzzle_for_day(19_000);
        let b = puzzle_for_day(19_001);
        assert!(a.text != b.text || a.answer != b.answer);
    }

    #[test]
    fn all_answers_are_plausible_integers() {
        for day in 18_000..18_400 {
            let p = puzzle_for_day(day);
            // Integer answers are always finite; just keep them in bounds.
            assert!(p.answer > 0 && p.answer < 1_000_000, "day {} = {}", day, p.answer);
            assert!(!p.text.is_empty());
        }
    }

    #[test]
    fn every_template_yields_a_positive_answer() {
        for day in 0..2_000i64 {
            let p = puzzle_for_day(day);
            assert!(p.answer > 0, "day {} answer {}", day, p.answer);
        }
    }

    #[test]
    fn rollover_resets_attempts_and_breaks_missed_streak() {
        let mut s = DailyState::default();
        s.last_day = 100;
        s.solved_today = true;
        s.streak = 3;
        s.attempts = 2;
        // Next day: streak survives (solved yesterday).
        rollover(&mut s, 101);
        assert_eq!(s.streak, 3);
        assert_eq!(s.attempts, 0);
        assert!(!s.solved_today);
        // Skip a day without solving: streak breaks.
        s.last_day = 101;
        s.solved_today = false;
        rollover(&mut s, 103);
        assert_eq!(s.streak, 0);
    }

    #[test]
    fn correct_guess_increments_streak() {
        let mut s = DailyState::default();
        let ok = submit_guess(&mut s, 42, 42, 500);
        assert!(ok);
        assert!(s.solved_today);
        assert_eq!(s.streak, 1);
        assert_eq!(s.total_solved, 1);
        assert_eq!(s.attempts, 1);
    }

    #[test]
    fn wrong_guess_consumes_attempt() {
        let mut s = DailyState::default();
        assert!(!submit_guess(&mut s, 1, 42, 500));
        assert_eq!(s.attempts, 1);
        assert!(!s.solved_today);
        assert_eq!(s.streak, 0);
    }

    #[test]
    fn out_of_attempts_blocks_further_guesses() {
        let mut s = DailyState::default();
        for _ in 0..MAX_ATTEMPTS {
            submit_guess(&mut s, 1, 42, 500);
        }
        assert_eq!(s.attempts, MAX_ATTEMPTS);
        // A 5th guess does nothing (still not solved).
        assert!(!submit_guess(&mut s, 42, 42, 500));
        assert!(!s.solved_today);
    }

    #[test]
    fn share_text_shape() {
        let solved = share_text(7, 2, 3, true);
        assert!(solved.contains("Banana Calc Daily #7"));
        assert!(solved.contains('\u{1f7e9}')); // green
        assert!(solved.contains('\u{2b1b}')); // black
        assert!(solved.contains("streak: 3"));
        let lost = share_text(7, 4, 0, false);
        assert!(lost.contains('\u{1f7e5}')); // red
        assert!(lost.contains("better luck"));
    }

    #[test]
    fn daily_state_serde_roundtrip() {
        let mut s = DailyState::default();
        s.last_day = 9;
        s.streak = 2;
        s.total_solved = 5;
        let json = serde_json::to_string(&s).unwrap();
        let back: DailyState = serde_json::from_str(&json).unwrap();
        assert_eq!(back.last_day, 9);
        assert_eq!(back.streak, 2);
        assert_eq!(back.total_solved, 5);
    }

    #[test]
    fn old_save_without_daily_field_defaults() {
        // A SaveFile-era JSON with no "daily" key must still deserialize.
        #[derive(Deserialize)]
        struct Wrapper {
            #[serde(default)]
            daily: DailyState,
        }
        let w: Wrapper = serde_json::from_str("{}").unwrap();
        assert_eq!(w.daily.last_day, -1);
        assert_eq!(w.daily.attempts, 0);
    }
}
