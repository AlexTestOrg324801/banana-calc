// v23: Banana Pinball — the hub's second physics game, and the first with
// flippers. A 160x240 portrait table: three pop bumpers, two slingshots,
// three jackpot rollover lanes up top, and a pair of flippers guarding the
// drain. Gravity does the rest. Clear lanes light up; light all three and
// the JACKPOT fires. Three balls per game. Pure logic: seeded launch, fixed
// substeps for stability, no clock, no I/O, no wallet — the wiring layer
// keeps the frame time and banks coins.
use serde::{Deserialize, Serialize};

/// Logical table size.
pub const FIELD_W: f32 = 160.0;
pub const FIELD_H: f32 = 240.0;
pub const BALL_R: f32 = 3.0;
/// Downward pull, table units per second squared.
pub const GRAVITY: f32 = 130.0;
/// Energy kept on wall bounces.
pub const REST: f32 = 0.82;
pub const MAX_SPEED: f32 = 280.0;
/// Balls per game.
pub const BALLS: u32 = 3;

// Bumpers (pop targets).
pub const BUMPER_R: f32 = 10.0;
pub const BUMP_KICK: f32 = 45.0;
pub const BUMP_POINTS: u32 = 25;
pub const BUMPERS: [(f32, f32); 3] = [(45.0, 60.0), (115.0, 60.0), (80.0, 98.0)];

// Slingshots (kicker segments above the flippers).
pub const SLING_KICK: f32 = 75.0;
pub const SLING_POINTS: u32 = 10;
/// (x1, y1, x2, y2)
pub const SLINGS: [(f32, f32, f32, f32); 2] = [
    (30.0, 178.0, 50.0, 204.0),
    (130.0, 178.0, 110.0, 204.0),
];

// Jackpot rollover lanes near the top of the table.
pub const LANES: [(f32, f32); 3] = [(55.0, 20.0), (80.0, 14.0), (105.0, 20.0)];
pub const LANE_RADIUS: f32 = 7.0;
pub const LANE_POINTS: u32 = 50;
pub const JACKPOT_POINTS: u32 = 500;

// Flippers.
pub const FLIP_LEN: f32 = 22.0;
pub const FLIP_R: f32 = 2.0;
pub const FLIP_SPEED: f32 = 14.0;
/// Impulse added along the contact normal when a held flipper smacks the
/// ball — the difference between a dead bounce and a skill save.
pub const FLIP_IMPULSE: f32 = 135.0;
pub const L_PIVOT: (f32, f32) = (54.0, 212.0);
pub const R_PIVOT: (f32, f32) = (106.0, 212.0);
/// Rest angle sits below horizontal (tips toward the drain); the active
/// angle mirrors it above horizontal.
pub const REST_ANGLE: f32 = 0.55;
pub const ACTIVE_ANGLE: f32 = -0.55;

// Plunger.
pub const PLUNGER_X: f32 = 80.0;
pub const PLUNGER_Y: f32 = 230.0;
pub const LAUNCH_VY: f32 = -185.0;
pub const LAUNCH_VX_SPREAD: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    /// Ball resting on the plunger, waiting for launch.
    Ready,
    Playing,
    GameOver,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pinball {
    pub state: State,
    pub ball_x: f32,
    pub ball_y: f32,
    pub vx: f32,
    pub vy: f32,
    /// Balls remaining in the current game (including the one in play).
    pub balls_left: u32,
    pub score: u32,
    /// Lit jackpot lanes.
    pub lanes: [bool; 3],
    /// Jackpots hit this run.
    pub jackpots: u32,
    /// Current flipper angles (animated toward rest/active).
    pub left_angle: f32,
    pub right_angle: f32,
    pub left_held: bool,
    pub right_held: bool,
    seed: u64,
    /// Per-object hit cooldowns: 3 bumpers + 2 slingshots.
    cooldowns: [f32; 5],
    /// Rollover cooldown so a ball lingering in a lane can't re-light it.
    #[serde(default)]
    lane_cd: f32,
    /// Lifetime stats, banked by finish().
    pub games: u32,
    pub best: u32,
    pub new_best: bool,
    /// Latch so finish() banks a run exactly once.
    pub finished: bool,
}

