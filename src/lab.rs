// v16: Banana Laboratory — mix reagents harvested from the other systems into
// hybrid bananas, each granting a permanent passive perk. Pure logic: the
// reagent inventory is mutable state the wiring layer tops up from lifetime
// counters; mixing is a deterministic pairing table so it is fully testable
// with no file I/O.
use serde::{Deserialize, Serialize};

// ===================== Reagents =====================

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Reagent {
    Sap,    // from the garden
    Slime,  // from the fishing pond
    Dew,    // from the caves
    Dust,   // from the casino
    Butter, // from the butter churn
    Essence,// from pure calculation
}

impl Reagent {
    pub const ALL: [Reagent; 6] = [
        Reagent::Sap, Reagent::Slime, Reagent::Dew,
        Reagent::Dust, Reagent::Butter, Reagent::Essence,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Reagent::Sap => "Garden Sap",
            Reagent::Slime => "Fish Slime",
            Reagent::Dew => "Cave Dew",
            Reagent::Dust => "Casino Dust",
            Reagent::Butter => "Churn Butter",
            Reagent::Essence => "Peel Essence",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Reagent::Sap => "\u{1f331}",
            Reagent::Slime => "\u{1f41f}",
            Reagent::Dew => "\u{1f4a7}",
            Reagent::Dust => "\u{2728}",
            Reagent::Butter => "\u{1f9c8}",
            Reagent::Essence => "\u{1f31f}",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Reagent::Sap => 0, Reagent::Slime => 1, Reagent::Dew => 2,
            Reagent::Dust => 3, Reagent::Butter => 4, Reagent::Essence => 5,
        }
    }

    pub fn from_index(i: usize) -> Reagent {
        Self::ALL[i.min(5)]
    }
}

// ===================== Perks =====================

/// A permanent passive bonus granted by a discovered hybrid. Percentages the
/// wiring layer applies at the relevant banking moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Perk {
    /// +% coins from cave cash-outs.
    CaveLoot(u32),
    /// +% casino spin/dice winnings.
    CasinoWin(u32),
    /// +% Tycoon passive income.
    TycoonIncome(u32),
    /// +% fishing coin rewards.
    FishValue(u32),
    /// +% coins from calculations.
    CalcCoins(u32),
    /// % discount at the coin shop.
    ShopDiscount(u32),
}

impl Perk {
    pub fn percent(self) -> u32 {
        match self {
            Perk::CaveLoot(n) | Perk::CasinoWin(n) | Perk::TycoonIncome(n)
            | Perk::FishValue(n) | Perk::CalcCoins(n) | Perk::ShopDiscount(n) => n,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Perk::CaveLoot(_) => "cave loot",
            Perk::CasinoWin(_) => "casino winnings",
            Perk::TycoonIncome(_) => "tycoon income",
            Perk::FishValue(_) => "fish value",
            Perk::CalcCoins(_) => "calc coins",
            Perk::ShopDiscount(_) => "shop discount",
        }
    }
}

// ===================== Hybrids =====================

#[derive(Clone, Copy, Debug)]
pub struct Hybrid {
    pub a: Reagent,
    pub b: Reagent,
    pub name: &'static str,
    pub emoji: &'static str,
    pub flavor: &'static str,
    pub perk: Perk,
}

