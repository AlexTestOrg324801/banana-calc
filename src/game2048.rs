// v10: Peely 2048 — a banana-themed 2048. Pure game logic lives here;
// the egui window is drawn by `game2048_window` (wired in ui.rs).
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

pub const N: usize = 4;
pub const WIN_TILE: i64 = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Full 2048 state. `cells` is row-major, 0 = empty. Spawns are
/// deterministic from `seed` so tests (and demo hooks) can replay games.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game2048 {
    pub cells: [i64; N * N],
    pub score: u64,
    pub best: u64,
    pub won: bool,
    pub over: bool,
    pub seed: u64,
    /// Tiles merged this game (for stats/HOF).
    pub merges: u32,
}

impl Default for Game2048 {
    fn default() -> Self {
        Self::new()
    }
}

impl Game2048 {
    pub fn new() -> Self {
        let mut g = Self {
            cells: [0; N * N],
            score: 0,
            best: 0,
            won: false,
            over: false,
            seed: 0x9e3779b97f4a7c15,
            merges: 0,
        };
        g.spawn();
        g.spawn();
        g
    }

    /// xorshift64 — same family as daily.rs, kept local so the game is
    /// self-contained and deterministic.
    fn next_rand(&mut self) -> u64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        x
    }

    /// Place a 2 (90%) or 4 (10%) on a random empty cell. Returns false if
    /// the board is full.
    pub fn spawn(&mut self) -> bool {
        let empties: Vec<usize> = (0..N * N).filter(|&i| self.cells[i] == 0).collect();
        if empties.is_empty() {
            return false;
        }
        let idx = empties[(self.next_rand() as usize) % empties.len()];
        self.cells[idx] = if self.next_rand() % 10 == 0 { 4 } else { 2 };
        true
    }

    /// Slide+merge one row toward index 0. Returns (points, moved).
    fn slide_row(row: &mut [i64; N]) -> (u64, bool) {
        let mut pts = 0u64;
        let mut moved = false;
        // Compact non-zero values left.
        let mut w = 0;
        for r in 0..N {
            if row[r] != 0 {
                if w != r {
                    row[w] = row[r];
                    row[r] = 0;
                    moved = true;
                }
                w += 1;
            }
        }
        // Merge adjacent equals exactly once per tile.
        let mut i = 0;
        while i + 1 < w {
            if row[i] != 0 && row[i] == row[i + 1] {
                row[i] *= 2;
                pts += row[i] as u64;
                row[i + 1] = 0;
                moved = true;
                i += 1;
            }
            i += 1;
        }
        // Compact again after merges.
        let mut w = 0;
        for r in 0..N {
            if row[r] != 0 {
                if w != r {
                    row[w] = row[r];
                    row[r] = 0;
                }
                w += 1;
            }
        }
        (pts, moved)
    }

    fn row(&self, r: usize) -> [i64; N] {
        let mut out = [0; N];
        for c in 0..N {
            out[c] = self.cells[r * N + c];
        }
        out
    }

    fn col(&self, c: usize) -> [i64; N] {
        let mut out = [0; N];
        for r in 0..N {
            out[r] = self.cells[r * N + c];
        }
        out
    }

    fn set_row(&mut self, r: usize, v: [i64; N]) {
        for c in 0..N {
            self.cells[r * N + c] = v[c];
        }
    }

    fn set_col(&mut self, c: usize, v: [i64; N]) {
        for r in 0..N {
            self.cells[r * N + c] = v[r];
        }
    }

    /// Apply one move. Returns true if anything moved (a legal move).
    pub fn move_dir(&mut self, d: Dir) -> bool {
        if self.over {
            return false;
        }
        let mut moved = false;
        match d {
            Dir::Left | Dir::Right => {
                let rev = d == Dir::Right;
                for r in 0..N {
                    let mut row = self.row(r);
                    if rev {
                        row.reverse();
                    }
                    let (pts, m) = Self::slide_row(&mut row);
                    if rev {
                        row.reverse();
                    }
                    if m {
                        moved = true;
                        self.score += pts;
                        self.merges += 1;
                    }
                    self.set_row(r, row);
                }
            }
            Dir::Up | Dir::Down => {
                let rev = d == Dir::Down;
                for c in 0..N {
                    let mut col = self.col(c);
                    if rev {
                        col.reverse();
                    }
                    let (pts, m) = Self::slide_row(&mut col);
                    if rev {
                        col.reverse();
                    }
                    if m {
                        moved = true;
                        self.score += pts;
                        self.merges += 1;
                    }
                    self.set_col(c, col);
                }
            }
        }
        if moved {
            self.best = self.best.max(self.score);
            self.spawn();
            if self.cells.iter().any(|&v| v >= WIN_TILE) {
                self.won = true;
            }
        }
        self.over = !self.can_move();
        moved
    }

    /// Any legal move left? (Empty cell, or an adjacent equal pair.)
    pub fn can_move(&self) -> bool {
        if self.cells.iter().any(|&v| v == 0) {
            return true;
        }
        for r in 0..N {
            for c in 0..N {
                let v = self.cells[r * N + c];
                if c + 1 < N && self.cells[r * N + c + 1] == v {
                    return true;
                }
                if r + 1 < N && self.cells[(r + 1) * N + c] == v {
                    return true;
                }
            }
        }
        false
    }

    /// v11: shop "continue" — revive a lost run by clearing the lowest
    /// tile. Returns false when the game isn't over (or the board is empty).
    pub fn revive(&mut self) -> bool {
        if !self.over {
            return false;
        }
        let mut lowest_idx: Option<usize> = None;
        let mut lowest = i64::MAX;
        for (i, &v) in self.cells.iter().enumerate() {
            if v > 0 && v < lowest {
                lowest = v;
                lowest_idx = Some(i);
            }
        }
        match lowest_idx {
            Some(i) => self.cells[i] = 0,
            None => return false,
        }
        self.over = false;
        true
    }

    pub fn tile_at(&self, r: usize, c: usize) -> i64 {
        self.cells[r * N + c]
    }
}

