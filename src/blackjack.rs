// v24: Peel-jack — blackjack against the house, pure logic. No I/O, no
// wallet: the hub spends bets and collects payouts. Cards are (rank, suit)
// pairs with rank 2..=14 (14 = ace). Hands are scored best-of with aces as
// 11 or 1. The dealer stands on all 17s. Seeded shuffle via splitmix64.
/// Card ranks: 2..=10 pip cards, 11 J, 12 Q, 13 K, 14 A.
pub type Card = (u8, u8); // (rank, suit 0..3)
pub const SUITS: [char; 4] = ['\u{2660}', '\u{2665}', '\u{2666}', '\u{2663}'];

/// How a settled hand paid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Settlement {
    Win,      // 2x bet back (stake + even money)
    Blackjack, // 2.5x bet back
    Push,     // stake back
    Loss,     // nothing (bust or beaten)
}

impl Settlement {
    /// Coins returned to the wallet for a given bet.
    pub fn payout(self, bet: i64) -> i64 {
        match self {
            Settlement::Win => bet * 2,
            Settlement::Blackjack => (bet * 5) / 2,
            Settlement::Push => bet,
            Settlement::Loss => 0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Settlement::Win => "You win!",
            Settlement::Blackjack => "BLACKJACK!",
            Settlement::Push => "Push — stake back.",
            Settlement::Loss => "House takes it.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum State {
    Betting, // choosing a bet
    Player,  // hitting/standing
    Settled, // hand over, showing result
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

/// Best hand value plus whether an ace is still counted as 11 (soft).
pub fn hand_value(cards: &[Card]) -> (u16, bool) {
    let mut total = 0u16;
    let mut aces = 0u16;
    for &(r, _) in cards {
        if r == 14 {
            aces += 1;
            total += 1;
        } else {
            total += if r >= 11 { 10 } else { r as u16 };
        }
    }
    let mut soft = false;
    if aces > 0 && total + 10 <= 21 {
        total += 10;
        soft = true;
    }
    (total, soft)
}

pub fn is_bust(cards: &[Card]) -> bool {
    hand_value(cards).0 > 21
}

pub fn is_blackjack(cards: &[Card]) -> bool {
    cards.len() == 2 && hand_value(cards).0 == 21
}

/// Card label for the UI: "A\u{2660}", "10\u{2665}", "7\u{2666}"...
pub fn card_label(card: Card) -> String {
    let (r, s) = card;
    let rank = match r {
        14 => "A".to_string(),
        11 => "J".to_string(),
        12 => "Q".to_string(),
        13 => "K".to_string(),
        n => n.to_string(),
    };
    format!("{}{}", rank, SUITS[(s as usize) % 4])
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Blackjack {
    pub deck: Vec<Card>,
    pub pos: usize,
    pub player: Vec<Card>,
    pub dealer: Vec<Card>,
    pub bet: i64,
    pub state: State,
    pub settlement: Option<Settlement>,
    /// Last settled result, kept for display after `bank` clears it.
    pub last: Option<Settlement>,
    /// Session stats (persisted across hands).
    pub games: u32,
    pub wins: u32,
    pub blackjacks: u32,
    pub streak: u32,
    pub best_streak: u32,
    /// Latched once per new personal-best streak; the hub pays and clears.
    pub new_best_streak: bool,
    pub seed: u64,
}

impl Default for Blackjack {
    fn default() -> Self {
        Self {
            deck: Vec::new(),
            pos: 0,
            player: Vec::new(),
            dealer: Vec::new(),
            bet: 0,
            state: State::Betting,
            settlement: None,
            last: None,
            games: 0,
            wins: 0,
            blackjacks: 0,
            streak: 0,
            best_streak: 0,
            new_best_streak: false,
            seed: 1,
        }
    }
}

impl Blackjack {
    /// Fresh shoe + fresh hand; stats survive.
    pub fn new_game(&mut self, seed: u32) {
        self.seed = mix(seed as u64);
        self.deck = (0..4u8)
            .flat_map(|s| (2..=14u8).map(move |r| (r, s)))
            .collect();
        // Fisher-Yates with the seeded stream.
        for i in (1..self.deck.len()).rev() {
            self.seed = mix(self.seed);
            let j = (self.seed >> 32) as usize % (i + 1);
            self.deck.swap(i, j);
        }
        self.pos = 0;
        self.player.clear();
        self.dealer.clear();
        self.bet = 0;
        self.state = State::Betting;
        self.settlement = None;
        self.last = None;
    }

    fn draw(&mut self) -> Card {
        let c = self.deck[self.pos];
        self.pos += 1;
        c
    }

    /// Re-shuffle the shoe in place (keeps stats). Called automatically when
    /// the shoe runs low so a long session never exhausts it.
    pub fn reshuffle(&mut self) {
        for i in (1..self.deck.len()).rev() {
            self.seed = mix(self.seed);
            let j = (self.seed >> 32) as usize % (i + 1);
            self.deck.swap(i, j);
        }
        self.pos = 0;
    }

    /// Deal the opening two cards each. The bet must already be set by the
    /// hub (wallet spent). Returns true when the hand settled immediately
    /// (player or dealer blackjack).
    pub fn deal(&mut self) -> bool {
        // Fresh hand; auto-reshuffle when the shoe runs low.
        self.player.clear();
        self.dealer.clear();
        if self.pos + 12 > self.deck.len() {
            self.reshuffle();
        }
        let c1 = self.draw();
        let c2 = self.draw();
        let c3 = self.draw();
        let c4 = self.draw();
        self.player.push(c1);
        self.dealer.push(c2);
        self.player.push(c3);
        self.dealer.push(c4);
        self.state = State::Player;
        self.settlement = None;
        if is_blackjack(&self.player) {
            if is_blackjack(&self.dealer) {
                self.settle(Settlement::Push);
            } else {
                self.blackjacks += 1;
                self.settle(Settlement::Blackjack);
            }
            true
        } else if is_blackjack(&self.dealer) {
            self.settle(Settlement::Loss);
            true
        } else {
            false
        }
    }

    /// Hit: one card. Busts settle immediately; 21 auto-stands. Returns the
    /// settlement if the hand ended, else None.
    pub fn hit(&mut self) -> Option<Settlement> {
        if self.state != State::Player {
            return None;
        }
        let c = self.draw();
        self.player.push(c);
        if is_bust(&self.player) {
            self.settle(Settlement::Loss);
            return self.settlement;
        }
        if hand_value(&self.player).0 == 21 {
            self.stand();
            return self.settlement;
        }
        None
    }

    /// Double: exactly one card, then auto-stand into the dealer turn.
    /// The hub spends the extra bet before calling this.
    pub fn double(&mut self) -> Option<Settlement> {
        if self.state != State::Player || self.player.len() != 2 {
            return None;
        }
        self.bet *= 2;
        let c = self.draw();
        self.player.push(c);
        if is_bust(&self.player) {
            self.settle(Settlement::Loss);
            return self.settlement;
        }
        self.stand();
        self.settlement
    }

    /// Stand: dealer draws to 17 (stands on all 17s), then compare.
    pub fn stand(&mut self) -> Option<Settlement> {
        if self.state != State::Player {
            return None;
        }
        while hand_value(&self.dealer).0 < 17 {
            let c = self.draw();
            self.dealer.push(c);
        }
        let (p, _) = hand_value(&self.player);
        let (d, _) = hand_value(&self.dealer);
        let s = if d > 21 || p > d {
            Settlement::Win
        } else if p == d {
            Settlement::Push
        } else {
            Settlement::Loss
        };
        self.settle(s);
        self.settlement
    }

    fn settle(&mut self, s: Settlement) {
        self.state = State::Settled;
        self.settlement = Some(s);
        self.last = Some(s);
        self.games += 1;
        match s {
            Settlement::Win | Settlement::Blackjack => {
                self.wins += 1;
                self.streak += 1;
                if self.streak > self.best_streak {
                    self.best_streak = self.streak;
                    self.new_best_streak = true;
                }
            }
            _ => self.streak = 0,
        }
    }

    /// Bank the finished hand (hub calls this once per settled hand).
    /// Returns the payout for the current bet; clears the settlement.
    pub fn bank(&mut self) -> i64 {
        match self.settlement {
            Some(s) => {
                let p = s.payout(self.bet);
                self.settlement = None;
                self.bet = 0;
                self.state = State::Betting;
                p
            }
            None => 0,
        }
    }

    /// Ready for a fresh hand? (Settled hands auto-reset in `bank`.)
    pub fn can_bet(&self) -> bool {
        self.state == State::Betting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dealt(seed: u32, bet: i64) -> Blackjack {
        let mut g = Blackjack::default();
        g.new_game(seed);
        g.bet = bet;
        g.deal();
        g
    }

    #[test]
    fn hand_values_and_aces() {
        let k = (13, 0);
        let n9 = (9, 1);
        let a = (14, 2);
        assert_eq!(hand_value(&[k, n9]), (19, false));
        assert_eq!(hand_value(&[a, k]), (21, true)); // A+K = soft 21 (ace as 11)
        assert_eq!(hand_value(&[a, a]), (12, true));
        assert_eq!(hand_value(&[a, a, n9]), (21, true)); // 11+1+9, soft
        assert_eq!(hand_value(&[a, (2, 0), (3, 1)]), (16, true));
        assert!(is_bust(&[k, k, (9, 0)])); // 29
        assert!(!is_bust(&[a, (9, 0), (9, 1)])); // 19 soft->hard
        assert!(is_blackjack(&[a, k]));
        assert!(!is_blackjack(&[a, (9, 0), (9, 1)]));
    }

    #[test]
    fn card_labels() {
        assert_eq!(card_label((14, 0)), "A\u{2660}");
        assert_eq!(card_label((10, 1)), "10\u{2665}");
        assert_eq!(card_label((13, 3)), "K\u{2663}");
        assert_eq!(card_label((7, 2)), "7\u{2666}");
    }

    #[test]
    fn deck_is_52_unique_cards() {
        let mut g = Blackjack::default();
        g.new_game(7);
        assert_eq!(g.deck.len(), 52);
        let mut sorted = g.deck.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 52);
    }

    #[test]
    fn shuffle_is_seeded_and_deterministic() {
        let mut a = Blackjack::default();
        let mut b = Blackjack::default();
        let mut c = Blackjack::default();
        a.new_game(42);
        b.new_game(42);
        c.new_game(43);
        assert_eq!(a.deck, b.deck);
        assert_ne!(a.deck, c.deck);
    }

    #[test]
    fn deal_posts_two_each_and_keeps_hand_live() {
        let g = dealt(11, 10);
        if g.state == State::Player {
            assert_eq!(g.player.len(), 2);
            assert_eq!(g.dealer.len(), 2);
            assert!(g.settlement.is_none());
        }
    }

    #[test]
    fn player_blackjack_pays_two_and_a_half() {
        // Force a blackjack hand by planting cards, then dealing around it.
        let mut g = Blackjack::default();
        g.new_game(5);
        g.player = vec![(14, 0), (13, 1)];
        g.dealer = vec![(10, 2), (9, 3)];
        g.pos = 4;
        g.bet = 10;
        g.state = State::Player;
        // Simulate the deal-time check directly.
        assert!(is_blackjack(&g.player));
        let s = Settlement::Blackjack;
        assert_eq!(s.payout(10), 25);
        assert_eq!(s.payout(4), 10);
    }

    #[test]
    fn bust_settles_as_loss() {
        let mut g = Blackjack::default();
        g.new_game(9);
        g.player = vec![(13, 0), (13, 1)]; // 20
        g.dealer = vec![(2, 2), (3, 3)];
        g.pos = 4;
        g.bet = 10;
        g.state = State::Player;
        // One more card must bust (deck has only 2..14 ranks left).
        let s = g.hit();
        assert_eq!(s, Some(Settlement::Loss));
        assert_eq!(g.state, State::Settled);
        assert_eq!(g.streak, 0);
    }

    #[test]
    fn stand_draws_dealer_to_seventeen() {
        for seed in 0..12u32 {
            let g = dealt(seed, 5);
            if g.state == State::Settled {
                continue; // natural blackjack settled instantly
            }
            let mut g2 = g;
            g2.stand();
            let (d, _) = hand_value(&g2.dealer);
            assert!(d >= 17 || d > 21, "dealer must stand on 17+");
        }
    }

    #[test]
    fn win_and_push_payouts() {
        assert_eq!(Settlement::Win.payout(25), 50);
        assert_eq!(Settlement::Push.payout(25), 25);
        assert_eq!(Settlement::Loss.payout(25), 0);
    }

    #[test]
    fn double_draws_one_and_doubles_bet() {
        let mut g = Blackjack::default();
        g.new_game(21);
        g.player = vec![(5, 0), (6, 1)]; // 11
        g.dealer = vec![(9, 2), (10, 3)];
        g.pos = 4;
        g.bet = 10;
        g.state = State::Player;
        let before = g.player.len();
        g.double();
        assert_eq!(g.player.len(), before + 1);
        assert_eq!(g.bet, 20);
        assert_eq!(g.state, State::Settled);
    }

    #[test]
    fn double_rejected_after_first_card() {
        let mut g = Blackjack::default();
        g.new_game(22);
        g.player = vec![(5, 0), (6, 1), (2, 2)];
        g.dealer = vec![(9, 3), (10, 0)];
        g.pos = 5;
        g.state = State::Player;
        assert!(g.double().is_none());
    }

    #[test]
    fn streaks_track_and_reset() {
        let mut g = Blackjack::default();
        g.new_game(31);
        g.settle(Settlement::Win);
        g.settle(Settlement::Blackjack);
        g.settle(Settlement::Win);
        assert_eq!(g.streak, 3);
        assert_eq!(g.best_streak, 3);
        assert!(g.new_best_streak);
        g.settle(Settlement::Loss);
        assert_eq!(g.streak, 0);
        assert_eq!(g.best_streak, 3); // best survives
    }

    #[test]
    fn best_streak_bonus_latches_once() {
        let mut g = Blackjack::default();
        g.new_game(32);
        g.settle(Settlement::Win);
        assert!(g.new_best_streak);
        g.new_best_streak = false; // hub pays + clears
        g.settle(Settlement::Loss);
        g.settle(Settlement::Win); // streak 1, not a new best
        assert!(!g.new_best_streak);
    }

    #[test]
    fn bank_pays_once_and_resets_to_betting() {
        let mut g = Blackjack::default();
        g.new_game(33);
        g.bet = 10;
        g.settle(Settlement::Win);
        assert_eq!(g.bank(), 20);
        assert_eq!(g.bank(), 0); // second bank is a no-op
        assert_eq!(g.state, State::Betting);
        assert!(g.can_bet());
    }

    #[test]
    fn reshuffle_keeps_52_unique_and_is_seeded() {
        let mut g = Blackjack::default();
        g.new_game(51);
        g.pos = 50; // pretend the shoe is nearly gone
        g.reshuffle();
        assert_eq!(g.pos, 0);
        assert_eq!(g.deck.len(), 52);
        let mut sorted = g.deck.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 52);
        // Deterministic: same seed stream, same order.
        let mut h = Blackjack::default();
        h.new_game(51);
        h.reshuffle();
        assert_eq!(g.deck, h.deck);
    }

    #[test]
    fn deal_clears_previous_hand() {
        let mut g = Blackjack::default();
        g.new_game(52);
        g.bet = 5;
        g.deal();
        let n = g.player.len();
        g.bet = 5;
        g.deal();
        assert_eq!(g.player.len(), n); // still 2 (or settled), not 4
        assert!(g.player.len() <= 3);
    }

    #[test]
    fn shoe_reshuffles_automatically_when_low() {
        let mut g = Blackjack::default();
        g.new_game(53);
        g.pos = g.deck.len() - 2; // nearly empty
        g.bet = 5;
        g.deal(); // must reshuffle instead of panicking
        assert!(g.pos < 12);
        assert_eq!(g.player.len() + g.dealer.len(), 4); // two cards each
        assert!(!g.player.is_empty());
    }

    #[test]
    fn stats_accumulate_across_hands() {
        let mut g = Blackjack::default();
        g.new_game(34);
        for i in 0..5 {
            g.bet = 5;
            g.settle(if i % 2 == 0 {
                Settlement::Win
            } else {
                Settlement::Push
            });
            g.bank();
        }
        assert_eq!(g.games, 5);
        assert_eq!(g.wins, 3);
    }

    #[test]
    fn twenty_one_auto_stands() {
        let mut g = Blackjack::default();
        g.new_game(35);
        g.player = vec![(10, 0), (9, 1)]; // 19
        g.dealer = vec![(2, 2), (3, 3)]; // 5
        // Stack the shoe so the draws are known: player hits to 21,
        // dealer then stands on 20.
        g.deck = vec![(2, 3), (4, 1), (5, 0), (6, 1), (7, 2)];
        g.pos = 0;
        g.bet = 5;
        g.state = State::Player;
        let s = g.hit(); // 19 + 2 = 21 -> auto-stand
        assert_eq!(hand_value(&g.player).0, 21);
        assert!(s.is_some()); // the hand settled after the auto-stand
        assert_eq!(g.state, State::Settled);
        assert_eq!(g.streak, 1); // a win for the books
    }
}
