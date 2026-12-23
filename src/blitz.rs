// v20: Banana Blitz — a 30-second mental-math sprint. Questions ramp up in
// difficulty as the clock runs down; a wrong answer costs 2 seconds and
// breaks the streak; every correct answer scores 10 + 2×streak. Beating your
// personal best is the payout moment (wired in the hub layer). Pure logic:
// questions come from a seed the caller supplies; no I/O, no wallet.
use serde::{Deserialize, Serialize};

/// Run length in seconds.
pub const RUN_SECONDS: f32 = 30.0;
/// Wrong-answer time penalty, in seconds.
pub const TIME_PENALTY: f32 = 2.0;
/// Answer buffer length (digits).
pub const MAX_DIGITS: usize = 4;
/// Base points for a correct answer.
pub const BASE_POINTS: u32 = 10;
/// Extra points per current streak step.
pub const STREAK_POINTS: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub fn symbol(&self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "\u{2212}",
            Op::Mul => "\u{00d7}",
            Op::Div => "\u{00f7}",
        }
    }
}

/// One question. Division is always exact; subtraction never goes negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub a: u32,
    pub b: u32,
    pub op: Op,
}

impl Question {
    pub fn answer(&self) -> u32 {
        match self.op {
            Op::Add => self.a + self.b,
            Op::Sub => self.a - self.b,
            Op::Mul => self.a * self.b,
            Op::Div => self.a / self.b,
        }
    }

    pub fn text(&self) -> String {
        format!("{} {} {}", self.a, self.op.symbol(), self.b)
    }
}

/// Difficulty band from elapsed run time.
fn band(elapsed: f32) -> usize {
    if elapsed < 10.0 {
        0
    } else if elapsed < 20.0 {
        1
    } else {
        2
    }
}

/// Draw the next question for `elapsed` seconds into the run.
pub fn next_question(rng: &mut u64, elapsed: f32) -> Question {
    let b = band(elapsed);
    let op = if b == 0 {
        // Easy: small numbers, no division.
        let ops = [Op::Add, Op::Sub, Op::Mul];
        ops[(next_u64(rng) % 3) as usize]
    } else {
        let ops = [Op::Add, Op::Sub, Op::Mul, Op::Div];
        ops[(next_u64(rng) % 4) as usize]
    };
    let (lo_a, hi_a, lo_b, hi_b) = match b {
        0 => (1, 9, 1, 9),
        1 => (2, 12, 2, 12),
        _ => (3, 20, 2, 15),
    };
    let a = lo_a + (next_u64(rng) % (hi_a - lo_a + 1) as u64) as u32;
    let bnd = lo_b + (next_u64(rng) % (hi_b - lo_b + 1) as u64) as u32;
    match op {
        Op::Div => {
            // Exact division: pick divisor and quotient, multiply back.
            let d = 2 + (next_u64(rng) % 8) as u32; // 2..=9
            let q = if b == 2 {
                2 + (next_u64(rng) % 11) as u32
            } else {
                2 + (next_u64(rng) % 8) as u32
            };
            Question {
                a: d * q,
                b: d,
                op: Op::Div,
            }
        }
        Op::Sub => {
            // Never negative: bigger operand first.
            let (x, y) = if a >= bnd { (a, bnd) } else { (bnd, a) };
            Question {
                a: x,
                b: y,
                op: Op::Sub,
            }
        }
        _ => Question {
            a,
            b: bnd,
            op,
        },
    }
}

fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// What a submit produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Submit {
    /// Empty buffer — ignored.
    Ignored,
    Correct,
    Wrong,
    /// Wrong AND the clock hit zero: run over.
    WrongOver,
}

/// The persisted blitz state. Best score and lifetime runs survive resets.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Blitz {
    pub running: bool,
    pub time_left: f32,
    pub score: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub best: u32,
    pub runs: u32,
    pub answered: u32,
    pub correct: u32,
    pub question: Question,
    pub buffer: String,
    pub seed: u64,
}

impl Default for Blitz {
    fn default() -> Self {
        Self {
            running: false,
            time_left: RUN_SECONDS,
            score: 0,
            streak: 0,
            best_streak: 0,
            best: 0,
            runs: 0,
            answered: 0,
            correct: 0,
            question: Question {
                a: 0,
                b: 0,
                op: Op::Add,
            },
            buffer: String::new(),
            seed: 0,
        }
    }
}

impl Blitz {
    /// Start a run. The caller supplies a seed (time-based in the wiring
    /// layer; fixed in tests).
    pub fn start(&mut self, seed: u64) {
        self.running = true;
        self.time_left = RUN_SECONDS;
        self.score = 0;
        self.streak = 0;
        self.answered = 0;
        self.correct = 0;
        self.buffer.clear();
        self.seed = seed;
        let mut r = seed | 1; // xorshift dislikes 0
        self.question = next_question(&mut r, 0.0);
    }

