// v21: Banana Match-3 — an 8×8 fruit board. Swap two adjacent fruits; if the
// swap makes a row/column of 3+, they clear, everything above collapses, and
// fresh fruit rains in — chain reactions ("cascades") score with a rising
// combo multiplier. Runs of 4 forge a stripe (clears a row/column when it
// gets caught in a clear), runs of 5+ forge a bomb (clears 3×3). Games are
// 20 moves; beating your best score is the payout moment (wired in the hub
// layer). Pure logic: boards come from seeds the caller supplies; no I/O, no
// wallet.
use serde::{Deserialize, Serialize};

pub const W: usize = 8;
pub const H: usize = 8;
/// Number of fruit kinds (banana, apple, grapes, melon, cherries, lemon).
pub const KINDS: u8 = 6;
/// Sentinel kind for "no fruit here" (mid-resolve only).
pub const EMPTY: u8 = u8::MAX;
/// Successful swaps per game.
pub const MOVES_PER_GAME: u32 = 20;
/// Points per cleared cell, multiplied by the combo step.
pub const BASE_POINTS: u64 = 10;
/// Bonus for forging a special fruit.
pub const SPECIAL_CREATE_BONUS: u64 = 20;
/// Bonus for detonating a special fruit.
pub const SPECIAL_TRIGGER_BONUS: u64 = 30;

pub fn idx(r: usize, c: usize) -> usize {
    r * W + c
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Special {
    None,
    /// Clears its whole row when caught in a clear.
    Row,
    /// Clears its whole column.
    Col,
    /// Clears the 3×3 around it.
    Bomb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub kind: u8,
    pub special: Special,
}

impl Cell {
    fn plain(kind: u8) -> Cell {
        Cell {
            kind,
            special: Special::None,
        }
    }
}

/// Fruit names for the UI layer (and for bragging rights).
pub fn fruit_name(kind: u8) -> &'static str {
    match kind {
        0 => "banana",
        1 => "apple",
        2 => "grapes",
        3 => "melon",
        4 => "cherries",
        5 => "lemon",
        _ => "mystery fruit",
    }
}

/// A horizontal or vertical run of 3+ same-kind fruit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub kind: u8,
    pub cells: Vec<(usize, usize)>,
    pub horizontal: bool,
}

/// What one `resolve` pass produced, for the FX + payout layers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Resolve {
    /// Cells cleared across all cascades.
    pub cleared: usize,
    /// Points earned (cells × 10 × combo, plus special bonuses).
    pub score: u64,
    /// Cascade steps that happened.
    pub cascades: u32,
    /// Highest combo step reached.
    pub max_combo: u32,
    /// Special fruits forged (4/5-runs).
    pub specials_created: u32,
    /// Special fruits detonated.
    pub specials_triggered: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Board {
    pub cells: Vec<Cell>,
    /// RNG state for refills (kept in the save so games survive restarts).
    pub rng: u64,
}

impl Board {
    /// A fresh board with no pre-made matches and at least one legal move.
    pub fn new(seed: u64) -> Board {
        let mut rng = mix(seed) | 1;
        let mut board = Board {
            cells: generate(&mut rng),
            rng,
        };
        let mut tries = 0;
        while !board.has_any_move() && tries < 64 {
            rng = mix(rng) | 1;
            board = Board {
                cells: generate(&mut rng),
                rng,
            };
            tries += 1;
        }
        board
    }

    pub fn get(&self, r: usize, c: usize) -> Cell {
        self.cells[idx(r, c)]
    }

    /// Horizontal + vertical runs of 3+ (EMPTY cells never match).
    pub fn find_matches(&self) -> Vec<Run> {
        let mut runs = Vec::new();
        for r in 0..H {
            let mut c = 0;
            while c < W {
                let k = self.cells[idx(r, c)].kind;
                if k == EMPTY {
                    c += 1;
                    continue;
                }
                let mut e = c + 1;
                while e < W && self.cells[idx(r, e)].kind == k {
                    e += 1;
                }
                if e - c >= 3 {
                    runs.push(Run {
                        kind: k,
                        cells: (c..e).map(|cc| (r, cc)).collect(),
                        horizontal: true,
                    });
                }
                c = e;
            }
        }
        for c in 0..W {
            let mut r = 0;
            while r < H {
                let k = self.cells[idx(r, c)].kind;
                if k == EMPTY {
                    r += 1;
                    continue;
                }
                let mut e = r + 1;
                while e < H && self.cells[idx(e, c)].kind == k {
                    e += 1;
                }
                if e - r >= 3 {
                    runs.push(Run {
                        kind: k,
                        cells: (r..e).map(|rr| (rr, c)).collect(),
                        horizontal: false,
                    });
                }
                r = e;
            }
        }
        runs
    }

