// v8: Hidden Mini-Game — "Peel Snake" on the calculator keypad.
// Hidden: it only surfaces when you type the Konami-ish code
// S-N-A-K-E on the number pad (wired in app.rs). Pure grid logic;
// the wiring layer renders + plays sounds. No audio, no file I/O.
//
// v23: Peel Snake goes public — a full hub tab with seeded runs,
// a speed ramp as the snake eats, and lifetime stats (games, best
// score, new-best flag) the wiring layer banks on death. Pure logic:
// no clock, no I/O, no wallet here.
use serde::{Deserialize, Serialize};

/// Board width/height in cells.
pub const W: usize = 9;
pub const H: usize = 9;
/// Cells per snake step while the game is live.
pub const STEP_SECS: f32 = 0.28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub fn delta(self) -> (isize, isize) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnakeEvent {
    Ate,
    Died,
    None,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snake {
    pub active: bool,
    /// Demo/capture freeze: when true, step() is a no-op so the pose holds.
    pub frozen: bool,
    /// Snake cells, head first.
    pub body: Vec<(usize, usize)>, 
    pub dir: Dir,
    pub food: (usize, usize),
    pub score: u32,
    /// Countdown to the next step.
    pub timer: f32,
    seed: u32,
    /// v23: lifetime stats, banked by the wiring layer via note_death().
    #[serde(default)]
    pub games: u32,
    #[serde(default)]
    pub best: Option<u32>,
    #[serde(default)]
    pub new_best: bool,
}

impl Default for Snake {
    fn default() -> Self {
        // NOTE: starts idle. A run only begins via reset() (SNAKE code, the
        // demo hook, or the "play again" button) — never at app startup.
        Self {
            active: false,
            frozen: false,
            body: Vec::new(),
            dir: Dir::Right,
            food: (6, 4),
            score: 0,
            timer: 0.0,
            seed: 0x5EED_u32 | 1,
            games: 0,
            best: None,
            new_best: false,
        }
    }
}

/// splitmix64 avalanche so nearby seeds produce unrelated runs.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl Snake {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.seed >> 8) as f32 / 16_777_216.0).clamp(0.0, 0.999999)
    }

    /// Start a fresh run.
    pub fn reset(&mut self) {
        self.body = vec![(2, 4), (1, 4), (0, 4)];
        self.dir = Dir::Right;
        self.score = 0;
        self.timer = 0.0;
        self.food = self.random_food();
        self.active = true;
        self.frozen = false;
    }

    /// v23: start a seeded run (hub tab). Same seed -> same run.
    pub fn new_game(&mut self, seed: u32) {
        self.seed = mix(seed as u64) as u32;
        self.new_best = false;
        self.reset();
    }

    /// v23: current step cadence — ramps down (faster) as the snake eats.
    pub fn step_secs(&self) -> f32 {
        (STEP_SECS - self.score as f32 * 0.008).max(0.12)
    }

    /// v23: bank a finished run. The wiring layer calls this when step()
    /// returns Died, so the hidden keypad run never touches stats.
    pub fn note_death(&mut self) {
        self.games += 1;
        match self.best {
            None => {
                self.best = Some(self.score);
                self.new_best = true;
            }
            Some(b) if self.score > b => {
                self.best = Some(self.score);
                self.new_best = true;
            }
            _ => self.new_best = false,
        }
    }

    /// Quit the run (back to the calculator).
    pub fn quit(&mut self) {
        self.active = false;
        self.body.clear();
    }

    fn random_food(&mut self) -> (usize, usize) {
        let mut x = (self.rand() * W as f32) as usize;
        let mut y = (self.rand() * H as f32) as usize;
        // Never drop food under the snake (retry a few times).
        for _ in 0..20 {
            if !self.body.contains(&(x, y)) {
                break;
            }
            x = (self.rand() * W as f32) as usize;
            y = (self.rand() * H as f32) as usize;
        }
        (x.min(W - 1), y.min(H - 1))
    }

    /// Turn; ignores 180-degree flips (would insta-die).
    pub fn turn(&mut self, d: Dir) {
        if d != self.dir.opposite() {
            self.dir = d;
        }
    }

    /// Advance the sim. Call every frame with dt; steps on a cadence.
    pub fn step(&mut self, dt: f32) -> SnakeEvent {
        if !self.active || self.frozen {
            return SnakeEvent::None;
        }
        self.timer += dt;
        if self.timer < self.step_secs() {
            return SnakeEvent::None;
        }
        self.timer = 0.0;
        let (dx, dy) = self.dir.delta();
        let head = self.body[0];
        let nx = head.0 as isize + dx;
        let ny = head.1 as isize + dy;
        // Wall or self collision = death.
        if nx < 0 || ny < 0 || nx >= W as isize || ny >= H as isize {
            self.active = false;
            return SnakeEvent::Died;
        }
        let new_head = (nx as usize, ny as usize);
        if self.body.contains(&new_head) {
            self.active = false;
            return SnakeEvent::Died;
        }
        self.body.insert(0, new_head);
        if new_head == self.food {
            self.score += 1;
            self.food = self.random_food();
            return SnakeEvent::Ate;
        }
        self.body.pop();
        SnakeEvent::None
    }
}

