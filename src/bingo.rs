// v21: Banana Bingo — a 5×5 bingo card with classic B-I-N-G-O number
// ranges. Each card is drawn deterministically from a seed (the wiring layer
// uses the date for a daily card). You draw numbered banana balls from a
// shuffled bag; completing a row, column, or diagonal is a "line", and
// marking every square is a blackout. Payouts (coins per line, blackout bonus)
// live in economy.rs and are paid by the hub layer — this module is pure
// logic: no I/O, no wallet.
use serde::{Deserialize, Serialize};

/// Grid is 5×5 (B-I-N-G-O columns).
pub const GRID: usize = 5;
/// The center square is a free banana (pre-marked).
pub const FREE_ROW: usize = 2;
pub const FREE_COL: usize = 2;
/// Numbers run 1..=75, fifteen per column letter.
pub const NUM_MIN: u8 = 1;
pub const NUM_MAX: u8 = 75;
/// Total possible lines: 5 rows + 5 columns + 2 diagonals.
pub const MAX_LINES: u32 = 12;

/// A bingo card. `cells[row][col]` holds the ball number; 0 is the free space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub cells: [[u8; GRID]; GRID],
}

impl Card {
    /// Is this the free center square?
    pub fn is_free(&self, r: usize, c: usize) -> bool {
        r == FREE_ROW && c == FREE_COL
    }

    /// Deterministic card from a seed. Column `c` draws from its 15-number
    /// range; the free column draws four numbers and skips the center.
    pub fn from_seed(seed: u64) -> Card {
        let mut rng = mix(seed) | 1; // xorshift dislikes 0
        let mut cells = [[0u8; GRID]; GRID];
        for c in 0..GRID {
            let lo = NUM_MIN + (c as u8) * 15;
            let hi = lo + 14;
            if c == FREE_COL {
                let nums = col_numbers(&mut rng, lo, hi, 4);
                let rows = [0, 1, 3, 4];
                for (i, &r) in rows.iter().enumerate() {
                    cells[r][c] = nums[i];
                }
                cells[FREE_ROW][FREE_COL] = 0; // free banana
            } else {
                let nums = col_numbers(&mut rng, lo, hi, 5);
                for r in 0..GRID {
                    cells[r][c] = nums[r];
                }
            }
        }
        Card { cells }
    }
}

/// Pick `count` distinct numbers from `lo..=hi`, ascending.
fn col_numbers(rng: &mut u64, lo: u8, hi: u8, count: usize) -> [u8; 5] {
    let n = (hi - lo + 1) as usize; // 15
    let mut pool: Vec<u8> = (lo..=hi).collect();
    let mut out = [0u8; 5];
    for i in 0..count {
        let j = i + (next_u64(rng) % (n - i) as u64) as usize;
        pool.swap(i, j);
        out[i] = pool[i];
    }
    out[..count].sort();
    out
}

fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

/// splitmix64 finalizer — avalanche a small seed into a well-distributed
/// xorshift state. Plain `seed | 1` collides neighbours (42 and 43 both map
/// to 43), which would deal identical cards for close seeds.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

/// What a single draw produced, for the hub layer to pay out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawResult {
    /// The ball number drawn (1..=75).
    pub number: u8,
    /// Whether that number was on the current card.
    pub on_card: bool,
    /// Lines newly completed by this draw.
    pub new_lines: u32,
    /// True only when this draw completed the blackout.
    pub blackout: bool,
    /// The bag is now empty (all 75 drawn).
    pub bag_empty: bool,
}

/// The persisted bingo state. Cards played, best lines, and blackouts survive
/// new cards.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bingo {
    /// Current card.
    pub card: Card,
    /// Shuffled draw bag (1..=75, no repeats).
    pub bag: Vec<u8>,
    /// How many balls have been drawn (index into `bag`).
    pub drawn: usize,
    /// Marked squares; the free center starts marked.
    pub marked: [[bool; GRID]; GRID],
    /// Lines completed on the current card.
    pub lines: u32,
    /// Blackout achieved on the current card.
    pub blackout: bool,
    /// Seed the current card came from.
    pub seed: u64,
    // Persistent stats.
    pub cards_played: u32,
    pub best_lines: u32,
    pub blackouts: u32,
    pub lifetime_lines: u32,
}

impl Default for Bingo {
    fn default() -> Self {
        Self::new(1)
    }
}

