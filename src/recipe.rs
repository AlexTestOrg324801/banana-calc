// v12: Banana Recipe Book — cook the garden, the fishing pond, and the
// butter churn into nonsense cuisine. Discoveries pay coins + XP and can
// unlock wearable titles.
//
// Pure logic lives here; pixels/sound wiring lives in v12fx + v10hub.
// Pantry stock arrives via hooks in v8fx (harvest/catch/claim events).
use serde::{Deserialize, Serialize};

/// A pantry ingredient. Keys are stable strings so saves survive reorders.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ingredient {
    Banana,  // garden harvest
    Butter,  // butter churn claim
    Kelp,    // fishing: kelp banana
    Golden,  // fishing: golden banana
    Pearl,   // fishing: pearl of potassium
    Sneaker, // fishing: old sneaker
    Duck,    // fishing: rubber duck
}

impl Ingredient {
    pub fn emoji(self) -> &'static str {
        match self {
            Ingredient::Banana => "\u{1f34c}",
            Ingredient::Butter => "\u{1f9c8}",
            Ingredient::Kelp => "\u{1f33f}",
            Ingredient::Golden => "\u{2b50}",
            Ingredient::Pearl => "\u{1f9ea}",
            Ingredient::Sneaker => "\u{1f45f}",
            Ingredient::Duck => "\u{1f986}",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Ingredient::Banana => "banana",
            Ingredient::Butter => "butter",
            Ingredient::Kelp => "kelp",
            Ingredient::Golden => "golden banana",
            Ingredient::Pearl => "pearl",
            Ingredient::Sneaker => "sneaker",
            Ingredient::Duck => "duck",
        }
    }
}

/// Pantry stock counts.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Pantry {
    pub counts: [u32; 7],
}

impl Pantry {
    fn idx(i: Ingredient) -> usize {
        i as usize
    }
    pub fn get(&self, i: Ingredient) -> u32 {
        self.counts[Self::idx(i)]
    }
    pub fn add(&mut self, i: Ingredient, n: u32) {
        self.counts[Self::idx(i)] = self.counts[Self::idx(i)].saturating_add(n);
    }
    pub fn take(&mut self, i: Ingredient, n: u32) -> bool {
        if self.get(i) < n {
            return false;
        }
        self.counts[Self::idx(i)] -= n;
        true
    }
}

/// A recipe: name, emoji, ingredient needs, and the reward payload.
pub struct RecipeDef {
    pub name: &'static str,
    pub emoji: &'static str,
    pub needs: &'static [(Ingredient, u32)],
    pub coins: i64,
    pub xp: u64,
    /// Title granted on FIRST discovery only (worn via the shop).
    pub title: Option<&'static str>,
}

/// The cookbook. Six dishes, from humble to absurd.
pub const RECIPES: [RecipeDef; 6] = [
    RecipeDef {
        name: "Banana Bread",
        emoji: "\u{1f35e}",
        needs: &[
            (Ingredient::Banana, 4),
            (Ingredient::Butter, 1),
        ],
        coins: 60,
        xp: 20,
        title: None,
    },
    RecipeDef {
        name: "Hot Peely Cocoa",
        emoji: "\u{2615}",
        needs: &[
            (Ingredient::Banana, 2),
            (Ingredient::Butter, 2),
        ],
        coins: 70,
        xp: 22,
        title: None,
    },
    RecipeDef {
        name: "Peel Pizza",
        emoji: "\u{1f355}",
        needs: &[
            (Ingredient::Banana, 3),
            (Ingredient::Butter, 1),
            (Ingredient::Sneaker, 1),
        ],
        coins: 75,
        xp: 25,
        title: None,
    },
    RecipeDef {
        name: "Monkey Sushi",
        emoji: "\u{1f363}",
        needs: &[
            (Ingredient::Banana, 2),
            (Ingredient::Kelp, 2),
            (Ingredient::Pearl, 1),
        ],
        coins: 90,
        xp: 30,
        title: None,
    },
    RecipeDef {
        name: "Kraken Gumbo",
        emoji: "\u{1f991}",
        needs: &[
            (Ingredient::Banana, 2),
            (Ingredient::Kelp, 2),
            (Ingredient::Duck, 1),
        ],
        coins: 120,
        xp: 40,
        title: Some("Gumbo Peely"),
    },
    RecipeDef {
        name: "Golden Banana Split",
        emoji: "\u{1f368}",
        needs: &[
            (Ingredient::Banana, 3),
            (Ingredient::Golden, 1),
            (Ingredient::Butter, 1),
        ],
        coins: 150,
        xp: 50,
        title: Some("Sous Peely"),
    },
];