impl Default for Pinball {
    fn default() -> Self {
        Self {
            state: State::Ready,
            ball_x: PLUNGER_X,
            ball_y: PLUNGER_Y,
            vx: 0.0,
            vy: 0.0,
            balls_left: BALLS,
            score: 0,
            lanes: [false; 3],
            jackpots: 0,
            left_angle: REST_ANGLE,
            right_angle: REST_ANGLE,
            left_held: false,
            right_held: false,
            seed: 0xCAFE | 1,
            cooldowns: [0.0; 5],
            lane_cd: 0.0,
            games: 0,
            best: 0,
            new_best: false,
            finished: true,
        }
    }
}

/// splitmix64 avalanche so nearby seeds produce unrelated launches.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

impl Pinball {
    fn next_f32(&mut self) -> f32 {
        self.seed = mix(self.seed.wrapping_add(0x9E3779B97F4A7C15));
        ((self.seed >> 32) as f32 / 4_294_967_296.0).clamp(0.0, 0.999999)
    }

    /// Start a fresh seeded game (three balls on the plunger).
    pub fn new_game(&mut self, seed: u32) {
        self.seed = mix(seed as u64);
        self.state = State::Ready;
        self.lane_cd = 0.0;
        self.reset_ball();
        self.score = 0;
        self.lanes = [false; 3];
        self.jackpots = 0;
        self.balls_left = BALLS;
        self.left_angle = REST_ANGLE;
        self.right_angle = REST_ANGLE;
        self.left_held = false;
        self.right_held = false;
        self.cooldowns = [0.0; 5];
        self.new_best = false;
        self.finished = false;
    }

    fn reset_ball(&mut self) {
        self.ball_x = PLUNGER_X;
        self.ball_y = PLUNGER_Y;
        self.vx = 0.0;
        self.vy = 0.0;
    }

    /// Fire the plunger: Ready -> Playing with a seeded launch arc.
    pub fn launch(&mut self) {
        if self.state != State::Ready {
            return;
        }
        self.state = State::Playing;
        let spread = (self.next_f32() * 2.0 - 1.0) * LAUNCH_VX_SPREAD;
        let boost = 0.95 + self.next_f32() * 0.1;
        self.vx = spread;
        self.vy = LAUNCH_VY * boost;
    }

    /// Flipper input (keys or on-screen buttons).
    pub fn hold_left(&mut self, held: bool) {
        self.left_held = held;
    }
    pub fn hold_right(&mut self, held: bool) {
        self.right_held = held;
    }

    /// Flipper segment endpoints for the renderer.
    pub fn flipper_seg(&self, left: bool) -> ((f32, f32), (f32, f32)) {
        let (px, py) = if left { L_PIVOT } else { R_PIVOT };
        let a = if left { self.left_angle } else { self.right_angle };
        let (dx, dy) = if left {
            (a.cos(), a.sin())
        } else {
            (-a.cos(), a.sin())
        };
        ((px, py), (px + dx * FLIP_LEN, py + dy * FLIP_LEN))
    }

    /// Advance the sim. The wiring layer feeds real dt; substeps keep the
    /// ball from tunneling through thin geometry.
    pub fn tick(&mut self, dt: f32) {
        if self.state != State::Playing {
            // Flippers still animate at rest; the ball waits on the plunger.
            let h = dt.min(0.05);
            self.animate_flippers(h);
            return;
        }
        let h = dt.min(0.05) / 4.0;
        for _ in 0..4 {
            self.substep(h);
            if self.state != State::Playing {
                break;
            }
        }
    }

    fn animate_flippers(&mut self, h: f32) {
        let step = FLIP_SPEED * h;
        let targets = [
            (self.left_held, &mut self.left_angle),
            (self.right_held, &mut self.right_angle),
        ];
        for (held, angle) in targets {
            let target = if held { ACTIVE_ANGLE } else { REST_ANGLE };
            let diff = target - *angle;
            if diff.abs() <= step {
                *angle = target;
            } else {
                *angle += diff.signum() * step;
            }
        }
    }