    /// Swap two adjacent cells. Keeps the swap only when it creates a match;
    /// otherwise reverts and reports false.
    pub fn try_swap(&mut self, a: (usize, usize), b: (usize, usize)) -> bool {
        let (ar, ac) = a;
        let (br, bc) = b;
        if ar == br && ac == bc {
            return false;
        }
        if ar.abs_diff(br) + ac.abs_diff(bc) != 1 {
            return false;
        }
        self.cells.swap(idx(ar, ac), idx(br, bc));
        if self.find_matches().is_empty() {
            self.cells.swap(idx(ar, ac), idx(br, bc));
            false
        } else {
            true
        }
    }

    /// True when some adjacent swap would create a match.
    pub fn has_any_move(&self) -> bool {
        for r in 0..H {
            for c in 0..W {
                if c + 1 < W && self.swap_would_match(r, c, r, c + 1) {
                    return true;
                }
                if r + 1 < H && self.swap_would_match(r, c, r + 1, c) {
                    return true;
                }
            }
        }
        false
    }

    fn swap_would_match(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
        let mut cells = self.cells.clone();
        cells.swap(idx(r1, c1), idx(r2, c2));
        let tmp = Board {
            cells,
            rng: self.rng,
        };
        !tmp.find_matches().is_empty()
    }

    /// Clear every match, collapse, refill, and repeat while matches remain.
    pub fn resolve(&mut self) -> Resolve {
        let mut res = Resolve::default();
        let mut combo = 0u32;
        loop {
            let runs = self.find_matches();
            if runs.is_empty() {
                break;
            }
            combo += 1;

            let mut clear = [false; W * H];
            for run in &runs {
                for &(r, c) in &run.cells {
                    clear[idx(r, c)] = true;
                }
            }

            // Runs of 4+ forge a special at the run's middle cell; that cell
            // survives the clear.
            let mut creations: Vec<(usize, Cell)> = Vec::new();
            for run in &runs {
                if run.cells.len() >= 4 {
                    let (mr, mc) = run.cells[run.cells.len() / 2];
                    let special = if run.cells.len() >= 5 {
                        Special::Bomb
                    } else if run.horizontal {
                        Special::Row
                    } else {
                        Special::Col
                    };
                    creations.push((idx(mr, mc), Cell { kind: run.kind, special }));
                }
            }
            for &(i, _) in &creations {
                clear[i] = false;
            }

            // Detonate specials caught in the clear; their blasts chain.
            let mut triggered = 0u32;
            let mut done = [false; W * H];
            let mut stack: Vec<usize> = (0..W * H)
                .filter(|&i| clear[i] && self.cells[i].special != Special::None)
                .collect();
            while let Some(i) = stack.pop() {
                if done[i] || !clear[i] {
                    continue;
                }
                done[i] = true;
                triggered += 1;
                let (r, c) = (i / W, i % W);
                let mut blast: Vec<usize> = Vec::new();
                match self.cells[i].special {
                    Special::Row => {
                        for cc in 0..W {
                            blast.push(idx(r, cc));
                        }
                    }
                    Special::Col => {
                        for rr in 0..H {
                            blast.push(idx(rr, c));
                        }
                    }
                    Special::Bomb => {
                        for rr in r.saturating_sub(1)..=(r + 1).min(H - 1) {
                            for cc in c.saturating_sub(1)..=(c + 1).min(W - 1) {
                                blast.push(idx(rr, cc));
                            }
                        }
                    }
                    Special::None => {}
                }
                for j in blast {
                    if !clear[j] {
                        clear[j] = true;
                        if self.cells[j].special != Special::None {
                            stack.push(j);
                        }
                    }
                }
            }

            let n_clear = clear.iter().filter(|x| **x).count();
            res.cleared += n_clear;
            res.score += (n_clear as u64) * BASE_POINTS * (combo as u64);
            res.specials_created += creations.len() as u32;
            res.score += (creations.len() as u64) * SPECIAL_CREATE_BONUS;
            res.specials_triggered += triggered;
            res.score += (triggered as u64) * SPECIAL_TRIGGER_BONUS;
            res.cascades = combo;
            res.max_combo = res.max_combo.max(combo);

            for i in 0..W * H {
                if clear[i] {
                    self.cells[i] = Cell::plain(EMPTY);
                }
            }
            for &(i, cell) in &creations {
                self.cells[i] = cell;
            }
            self.collapse();
        }
        res
    }

