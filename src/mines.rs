// v22: Banana Minesweeper — the classic logic sweep with banana peels buried
// in the grass. A seeded 9x9 field hides 10 mines; the first click is always
// safe (its mine, if any, hops elsewhere), numbers count adjacent mines,
// empty areas flood-fill, and flags mark suspicion. Win by revealing every
// safe square; touch a peel and the field explodes. Pure logic: boards come
// from seeds the caller supplies, no timer here (the hub layer keeps the
// clock), no I/O, no wallet.
use serde::{Deserialize, Serialize};

pub const W: usize = 9;
pub const H: usize = 9;
/// Buried banana peels.
pub const MINES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub mine: bool,
    /// Adjacent mines (0..=8); meaningful once revealed or on loss.
    pub adjacent: u8,
    pub revealed: bool,
    pub flagged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    Playing,
    Won,
    Lost,
}

/// What one reveal produced, for the FX + payout layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reveal {
    /// Squares opened by this reveal (1, or many with a flood).
    pub flooded: usize,
    /// True when a mine was opened (the game is lost).
    pub hit_mine: bool,
    /// True when this reveal finished the field.
    pub won: bool,
}

/// The persisted minesweeper state. Games/wins/best survive new deals.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mines {
    pub cells: Vec<Cell>,
    pub state: State,
    /// True until the first reveal (first-click safety window).
    pub first: bool,
    /// Player actions (reveals + flags) in the current game.
    pub moves: u32,
    /// Flags currently down.
    pub flags: u32,
    pub seed: u64,
    // Persistent stats.
    pub games: u32,
    pub wins: u32,
    /// Fewest moves on a won game.
    pub best_moves: Option<u32>,
    /// Set when the current win beat best_moves (hub pays + clears).
    pub new_best: bool,
}

impl Default for Mines {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Mines {
    /// A fresh mines with persistent stats zeroed and a seeded field.
    pub fn new(seed: u64) -> Self {
        let mut m = Self {
            cells: deal(seed),
            state: State::Playing,
            first: true,
            moves: 0,
            flags: 0,
            seed,
            games: 0,
            wins: 0,
            best_moves: None,
            new_best: false,
        };
        m.recount_adjacent();
        m
    }

    /// Deal a fresh game, keeping persistent stats.
    pub fn new_game(&mut self, seed: u64) {
        let (games, wins, best_moves) = (self.games, self.wins, self.best_moves);
        *self = Self::new(seed);
        self.games = games;
        self.wins = wins;
        self.best_moves = best_moves;
    }

    pub fn idx(r: usize, c: usize) -> usize {
        r * W + c
    }

    fn recount_adjacent(&mut self) {
        for r in 0..H {
            for c in 0..W {
                let mut n = 0u8;
                for (dr, dc) in NEIGHBORS {
                    let (rr, cc) = (r as i64 + dr, c as i64 + dc);
                    if rr >= 0 && cc >= 0 && (rr as usize) < H && (cc as usize) < W {
                        if self.cells[Self::idx(rr as usize, cc as usize)].mine {
                            n += 1;
                        }
                    }
                }
                self.cells[Self::idx(r, c)].adjacent = n;
            }
        }
    }

    /// Reveal a square. Returns `None` when ignored (not playing, already
    /// revealed, or flagged). The first reveal is mine-safe: if the clicked
    /// square hides a mine, that mine hops to a random safe square first.
    pub fn reveal(&mut self, i: usize) -> Option<Reveal> {
        if self.state != State::Playing || i >= W * H {
            return None;
        }
        let cell = self.cells[i];
        if cell.revealed || cell.flagged {
            return None;
        }
        if self.first {
            self.first = false;
            if self.cells[i].mine {
                let j = (self.rng_next() % (W * H) as u64) as usize;
                if !self.cells[j].mine && j != i {
                    self.cells.swap(i, j);
                    self.recount_adjacent();
                }
            }
        }
        self.moves += 1;
        if self.cells[i].mine {
            self.cells[i].revealed = true;
            self.state = State::Lost;
            return Some(Reveal {
                flooded: 1,
                hit_mine: true,
                won: false,
            });
        }
        // Flood fill from zero-adjacent squares (BFS over the stack).
        let mut flooded = 0;
        let mut stack = vec![i];
        while let Some(k) = stack.pop() {
            let c = self.cells[k];
            if c.revealed || c.flagged || c.mine {
                continue;
            }
            self.cells[k].revealed = true;
            flooded += 1;
            if c.adjacent == 0 {
                let (r, col) = (k / W, k % W);
                for (dr, dc) in NEIGHBORS {
                    let (rr, cc) = (r as i64 + dr, col as i64 + dc);
                    if rr >= 0 && cc >= 0 && (rr as usize) < H && (cc as usize) < W {
                        stack.push(Self::idx(rr as usize, cc as usize));
                    }
                }
            }
        }
        let won = (0..W * H).all(|k| self.cells[k].mine || self.cells[k].revealed);
        if won {
            self.state = State::Won;
            self.wins += 1;
            self.games += 1;
            if self.best_moves.map_or(true, |b| self.moves < b) {
                self.best_moves = Some(self.moves);
                self.new_best = true;
            }
        }
        Some(Reveal {
            flooded,
            hit_mine: false,
            won,
        })
    }

