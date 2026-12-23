// v19: Banana Memory Match — pure game logic. A 4x4 board of banana-verse
// emoji pairs: flip two cards per move; matched pairs stay face-up, mismatches
// hide again after a beat. Fewest moves wins; the record persists and pays a
// small coin bonus (awarded by the wiring layer, not here).
use serde::{Deserialize, Serialize};

/// Number of distinct pairs on the board.
pub const PAIRS: usize = 8;
/// Total cards (pairs x 2).
pub const CARDS: usize = PAIRS * 2;
/// Coins awarded for a new best clear (wiring layer applies it).
pub const NEW_BEST_COINS: i64 = 6;

/// The eight faces, paired by index.
pub const FACES: [&str; PAIRS] = [
    "\u{1f34c}", // 🍌 banana
    "\u{1f412}", // 🐒 monkey
    "\u{1f334}", // 🌴 palm
    "\u{1f451}", // 👑 crown
    "\u{1f3a9}", // 🎩 tophat
    "\u{1f9c8}", // 🧈 butter
    "\u{1f680}", // 🚀 rocket
    "\u{1f3aa}", // 🎪 circus tent
];

/// One card on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    /// Which pair this card belongs to (index into FACES).
    pub pair: u8,
    /// Currently face-up.
    pub up: bool,
    /// Already matched (stays face-up forever).
    pub matched: bool,
}

/// What a flip did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flip {
    /// First card of a move revealed; resolution comes with the second.
    Reveal,
    /// Second card matched its partner; both stay face-up.
    Matched,
    /// Second card did not match; the UI hides both after a beat
    /// (call `resolve_pending`).
    Mismatched,
    /// The flip cleared the board.
    Won,
    /// Flip ignored (out of bounds, already up/matched, two cards pending,
    /// or the game is won).
    Ignored,
}

/// The whole game state. Persists in the save file via `serde(default)`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchGame {
    pub cards: Vec<Card>,
    /// Moves made this run (every flip counts as a move).
    pub moves: u32,
    /// Face-up cards awaiting resolution (empty, or exactly two).
    pub pending: Vec<usize>,
    pub won: bool,
    /// True once the first card of the run is flipped.
    pub started: bool,
    /// Fewest moves ever used to clear the board, if ever won.
    pub best_moves: Option<u32>,
    /// Seed of the current deal; 0 re-seeds deterministically.
    pub seed: u64,
}