/// What a successful cook produced.
pub struct CookResult {
    pub coins: i64,
    pub xp: u64,
    /// Set when this was the FIRST time this recipe was cooked.
    pub new_title: Option<&'static str>,
}

/// Persisted cookbook state.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RecipeBook {
    pub pantry: Pantry,
    /// Times each recipe has been cooked (index-aligned with RECIPES).
    pub cooked: [u32; RECIPES.len()],
    /// Which recipes have been discovered at least once.
    pub discovered: [bool; RECIPES.len()],
    /// Coins the kitchen has earned.
    pub kitchen_lifetime: i64,
}

impl Default for RecipeBook {
    fn default() -> Self {
        Self {
            pantry: Pantry::default(),
            cooked: [0; RECIPES.len()],
            discovered: [false; RECIPES.len()],
            kitchen_lifetime: 0,
        }
    }
}

impl RecipeBook {
    pub fn new() -> Self {
        Self::default()
    }

    /// Can recipe `i` be cooked from the current pantry?
    pub fn can_cook(&self, i: usize) -> bool {
        if i >= RECIPES.len() {
            return false;
        }
        RECIPES[i]
            .needs
            .iter()
            .all(|(ing, n)| self.pantry.get(*ing) >= *n)
    }

    /// Number of distinct ingredients missing for recipe `i` (0 = ready).
    pub fn missing_kinds(&self, i: usize) -> u32 {
        if i >= RECIPES.len() {
            return 0;
        }
        RECIPES[i]
            .needs
            .iter()
            .filter(|(ing, n)| self.pantry.get(*ing) < *n)
            .count() as u32
    }

    /// Cook recipe `i`: consumes ingredients, pays out. None if not possible.
    /// The caller is responsible for moving `coins` into the wallet and
    /// `xp` into evolution; this keeps the module testable in isolation.
    pub fn cook(&mut self, i: usize) -> Option<CookResult> {
        if !self.can_cook(i) {
            return None;
        }
        let def = &RECIPES[i];
        for (ing, n) in def.needs {
            // can_cook already guaranteed these succeed.
            let _ = self.pantry.take(*ing, *n);
        }
        let first = !self.discovered[i];
        self.discovered[i] = true;
        self.cooked[i] += 1;
        self.kitchen_lifetime += def.coins;
        Some(CookResult {
            coins: def.coins,
            xp: def.xp,
            new_title: if first { def.title } else { None },
        })
    }

    /// How many recipes have been discovered.
    pub fn discovered_count(&self) -> usize {
        self.discovered.iter().filter(|d| **d).count()
    }
}