impl Bingo {
    /// A fresh bingo with persistent stats zeroed and a card from `seed`.
    pub fn new(seed: u64) -> Self {
        let mut b = Self {
            card: Card::from_seed(seed),
            bag: draw_bag(seed),
            drawn: 0,
            marked: [[false; GRID]; GRID],
            lines: 0,
            blackout: false,
            seed,
            cards_played: 0,
            best_lines: 0,
            blackouts: 0,
            lifetime_lines: 0,
        };
        b.marked[FREE_ROW][FREE_COL] = true; // free banana
        b
    }

    /// Deal a new card, keeping persistent stats.
    pub fn new_card(&mut self, seed: u64) {
        let stats = (
            self.cards_played,
            self.best_lines,
            self.blackouts,
            self.lifetime_lines,
        );
        *self = Self::new(seed);
        (self.cards_played, self.best_lines, self.blackouts, self.lifetime_lines) = stats;
    }

    /// Draw the next ball. Returns `None` when the bag is exhausted.
    pub fn draw_ball(&mut self) -> Option<DrawResult> {
        if self.drawn >= self.bag.len() {
            return None;
        }
        let number = self.bag[self.drawn];
        self.drawn += 1;

        let before_lines = self.line_count();
        let before_blackout = self.is_blackout();

        let mut on_card = false;
        for r in 0..GRID {
            for c in 0..GRID {
                if self.card.cells[r][c] == number {
                    self.marked[r][c] = true;
                    on_card = true;
                }
            }
        }

        let after_lines = self.line_count();
        let new_lines = after_lines - before_lines;
        let after_blackout = self.is_blackout();
        let blackout_now = after_blackout && !before_blackout;

        if new_lines > 0 {
            self.lines += new_lines;
            self.lifetime_lines += new_lines;
            if self.lines > self.best_lines {
                self.best_lines = self.lines;
            }
        }
        if blackout_now {
            self.blackout = true;
            self.blackouts += 1;
        }

        Some(DrawResult {
            number,
            on_card,
            new_lines,
            blackout: blackout_now,
            bag_empty: self.drawn >= self.bag.len(),
        })
    }

    /// Count completed lines on the current card (rows + cols + diagonals).
    pub fn line_count(&self) -> u32 {
        let m = &self.marked;
        let mut n = 0;
        for r in 0..GRID {
            if (0..GRID).all(|c| m[r][c]) {
                n += 1;
            }
        }
        for c in 0..GRID {
            if (0..GRID).all(|r| m[r][c]) {
                n += 1;
            }
        }
        if (0..GRID).all(|i| m[i][i]) {
            n += 1;
        }
        if (0..GRID).all(|i| m[i][GRID - 1 - i]) {
            n += 1;
        }
        n
    }

    /// True when every square (including the free banana) is marked.
    pub fn is_blackout(&self) -> bool {
        (0..GRID).all(|r| (0..GRID).all(|c| self.marked[r][c]))
    }
}