/// Hidden unlock: type S-N-A-K-E on the letter keys. Any wrong letter or
/// non-letter key resets the buffer (same spirit as the konami tracker).
pub struct SnakeCode {
    buf: String,
}

impl Default for SnakeCode {
    fn default() -> Self {
        Self {
            buf: String::new(),
        }
    }
}

impl SnakeCode {
    /// Feed a character. Returns true when the full code just completed.
    pub fn feed(&mut self, c: char) -> bool {
        if !c.is_ascii_alphabetic() {
            self.buf.clear();
            return false;
        }
        self.buf.push(c.to_ascii_uppercase());
        if self.buf.len() > 5 {
            self.buf.remove(0);
        }
        if self.buf == "SNAKE" {
            self.buf.clear();
            return true;
        }
        false
    }

    pub fn reset(&mut self) {
        self.buf.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_idle_then_reset_starts_a_live_run() {
        let mut s = Snake::default();
        // Idle at startup: no snake on screen until a run begins.
        assert!(!s.active);
        assert!(s.body.is_empty());
        s.reset();
        assert!(s.active);
        assert_eq!(s.body.len(), 3);
        assert_eq!(s.score, 0);
    }

    #[test]
    fn moves_forward_on_cadence() {
        let mut s = Snake::default();
        s.reset();
        let head0 = s.body[0];
        // Below cadence: nothing happens.
        assert_eq!(s.step(STEP_SECS * 0.5), SnakeEvent::None);
        assert_eq!(s.body[0], head0);
        // Over cadence: one step right.
        assert_eq!(s.step(STEP_SECS), SnakeEvent::None);
        assert_eq!(s.body[0], (head0.0 + 1, head0.1));
        assert_eq!(s.body.len(), 3); // tail kept length
    }

    #[test]
    fn eating_grows_and_scores() {
        let mut s = Snake::default();
        s.reset();
        // Place food directly ahead of the head.
        let head = s.body[0];
        s.food = (head.0 + 1, head.1);
        let ev = s.step(STEP_SECS);
        assert_eq!(ev, SnakeEvent::Ate);
        assert_eq!(s.score, 1);
        assert_eq!(s.body.len(), 4);
        assert_ne!(s.food, s.body[0]);
    }

    #[test]
    fn wall_kills() {
        let mut s = Snake::default();
        s.reset();
        // Run right until the wall.
        for _ in 0..W + 2 {
            if s.step(STEP_SECS) == SnakeEvent::Died {
                break;
            }
        }
        assert!(!s.active);
    }

    #[test]
    fn self_collision_kills() {
        let mut s = Snake::default();
        s.reset();
        // Force a coiled body: head (4,4) with its own tail crossing below.
        s.body = vec![(4, 4), (3, 4), (3, 5), (4, 5), (5, 5)];
        s.dir = Dir::Right; // moving right is safe; we'll turn down into (4,5)
        s.turn(Dir::Down); // not opposite of Right -> allowed
        let ev = s.step(STEP_SECS);
        assert_eq!(ev, SnakeEvent::Died);
    }

    #[test]
    fn cannot_reverse_into_self() {
        let mut s = Snake::default();
        s.dir = Dir::Right;
        s.turn(Dir::Left); // 180 flip ignored
        assert_eq!(s.dir, Dir::Right);
        s.turn(Dir::Up);
        assert_eq!(s.dir, Dir::Up);
    }

    #[test]
    fn quit_deactivates() {
        let mut s = Snake::default();
        s.quit();
        assert!(!s.active);
        assert!(s.body.is_empty());
        assert_eq!(s.step(STEP_SECS), SnakeEvent::None);
    }

    #[test]
    fn snake_code_fires_on_full_sequence() {
        let mut sc = SnakeCode::default();
        for c in "sna".chars() {
            assert!(!sc.feed(c));
        }
        assert!(!sc.feed('k'));
        assert!(sc.feed('e'));
        // Buffer resets after firing.
        assert!(!sc.feed('e'));
    }

    #[test]
    fn snake_code_resets_on_wrong_letter() {
        let mut sc = SnakeCode::default();
        for c in "snax".chars() {
            sc.feed(c);
        }
        // 'x' wiped the buffer, so typing SNAKE again starts over cleanly.
        assert!(!sc.feed('s'));
        assert!(!sc.feed('n'));
        assert!(!sc.feed('a'));
        assert!(!sc.feed('k'));
        assert!(sc.feed('e'));
    }

    #[test]
    fn snake_code_partial_then_wrong_never_fires() {
        let mut sc = SnakeCode::default();
        for c in "snakq".chars() {
            assert!(!sc.feed(c));
        }
        // 'q' wiped the buffer; a single 'e' must not fire.
        assert!(!sc.feed('e'));
    }

    #[test]
    fn snake_code_ignores_non_letters() {
        let mut sc = SnakeCode::default();
        sc.feed('s');
        sc.feed('1'); // resets
        assert!(!sc.feed('n'));
        assert!(!sc.feed('a'));
        assert!(!sc.feed('k'));
        assert!(!sc.feed('e'));
    }

    #[test]
    fn food_never_spawns_on_snake() {
        let mut s = Snake::default();
        s.reset();
        for _ in 0..50 {
            s.food = s.random_food();
            assert!(!s.body.contains(&s.food));
        }
    }

    #[test]
    fn new_game_is_seeded_and_deterministic() {
        let mut a = Snake::default();
        let mut b = Snake::default();
        a.new_game(20261223);
        b.new_game(20261223);
        assert_eq!(a.food, b.food);
        // Eating the same food stays in lockstep.
        a.food = a.body[0];
        a.turn(Dir::Right);
        let _ = a.step(a.step_secs());
        b.food = b.body[0];
        b.turn(Dir::Right);
        let _ = b.step(b.step_secs());
        assert_eq!(a.body, b.body);
        assert_eq!(a.score, b.score);
    }

    #[test]
    fn avalanche_keeps_nearby_seeds_unrelated() {
        let mut seen = std::collections::HashSet::new();
        let mut s = Snake::default();
        for seed in 0..12u32 {
            s.new_game(seed);
            seen.insert(s.food);
        }
        // 12 seeds over an 81-cell board: a few collisions are possible in
        // theory, but the avalanche should leave most cells distinct.
        assert!(seen.len() >= 8, "too many food collisions: {}", seen.len());
    }

    #[test]
    fn speed_ramps_as_the_snake_eats() {
        let mut s = Snake::default();
        s.new_game(7);
        let base = s.step_secs();
        s.score = 10;
        assert!(s.step_secs() < base);
        s.score = 10_000;
        // Floor keeps the sim sane even at absurd scores.
        assert_eq!(s.step_secs(), 0.12);
    }

    #[test]
    fn note_death_banks_best_and_new_best() {
        let mut s = Snake::default();
        s.new_game(1);
        s.score = 5;
        s.note_death();
        assert_eq!(s.games, 1);
        assert_eq!(s.best, Some(5));
        assert!(s.new_best);
        // A worse run banks the game but not the record.
        s.new_game(2);
        s.score = 3;
        s.note_death();
        assert_eq!(s.games, 2);
        assert_eq!(s.best, Some(5));
        assert!(!s.new_best);
        // A better run takes the record.
        s.new_game(3);
        s.score = 9;
        s.note_death();
        assert_eq!(s.best, Some(9));
        assert!(s.new_best);
    }

    #[test]
    fn snake_serde_roundtrips_stats() {
        let mut s = Snake::default();
        s.new_game(4);
        s.score = 4;
        s.note_death();
        let json = serde_json::to_string(&s).unwrap();
        let back: Snake = serde_json::from_str(&json).unwrap();
        assert_eq!(back.games, 1);
        assert_eq!(back.best, Some(4));
        assert!(back.new_best);
        assert_eq!(back.food, s.food);
    }
}
