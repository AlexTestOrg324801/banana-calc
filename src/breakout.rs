// v22: Banana Breakout — the first physics game in the app. A paddle slides
// along the bottom; a banana ball bounces off walls, paddle, and a seeded
// wall of bricks. Top rows pay more, lives are three, and clearing the wall
// wins the run. The hub layer feeds paddle position and ticks the sim; this
// module is pure logic: seeded layouts, no I/O, no wallet, no rendering.
use serde::{Deserialize, Serialize};

/// Playfield width in logical units.
pub const FIELD_W: f32 = 200.0;
/// Playfield height in logical units.
pub const FIELD_H: f32 = 150.0;
pub const BRICK_COLS: usize = 10;
pub const BRICK_ROWS: usize = 5;
/// Brick footprint (with a 2-unit gutter on the right/bottom).
pub const BRICK_W: f32 = 18.0;
pub const BRICK_H: f32 = 8.0;
pub const PADDLE_W: f32 = 36.0;
pub const PADDLE_H: f32 = 4.0;
/// Paddle top edge.
pub const PADDLE_Y: f32 = 142.0;
pub const BALL_R: f32 = 2.5;
/// Lives per game.
pub const LIVES: u32 = 3;
/// Launch speed components (x sign alternates per game via the seed).
pub const LAUNCH_VX: f32 = 55.0;
pub const LAUNCH_VY: f32 = -75.0;
/// Max horizontal speed after a paddle hit.
pub const MAX_VX: f32 = 65.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    /// Ball parked on the paddle, waiting for launch.
    Ready,
    Playing,
    Won,
    Lost,
}

/// The persisted breakout state. Games/wins/best survive new runs.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Breakout {
    /// `bricks[row * BRICK_COLS + col]` — alive or cleared.
    pub bricks: Vec<bool>,
    pub state: State,
    pub ball_x: f32,
    pub ball_y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Paddle center x (clamped on every write path).
    pub paddle_x: f32,
    pub score: u64,
    pub lives: u32,
    pub seed: u64,
    // Persistent stats.
    pub games: u32,
    pub wins: u32,
    pub best: u64,
    /// Set when the finished run beat `best` (hub pays + clears).
    pub new_best: bool,
    /// Latch so `finish()` only banks a run once.
    #[serde(default)]
    pub finished: bool,
}

impl Default for Breakout {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Breakout {
    /// A fresh breakout with persistent stats zeroed and a seeded wall.
    pub fn new(seed: u64) -> Self {
        let mut b = Self {
            bricks: deal_wall(seed),
            state: State::Ready,
            ball_x: FIELD_W / 2.0,
            ball_y: PADDLE_Y - BALL_R,
            vx: 0.0,
            vy: 0.0,
            paddle_x: FIELD_W / 2.0,
            score: 0,
            lives: LIVES,
            seed,
            games: 0,
            wins: 0,
            best: 0,
            new_best: false,
            finished: false,
        };
        b.park_ball();
        b
    }

    /// Start a fresh run, keeping persistent stats.
    pub fn new_game(&mut self, seed: u64) {
        let (games, wins, best) = (self.games, self.wins, self.best);
        *self = Self::new(seed);
        self.games = games;
        self.wins = wins;
        self.best = best;
    }

    /// Brick footprint top-left for `i = row * BRICK_COLS + col`.
    pub fn brick_rect(i: usize) -> (f32, f32) {
        let (r, c) = (i / BRICK_COLS, i % BRICK_COLS);
        (2.0 + c as f32 * (BRICK_W + 2.0), 8.0 + r as f32 * (BRICK_H + 2.0))
    }

    /// Points for clearing brick `i` (top rows pay more).
    pub fn brick_points(i: usize) -> u64 {
        let r = i / BRICK_COLS;
        ((BRICK_ROWS - r) * 10) as u64
    }

    /// Clamp + store the paddle center.
    pub fn set_paddle(&mut self, x: f32) {
        let half = PADDLE_W / 2.0;
        self.paddle_x = x.clamp(half, FIELD_W - half);
    }

    /// Nudge the paddle by `dx` (keyboard/buttons), clamped.
    pub fn move_paddle(&mut self, dx: f32) {
        self.set_paddle(self.paddle_x + dx);
    }