    /// Drop cleared cells down each column and refill the tops.
    fn collapse(&mut self) {
        for c in 0..W {
            let mut write = H;
            for r in (0..H).rev() {
                let i = idx(r, c);
                if self.cells[i].kind != EMPTY {
                    write -= 1;
                    if write != r {
                        let cell = self.cells[i];
                        self.cells[i] = Cell::plain(EMPTY);
                        self.cells[idx(write, c)] = cell;
                    }
                }
            }
            for r in 0..write {
                let kind = (next_u64(&mut self.rng) % KINDS as u64) as u8;
                self.cells[idx(r, c)] = Cell::plain(kind);
            }
        }
    }
}

/// Fill a board avoiding any pre-made 3-runs (checks the two cells left/above).
fn generate(rng: &mut u64) -> Vec<Cell> {
    let mut cells = vec![Cell::plain(EMPTY); W * H];
    for r in 0..H {
        for c in 0..W {
            let kind;
            loop {
                let k = (next_u64(rng) % KINDS as u64) as u8;
                let left2 = c >= 2
                    && cells[idx(r, c - 1)].kind == k
                    && cells[idx(r, c - 2)].kind == k;
                let up2 = r >= 2
                    && cells[idx(r - 1, c)].kind == k
                    && cells[idx(r - 2, c)].kind == k;
                if !left2 && !up2 {
                    kind = k;
                    break;
                }
            }
            cells[idx(r, c)] = Cell::plain(kind);
        }
    }
    cells
}

fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// splitmix64 finalizer (same avalanche as bingo.rs).
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// A 20-move game. `new_best` is the payout flag for the hub layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Match3 {
    pub board: Board,
    pub playing: bool,
    pub score: u64,
    pub moves_left: u32,
    pub best: u64,
    pub games: u32,
    /// Biggest cascade achieved in any single swap, ever.
    pub best_cascade: u32,
    pub new_best: bool,
    pub seed: u64,
}

impl Default for Match3 {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Match3 {
    pub fn new(seed: u64) -> Self {
        Self {
            board: Board::new(seed),
            playing: true,
            score: 0,
            moves_left: MOVES_PER_GAME,
            best: 0,
            games: 0,
            best_cascade: 0,
            new_best: false,
            seed,
        }
    }

    /// Start a fresh game, keeping lifetime stats.
    pub fn start(&mut self, seed: u64) {
        self.board = Board::new(seed);
        self.playing = true;
        self.score = 0;
        self.moves_left = MOVES_PER_GAME;
        self.new_best = false;
        self.seed = seed;
    }

    /// Attempt a swap. Returns `None` when ignored (not playing, or no match);
    /// otherwise the swap happens, a move is spent, matches resolve, and the
    /// game may finish.
    pub fn swap(&mut self, a: (usize, usize), b: (usize, usize)) -> Option<Resolve> {
        if !self.playing || !self.board.try_swap(a, b) {
            return None;
        }
        self.moves_left -= 1;
        let res = self.board.resolve();
        self.score += res.score;
        if res.cascades > self.best_cascade {
            self.best_cascade = res.cascades;
        }
        if self.moves_left == 0 {
            self.finish();
        }
        Some(res)
    }