/// Shuffle 1..=75 deterministically from a seed (Fisher-Yates).
fn draw_bag(seed: u64) -> Vec<u8> {
    // Different multiplier than the card seed so card and bag decorrelate.
    let mut rng = mix(seed.wrapping_mul(0x2545F4914F6CDD1D)) | 1;
    let mut bag: Vec<u8> = (NUM_MIN..=NUM_MAX).collect();
    for i in (1..bag.len()).rev() {
        let j = (next_u64(&mut rng) % (i as u64 + 1)) as usize;
        bag.swap(i, j);
    }
    bag
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_is_deterministic_per_seed() {
        let a = Card::from_seed(42);
        let b = Card::from_seed(42);
        let c = Card::from_seed(43);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn card_columns_respect_bingo_ranges() {
        let card = Card::from_seed(7);
        for c in 0..GRID {
            let lo = NUM_MIN + (c as u8) * 15;
            let hi = lo + 14;
            for r in 0..GRID {
                let v = card.cells[r][c];
                if card.is_free(r, c) {
                    assert_eq!(v, 0);
                } else {
                    assert!(v >= lo && v <= hi, "col {} row {} out of range: {}", c, r, v);
                }
            }
        }
    }

    #[test]
    fn card_numbers_are_distinct_per_column() {
        let card = Card::from_seed(99);
        for c in 0..GRID {
            let mut nums: Vec<u8> = (0..GRID)
                .map(|r| card.cells[r][c])
                .filter(|&v| v != 0)
                .collect();
            let n = nums.len();
            nums.sort();
            nums.dedup();
            assert_eq!(nums.len(), n, "col {} has repeats", c);
        }
    }

    #[test]
    fn free_center_is_marked_on_new() {
        let b = Bingo::new(5);
        assert!(b.marked[FREE_ROW][FREE_COL]);
        assert_eq!(b.card.cells[FREE_ROW][FREE_COL], 0);
    }

    #[test]
    fn draw_bag_is_a_permutation_of_1_to_75() {
        let bag = draw_bag(123);
        assert_eq!(bag.len(), 75);
        let mut sorted = bag.clone();
        sorted.sort();
        let expect: Vec<u8> = (NUM_MIN..=NUM_MAX).collect();
        assert_eq!(sorted, expect);
    }

    #[test]
    fn draws_never_repeat_and_stop_at_bag_end() {
        let mut b = Bingo::new(3);
        let mut seen = std::collections::HashSet::new();
        let mut count = 0;
        while let Some(res) = b.draw_ball() {
            assert!(seen.insert(res.number), "repeat draw {}", res.number);
            count += 1;
        }
        assert_eq!(count, 75);
        assert!(b.draw_ball().is_none());
    }

    #[test]
    fn drawing_a_card_number_marks_it() {
        let mut b = Bingo::new(11);
        // Draw every number on the card and confirm on_card fires.
        let mut found = 0;
        while let Some(res) = b.draw_ball() {
            if res.on_card {
                found += 1;
            }
            if found == 24 {
                break;
            }
        }
        assert_eq!(found, 24, "card has 24 numbered squares");
    }

    #[test]
    fn completing_a_row_counts_a_line() {
        let mut b = Bingo::new(21);
        assert_eq!(b.line_count(), 0);
        for c in 0..GRID {
            b.marked[0][c] = true;
        }
        assert_eq!(b.line_count(), 1, "top row should be complete");
    }

    #[test]
    fn diagonal_detection_works() {
        let mut b = Bingo::new(31);
        // Mark the main diagonal by hand and count.
        for i in 0..GRID {
            b.marked[i][i] = true;
        }
        // Diagonal + whatever free center contributes (already on diagonal).
        assert_eq!(b.line_count(), 1);
    }

    #[test]
    fn blackout_when_all_marked() {
        let mut b = Bingo::new(41);
        for r in 0..GRID {
            for c in 0..GRID {
                b.marked[r][c] = true;
            }
        }
        assert!(b.is_blackout());
        // 5 rows + 5 cols + 2 diagonals = 12.
        assert_eq!(b.line_count(), MAX_LINES);
    }

    #[test]
    fn new_card_resets_round_keeps_stats() {
        let mut b = Bingo::new(2);
        b.cards_played = 5;
        b.best_lines = 3;
        b.blackouts = 1;
        b.lifetime_lines = 9;
        // Complete nothing, just deal a new card.
        b.new_card(555);
        assert_eq!(b.cards_played, 5);
        assert_eq!(b.best_lines, 3);
        assert_eq!(b.blackouts, 1);
        assert_eq!(b.lifetime_lines, 9);
        // Round state is fresh.
        assert_eq!(b.drawn, 0);
        assert_eq!(b.lines, 0);
        assert!(!b.blackout);
        assert_eq!(b.seed, 555);
        assert!(b.marked[FREE_ROW][FREE_COL]);
    }

    #[test]
    fn drawing_every_ball_blacks_out_and_banks_lines() {
        let mut b = Bingo::new(21);
        let mut last = None;
        while let Some(res) = b.draw_ball() {
            last = Some(res);
        }
        assert!(b.is_blackout());
        assert_eq!(b.blackouts, 1, "blackout counted once");
        assert_eq!(b.lifetime_lines, MAX_LINES);
        assert_eq!(b.best_lines, MAX_LINES);
        assert_eq!(b.lines, MAX_LINES);
        assert!(last.unwrap().bag_empty);
    }

    #[test]
    fn serde_roundtrip() {
        let mut b = Bingo::new(13);
        b.draw_ball();
        b.draw_ball();
        let json = serde_json::to_string(&b).unwrap();
        let back: Bingo = serde_json::from_str(&json).unwrap();
        assert_eq!(back.card, b.card);
        assert_eq!(back.drawn, b.drawn);
        assert_eq!(back.marked, b.marked);
    }

    #[test]
    fn old_saves_default_to_fresh_bingo() {
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            b: Bingo,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert_eq!(h.b.drawn, 0);
        assert_eq!(h.b.cards_played, 0);
        assert!(h.b.marked[FREE_ROW][FREE_COL]);
    }
}