    /// Send the ball flying from the paddle.
    pub fn launch(&mut self) {
        if self.state != State::Ready {
            return;
        }
        self.state = State::Playing;
        // Alternate launch direction per game so runs feel different.
        let sign = if (self.seed >> 1) & 1 == 1 { -1.0 } else { 1.0 };
        self.vx = LAUNCH_VX * sign;
        self.vy = LAUNCH_VY;
    }

    fn park_ball(&mut self) {
        self.ball_x = self.paddle_x;
        self.ball_y = PADDLE_Y - BALL_R;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    /// Advance the sim by `dt` seconds. Ready keeps the ball parked on the
    /// paddle; Playing integrates, bounces, and resolves lives/wins.
    pub fn tick(&mut self, dt: f32) {
        if self.state == State::Ready {
            self.park_ball();
            return;
        }
        if self.state != State::Playing {
            return;
        }
        self.ball_x += self.vx * dt;
        self.ball_y += self.vy * dt;

        // Walls: left, right, top.
        if self.ball_x - BALL_R < 0.0 {
            self.ball_x = BALL_R;
            self.vx = self.vx.abs();
        } else if self.ball_x + BALL_R > FIELD_W {
            self.ball_x = FIELD_W - BALL_R;
            self.vx = -self.vx.abs();
        }
        if self.ball_y - BALL_R < 0.0 {
            self.ball_y = BALL_R;
            self.vy = self.vy.abs();
        }

        // Paddle: only when falling, and only across its top edge.
        if self.vy > 0.0
            && self.ball_y + BALL_R >= PADDLE_Y
            && self.ball_y - BALL_R <= PADDLE_Y + PADDLE_H
            && (self.ball_x - self.paddle_x).abs() <= PADDLE_W / 2.0 + BALL_R
        {
            let offset = ((self.ball_x - self.paddle_x) / (PADDLE_W / 2.0)).clamp(-1.0, 1.0);
            self.vx = (offset * MAX_VX).max(-MAX_VX).min(MAX_VX);
            self.vy = -self.vy.abs();
            self.ball_y = PADDLE_Y - BALL_R;
        }

        // Bricks: one per tick, axis resolved by shallowest penetration.
        for i in 0..self.bricks.len() {
            if !self.bricks[i] {
                continue;
            }
            let (bx, by) = Self::brick_rect(i);
            let overlap_x =
                (self.ball_x + BALL_R).min(bx + BRICK_W) - (self.ball_x - BALL_R).max(bx);
            let overlap_y =
                (self.ball_y + BALL_R).min(by + BRICK_H) - (self.ball_y - BALL_R).max(by);
            if overlap_x > 0.0 && overlap_y > 0.0 {
                self.bricks[i] = false;
                self.score += Self::brick_points(i);
                if overlap_x < overlap_y {
                    self.vx = -self.vx;
                    self.ball_x += if self.vx > 0.0 { overlap_x } else { -overlap_x };
                } else {
                    self.vy = -self.vy;
                    self.ball_y += if self.vy > 0.0 { overlap_y } else { -overlap_y };
                }
                break;
            }
        }

        // Clear the wall -> win.
        if self.bricks.iter().all(|&b| !b) {
            self.state = State::Won;
            self.wins += 1;
            self.finish();
            return;
        }

        // Floor -> lose a life, or end the run.
        if self.ball_y - BALL_R > FIELD_H {
            self.lives -= 1;
            if self.lives == 0 {
                self.state = State::Lost;
                self.finish();
            } else {
                self.state = State::Ready;
                self.park_ball();
            }
        }
    }

    /// Bank the finished run. Idempotent until the next game.
    pub fn finish(&mut self) {
        if self.finished {
            return;
        }
        if self.state != State::Won && self.state != State::Lost {
            return;
        }
        self.finished = true;
        self.games += 1;
        if self.score > self.best {
            self.best = self.score;
            self.new_best = true;
        }
    }

    /// Bricks still standing.
    pub fn bricks_left(&self) -> usize {
        self.bricks.iter().filter(|&&b| b).count()
    }
}

/// splitmix64 finalizer — same avalanche as bingo/match3/mines.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// Seed a brick wall: each slot alive with ~85% probability (never empty).
fn deal_wall(seed: u64) -> Vec<bool> {
    let mut rng = mix(seed) | 1;
    let total = BRICK_ROWS * BRICK_COLS;
    let mut bricks = vec![false; total];
    let mut alive = 0;
    for b in bricks.iter_mut() {
        if next_u64(&mut rng) % 100 < 85 {
            *b = true;
            alive += 1;
        }
    }
    if alive == 0 {
        bricks[0] = true;
    }
    bricks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Breakout {
        let mut b = Breakout::new(7);
        b.launch();
        b
    }

    #[test]
    fn wall_is_deterministic_per_seed() {
        assert_eq!(Breakout::new(42).bricks, Breakout::new(42).bricks);
        assert_ne!(Breakout::new(42).bricks, Breakout::new(43).bricks);
        let n = Breakout::new(42).bricks_left();
        assert!(n > 0 && n <= BRICK_ROWS * BRICK_COLS, "bricks {}", n);
    }

    #[test]
    fn ready_parks_ball_and_launch_starts() {
        let b = Breakout::new(3);
        assert_eq!(b.state, State::Ready);
        assert_eq!(b.ball_y, PADDLE_Y - BALL_R);
        assert_eq!(b.vx, 0.0);
        let mut b = b;
        b.set_paddle(60.0);
        b.tick(0.016);
        assert_eq!(b.ball_x, 60.0);
        b.launch();
        assert_eq!(b.state, State::Playing);
        assert!(b.vy < 0.0);
    }

    #[test]
    fn launch_direction_alternates_with_seed() {
        let mut a = Breakout::new(4);
        a.launch();
        let mut b = Breakout::new(6);
        b.launch();
        // (seed>>1)&1 differs between 4 (0) and 6 (1) -> opposite x signs.
        assert_ne!(a.vx.signum(), b.vx.signum());
    }

    #[test]
    fn paddle_clamps() {
        let mut b = Breakout::new(1);
        b.set_paddle(-50.0);
        assert_eq!(b.paddle_x, PADDLE_W / 2.0);
        b.set_paddle(9999.0);
        assert_eq!(b.paddle_x, FIELD_W - PADDLE_W / 2.0);
        b.move_paddle(-1000.0);
        assert_eq!(b.paddle_x, PADDLE_W / 2.0);
    }

    #[test]
    fn side_and_top_walls_bounce() {
        let mut b = playing();
        b.ball_x = FIELD_W - BALL_R - 0.1;
        b.ball_y = 50.0;
        b.vx = 100.0;
        b.vy = 30.0;
        b.tick(0.016);
        assert!(b.vx < 0.0, "right wall did not bounce");
        b.ball_x = 100.0;
        b.ball_y = BALL_R + 0.1;
        b.vy = -100.0;
        b.tick(0.016);
        assert!(b.vy > 0.0, "top wall did not bounce");
    }

    #[test]
    fn paddle_sends_ball_up() {
        let mut b = playing();
        b.ball_x = 100.0;
        b.ball_y = PADDLE_Y - BALL_R - 0.1;
        b.paddle_x = 100.0;
        b.vx = 10.0;
        b.vy = 80.0;
        b.tick(0.016);
        assert!(b.vy < 0.0, "paddle did not return the ball");
        assert!(b.ball_y <= PADDLE_Y - BALL_R + 0.001);
    }

    #[test]
    fn paddle_offset_changes_angle() {
        let mut b = playing();
        b.ball_x = 115.0; // right edge of paddle
        b.ball_y = PADDLE_Y - BALL_R - 0.1;
        b.paddle_x = 100.0;
        b.vx = 0.0;
        b.vy = 80.0;
        b.tick(0.016);
        assert!(b.vx > 20.0, "edge hit should angle right, got {}", b.vx);
    }

    #[test]
    fn brick_hit_clears_and_scores() {
        let mut b = playing();
        // Aim straight up into a standing brick in row 0.
        let row0: Vec<usize> = (0..BRICK_COLS).filter(|&i| b.bricks[i]).collect();
        assert!(!row0.is_empty());
        let i = row0[0];
        let (bx, by) = Breakout::brick_rect(i);
        b.ball_x = bx + BRICK_W / 2.0;
        b.ball_y = by + BRICK_H + BALL_R + 0.1;
        b.vx = 0.0;
        b.vy = -80.0;
        b.tick(0.016);
        assert!(!b.bricks[i], "brick not cleared");
        assert_eq!(b.score, Breakout::brick_points(i));
        assert!(b.vy > 0.0, "ball should bounce down off the brick");
    }

    #[test]
    fn top_rows_pay_more() {
        assert!(Breakout::brick_points(0) > Breakout::brick_points(BRICK_COLS));
        assert!(Breakout::brick_points(BRICK_COLS) > Breakout::brick_points(4 * BRICK_COLS));
    }

    #[test]
    fn floor_costs_a_life_then_re_parks() {
        let mut b = playing();
        b.ball_x = 100.0;
        b.ball_y = FIELD_H + 5.0;
        b.vy = 50.0;
        b.tick(0.016);
        assert_eq!(b.lives, LIVES - 1);
        assert_eq!(b.state, State::Ready);
        assert_eq!(b.ball_y, PADDLE_Y - BALL_R);
    }

    #[test]
    fn three_floors_end_the_run() {
        let mut b = playing();
        for _ in 0..3 {
            b.launch();
            b.ball_x = 100.0;
            b.ball_y = FIELD_H + 5.0;
            b.vy = 50.0;
            b.tick(0.016);
        }
        assert_eq!(b.state, State::Lost);
        assert_eq!(b.lives, 0);
        assert_eq!(b.games, 1);
        assert_eq!(b.wins, 0);
    }

    #[test]
    fn clearing_the_wall_wins() {
        let mut b = playing();
        for brick in b.bricks.iter_mut() {
            *brick = false;
        }
        b.bricks[0] = true;
        let i = 0;
        let (bx, by) = Breakout::brick_rect(i);
        b.ball_x = bx + BRICK_W / 2.0;
        b.ball_y = by + BRICK_H + BALL_R + 0.1;
        b.vx = 0.0;
        b.vy = -80.0;
        b.tick(0.016);
        assert_eq!(b.state, State::Won);
        assert_eq!(b.wins, 1);
        assert_eq!(b.games, 1);
        assert!(b.new_best);
    }

    #[test]
    fn finish_is_idempotent_and_best_strict() {
        let mut b = playing();
        b.score = 100;
        b.state = State::Lost;
        b.finish();
        b.finish();
        assert_eq!(b.games, 1);
        assert_eq!(b.best, 100);
        assert!(b.new_best);
        b.new_best = false;
        b.state = State::Ready;
        b.finish(); // not a finished state: ignored
        assert_eq!(b.games, 1);
    }

    #[test]
    fn new_game_keeps_stats() {
        let mut b = Breakout::new(2);
        b.games = 5;
        b.wins = 2;
        b.best = 300;
        b.new_game(9);
        assert_eq!(b.games, 5);
        assert_eq!(b.wins, 2);
        assert_eq!(b.best, 300);
        assert_eq!(b.seed, 9);
        assert_eq!(b.lives, LIVES);
        assert_eq!(b.score, 0);
        assert_eq!(b.state, State::Ready);
    }

    #[test]
    fn tick_is_ignored_when_over() {
        let mut b = playing();
        b.state = State::Lost;
        b.ball_x = 100.0;
        b.ball_y = 100.0;
        b.vx = 50.0;
        b.vy = 50.0;
        b.tick(0.016);
        assert_eq!(b.ball_x, 100.0);
        assert_eq!(b.ball_y, 100.0);
    }

    #[test]
    fn serde_roundtrip() {
        let mut b = playing();
        b.score = 250;
        b.lives = 2;
        let json = serde_json::to_string(&b).unwrap();
        let back: Breakout = serde_json::from_str(&json).unwrap();
        assert_eq!(back.bricks, b.bricks);
        assert_eq!(back.score, 250);
        assert_eq!(back.lives, 2);
        assert_eq!(back.state, State::Playing);
    }

    #[test]
    fn old_saves_default_to_fresh_run() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            b: Breakout,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert_eq!(h.b.state, State::Ready);
        assert_eq!(h.b.lives, LIVES);
        assert_eq!(h.b.bricks.len(), BRICK_ROWS * BRICK_COLS);
    }
}