    /// End the current game and bank the score.
    pub fn finish(&mut self) {
        if !self.playing {
            return;
        }
        self.playing = false;
        self.games += 1;
        if self.score > self.best {
            self.best = self.score;
            self.new_best = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filler pattern where no two orthogonal neighbors share a kind, so
    /// the bare board has zero matches. Tests overwrite specific cells.
    fn pattern_board() -> Board {
        let mut cells = Vec::with_capacity(W * H);
        for r in 0..H {
            for c in 0..W {
                cells.push(Cell::plain(((r + c * 2) % 6) as u8));
            }
        }
        Board { cells, rng: 7 }
    }

    #[test]
    fn generated_boards_have_no_matches_and_have_moves() {
        for seed in 1..=10u64 {
            let b = Board::new(seed);
            assert!(b.find_matches().is_empty(), "seed {} starts matched", seed);
            assert!(b.has_any_move(), "seed {} starts dead", seed);
        }
    }

    #[test]
    fn generation_is_deterministic() {
        let a = Board::new(42);
        let b = Board::new(42);
        assert_eq!(a.cells, b.cells);
        assert_ne!(a.cells, Board::new(43).cells);
    }

    #[test]
    fn swap_reverts_when_no_match() {
        let mut b = pattern_board();
        let before = b.cells.clone();
        assert!(!b.try_swap((0, 0), (0, 1)));
        assert_eq!(b.cells, before);
    }

    #[test]
    fn swap_keeps_when_match() {
        let mut b = pattern_board();
        // Row 3: make cols 0,1 lemon(5); swapping (3,2)<->(4,2) completes 5,5,5.
        b.cells[idx(3, 0)] = Cell::plain(5);
        b.cells[idx(4, 2)] = Cell::plain(5);
        assert!(b.find_matches().is_empty());
        assert!(b.try_swap((3, 2), (4, 2)));
        assert_eq!(b.get(3, 0).kind, 5);
        assert_eq!(b.get(3, 1).kind, 5);
        assert_eq!(b.get(3, 2).kind, 5);
    }

    #[test]
    fn non_adjacent_and_same_cell_swaps_rejected() {
        let mut b = pattern_board();
        let before = b.cells.clone();
        assert!(!b.try_swap((0, 0), (0, 2)));
        assert!(!b.try_swap((3, 3), (3, 3)));
        assert_eq!(b.cells, before);
    }

    #[test]
    fn resolve_clears_a_simple_vertical_match() {
        let mut b = pattern_board();
        for r in 5..=7 {
            b.cells[idx(r, 7)] = Cell::plain(4);
        }
        let runs = b.find_matches();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].cells.len(), 3);
        let res = b.resolve();
        assert!(res.cascades >= 1);
        assert!(res.cleared >= 3);
        assert!(res.score >= 30);
    }

    #[test]
    fn cascades_chain_when_collapse_makes_new_matches() {
        // Col 0 rows 5-7 are a kind-0 triple (the trigger). Col 0 shifts down
        // 3 after the clear, landing the overwritten (2,0)=1 next to the
        // (5,1)=(5,2)=1 pair -> a second match on the new row 5.
        let mut b = pattern_board();
        for r in 5..=7 {
            b.cells[idx(r, 0)] = Cell::plain(0);
        }
        b.cells[idx(5, 1)] = Cell::plain(1);
        b.cells[idx(5, 2)] = Cell::plain(1);
        b.cells[idx(2, 0)] = Cell::plain(1);
        let runs = b.find_matches();
        assert_eq!(runs.len(), 1, "only the trigger match pre-resolve");
        let res = b.resolve();
        assert!(res.cascades >= 2, "expected a cascade, got {}", res.cascades);
        assert!(res.cleared >= 6);
        assert!(res.score >= 30 + 60); // step1 ×1 + step2 ×2 minimum
    }

    #[test]
    fn four_run_forges_a_stripe() {
        let mut b = pattern_board();
        for r in 3..=6 {
            b.cells[idx(r, 0)] = Cell::plain(5);
        }
        let res = b.resolve();
        assert_eq!(res.specials_created, 1);
        assert!(res.score >= 30 + 20); // 3 cleared cells + forge bonus
        let specials: Vec<usize> = (0..H)
            .filter(|&r| b.get(r, 0).special != Special::None)
            .collect();
        assert_eq!(specials.len(), 1);
        assert_eq!(b.get(specials[0], 0).kind, 5);
        assert_eq!(b.get(specials[0], 0).special, Special::Col); // vertical run
    }