/// Map a fishing catch index to a pantry ingredient, if any.
/// Index-aligned with fishing::CATCHES.
pub fn catch_to_ingredient(catch_idx: usize) -> Option<(Ingredient, u32)> {
    match catch_idx {
        2 => Some((Ingredient::Sneaker, 1)),  // old sneaker
        3 => Some((Ingredient::Duck, 1)),     // rubber duck
        7 => Some((Ingredient::Kelp, 1)),     // kelp banana
        8 => Some((Ingredient::Golden, 1)),   // golden banana
        9 => Some((Ingredient::Pearl, 1)),    // pearl of potassium
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pantry_add_get_take() {
        let mut p = Pantry::default();
        p.add(Ingredient::Banana, 4);
        assert_eq!(p.get(Ingredient::Banana), 4);
        assert!(p.take(Ingredient::Banana, 4));
        assert_eq!(p.get(Ingredient::Banana), 0);
        assert!(!p.take(Ingredient::Banana, 1));
    }

    #[test]
    fn pantry_saturates() {
        let mut p = Pantry::default();
        p.add(Ingredient::Duck, u32::MAX);
        p.add(Ingredient::Duck, 1);
        assert_eq!(p.get(Ingredient::Duck), u32::MAX);
    }

    #[test]
    fn can_cook_requires_all_ingredients() {
        let mut b = RecipeBook::new();
        assert!(!b.can_cook(0)); // banana bread needs 4 bananas + butter
        b.pantry.add(Ingredient::Banana, 4);
        assert!(!b.can_cook(0)); // still missing butter
        b.pantry.add(Ingredient::Butter, 1);
        assert!(b.can_cook(0));
        assert_eq!(b.missing_kinds(0), 0);
    }

    #[test]
    fn cook_consumes_and_pays() {
        let mut b = RecipeBook::new();
        b.pantry.add(Ingredient::Banana, 4);
        b.pantry.add(Ingredient::Butter, 1);
        let r = b.cook(0).expect("bread");
        assert_eq!(r.coins, 60);
        assert_eq!(r.xp, 20);
        assert_eq!(r.new_title, None);
        assert_eq!(b.pantry.get(Ingredient::Banana), 0);
        assert_eq!(b.pantry.get(Ingredient::Butter), 0);
        assert_eq!(b.cooked[0], 1);
        assert!(b.discovered[0]);
        assert_eq!(b.kitchen_lifetime, 60);
    }

    #[test]
    fn cook_refuses_without_ingredients() {
        let mut b = RecipeBook::new();
        b.pantry.add(Ingredient::Banana, 3);
        assert!(b.cook(0).is_none());
        assert_eq!(b.cooked[0], 0);
        assert!(!b.discovered[0]);
    }

    #[test]
    fn cook_bad_index_is_none() {
        let mut b = RecipeBook::new();
        assert!(b.cook(99).is_none());
        assert!(!b.can_cook(99));
        assert_eq!(b.missing_kinds(99), 0);
    }

    #[test]
    fn first_discovery_grants_title_once() {
        let mut b = RecipeBook::new();
        b.pantry.add(Ingredient::Banana, 6);
        b.pantry.add(Ingredient::Butter, 2);
        b.pantry.add(Ingredient::Golden, 2); // two cooks, one golden each
        let r1 = b.cook(5).expect("split");
        assert_eq!(r1.new_title, Some("Sous Peely"));
        let r2 = b.cook(5).expect("split again");
        assert_eq!(r2.new_title, None); // already discovered
    }

    #[test]
    fn gumbo_title_and_counts() {
        let mut b = RecipeBook::new();
        b.pantry.add(Ingredient::Banana, 2);
        b.pantry.add(Ingredient::Kelp, 2);
        b.pantry.add(Ingredient::Duck, 1);
        let r = b.cook(4).expect("gumbo");
        assert_eq!(r.new_title, Some("Gumbo Peely"));
        assert_eq!(b.discovered_count(), 1);
    }

    #[test]
    fn missing_kinds_counts_distinct() {
        let mut b = RecipeBook::new();
        b.pantry.add(Ingredient::Banana, 3); // peel pizza: banana ok, butter+sneaker missing
        assert_eq!(b.missing_kinds(2), 2);
    }

    #[test]
    fn catch_mapping_is_stable() {
        assert_eq!(
            catch_to_ingredient(7),
            Some((Ingredient::Kelp, 1))
        );
        assert_eq!(
            catch_to_ingredient(8),
            Some((Ingredient::Golden, 1))
        );
        assert_eq!(
            catch_to_ingredient(9),
            Some((Ingredient::Pearl, 1))
        );
        assert_eq!(
            catch_to_ingredient(3),
            Some((Ingredient::Duck, 1))
        );
        assert_eq!(
            catch_to_ingredient(2),
            Some((Ingredient::Sneaker, 1))
        );
        assert_eq!(catch_to_ingredient(0), None); // soggy peel -> nothing
        assert_eq!(catch_to_ingredient(10), None); // kraken -> nothing
    }

    #[test]
    fn every_recipe_is_cookable_with_stock() {
        // Sanity: each recipe's needs can be satisfied from a full pantry.
        let mut b = RecipeBook::new();
        for i in 0..RECIPES.len() {
            for (ing, n) in RECIPES[i].needs {
                b.pantry.add(*ing, *n);
            }
            assert!(b.can_cook(i), "recipe {} should be cookable", i);
        }
        assert_eq!(b.discovered_count(), 0);
    }

    #[test]
    fn default_is_fresh() {
        let b = RecipeBook::new();
        assert_eq!(b.discovered_count(), 0);
        assert_eq!(b.kitchen_lifetime, 0);
    }
}