/// Banana-ramp tile colors: pale cream for 2, deepening gold to a glowing
/// mega-banana at 2048+.
pub fn tile_color(v: i64) -> Color32 {
    match v {
        0 => Color32::from_rgba_unmultiplied(60, 50, 30, 60),
        2 => Color32::from_rgb(255, 248, 220),
        4 => Color32::from_rgb(255, 240, 180),
        8 => Color32::from_rgb(255, 228, 130),
        16 => Color32::from_rgb(255, 214, 90),
        32 => Color32::from_rgb(250, 196, 60),
        64 => Color32::from_rgb(240, 176, 40),
        128 => Color32::from_rgb(226, 154, 32),
        256 => Color32::from_rgb(210, 132, 26),
        512 => Color32::from_rgb(192, 110, 22),
        1024 => Color32::from_rgb(172, 90, 20),
        2048 => Color32::from_rgb(255, 200, 40),
        _ => Color32::from_rgb(255, 170, 20), // MEGA BANANA territory
    }
}

pub fn tile_text_color(v: i64) -> Color32 {
    if v == 0 {
        Color32::TRANSPARENT
    } else if v >= 256 {
        Color32::from_rgb(255, 250, 230)
    } else {
        Color32::from_rgb(80, 60, 20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(cells: [i64; 16]) -> Game2048 {
        Game2048 {
            cells,
            score: 0,
            best: 0,
            won: false,
            over: false,
            seed: 12345,
            merges: 0,
        }
    }

    #[test]
    fn slide_merges_pair_once() {
        let mut row = [2, 2, 0, 0];
        let (pts, moved) = Game2048::slide_row(&mut row);
        assert_eq!(row, [4, 0, 0, 0]);
        assert_eq!(pts, 4);
        assert!(moved);
    }

    #[test]
    fn slide_two_pairs() {
        let mut row = [2, 2, 2, 2];
        let (pts, _) = Game2048::slide_row(&mut row);
        assert_eq!(row, [4, 4, 0, 0]);
        assert_eq!(pts, 8);
    }

    #[test]
    fn slide_no_double_merge() {
        // [4,2,2] must become [4,4], not [8].
        let mut row = [4, 2, 2, 0];
        Game2048::slide_row(&mut row);
        assert_eq!(row, [4, 4, 0, 0]);
    }

    #[test]
    fn slide_compacts_gaps() {
        let mut row = [0, 2, 0, 2];
        let (pts, moved) = Game2048::slide_row(&mut row);
        assert_eq!(row, [4, 0, 0, 0]);
        assert_eq!(pts, 4);
        assert!(moved);
    }

    #[test]
    fn slide_noop_returns_false() {
        let mut row = [2, 4, 8, 16];
        let (_, moved) = Game2048::slide_row(&mut row);
        assert!(!moved);
    }

    #[test]
    fn move_left_and_right() {
        let mut game = g([2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(game.move_dir(Dir::Left));
        assert_eq!(game.tile_at(0, 0), 4);
        // Right after a spawn: board has the 4 plus a fresh 2/4 somewhere.
        assert!(game.score >= 4);

        let mut game = g([0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(game.move_dir(Dir::Right));
        assert_eq!(game.tile_at(0, 3), 4);
    }

    #[test]
    fn move_up_and_down() {
        let mut game = g([2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(game.move_dir(Dir::Up));
        assert_eq!(game.tile_at(0, 0), 4);

        let mut game = g([0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]);
        assert!(game.move_dir(Dir::Down));
        assert_eq!(game.tile_at(3, 0), 4);
    }

    #[test]
    fn illegal_move_changes_nothing() {
        // Checkerboard: no empties, no adjacent equals.
        let mut game = g([
            2, 4, 2, 4, 4, 2, 4, 2, 2, 4, 2, 4, 4, 2, 4, 2,
        ]);
        game.over = false;
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            assert!(!game.move_dir(d));
        }
        assert!(game.over);
        assert!(!game.can_move());
    }

    #[test]
    fn spawn_fills_one_empty() {
        let mut game = g([2, 4, 8, 16, 32, 64, 128, 256, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(game.spawn());
        let filled = game.cells.iter().filter(|&&v| v != 0).count();
        assert_eq!(filled, 9);
        assert!(game.cells.iter().any(|&v| v == 2 || v == 4));
    }

    #[test]
    fn new_game_has_two_tiles() {
        let game = Game2048::new();
        let filled = game.cells.iter().filter(|&&v| v != 0).count();
        assert_eq!(filled, 2);
        assert!(!game.over);
    }

    #[test]
    fn spawns_are_deterministic() {
        let mut a = Game2048::new();
        let mut b = Game2048::new();
        for _ in 0..20 {
            a.spawn();
            b.spawn();
        }
        assert_eq!(a.cells, b.cells);
        assert_eq!(a.seed, b.seed);
    }

    #[test]
    fn win_flag_on_2048() {
        let mut game = g([1024, 1024, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        game.move_dir(Dir::Left);
        assert!(game.won);
        assert_eq!(game.tile_at(0, 0), 2048);
    }

    #[test]
    fn best_tracks_score() {
        let mut game = g([2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        game.move_dir(Dir::Left);
        assert!(game.best >= 4);
    }

    #[test]
    fn revive_clears_lowest_and_reopens() {
        let mut game = g([2, 4, 8, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        game.over = true;
        assert!(game.revive());
        assert!(!game.over);
        assert_eq!(game.tile_at(0, 0), 0); // the 2 is gone
        assert_eq!(game.tile_at(0, 1), 4); // everything else stays
    }

    #[test]
    fn revive_refuses_when_not_over() {
        let mut game = g([2, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(!game.revive());
        assert_eq!(game.tile_at(0, 0), 2); // untouched
    }

    #[test]
    fn revive_refuses_empty_board() {
        let mut game = g([0; 16]);
        game.over = true;
        assert!(!game.revive());
        assert!(game.over); // still over, nothing cleared
    }
}