/// All 15 pairings of the 6 reagents, in a stable order. `pair(i, j)` returns
/// the hybrid for reagent indices i<j.
pub const HYBRIDS: [Hybrid; 15] = [
    Hybrid { a: Reagent::Sap, b: Reagent::Slime, name: "Squish Banana", emoji: "\u{1f34c}", flavor: "Grows in ponds. Tastes like a salad that gave up.", perk: Perk::FishValue(5) },
    Hybrid { a: Reagent::Sap, b: Reagent::Dew, name: "Damp Banana", emoji: "\u{1f343}", flavor: "Always a little humid. Caves love it.", perk: Perk::CaveLoot(5) },
    Hybrid { a: Reagent::Sap, b: Reagent::Dust, name: "Glitter Banana", emoji: "\u{1f34b}", flavor: "Sparkles when you spin it. Probably fine.", perk: Perk::CasinoWin(5) },
    Hybrid { a: Reagent::Sap, b: Reagent::Butter, name: "Soggy Toast Banana", emoji: "\u{1f35e}", flavor: "Breakfast in a panic.", perk: Perk::TycoonIncome(5) },
    Hybrid { a: Reagent::Sap, b: Reagent::Essence, name: "Puree Banana", emoji: "\u{1f346}", flavor: "So calculated it became soup.", perk: Perk::CalcCoins(5) },
    Hybrid { a: Reagent::Slime, b: Reagent::Dew, name: "Murky Banana", emoji: "\u{1f9df}", flavor: "Do not ask where it's been.", perk: Perk::CaveLoot(8) },
    Hybrid { a: Reagent::Slime, b: Reagent::Dust, name: "Glimmer Banana", emoji: "\u{1f387}", flavor: "Sticks to your luck.", perk: Perk::CasinoWin(8) },
    Hybrid { a: Reagent::Slime, b: Reagent::Butter, name: "Slippery Banana", emoji: "\u{1f9c8}", flavor: "The monkeys slide right past the vault.", perk: Perk::TycoonIncome(8) },
    Hybrid { a: Reagent::Slime, b: Reagent::Essence, name: "Clarity Banana", emoji: "\u{1f4a0}", flavor: "You see the decimals within.", perk: Perk::CalcCoins(8) },
    Hybrid { a: Reagent::Dew, b: Reagent::Dust, name: "Static Banana", emoji: "\u{1f329}", flavor: "Crackles with cave static.", perk: Perk::CasinoWin(10) },
    Hybrid { a: Reagent::Dew, b: Reagent::Butter, name: "Rancid Banana", emoji: "\u{1f922}", flavor: "The shopkeeper respects its honesty.", perk: Perk::ShopDiscount(10) },
    Hybrid { a: Reagent::Dew, b: Reagent::Essence, name: "Distilled Banana", emoji: "\u{2697}", flavor: "99% peel essence, 1% regret.", perk: Perk::CaveLoot(12) },
    Hybrid { a: Reagent::Dust, b: Reagent::Butter, name: "Jackpot Butter", emoji: "\u{1f9c8}", flavor: "Churned on a winning streak.", perk: Perk::TycoonIncome(12) },
    Hybrid { a: Reagent::Dust, b: Reagent::Essence, name: "Quantum Banana", emoji: "\u{269b}", flavor: "Both ripe and unripe until observed.", perk: Perk::CalcCoins(12) },
    Hybrid { a: Reagent::Butter, b: Reagent::Essence, name: "Philosopher Banana", emoji: "\u{1f9e0}", flavor: "It ponders the meaning of the churn.", perk: Perk::ShopDiscount(15) },
];

/// Look up the hybrid for a reagent pair (order-insensitive). None if same
/// reagent or out of range.
pub fn pair(a: Reagent, b: Reagent) -> Option<&'static Hybrid> {
    if a == b {
        return None;
    }
    let (lo, hi) = if a.index() < b.index() { (a.index(), b.index()) } else { (b.index(), a.index()) };
    HYBRIDS.iter().find(|h| h.a.index() == lo && h.b.index() == hi)
}

// ===================== Lab state =====================

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lab {
    /// Reagent inventory, indexed by Reagent::index().
    pub reagents: [u32; 6],
    /// Discovered hybrids, as indices into HYBRIDS.
    pub discovered: Vec<usize>,
    /// Total mixes attempted (for stats / flavor).
    pub mixes: u32,
}

impl Lab {
    /// Add reagents of a kind (capped so a long idle can't overflow u32).
    pub fn add(&mut self, r: Reagent, n: u32) {
        let i = r.index();
        self.reagents[i] = self.reagents[i].saturating_add(n).min(999);
    }

    /// Can we mix this pair right now? (Have both reagents, pair is valid,
    /// and not already discovered.)
    pub fn can_mix(&self, a: Reagent, b: Reagent) -> bool {
        if pair(a, b).is_none() {
            return false;
        }
        if self.reagents[a.index()] == 0 || self.reagents[b.index()] == 0 {
            return false;
        }
        !self.is_discovered(a, b)
    }

    pub fn is_discovered(&self, a: Reagent, b: Reagent) -> bool {
        let h = match pair(a, b) {
            Some(h) => h,
            None => return false,
        };
        let want = HYBRIDS.iter().position(|x| std::ptr::eq(x, h)).unwrap_or(usize::MAX);
        self.discovered.contains(&want)
    }

    /// Mix a pair. Returns the discovered hybrid index on success, or None if
    /// the mix is impossible (missing reagents / already discovered / invalid).
    /// Consumes one of each reagent only on success.
    pub fn mix(&mut self, a: Reagent, b: Reagent) -> Option<usize> {
        if !self.can_mix(a, b) {
            return None;
        }
        self.reagents[a.index()] -= 1;
        self.reagents[b.index()] -= 1;
        self.mixes += 1;
        let h = pair(a, b).unwrap();
        let idx = HYBRIDS.iter().position(|x| std::ptr::eq(x, h)).unwrap();
        self.discovered.push(idx);
        Some(idx)
    }

    pub fn discovered_count(&self) -> usize {
        self.discovered.len()
    }