    /// Countdown. Returns true when the run just ended.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.running {
            return false;
        }
        self.time_left -= dt;
        if self.time_left <= 0.0 {
            self.finish();
            true
        } else {
            false
        }
    }

    fn finish(&mut self) {
        self.running = false;
        self.time_left = 0.0;
        self.runs += 1;
        if self.score > self.best {
            self.best = self.score;
        }
        if self.streak > self.best_streak {
            self.best_streak = self.streak;
        }
    }

    /// Back to idle; best/runs survive.
    pub fn reset(&mut self) {
        self.running = false;
        self.time_left = RUN_SECONDS;
        self.score = 0;
        self.streak = 0;
        self.answered = 0;
        self.correct = 0;
        self.buffer.clear();
    }

    /// Type a digit into the answer buffer (max MAX_DIGITS).
    pub fn push_digit(&mut self, d: char) {
        if !self.running || !d.is_ascii_digit() {
            return;
        }
        if self.buffer.len() < MAX_DIGITS {
            self.buffer.push(d);
        }
    }

    pub fn backspace(&mut self) {
        self.buffer.pop();
    }

    pub fn clear_buffer(&mut self) {
        self.buffer.clear();
    }

    /// Submit the typed answer against the current question.
    pub fn submit(&mut self) -> Submit {
        if !self.running || self.buffer.is_empty() {
            return Submit::Ignored;
        }
        let typed: u32 = self.buffer.parse().unwrap_or(u32::MAX);
        self.buffer.clear();
        self.answered += 1;
        if typed == self.question.answer() {
            self.correct += 1;
            self.score += BASE_POINTS + STREAK_POINTS * self.streak;
            self.streak += 1;
            if self.streak > self.best_streak {
                self.best_streak = self.streak;
            }
            // Next question, difficulty from elapsed time.
            let mut r = self.seed.wrapping_add(self.answered as u64) | 1;
            self.question = next_question(&mut r, RUN_SECONDS - self.time_left);
            Submit::Correct
        } else {
            self.streak = 0;
            self.time_left -= TIME_PENALTY;
            if self.time_left <= 0.0 {
                self.finish();
                Submit::WrongOver
            } else {
                Submit::Wrong
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_idle() {
        let b = Blitz::default();
        assert!(!b.running);
        assert_eq!(b.time_left, RUN_SECONDS);
        assert_eq!(b.best, 0);
    }

    #[test]
    fn start_fresh_run_keeps_best() {
        let mut b = Blitz::default();
        b.best = 123;
        b.best_streak = 9;
        b.runs = 4;
        b.start(42);
        assert!(b.running);
        assert_eq!(b.time_left, RUN_SECONDS);
        assert_eq!(b.score, 0);
        assert_eq!(b.best, 123);
        assert_eq!(b.best_streak, 9);
        assert_eq!(b.runs, 4);
    }

    #[test]
    fn answers_are_correct_per_op() {
        let q = |a, b, op| Question { a, b, op };
        assert_eq!(q(7, 5, Op::Add).answer(), 12);
        assert_eq!(q(7, 5, Op::Sub).answer(), 2);
        assert_eq!(q(7, 5, Op::Mul).answer(), 35);
        assert_eq!(q(21, 7, Op::Div).answer(), 3);
    }

    #[test]
    fn subtraction_never_negative_and_division_exact() {
        let mut r = 12345u64;
        for t in [0.0, 9.0, 15.0, 25.0, 29.0] {
            for _ in 0..200 {
                let q = next_question(&mut r, t);
                if q.op == Op::Sub {
                    assert!(q.a >= q.b, "negative sub: {:?}", q);
                }
                if q.op == Op::Div {
                    assert_eq!(q.a % q.b, 0, "inexact div: {:?}", q);
                    assert!(q.b >= 2);
                }
                // Answers fit the 4-digit buffer.
                assert!(q.answer() <= 9999, "overflow: {:?}", q);
            }
        }
    }

    #[test]
    fn difficulty_ramps_with_time() {
        // Early runs: no division, small operands. Late runs: division shows up.
        let mut early_ops = 0;
        let mut late_divs = 0;
        let mut r = 777u64;
        for _ in 0..300 {
            let q = next_question(&mut r, 0.0);
            if q.op == Op::Div {
                early_ops += 1;
            }
            assert!(q.a <= 9 && q.b <= 9 || q.op == Op::Div);
        }
        for _ in 0..300 {
            let q = next_question(&mut r, 25.0);
            if q.op == Op::Div {
                late_divs += 1;
            }
        }
        assert_eq!(early_ops, 0, "division must not appear in band 0");
        assert!(late_divs > 50, "division should be common in band 2");
    }

    #[test]
    fn buffer_takes_digits_only_and_caps() {
        let mut b = Blitz::default();
        b.start(1);
        b.push_digit('5');
        b.push_digit('x'); // rejected
        b.push_digit('2');
        assert_eq!(b.buffer, "52");
        for _ in 0..10 {
            b.push_digit('9');
        }
        assert_eq!(b.buffer.len(), MAX_DIGITS);
        assert_eq!(b.buffer, "5299");
        b.backspace();
        assert_eq!(b.buffer, "529");
        b.clear_buffer();
        assert!(b.buffer.is_empty());
    }

    #[test]
    fn buffer_ignored_when_not_running() {
        let mut b = Blitz::default();
        b.push_digit('7');
        assert!(b.buffer.is_empty());
        assert_eq!(b.submit(), Submit::Ignored);
    }

    #[test]
    fn correct_scores_with_streak_bonus() {
        let mut b = Blitz::default();
        b.start(9);
        // Answer the first question correctly by reading its answer.
        let ans = b.question.answer().to_string();
        for c in ans.chars() {
            b.push_digit(c);
        }
        assert_eq!(b.submit(), Submit::Correct);
        assert_eq!(b.score, BASE_POINTS); // streak was 0
        assert_eq!(b.streak, 1);
        // Second correct: 10 + 2*1.
        let ans2 = b.question.answer().to_string();
        for c in ans2.chars() {
            b.push_digit(c);
        }
        assert_eq!(b.submit(), Submit::Correct);
        assert_eq!(b.score, BASE_POINTS + (BASE_POINTS + STREAK_POINTS));
        assert_eq!(b.streak, 2);
        assert_eq!(b.correct, 2);
    }

    #[test]
    fn wrong_breaks_streak_and_costs_time() {
        let mut b = Blitz::default();
        b.start(9);
        // Force a streak of 3 first.
        for _ in 0..3 {
            let ans = b.question.answer().to_string();
            for c in ans.chars() {
                b.push_digit(c);
            }
            b.submit();
        }
        assert_eq!(b.streak, 3);
        // Now answer wrong.
        let wrong = if b.question.answer() == 9999 {
            "8888"
        } else {
            "9999"
        };
        for c in wrong.chars() {
            b.push_digit(c);
        }
        assert_eq!(b.submit(), Submit::Wrong);
        assert_eq!(b.streak, 0);
        assert!((b.time_left - (RUN_SECONDS - TIME_PENALTY)).abs() < 0.001);
        assert_eq!(b.answered, 4);
    }

    #[test]
    fn wrong_at_zero_ends_run_and_updates_best() {
        let mut b = Blitz::default();
        b.start(5);
        b.score = 0; // no points banked
        b.time_left = 1.0; // one wrong answer will end it
        for c in "9999".chars() {
            b.push_digit(c);
        }
        // Make sure 9999 isn't the answer.
        if b.question.answer() == 9999 {
            b.question.a += 1;
        }
        assert_eq!(b.submit(), Submit::WrongOver);
        assert!(!b.running);
        assert_eq!(b.time_left, 0.0);
        assert_eq!(b.runs, 1);
        assert_eq!(b.best, 0); // score 0 doesn't beat best 0
    }

    #[test]
    fn tick_counts_down_and_finishes() {
        let mut b = Blitz::default();
        b.start(3);
        b.score = 50;
        assert!(!b.tick(10.0));
        assert!((b.time_left - 20.0).abs() < 0.001);
        assert!(b.tick(25.0)); // over the edge
        assert!(!b.running);
        assert_eq!(b.runs, 1);
        assert_eq!(b.best, 50);
        // Ticks after the run do nothing.
        assert!(!b.tick(1.0));
        assert_eq!(b.runs, 1);
    }

    #[test]
    fn new_best_is_recorded_once() {
        let mut b = Blitz::default();
        b.start(1);
        b.score = 77;
        b.tick(RUN_SECONDS); // finish with 77
        assert_eq!(b.best, 77);
        b.start(2);
        b.score = 30;
        b.tick(RUN_SECONDS);
        assert_eq!(b.best, 77); // 30 doesn't beat it
        assert_eq!(b.runs, 2);
    }

    #[test]
    fn reset_keeps_permanent_stats() {
        let mut b = Blitz::default();
        b.start(1);
        b.score = 20;
        b.streak = 2;
        b.tick(RUN_SECONDS);
        b.reset();
        assert!(!b.running);
        assert_eq!(b.score, 0);
        assert_eq!(b.streak, 0);
        assert_eq!(b.time_left, RUN_SECONDS);
        assert_eq!(b.best, 20);
        assert_eq!(b.best_streak, 2);
        assert_eq!(b.runs, 1);
    }

    #[test]
    fn serde_roundtrip() {
        let mut b = Blitz::default();
        b.start(11);
        b.score = 42;
        let json = serde_json::to_string(&b).unwrap();
        let back: Blitz = serde_json::from_str(&json).unwrap();
        assert_eq!(back.score, 42);
        assert_eq!(back.question, b.question);
        assert_eq!(back.running, b.running);
    }

    #[test]
    fn old_saves_default_to_idle_blitz() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            b: Blitz,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert!(!h.b.running);
        assert_eq!(h.b.time_left, RUN_SECONDS);
    }
}