    fn substep(&mut self, h: f32) {
        self.animate_flippers(h);
        for cd in self.cooldowns.iter_mut() {
            *cd = (*cd - h).max(0.0);
        }
        self.lane_cd = (self.lane_cd - h).max(0.0);

        // Integrate.
        self.vy += GRAVITY * h;
        self.clamp_speed();
        self.ball_x += self.vx * h;
        self.ball_y += self.vy * h;

        // Table walls.
        if self.ball_x < BALL_R {
            self.ball_x = BALL_R;
            self.vx = self.vx.abs() * REST;
        } else if self.ball_x > FIELD_W - BALL_R {
            self.ball_x = FIELD_W - BALL_R;
            self.vx = -self.vx.abs() * REST;
        }
        if self.ball_y < BALL_R {
            self.ball_y = BALL_R;
            self.vy = self.vy.abs() * REST;
        }

        // Bumpers.
        for (i, &(bx, by)) in BUMPERS.iter().enumerate() {
            let dx = self.ball_x - bx;
            let dy = self.ball_y - by;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < BALL_R + BUMPER_R && dist > 0.001 {
                let nx = dx / dist;
                let ny = dy / dist;
                // Push out, reflect, and pop.
                self.ball_x = bx + nx * (BALL_R + BUMPER_R + 0.1);
                self.ball_y = by + ny * (BALL_R + BUMPER_R + 0.1);
                let dot = self.vx * nx + self.vy * ny;
                if dot < 0.0 {
                    self.vx -= 2.0 * dot * nx;
                    self.vy -= 2.0 * dot * ny;
                }
                if self.cooldowns[i] <= 0.0 {
                    self.cooldowns[i] = 0.15;
                    self.vx += nx * BUMP_KICK;
                    self.vy += ny * BUMP_KICK;
                    self.clamp_speed();
                    self.score += BUMP_POINTS;
                }
            }
        }

        // Slingshots.
        for (i, &(x1, y1, x2, y2)) in SLINGS.iter().enumerate() {
            let (qx, qy) = closest_on_seg(self.ball_x, self.ball_y, x1, y1, x2, y2);
            let dx = self.ball_x - qx;
            let dy = self.ball_y - qy;
            let dist = (dx * dx + dy * dy).sqrt();
            let touch = BALL_R + 1.5;
            if dist < touch && dist > 0.001 {
                let nx = dx / dist;
                let ny = dy / dist;
                self.ball_x = qx + nx * (touch + 0.1);
                self.ball_y = qy + ny * (touch + 0.1);
                let dot = self.vx * nx + self.vy * ny;
                if dot < 0.0 {
                    self.vx -= 2.0 * dot * nx;
                    self.vy -= 2.0 * dot * ny;
                }
                if self.cooldowns[3 + i] <= 0.0 {
                    self.cooldowns[3 + i] = 0.15;
                    self.vx += nx * SLING_KICK;
                    self.vy += ny * SLING_KICK;
                    self.clamp_speed();
                    self.score += SLING_POINTS;
                }
            }
        }

        // Flippers.
        self.flipper_collision(true);
        self.flipper_collision(false);

        // Jackpot lanes.
        for i in 0..3 {
            let (lx, ly) = LANES[i];
            let dx = self.ball_x - lx;
            let dy = self.ball_y - ly;
            if self.lane_cd <= 0.0
                && dx * dx + dy * dy < LANE_RADIUS * LANE_RADIUS
                && !self.lanes[i]
            {
                self.lanes[i] = true;
                self.lane_cd = 0.2;
                self.score += LANE_POINTS;
                if self.lanes.iter().all(|&l| l) {
                    self.score += JACKPOT_POINTS;
                    self.jackpots += 1;
                    self.lanes = [false; 3];
                }
            }
        }

        // Drain.
        if self.ball_y > FIELD_H + 8.0 {
            self.lose_ball();
        }
    }

    fn flipper_collision(&mut self, left: bool) {
        let held = if left { self.left_held } else { self.right_held };
        let ((px, py), (tx, ty)) = self.flipper_seg(left);
        let (qx, qy) = closest_on_seg(self.ball_x, self.ball_y, px, py, tx, ty);
        let dx = self.ball_x - qx;
        let dy = self.ball_y - qy;
        let dist = (dx * dx + dy * dy).sqrt();
        let touch = BALL_R + FLIP_R;
        if dist >= touch || dist <= 0.001 {
            return;
        }
        let nx = dx / dist;
        let ny = dy / dist;
        self.ball_x = qx + nx * (touch + 0.1);
        self.ball_y = qy + ny * (touch + 0.1);
        let dot = self.vx * nx + self.vy * ny;
        if dot < 0.0 {
            self.vx -= 2.0 * dot * nx;
            self.vy -= 2.0 * dot * ny;
        }
        if held {
            // A live flipper smacks the ball skyward.
            self.vx = self.vx * 0.85 + nx * FLIP_IMPULSE;
            self.vy = self.vy * 0.85 + ny * FLIP_IMPULSE;
            self.clamp_speed();
        } else {
            // Dead bounce off a resting flipper.
            self.vx *= 0.7;
            self.vy *= 0.7;
        }
    }