    /// Plant or pull a flag. Returns the new flag count, or `None` when the
    /// move is ignored (not playing, or the square is revealed).
    pub fn toggle_flag(&mut self, i: usize) -> Option<u32> {
        if self.state != State::Playing || i >= W * H {
            return None;
        }
        if self.cells[i].revealed {
            return None;
        }
        self.moves += 1;
        if self.cells[i].flagged {
            self.cells[i].flagged = false;
            self.flags -= 1;
        } else {
            self.cells[i].flagged = true;
            self.flags += 1;
        }
        Some(self.flags)
    }

    /// Small xorshift for the first-click mine hop (deterministic per seed).
    fn rng_next(&mut self) -> u64 {
        let mut s = self.seed ^ (self.moves as u64).wrapping_mul(0x9E3779B97F4A7C15);
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        self.seed = s;
        s
    }
}

const NEIGHBORS: [(i64, i64); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// splitmix64 finalizer — same avalanche as bingo/match3.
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

/// Seed a field with MINES mines at random positions (partial Fisher-Yates).
fn deal(seed: u64) -> Vec<Cell> {
    let mut rng = mix(seed) | 1;
    let mut order: Vec<usize> = (0..W * H).collect();
    // Canonical partial Fisher-Yates: a uniform random MINES-subset.
    for i in 0..MINES {
        let j = i + (next_u64(&mut rng) % (W * H - i) as u64) as usize;
        order.swap(i, j);
    }
    let mut cells = vec![
        Cell {
            mine: false,
            adjacent: 0,
            revealed: false,
            flagged: false,
        };
        W * H
    ];
    for &i in &order[..MINES] {
        cells[i].mine = true;
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deal_is_deterministic_and_has_mine_count() {
        let a = Mines::new(42);
        let b = Mines::new(42);
        assert_eq!(a.cells, b.cells);
        assert_ne!(a.cells, Mines::new(43).cells);
        assert_eq!(a.cells.iter().filter(|c| c.mine).count(), MINES);
    }

    #[test]
    fn first_click_is_never_a_mine() {
        for seed in 1..=30u64 {
            let mut m = Mines::new(seed);
            let res = m.reveal(Mines::idx(4, 4)).unwrap();
            assert!(!res.hit_mine, "seed {} first click hit a mine", seed);
            assert!(!m.cells[Mines::idx(4, 4)].mine);
        }
    }

    #[test]
    fn flood_fill_opens_connected_zeros() {
        let mut m = Mines::new(7);
        // Hand-build: mines only in the far corner, zeros elsewhere.
        for c in m.cells.iter_mut() {
            *c = Cell {
                mine: false,
                adjacent: 0,
                revealed: false,
                flagged: false,
            };
        }
        m.cells[Mines::idx(8, 8)].mine = true;
        m.recount_adjacent();
        let res = m.reveal(Mines::idx(4, 4)).unwrap();
        // The whole field floods: every non-mine square opens (the mine's
        // neighbors open too, they just don't propagate further).
        assert_eq!(res.flooded, W * H - 1);
        assert!(m.cells[Mines::idx(4, 4)].revealed);
        assert!(!m.cells[Mines::idx(8, 8)].revealed);
        assert_eq!(m.state, State::Won);
    }

    #[test]
    fn adjacent_counts_match_manual_layout() {
        let mut m = Mines::new(1);
        for c in m.cells.iter_mut() {
            *c = Cell {
                mine: false,
                adjacent: 0,
                revealed: false,
                flagged: false,
            };
        }
        m.cells[Mines::idx(0, 0)].mine = true;
        m.cells[Mines::idx(1, 1)].mine = true;
        m.recount_adjacent();
        assert_eq!(m.cells[Mines::idx(0, 1)].adjacent, 2);
        assert_eq!(m.cells[Mines::idx(1, 0)].adjacent, 2);
        assert_eq!(m.cells[Mines::idx(0, 2)].adjacent, 1);
        assert_eq!(m.cells[Mines::idx(5, 5)].adjacent, 0);
    }

    #[test]
    fn reveal_on_mine_loses() {
        let mut m = Mines::new(3);
        m.first = false;
        let mine = (0..W * H).find(|&i| m.cells[i].mine).unwrap();
        let res = m.reveal(mine).unwrap();
        assert!(res.hit_mine);
        assert_eq!(m.state, State::Lost);
        assert!(m.reveal(0).is_none()); // no more moves
    }

    #[test]
    fn flags_block_and_reenable_reveal() {
        let mut m = Mines::new(5);
        m.first = false;
        let i = Mines::idx(0, 0);
        assert_eq!(m.toggle_flag(i), Some(1));
        assert!(m.reveal(i).is_none());
        assert_eq!(m.toggle_flag(i), Some(0));
        assert!(m.reveal(i).is_some());
    }

    #[test]
    fn flags_and_reveals_are_ignored_when_over() {
        let mut m = Mines::new(5);
        m.first = false;
        let mine = (0..W * H).find(|&i| m.cells[i].mine).unwrap();
        m.reveal(mine).unwrap();
        assert!(m.toggle_flag(0).is_none());
        assert!(m.reveal(0).is_none());
    }

    #[test]
    fn revealing_all_safe_squares_wins() {
        let mut m = Mines::new(9);
        m.first = false;
        for i in 0..W * H {
            if !m.cells[i].mine {
                m.reveal(i);
            }
        }
        assert_eq!(m.state, State::Won);
        assert_eq!(m.wins, 1);
        assert_eq!(m.games, 1);
        assert!(m.best_moves.is_some());
    }

    #[test]
    fn new_best_fires_once_and_beats_are_strict() {
        let mut m = Mines::new(9);
        m.first = false;
        for i in 0..W * H {
            if !m.cells[i].mine {
                m.reveal(i);
            }
        }
        assert!(m.new_best);
        let first_best = m.best_moves.unwrap();
        m.new_best = false;
        m.new_game(10);
        m.first = false;
        for i in 0..W * H {
            if !m.cells[i].mine {
                m.reveal(i);
            }
        }
        assert_eq!(m.state, State::Won);
        // Same move count => not a new best (strictly fewer).
        assert_eq!(m.best_moves, Some(first_best));
        assert!(!m.new_best);
    }

    #[test]
    fn new_game_keeps_stats() {
        let mut m = Mines::new(2);
        m.games = 5;
        m.wins = 2;
        m.best_moves = Some(20);
        m.new_game(77);
        assert_eq!(m.games, 5);
        assert_eq!(m.wins, 2);
        assert_eq!(m.best_moves, Some(20));
        assert_eq!(m.seed, 77);
        assert!(m.first);
        assert_eq!(m.moves, 0);
        assert_eq!(m.flags, 0);
    }

    #[test]
    fn out_of_range_and_repeat_moves_ignored() {
        let mut m = Mines::new(4);
        assert!(m.reveal(W * H).is_none());
        assert!(m.toggle_flag(W * H).is_none());
        let i = Mines::idx(0, 0);
        m.reveal(i);
        let moves_before = m.moves;
        assert!(m.reveal(i).is_none()); // already revealed
        assert_eq!(m.moves, moves_before);
    }

    #[test]
    fn serde_roundtrip() {
        let mut m = Mines::new(13);
        m.reveal(Mines::idx(4, 4));
        m.toggle_flag(Mines::idx(0, 0));
        let json = serde_json::to_string(&m).unwrap();
        let back: Mines = serde_json::from_str(&json).unwrap();
        assert_eq!(back.cells, m.cells);
        assert_eq!(back.moves, m.moves);
        assert_eq!(back.flags, m.flags);
    }

    #[test]
    fn old_saves_default_to_fresh_field() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            m: Mines,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert_eq!(h.m.state, State::Playing);
        assert!(h.m.first);
        assert_eq!(h.m.cells.len(), W * H);
        assert_eq!(h.m.cells.iter().filter(|c| c.mine).count(), MINES);
    }
}