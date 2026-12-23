// v8: Ask the Peel — a banana magic 8-ball. Type a question on the
// calculator (or leave it blank and let the Peel ask for you), press Q,
// the calc rattles, and a prophecy drops with a voice reading.
// Pure state machine; the wiring layer (v8fx) turns events into sound.

/// Classic 8-ball style verdicts, banana-ified.
pub const ANSWERS: [&str; 16] = [
    "It is decidedly un-peely.",
    "Signs point to extra potassium.",
    "Do not microwave the pet.",
    "Yes \u{2014} but peel it slowly.",
    "No. And no second guesses.",
    "The bunch is watching.",
    "Very ripening.",
    "Ask again after snack time.",
    "Don't count on it. Count on bananas.",
    "Outlook sweet, like the flesh.",
    "All signs converge on one banana.",
    "My answer is rind, but yes.",
    "Better not tell you now.",
    "The peel says maybe, the fruit says no.",
    "Yes, definitely \u{2014} slip carefully.",
    "Hash it out. Then have a snack about it.",
];

/// Questions the Peel asks for you when the display is blank.
pub const GENERIC: [&str; 6] = [
    "Should I eat another banana?",
    "Will the radio play lo-fi forever?",
    "Is Peely plotting something?",
    "Should I buy more banana futures?",
    "Will it rain bananas today?",
    "Am I a certified banana?",
];

/// How long the calc rattles before revealing (s).
pub const SHAKE_SECS: f32 = 0.9;
/// How long the answer bubble stays up (s).
pub const ANSWER_SECS: f32 = 4.0;
/// Rattle event cadence during the shake (s).
pub const RATTLE_SECS: f32 = 0.18;
/// Max question length kept from the display.
pub const MAX_QUESTION: usize = 64;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PeelPhase {
    Idle,
    Shaking,
    Answer,
}

/// Events for the wiring layer to turn into sound/voice.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PeelEvent {
    Rattle,
    Revealed,
}

pub struct AskPeel {
    pub phase: PeelPhase,
    /// Countdown within the current phase.
    pub timer: f32,
    /// Rattle accumulator (emits an event every RATTLE_SECS while shaking).
    pub rattle_t: f32,
    pub answer: usize,
    pub question: String,
    /// Total questions asked.
    pub asked: u32,
    seed: u32,
}

impl Default for AskPeel {
    fn default() -> Self {
        Self {
            phase: PeelPhase::Idle,
            timer: 0.0,
            rattle_t: 0.0,
            answer: 0,
            question: String::new(),
            asked: 0,
            seed: 0xb35eu32 | 1,
        }
    }
}

impl AskPeel {
    /// Deterministic LCG (no file I/O, test-friendly).
    fn next(&mut self) -> u32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.seed
    }

    /// Start a reading. Returns false if one is already in flight.
    /// `display` is the typed question; blank/zero gets a generic one.
    pub fn ask(&mut self, display: &str) -> bool {
        if self.phase != PeelPhase::Idle {
            return false;
        }
        let d = display.trim();
        self.question = if d.is_empty() || d == "0" {
            GENERIC[(self.next() % GENERIC.len() as u32) as usize].to_string()
        } else {
            d.chars().take(MAX_QUESTION).collect()
        };
        self.answer = (self.next() % ANSWERS.len() as u32) as usize;
        self.phase = PeelPhase::Shaking;
        self.timer = SHAKE_SECS;
        self.rattle_t = 0.0;
        self.asked += 1;
        true
    }

    /// Advance the state machine. Returns an event due this frame, if any.
    pub fn step(&mut self, dt: f32) -> Option<PeelEvent> {
        match self.phase {
            PeelPhase::Idle => None,
            PeelPhase::Shaking => {
                self.timer -= dt;
                self.rattle_t += dt;
                if self.rattle_t >= RATTLE_SECS {
                    self.rattle_t -= RATTLE_SECS;
                    return Some(PeelEvent::Rattle);
                }
                if self.timer <= 0.0 {
                    self.phase = PeelPhase::Answer;
                    self.timer = ANSWER_SECS;
                    Some(PeelEvent::Revealed)
                } else {
                    None
                }
            }
            PeelPhase::Answer => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.phase = PeelPhase::Idle;
                    self.timer = 0.0;
                }
                None
            }
        }
    }

    /// The answer text for the current reading.
    pub fn answer_text(&self) -> &'static str {
        ANSWERS[self.answer % ANSWERS.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ask_starts_shaking_and_is_one_shot() {
        let mut a = AskPeel::default();
        assert!(a.ask("42"));
        assert_eq!(a.phase, PeelPhase::Shaking);
        assert!(!a.ask("43")); // already in flight
        assert_eq!(a.question, "42");
    }

    #[test]
    fn blank_display_gets_a_generic_question() {
        let mut a = AskPeel::default();
        assert!(a.ask(""));
        assert!(GENERIC.contains(&a.question.as_str()));
        let mut b = AskPeel::default();
        assert!(b.ask("0"));
        assert!(GENERIC.contains(&b.question.as_str()));
    }

    #[test]
    fn long_questions_are_truncated() {
        let mut a = AskPeel::default();
        let long = "x".repeat(200);
        assert!(a.ask(&long));
        assert_eq!(a.question.chars().count(), MAX_QUESTION);
    }

    #[test]
    fn shaking_rattles_then_reveals() {
        let mut a = AskPeel::default();
        a.ask("42");
        let mut rattles = 0;
        let mut revealed = 0;
        for _ in 0..25 {
            // 1.25s: past the 0.9s shake, into the answer phase.
            if let Some(ev) = a.step(0.05) {
                match ev {
                    PeelEvent::Rattle => rattles += 1,
                    PeelEvent::Revealed => revealed += 1,
                }
            }
        }
        assert!(rattles >= 4); // ~0.9s at 0.18s cadence
        assert_eq!(revealed, 1);
        assert_eq!(a.phase, PeelPhase::Answer);
    }

    #[test]
    fn answer_expires_back_to_idle() {
        let mut a = AskPeel::default();
        a.ask("42");
        for _ in 0..25 {
            a.step(0.05); // burn through the shake
        }
        assert_eq!(a.phase, PeelPhase::Answer);
        for _ in 0..100 {
            a.step(0.05); // 5s > ANSWER_SECS
        }
        assert_eq!(a.phase, PeelPhase::Idle);
    }

    #[test]
    fn answer_index_is_always_in_range() {
        let mut a = AskPeel::default();
        for _ in 0..50 {
            assert!(a.ask(""));
            assert!(a.answer < ANSWERS.len());
            a.phase = PeelPhase::Idle; // reset for the next reading
        }
    }

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = AskPeel::default();
        let mut b = AskPeel::default();
        for _ in 0..10 {
            assert!(a.ask(""));
            assert!(b.ask(""));
            assert_eq!(a.answer, b.answer);
            assert_eq!(a.question, b.question);
            a.phase = PeelPhase::Idle;
            b.phase = PeelPhase::Idle;
        }
    }
}