    #[test]
    fn five_plus_run_forges_a_bomb() {
        let mut b = pattern_board();
        for r in 3..=7 {
            b.cells[idx(r, 0)] = Cell::plain(2);
        }
        // Col 0 now reads 0,1,2,2,2,2,2,2 -> a 6-run from row 2 down.
        let res = b.resolve();
        assert_eq!(res.specials_created, 1);
        let bombs: Vec<usize> = (0..H)
            .filter(|&r| b.get(r, 0).special == Special::Bomb)
            .collect();
        assert_eq!(bombs.len(), 1);
        assert_eq!(b.get(bombs[0], 0).kind, 2);
    }

    #[test]
    fn row_stripe_detonates_and_clears_its_row() {
        let mut b = pattern_board();
        b.cells[idx(5, 3)] = Cell {
            kind: 4,
            special: Special::Row,
        };
        b.cells[idx(5, 4)] = Cell::plain(4);
        b.cells[idx(5, 5)] = Cell::plain(4);
        let res = b.resolve();
        assert_eq!(res.specials_triggered, 1);
        assert!(res.cleared >= 8, "3 matched + 5 row-blast cells");
        assert!(res.score >= 80 + 30);
    }

    #[test]
    fn game_ends_at_zero_moves_and_pays_new_best() {
        let mut m = Match3::new(9);
        m.board = pattern_board();
        m.board.cells[idx(3, 0)] = Cell::plain(5);
        m.board.cells[idx(4, 2)] = Cell::plain(5);
        m.moves_left = 1;
        let res = m.swap((3, 2), (4, 2));
        assert!(res.is_some());
        assert!(!m.playing);
        assert_eq!(m.moves_left, 0);
        assert_eq!(m.games, 1);
        assert_eq!(m.best, m.score);
        assert!(m.new_best);
        assert!(m.score > 0);
    }

    #[test]
    fn invalid_swap_consumes_no_move() {
        let mut m = Match3::new(9);
        m.board = pattern_board();
        assert!(m.swap((0, 0), (0, 1)).is_none());
        assert_eq!(m.moves_left, MOVES_PER_GAME);
        assert!(m.playing);
        assert_eq!(m.score, 0);
    }

    #[test]
    fn start_deals_fresh_game_keeping_stats() {
        let mut m = Match3::new(4);
        assert!(m.playing);
        assert_eq!(m.moves_left, MOVES_PER_GAME);
        assert_eq!(m.score, 0);
        assert!(m.board.find_matches().is_empty());
        m.best = 500;
        m.games = 3;
        m.best_cascade = 4;
        m.start(5);
        assert_eq!(m.best, 500);
        assert_eq!(m.games, 3);
        assert_eq!(m.best_cascade, 4);
        assert_eq!(m.moves_left, MOVES_PER_GAME);
        assert!(!m.new_best);
    }

    #[test]
    fn finish_is_idempotent_until_next_start() {
        let mut m = Match3::new(2);
        m.score = 77;
        m.finish();
        assert_eq!(m.games, 1);
        assert_eq!(m.best, 77);
        m.finish(); // no double-count
        assert_eq!(m.games, 1);
        m.start(3);
        m.score = 10;
        m.finish();
        assert_eq!(m.games, 2);
        assert_eq!(m.best, 77);
        assert!(!m.new_best); // 10 doesn't beat 77
    }

    #[test]
    fn serde_roundtrip() {
        let mut m = Match3::new(13);
        m.score = 1234;
        m.moves_left = 7;
        let json = serde_json::to_string(&m).unwrap();
        let back: Match3 = serde_json::from_str(&json).unwrap();
        assert_eq!(back.board.cells, m.board.cells);
        assert_eq!(back.score, 1234);
        assert_eq!(back.moves_left, 7);
    }

    #[test]
    fn old_saves_default_to_fresh_game() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            m: Match3,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert!(h.m.playing);
        assert_eq!(h.m.moves_left, MOVES_PER_GAME);
        assert_eq!(h.m.games, 0);
    }
}