    /// Sum every discovered perk of a given kind (percent).
    pub fn perk_total(&self, kind: fn(Perk) -> bool) -> u32 {
        self.discovered
            .iter()
            .filter_map(|&i| HYBRIDS.get(i).map(|h| h.perk))
            .filter(|p| kind(*p))
            .map(|p| p.percent())
            .sum()
    }

    /// Convenience: total cave-loot percent from discovered hybrids.
    pub fn cave_loot_bonus(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::CaveLoot(_)))
    }
    pub fn casino_bonus(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::CasinoWin(_)))
    }
    pub fn tycoon_bonus(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::TycoonIncome(_)))
    }
    pub fn fish_bonus(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::FishValue(_)))
    }
    pub fn calc_bonus(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::CalcCoins(_)))
    }
    pub fn shop_discount(&self) -> u32 {
        self.perk_total(|p| matches!(p, Perk::ShopDiscount(_)))
    }
}

// ===================== Tests =====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_table_complete() {
        assert_eq!(HYBRIDS.len(), 15);
        // Every unordered pair of distinct reagents appears exactly once.
        for i in 0..6 {
            for j in i + 1..6 {
                let a = Reagent::from_index(i);
                let b = Reagent::from_index(j);
                assert!(pair(a, b).is_some(), "missing pair {} {}", a.name(), b.name());
            }
        }
    }

    #[test]
    fn pair_is_order_insensitive() {
        let h1 = pair(Reagent::Sap, Reagent::Slime);
        let h2 = pair(Reagent::Slime, Reagent::Sap);
        assert!(h1.is_some());
        assert_eq!(h1.unwrap().name, h2.unwrap().name);
    }

    #[test]
    fn same_reagent_no_pair() {
        assert!(pair(Reagent::Sap, Reagent::Sap).is_none());
    }

    #[test]
    fn add_caps_at_999() {
        let mut lab = Lab::default();
        lab.add(Reagent::Sap, 2000);
        assert_eq!(lab.reagents[0], 999);
        lab.add(Reagent::Sap, 500);
        assert_eq!(lab.reagents[0], 999);
    }

    #[test]
    fn mix_requires_reagents() {
        let mut lab = Lab::default();
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_none());
        lab.add(Reagent::Sap, 1);
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_none()); // still missing slime
        lab.add(Reagent::Slime, 1);
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_some());
    }

    #[test]
    fn mix_consumes_and_discovers() {
        let mut lab = Lab::default();
        lab.add(Reagent::Sap, 2);
        lab.add(Reagent::Slime, 1);
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_some());
        assert_eq!(lab.reagents[0], 1);
        assert_eq!(lab.reagents[1], 0);
        assert_eq!(lab.discovered_count(), 1);
        assert_eq!(lab.mixes, 1);
    }

    #[test]
    fn cannot_rediscover() {
        let mut lab = Lab::default();
        lab.add(Reagent::Sap, 5);
        lab.add(Reagent::Slime, 5);
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_some());
        // Already discovered: can't mix again even with reagents left.
        assert!(!lab.can_mix(Reagent::Sap, Reagent::Slime));
        assert!(lab.mix(Reagent::Sap, Reagent::Slime).is_none());
        assert_eq!(lab.discovered_count(), 1);
    }

    #[test]
    fn perks_sum_across_hybrids() {
        let mut lab = Lab::default();
        // Discover three cave-loot hybrids: Damp (5) + Murky (8) + Distilled (12).
        // All three mixes consume Dew, so stock 3 of it.
        lab.add(Reagent::Sap, 1);
        lab.add(Reagent::Slime, 1);
        lab.add(Reagent::Dew, 3);
        lab.add(Reagent::Essence, 1);
        lab.mix(Reagent::Sap, Reagent::Dew); // Damp +5
        lab.mix(Reagent::Slime, Reagent::Dew); // Murky +8
        lab.mix(Reagent::Dew, Reagent::Essence); // Distilled +12
        assert_eq!(lab.cave_loot_bonus(), 25);
        // Casino should be 0 (no casino hybrids discovered).
        assert_eq!(lab.casino_bonus(), 0);
    }

    #[test]
    fn discover_all_fifteen() {
        let mut lab = Lab::default();
        for r in Reagent::ALL {
            lab.add(r, 20);
        }
        for i in 0..6 {
            for j in i + 1..6 {
                let a = Reagent::from_index(i);
                let b = Reagent::from_index(j);
                assert!(lab.mix(a, b).is_some());
            }
        }
        assert_eq!(lab.discovered_count(), 15);
        // A few perk totals should be non-zero now.
        assert!(lab.shop_discount() > 0);
        assert!(lab.tycoon_bonus() > 0);
    }
}