    fn clamp_speed(&mut self) {
        let sp = (self.vx * self.vx + self.vy * self.vy).sqrt();
        if sp > MAX_SPEED {
            let k = MAX_SPEED / sp;
            self.vx *= k;
            self.vy *= k;
        }
    }

    fn lose_ball(&mut self) {
        self.balls_left = self.balls_left.saturating_sub(1);
        if self.balls_left == 0 {
            self.state = State::GameOver;
        } else {
            self.state = State::Ready;
            self.reset_ball();
        }
    }

    /// Bank the finished game exactly once (wiring calls this on GameOver).
    pub fn finish(&mut self) {
        if self.state != State::GameOver || self.finished {
            return;
        }
        self.finished = true;
        self.games += 1;
        if self.score > self.best {
            self.best = self.score;
            self.new_best = true;
        } else {
            self.new_best = false;
        }
    }
}

/// Closest point on segment (x1,y1)-(x2,y2) to (px,py).
fn closest_on_seg(px: f32, py: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> (f32, f32) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    if len2 < 0.0001 {
        return (x1, y1);
    }
    let t = ((px - x1) * dx + (py - y1) * dy) / len2;
    let t = t.clamp(0.0, 1.0);
    (x1 + t * dx, y1 + t * dy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing() -> Pinball {
        let mut p = Pinball::default();
        p.new_game(20261223);
        p.launch();
        p
    }

    #[test]
    fn starts_ready_with_three_balls() {
        let p = Pinball::default();
        assert_eq!(p.state, State::Ready);
        assert_eq!(p.balls_left, BALLS);
        assert_eq!(p.score, 0);
    }

    #[test]
    fn launch_is_seeded_and_deterministic() {
        let mut a = Pinball::default();
        let mut b = Pinball::default();
        a.new_game(42);
        b.new_game(42);
        a.launch();
        b.launch();
        assert_eq!(a.state, State::Playing);
        assert_eq!((a.vx, a.vy), (b.vx, b.vy));
        assert!(a.vy < 0.0, "launch must send the ball upward");
        // Different seeds launch differently.
        let mut c = Pinball::default();
        c.new_game(43);
        c.launch();
        assert_ne!((a.vx, a.vy), (c.vx, c.vy));
    }

    #[test]
    fn gravity_pulls_and_walls_reflect() {
        let mut p = playing();
        // Shove the ball at the right wall, fast and flat, one step away.
        p.ball_x = FIELD_W - BALL_R - 1.0;
        p.ball_y = 120.0;
        p.vx = 200.0;
        p.vy = 0.0;
        p.tick(0.016);
        assert!(p.vx < 0.0, "right wall must reflect vx");
        // Free fall gains downward speed.
        let mut q = playing();
        q.ball_x = 80.0;
        q.ball_y = 150.0;
        q.vx = 0.0;
        q.vy = 0.0;
        q.tick(0.05);
        assert!(q.vy > 0.0);
        assert!(q.ball_y > 150.0);
    }

    #[test]
    fn bumper_pops_and_scores() {
        let mut p = playing();
        let (bx, by) = BUMPERS[0];
        // Sit just below the bumper, moving up into it.
        p.ball_x = bx;
        p.ball_y = by + BUMPER_R + BALL_R - 1.0;
        p.vx = 0.0;
        p.vy = -100.0;
        p.tick(0.016);
        assert_eq!(p.score, BUMP_POINTS);
        assert!(p.ball_y > by, "ball must be pushed away from the bumper");
    }

    #[test]
    fn slingshot_kicks_and_scores() {
        let mut p = playing();
        // Midpoint of the left slingshot, nudged onto it.
        p.ball_x = 40.0 + 3.0;
        p.ball_y = 191.0 + 3.0;
        p.vx = -60.0;
        p.vy = 60.0;
        p.tick(0.016);
        assert!(p.score >= SLING_POINTS);
    }

    #[test]
    fn lane_rollovers_light_and_jackpot_fires() {
        let mut p = playing();
        p.lanes = [true, true, false];
        let (lx, ly) = LANES[2];
        p.ball_x = lx;
        p.ball_y = ly;
        p.vx = 0.0;
        p.vy = -50.0;
        let before = p.score;
        p.tick(0.016);
        // Last lane (50) + jackpot (500), lanes reset after firing.
        assert_eq!(p.score, before + LANE_POINTS + JACKPOT_POINTS);
        assert_eq!(p.jackpots, 1);
        assert_eq!(p.lanes, [false; 3]);
    }

    #[test]
    fn held_flipper_smacks_the_ball_up() {
        let mut p = playing();
        // Resting left flipper runs (54,212) -> (72.7,223.5); drop the ball
        // onto its upper face while the flipper is held up.
        p.ball_x = 63.0;
        p.ball_y = 213.0;
        p.vx = 0.0;
        p.vy = 80.0; // falling onto the flipper
        p.hold_left(true);
        p.tick(0.016);
        assert!(p.vy < 0.0, "a live flipper must launch the ball upward");
    }

    #[test]
    fn drain_costs_a_ball_and_ready_resets_it() {
        let mut p = playing();
        p.ball_x = 80.0;
        p.ball_y = FIELD_H + 2.0;
        p.vx = 0.0;
        p.vy = 100.0;
        for _ in 0..10 {
            if p.state != State::Playing {
                break;
            }
            p.tick(0.016);
        }
        assert_eq!(p.balls_left, BALLS - 1);
        assert_eq!(p.state, State::Ready);
        assert_eq!((p.ball_x, p.ball_y), (PLUNGER_X, PLUNGER_Y));
    }

    #[test]
    fn three_drains_end_the_game_and_finish_banks_once() {
        let mut p = Pinball::default();
        p.new_game(7);
        for _ in 0..BALLS {
            p.launch();
            p.ball_y = FIELD_H + 2.0;
            p.vy = 100.0;
            for _ in 0..10 {
                if p.state != State::Playing {
                    break;
                }
                p.tick(0.016);
            }
        }
        assert_eq!(p.state, State::GameOver);
        assert_eq!(p.balls_left, 0);
        p.score = 1200;
        p.finish();
        p.finish(); // latched: no double-bank
        assert_eq!(p.games, 1);
        assert_eq!(p.best, 1200);
        assert!(p.new_best);
    }

    #[test]
    fn finish_keeps_the_old_best_on_a_worse_run() {
        let mut p = Pinball::default();
        p.new_game(7);
        p.score = 900;
        p.state = State::GameOver;
        p.finished = false;
        p.finish();
        p.new_game(8);
        p.score = 300;
        p.state = State::GameOver;
        p.finished = false;
        p.finish();
        assert_eq!(p.games, 2);
        assert_eq!(p.best, 900);
        assert!(!p.new_best);
    }

    #[test]
    fn sim_stays_bounded_over_a_long_run() {
        // A full seeded game with no input must terminate (drain out) and
        // never let the ball escape the table sideways.
        let mut p = Pinball::default();
        p.new_game(99);
        let mut ticks = 0;
        while p.state != State::GameOver && ticks < 60_000 {
            if p.state == State::Ready {
                p.launch();
            }
            p.tick(0.016);
            ticks += 1;
            assert!(p.ball_x >= -1.0 && p.ball_x <= FIELD_W + 1.0);
            assert!(p.ball_y <= FIELD_H + 10.0);
        }
        assert_eq!(p.state, State::GameOver, "no-input game must drain out");
    }

    #[test]
    fn pinball_serde_roundtrips_stats() {
        let mut p = Pinball::default();
        p.new_game(4);
        p.score = 77;
        p.state = State::GameOver;
        p.finished = false;
        p.finish();
        let json = serde_json::to_string(&p).unwrap();
        let back: Pinball = serde_json::from_str(&json).unwrap();
        assert_eq!(back.games, 1);
        assert_eq!(back.best, 77);
        assert!(back.new_best);
    }
}
