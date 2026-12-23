// v5: Konami secret codes, typed on the number pad.
// Codes are matched against the last N digits pressed; any other key
// (or a wrong digit) resets the buffer.
use crate::app::Key;

/// A secret code: digit sequence + what it does + toast text.
pub struct SecretCode {
    pub digits: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    /// What the code does: reverse gravity, tiny bananas, mega bananas, disco.
    pub effect: Effect,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Effect {
    ReverseGravity,
    TinyBanana,
    MegaBanana,
    Disco,
}

/// The four secret codes.
pub const CODES: &[SecretCode] = &[
    SecretCode {
        digits: "1357",
        title: "Reverse Gravity",
        desc: "bananas now fall UP",
        effect: Effect::ReverseGravity,
    },
    SecretCode {
        digits: "2468",
        title: "Tiny Bananas",
        desc: "the pile shrinks to snack size",
        effect: Effect::TinyBanana,
    },
    SecretCode {
        digits: "9999",
        title: "MEGA Bananas",
        desc: "the pile goes full whale",
        effect: Effect::MegaBanana,
    },
    SecretCode {
        digits: "7734",
        title: "DISCO MODE",
        desc: "everything is rainbow now",
        effect: Effect::Disco,
    },
];

/// Tracks digit presses and reports when a full code completes.
pub struct KonamiTracker {
    buf: String,
}

impl Default for KonamiTracker {
    fn default() -> Self {
        Self {
            buf: String::new(),
        }
    }
}

impl KonamiTracker {
    /// Feed a keypress. Returns the completed code (if any). Non-digit keys
    /// reset the buffer. The buffer never grows past the longest code.
    pub fn feed(&mut self, key: &Key) -> Option<&'static SecretCode> {
        let d = match key {
            Key::Digit(c) if c.is_ascii_digit() => *c,
            _ => {
                self.buf.clear();
                return None;
            }
        };
        self.buf.push(d);
        let max = CODES.iter().map(|c| c.digits.len()).max().unwrap_or(4);
        if self.buf.len() > max {
            self.buf.remove(0);
        }
        // Longest-suffix match: a code fires as soon as the buffer ends with it.
        for code in CODES {
            if self.buf.len() >= code.digits.len()
                && self.buf.ends_with(code.digits)
            {
                self.buf.clear();
                return Some(code);
            }
        }
        None
    }

    /// Reset the buffer (e.g. on C).
    pub fn reset(&mut self) {
        self.buf.clear();
    }
}