/// xorshift64* — tiny deterministic RNG so deals are reproducible in tests.
fn next_u64(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

impl MatchGame {
    /// Deal a fresh board from `seed` (0 is remapped to a fixed constant so
    /// xorshift never stalls on an all-zero state).
    pub fn new(seed: u64) -> Self {
        // The stored seed is the deal identity; the RNG state is derived
        // from it (the shuffle mutates the state, not the seed).
        let base = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        let mut s = base;
        let mut pairs: Vec<u8> = (0..PAIRS as u8)
            .chain(0..PAIRS as u8)
            .collect();
        // Fisher-Yates shuffle.
        for i in (1..pairs.len()).rev() {
            let j = (next_u64(&mut s) % (i as u64 + 1)) as usize;
            pairs.swap(i, j);
        }
        Self {
            cards: pairs
                .into_iter()
                .map(|pair| Card { pair, up: false, matched: false })
                .collect(),
            moves: 0,
            pending: Vec::new(),
            won: false,
            started: false,
            best_moves: None,
            seed: base,
        }
    }

    /// Flip card `i`. See `Flip` for what happened.
    pub fn flip(&mut self, i: usize) -> Flip {
        if self.won || self.pending.len() == 2 || i >= self.cards.len() {
            return Flip::Ignored;
        }
        let card = &mut self.cards[i];
        if card.up || card.matched {
            return Flip::Ignored;
        }
        self.started = true;
        card.up = true;
        self.moves += 1;
        self.pending.push(i);
        if self.pending.len() < 2 {
            return Flip::Reveal;
        }
        let (a, b) = (self.pending[0], self.pending[1]);
        if self.cards[a].pair == self.cards[b].pair {
            self.cards[a].matched = true;
            self.cards[b].matched = true;
            self.pending.clear();
            if self.cards.iter().all(|c| c.matched) {
                self.won = true;
                if self.best_moves.map_or(true, |best| self.moves < best) {
                    self.best_moves = Some(self.moves);
                }
                return Flip::Won;
            }
            return Flip::Matched;
        }
        Flip::Mismatched
    }

    /// Hide the two mismatched cards after the UI's beat delay.
    pub fn resolve_pending(&mut self) {
        if self.pending.len() == 2 {
            let (a, b) = (self.pending[0], self.pending[1]);
            self.cards[a].up = false;
            self.cards[b].up = false;
        }
        self.pending.clear();
    }

    /// Start a new run, keeping the personal best.
    pub fn reset(&mut self, seed: u64) {
        let best = self.best_moves;
        let mut fresh = Self::new(seed);
        fresh.best_moves = best;
        *self = fresh;
    }

    /// Did this win set a new personal best?
    pub fn is_new_best(&self) -> bool {
        self.won && self.best_moves == Some(self.moves)
    }
}

impl Default for MatchGame {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face_counts(g: &MatchGame) -> [usize; PAIRS] {
        let mut c = [0usize; PAIRS];
        for card in &g.cards {
            c[card.pair as usize] += 1;
        }
        c
    }

    #[test]
    fn deal_covers_every_pair_exactly_twice() {
        let g = MatchGame::new(7);
        assert_eq!(g.cards.len(), CARDS);
        assert_eq!(face_counts(&g), [2; PAIRS]);
        assert!(g.cards.iter().all(|c| !c.up && !c.matched));
        assert_eq!(g.moves, 0);
        assert!(!g.started && !g.won);
        assert_eq!(g.best_moves, None);
    }

    #[test]
    fn same_seed_deals_the_same_board() {
        let a = MatchGame::new(123);
        let b = MatchGame::new(123);
        assert_eq!(a.cards, b.cards);
    }

    #[test]
    fn different_seeds_deal_differently() {
        let a = MatchGame::new(1);
        let b = MatchGame::new(2);
        assert_ne!(a.cards, b.cards);
    }

    #[test]
    fn zero_seed_is_remapped_and_valid() {
        let g = MatchGame::new(0);
        assert_ne!(g.seed, 0);
        assert_eq!(face_counts(&g), [2; PAIRS]);
    }

    #[test]
    fn flip_reveals_and_counts_moves() {
        let mut g = MatchGame::new(5);
        assert_eq!(g.flip(0), Flip::Reveal);
        assert!(g.cards[0].up);
        assert_eq!(g.moves, 1);
        assert!(g.started);
        assert_eq!(g.pending, vec![0]);
    }

    #[test]
    fn flipping_the_same_card_twice_is_ignored() {
        let mut g = MatchGame::new(5);
        g.flip(0);
        assert_eq!(g.flip(0), Flip::Ignored);
        assert_eq!(g.moves, 1);
    }

    #[test]
    fn out_of_bounds_flip_is_ignored() {
        let mut g = MatchGame::new(5);
        assert_eq!(g.flip(99), Flip::Ignored);
        assert_eq!(g.moves, 0);
    }

    #[test]
    fn matching_pair_stays_up_and_clears_pending() {
        let mut g = MatchGame::new(9);
        // Find the partner of card 0.
        let partner = (1..CARDS).find(|&i| g.cards[i].pair == g.cards[0].pair).unwrap();
        assert_eq!(g.flip(0), Flip::Reveal);
        assert_eq!(g.flip(partner), Flip::Matched);
        assert!(g.cards[0].matched && g.cards[partner].matched);
        assert!(g.pending.is_empty());
        assert_eq!(g.moves, 2);
    }

    #[test]
    fn mismatch_keeps_both_up_until_resolved() {
        let mut g = MatchGame::new(9);
        // Find a card that does NOT pair with card 0.
        let other = (1..CARDS).find(|&i| g.cards[i].pair != g.cards[0].pair).unwrap();
        assert_eq!(g.flip(0), Flip::Reveal);
        assert_eq!(g.flip(other), Flip::Mismatched);
        assert!(g.cards[0].up && g.cards[other].up);
        assert_eq!(g.pending.len(), 2);
        // While two are pending, further flips are ignored.
        let free = (0..CARDS).find(|&i| !g.cards[i].up).unwrap();
        assert_eq!(g.flip(free), Flip::Ignored);
        g.resolve_pending();
        assert!(!g.cards[0].up && !g.cards[other].up);
        assert!(g.pending.is_empty());
        assert_eq!(g.moves, 2); // the ignored flip did not count
    }

    #[test]
    fn clearing_the_board_wins_and_records_best() {
        let mut g = MatchGame::new(11);
        // Match every pair in order.
        let mut done = vec![false; CARDS];
        for i in 0..CARDS {
            if done[i] {
                continue;
            }
            let partner = (i + 1..CARDS)
                .find(|&j| !done[j] && g.cards[j].pair == g.cards[i].pair)
                .unwrap();
            done[i] = true;
            done[partner] = true;
            g.flip(i);
            g.flip(partner);
        }
        assert!(g.won);
        // Every flip counts as a move: a perfect clear is CARDS flips.
        assert_eq!(g.moves, CARDS as u32);
        assert_eq!(g.best_moves, Some(CARDS as u32));
        assert!(g.is_new_best());
        // Won game ignores further flips.
        assert_eq!(g.flip(0), Flip::Ignored);
    }

    #[test]
    fn best_only_improves_on_better_wins() {
        let mut g = MatchGame::new(3);
        g.best_moves = Some(20);
        // Simulate a worse win: best must stay.
        g.won = true;
        g.moves = 25;
        assert!(!g.is_new_best());
        // A better win updates it (via flip's win path below).
        let mut h = MatchGame::new(3);
        h.best_moves = Some(20);
        // Force the win path: all matched except card 0's pair.
        let last = 0usize;
        let last_pair = h.cards[last].pair;
        for c in h.cards.iter_mut() {
            if c.pair != last_pair {
                c.matched = true;
                c.up = true;
            }
        }
        // The two winning flips add 2 moves: 17 + 2 = 19 < 20 (old best).
        h.moves = 17;
        let partner = (1..CARDS)
            .find(|&i| h.cards[i].pair == last_pair)
            .unwrap();
        h.flip(last);
        assert_eq!(h.flip(partner), Flip::Won);
        assert_eq!(h.best_moves, Some(19));
        assert!(h.is_new_best());
    }

    #[test]
    fn reset_keeps_the_best() {
        let mut g = MatchGame::new(5);
        g.best_moves = Some(12);
        g.reset(77);
        assert_eq!(g.best_moves, Some(12));
        assert_eq!(g.moves, 0);
        assert!(!g.won && !g.started);
        assert_eq!(g.seed, 77);
        assert!(g.cards.iter().all(|c| !c.up && !c.matched));
    }

    #[test]
    fn serde_roundtrip() {
        let mut g = MatchGame::new(42);
        g.flip(0);
        let json = serde_json::to_string(&g).unwrap();
        let back: MatchGame = serde_json::from_str(&json).unwrap();
        assert_eq!(back.cards, g.cards);
        assert_eq!(back.moves, g.moves);
        assert_eq!(back.pending, g.pending);
        assert_eq!(back.seed, g.seed);
    }

    #[test]
    fn old_saves_default_to_a_fresh_game() {
        // SaveFile uses #[serde(default)]; an absent key must yield Default.
        #[derive(serde::Deserialize)]
        struct Holder {
            #[serde(default)]
            g: MatchGame,
        }
        let h: Holder = serde_json::from_str("{}").unwrap();
        assert_eq!(h.g.cards.len(), CARDS);
        assert_eq!(h.g.moves, 0);
        assert!(!h.g.won);
    }

    #[test]
    fn midrun_state_survives_a_reload() {
        let mut g = MatchGame::new(8);
        let partner = (1..CARDS).find(|&i| g.cards[i].pair == g.cards[0].pair).unwrap();
        g.flip(0);
        g.flip(partner);
        g.flip(3); // one card pending mid-move
        let json = serde_json::to_string(&g).unwrap();
        let back: MatchGame = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pending, vec![3]);
        assert!(back.cards[3].up);
        assert_eq!(back.cards[0].pair, back.cards[partner].pair);
        assert!(back.cards[0].matched);
    }
}
