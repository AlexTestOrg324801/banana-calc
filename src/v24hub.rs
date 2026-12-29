// v24: Peely's Playground hub tabs — Peel-jack (blackjack), the Table
// Gallery (pinball skins + weather unlocks), and Peely's Den (the pet, grown
// up with stages and tricks). Pure UI wiring: the game logic lives in
// blackjack.rs / skins.rs / pet.rs; the wallet, toasts and saves happen here.
// No file I/O (app.rs saves).
use crate::app::BananaCalc;
use eframe::egui::{self, Color32, RichText};

/// Index of the Peel-jack tab inside the v10 hub.
pub const PEELJACK_TAB: usize = 34;
/// Index of the Table Gallery tab inside the v10 hub.
pub const GALLERY_TAB: usize = 35;
/// Index of Peely's Den tab inside the v10 hub.
pub const DEN_TAB: usize = 36;

const BANANA: Color32 = Color32::from_rgb(255, 214, 10);
const CREAM: Color32 = Color32::from_rgb(255, 248, 220);
const DIM: Color32 = Color32::from_rgb(170, 165, 150);
const GOOD: Color32 = Color32::from_rgb(120, 220, 120);
const BAD: Color32 = Color32::from_rgb(255, 120, 90);
const PANEL: Color32 = Color32::from_rgb(60, 48, 22);
const CARD_EDGE: Color32 = Color32::from_rgb(150, 130, 90);
const RED_SUIT: Color32 = Color32::from_rgb(205, 45, 45);
const BLACK_SUIT: Color32 = Color32::from_rgb(35, 35, 45);

fn now_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

fn now() -> std::time::Instant {
    std::time::Instant::now()
}

fn rank_str(r: u8) -> String {
    match r {
        14 => "A".to_string(),
        11 => "J".to_string(),
        12 => "Q".to_string(),
        13 => "K".to_string(),
        n => n.to_string(),
    }
}

fn suit_str(s: u8) -> String {
    crate::blackjack::SUITS[(s as usize) % 4].to_string()
}

fn weather_label(k: crate::skins::WeatherKind) -> &'static str {
    match k {
        crate::skins::WeatherKind::Sunny => "sunny days",
        crate::skins::WeatherKind::Snowy => "snowy days",
        crate::skins::WeatherKind::Rainy => "rainy days",
    }
}

/// A small banana-yellow button used across the v24 tabs.
fn chip_button(ui: &mut egui::Ui, label: &str, fill: Color32, text: Color32) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).strong().color(text))
            .fill(fill)
            .corner_radius(8.0),
    )
    .clicked()
}

// ---------------------------------------------------------------------------
// Tab 34: Peel-jack (blackjack)
// ---------------------------------------------------------------------------

/// Settle the current hand: bank the payout, pay the streak bonus, feed Peely.
fn settle_now(c: &mut BananaCalc) {
    let pay = c.blackjack.bank();
    if pay > 0 {
        c.wallet.earn(pay);
    }
    let label = c
        .blackjack
        .last
        .map(|s| s.label())
        .unwrap_or("Hand over.");
    c.coin_msg = Some(if pay > 0 {
        format!("+{} coins — {}", pay, label)
    } else {
        label.to_string()
    });
    if c.blackjack.new_best_streak {
        c.blackjack.new_best_streak = false;
        c.wallet.earn(crate::economy::PEELJACK_STREAK_COINS);
        c.achievements.toasts.push(crate::achv::Toast {
            title: "Peel-jack streak!",
            desc: "A new best win streak at the banana table. Peely is impressed.",
            icon: "\u{1f0cf}",
            start: now(),
        });
    }
    c.pet.care_boost();
    if !c.sound.muted {
        match c.blackjack.last {
            Some(crate::blackjack::Settlement::Loss) => crate::orchestra::play_note(196.0),
            Some(crate::blackjack::Settlement::Blackjack) => {
                crate::orchestra::play_melody(&[523.0, 659.0, 784.0, 1047.0], 70)
            }
            _ => crate::orchestra::play_note(659.0),
        }
    }
    c.maybe_save();
}

/// One card tile: a cream rounded rect with rank + suit, or a banana back.
fn card_tile(ui: &mut egui::Ui, card: Option<crate::blackjack::Card>, hidden: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 50.0), egui::Sense::hover());
    let p = ui.painter();
    if hidden {
        p.rect_filled(rect, 6.0, BANANA);
        p.rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, CARD_EDGE),
            egui::StrokeKind::Middle,
        );
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "\u{1f34c}",
            egui::FontId::proportional(20.0),
            Color32::BLACK,
        );
        return;
    }
    p.rect_filled(rect, 6.0, CREAM);
    p.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0, CARD_EDGE),
        egui::StrokeKind::Middle,
    );
    if let Some((r, s)) = card {
        let col = if s == 1 || s == 2 { RED_SUIT } else { BLACK_SUIT };
        let top = egui::pos2(rect.center().x, rect.min.y + 11.0);
        let mid = egui::pos2(rect.center().x, rect.center().y + 7.0);
        p.text(
            top,
            egui::Align2::CENTER_CENTER,
            rank_str(r),
            egui::FontId::proportional(13.0),
            col,
        );
        p.text(
            mid,
            egui::Align2::CENTER_CENTER,
            suit_str(s),
            egui::FontId::proportional(15.0),
            col,
        );
    }
}

/// The Peel-jack hub tab. Called from the v10 hub dispatch.
pub fn tab_peeljack(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // Snapshot everything the renderer needs (no long-lived borrow of c).
    let state = c.blackjack.state;
    let coins = c.wallet.coins;
    let cur_bet = c.blackjack.bet;
    let player = c.blackjack.player.clone();
    let dealer = c.blackjack.dealer.clone();
    let last = c.blackjack.last;
    let games = c.blackjack.games;
    let wins = c.blackjack.wins;
    let blackjacks = c.blackjack.blackjacks;
    let streak = c.blackjack.streak;
    let best = c.blackjack.best_streak;

    use crate::blackjack::State;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f0cf} Peel-jack")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("\u{1f34c} {}", coins)).size(12.0).color(DIM));
        });
    });
    ui.add_space(4.0);

    // Player hand.
    if !player.is_empty() {
        ui.label(RichText::new("You").size(11.0).color(DIM));
        ui.horizontal(|ui| {
            for card in player.iter() {
                card_tile(ui, Some(*card), false);
                ui.add_space(4.0);
            }
            let (v, _) = crate::blackjack::hand_value(&player);
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{}", v)).size(13.0).strong().color(CREAM));
        });
        ui.add_space(4.0);
    }

    // Dealer hand (hole card hidden while the player is acting).
    if !dealer.is_empty() {
        ui.label(RichText::new("Dealer").size(11.0).color(DIM));
        ui.horizontal(|ui| {
            for (i, card) in dealer.iter().enumerate() {
                let hole = state == State::Player && i == 1;
                card_tile(ui, Some(*card), hole);
                ui.add_space(4.0);
            }
            let shown: Vec<crate::blackjack::Card> = if state == State::Player {
                dealer.iter().take(1).copied().collect()
            } else {
                dealer.clone()
            };
            let (v, _) = crate::blackjack::hand_value(&shown);
            ui.add_space(6.0);
            ui.label(RichText::new(format!("{}", v)).size(13.0).strong().color(CREAM));
        });
        ui.add_space(4.0);
    }

    // Result / action row.
    let mut click_bet: Option<i64> = None;
    let mut click_hit = false;
    let mut click_stand = false;
    let mut click_double = false;
    let mut click_continue = false;

    match state {
        State::Betting => {
            if let Some(s) = last {
                ui.label(RichText::new(s.label()).size(12.0).color(DIM));
                ui.add_space(2.0);
            }
            ui.label(RichText::new("Place your bet:").size(12.0).color(CREAM));
            ui.horizontal(|ui| {
                for &bet in &[5i64, 10, 25] {
                    let afford = coins >= bet;
                    let btn = egui::Button::new(
                        RichText::new(format!("{}c", bet))
                            .size(13.0)
                            .strong()
                            .color(if afford { Color32::BLACK } else { DIM }),
                    )
                    .fill(if afford { BANANA } else { PANEL })
                    .corner_radius(8.0);
                    if ui.add_enabled(afford, btn).clicked() {
                        click_bet = Some(bet);
                    }
                    ui.add_space(6.0);
                }
            });
        }
        State::Player => {
            let can_double = player.len() == 2 && coins >= cur_bet;
            ui.horizontal(|ui| {
                if chip_button(
                    ui,
                    "Hit \u{1f0cf}",
                    PANEL,
                    CREAM,
                ) {
                    click_hit = true;
                }
                ui.add_space(6.0);
                if chip_button(ui, "Stand \u{1f9cd}", PANEL, CREAM) {
                    click_stand = true;
                }
                ui.add_space(6.0);
                let btn = egui::Button::new(
                    RichText::new(format!("Double {}c", cur_bet))
                        .size(12.0)
                        .strong()
                        .color(if can_double { Color32::BLACK } else { DIM }),
                )
                .fill(if can_double { BANANA } else { PANEL })
                .corner_radius(8.0);
                if ui.add_enabled(can_double, btn).clicked() {
                    click_double = true;
                }
            });
        }
        State::Settled => {
            if let Some(s) = c.blackjack.settlement.or(last) {
                let col = match s {
                    crate::blackjack::Settlement::Loss => BAD,
                    crate::blackjack::Settlement::Push => DIM,
                    _ => GOOD,
                };
                ui.label(RichText::new(s.label()).size(13.0).strong().color(col));
            }
            if chip_button(ui, "Bank & continue \u{1f34c}", BANANA, Color32::BLACK) {
                click_continue = true;
            }
        }
    }

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!(
            "Games {} \u{2022} Wins {} \u{2022} Blackjacks {}",
            games, wins, blackjacks
        ))
        .size(10.5)
        .color(DIM),
    )
    .on_hover_text("Hands played and won this session.");
    ui.label(
        RichText::new(format!(
            "Win streak {} \u{2022} best {} (+{}c for a new best)",
            streak,
            best,
            crate::economy::PEELJACK_STREAK_COINS
        ))
        .size(10.5)
        .color(DIM),
    );

    // ---- Act on clicks (fresh mutable borrow) ----
    if let Some(bet) = click_bet {
        if c.wallet.spend(bet) {
            c.blackjack.bet = bet;
            let settled = c.blackjack.deal();
            if !c.sound.muted {
                crate::orchestra::play_whoosh();
            }
            if settled {
                settle_now(c);
            } else {
                c.maybe_save();
            }
        }
    }
    if click_hit {
        let ended = c.blackjack.hit();
        if !c.sound.muted {
            crate::orchestra::play_note(440.0);
        }
        if ended.is_some() {
            settle_now(c);
        } else {
            c.maybe_save();
        }
    }
    if click_stand {
        c.blackjack.stand();
        settle_now(c);
    }
    if click_double {
        let extra = c.blackjack.bet;
        if c.wallet.spend(extra) {
            c.blackjack.double();
            settle_now(c);
        }
    }
    if click_continue && state == State::Settled {
        settle_now(c);
    }
    let _ = now_seed(); // keep the helper referenced for future hands
}

// ---------------------------------------------------------------------------
// Tab 35: Table Gallery (pinball skins + weather unlocks)
// ---------------------------------------------------------------------------

/// A mini pinball preview painted with one skin's palette.
fn skin_swatch(ui: &mut egui::Ui, sk: &crate::skins::SkinPalette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(84.0, 46.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 6.0, sk.bg);
    p.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.5, sk.wall),
        egui::StrokeKind::Middle,
    );
    let c = rect.center();
    for dx in [-16.0f32, 16.0] {
        p.circle_filled(c + egui::vec2(dx, -6.0), 6.0, sk.bumper);
        p.circle_filled(c + egui::vec2(dx, -6.0), 2.5, sk.bumper_core);
    }
    let flip = egui::Stroke::new(3.0, sk.flipper);
    p.line_segment(
        [rect.min + egui::vec2(22.0, 40.0), c + egui::vec2(0.0, 12.0)],
        flip,
    );
    p.line_segment(
        [rect.min + egui::vec2(62.0, 40.0), c + egui::vec2(0.0, 12.0)],
        flip,
    );
    p.circle_filled(c + egui::vec2(0.0, 4.0), 3.0, sk.ball);
}

/// The Table Gallery hub tab: buy/equip pinball table skins.
pub fn tab_gallery(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let coins = c.wallet.coins;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f5bc}\u{fe0f} Table Gallery")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("\u{1f34c} {}", coins)).size(12.0).color(DIM));
        });
    });
    ui.add_space(4.0);

    let mut click_buy: Option<usize> = None;
    let mut click_equip: Option<usize> = None;

    egui::ScrollArea::vertical()
        .max_height(330.0)
        .show(ui, |ui| {
            for (i, sk) in crate::skins::SKINS.iter().enumerate() {
                let owned = c.skin_owned.get(i).copied().unwrap_or(false);
                let equipped = c.skin_idx == i;
                ui.horizontal(|ui| {
                    skin_swatch(ui, sk);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!("{} {}", sk.icon, sk.name))
                                .size(12.5)
                                .strong()
                                .color(if equipped { BANANA } else { CREAM }),
                        );
                        let sub = if owned {
                            if equipped {
                                "Equipped".to_string()
                            } else {
                                "Owned".to_string()
                            }
                        } else if sk.price == 0 {
                            match sk.weather {
                                Some(k) => format!("Unlocks in {}", weather_label(k)),
                                None => "Free".to_string(),
                            }
                        } else {
                            format!("{}c", sk.price)
                        };
                        ui.label(RichText::new(sub).size(10.5).color(DIM));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if equipped {
                            ui.add_enabled(
                                false,
                                egui::Button::new(
                                    RichText::new("Equipped \u{2713}")
                                        .size(11.0)
                                        .strong()
                                        .color(GOOD),
                                )
                                .fill(PANEL)
                                .corner_radius(8.0),
                            );
                        } else if owned {
                            if chip_button(ui, "Equip", BANANA, Color32::BLACK) {
                                click_equip = Some(i);
                            }
                        } else if sk.price == 0 {
                            // Weather skin, not unlocked yet.
                            ui.add_enabled(
                                false,
                                egui::Button::new(
                                    RichText::new("\u{1f324} weather")
                                        .size(10.5)
                                        .color(DIM),
                                )
                                .fill(PANEL)
                                .corner_radius(8.0),
                            );
                        } else if coins >= sk.price {
                            if chip_button(
                                ui,
                                &format!("Buy {}c", sk.price),
                                BANANA,
                                Color32::BLACK,
                            ) {
                                click_buy = Some(i);
                            }
                        } else {
                            ui.add_enabled(
                                false,
                                egui::Button::new(
                                    RichText::new(format!("Need {}c more", sk.price - coins))
                                        .size(10.5)
                                        .color(DIM),
                                )
                                .fill(PANEL)
                                .corner_radius(8.0),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });

    ui.add_space(2.0);
    ui.label(
        RichText::new("Skins restyle the Banana Pinball table. Weather skins unlock free \u{2014} play when it's sunny, snowy or rainy outside.")
            .size(10.0)
            .color(DIM),
    );

    // ---- Act ----
    if let Some(i) = click_buy {
        let price = crate::skins::SKINS[i].price;
        if c.wallet.spend(price) {
            if let Some(slot) = c.skin_owned.get_mut(i) {
                *slot = true;
            }
            c.skin_idx = i;
            c.coin_msg = Some(format!(
                "Bought {} {} — equipped!",
                crate::skins::SKINS[i].icon, crate::skins::SKINS[i].name
            ));
            if !c.sound.muted {
                crate::orchestra::play_melody(&[523.0, 784.0], 80);
            }
            c.maybe_save();
        }
    }
    if let Some(i) = click_equip {
        c.skin_idx = i;
        if !c.sound.muted {
            crate::orchestra::play_note(587.0);
        }
        c.maybe_save();
    }
}

// ---------------------------------------------------------------------------
// Tab 36: Peely's Den (the pet, grown up)
// ---------------------------------------------------------------------------

const TRICK_LABELS: [&str; 3] = [
    "Juggle \u{1f34c}",
    "Backflip \u{1f938}",
    "Encore \u{1f3a4}",
];

/// The Peely's Den hub tab: hang out with the pet, feed it, show off tricks.
pub fn tab_den(ui: &mut egui::Ui, c: &mut BananaCalc) {
    let mood = c.pet.mood();
    let wobble = c.pet.wobble;
    let ripe = c.pet.state.ripeness;
    let hunger = c.pet.state.hunger;
    let happiness = c.pet.state.happiness;
    let stage = c.pet.stage();
    let bubble_active = c.pet.bubble_active(now());
    let bubble = c.pet.bubble.clone();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("\u{1f412} Peely's Den")
                .size(14.0)
                .strong()
                .color(BANANA),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(crate::pet::STAGE_NAMES[stage])
                    .size(11.5)
                    .strong()
                    .color(GOOD),
            );
        });
    });
    ui.add_space(4.0);

    // The pet, centered.
    ui.horizontal(|ui| {
        ui.add_space(96.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(110.0, 110.0), egui::Sense::hover());
        crate::pet::paint_pet(&ui.painter(), rect, mood, wobble, ripe);
    });
    if bubble_active {
        ui.label(
            RichText::new(format!("\u{1f4ac} {}", bubble))
                .size(11.5)
                .color(CREAM),
        );
    } else {
        ui.label(
            RichText::new(format!("Feeling {}", mood.label()))
                .size(11.5)
                .color(DIM),
        );
    }
    ui.add_space(6.0);

    // Care meters (available_width, not INFINITY — inf widths NaN the window).
    let bar_w = ui.available_width();
    let fullness = 1.0 - hunger;
    ui.add(
        egui::ProgressBar::new(fullness.clamp(0.0, 1.0))
            .text(format!("Fullness {}%", (fullness * 100.0).round() as u32))
            .desired_width(bar_w),
    );
    ui.add(
        egui::ProgressBar::new(happiness.clamp(0.0, 1.0))
            .text(format!("Happiness {}%", (happiness * 100.0).round() as u32))
            .desired_width(bar_w),
    );
    ui.add(
        egui::ProgressBar::new(ripe.clamp(0.0, 1.0))
            .text(format!("Ripeness {}%", (ripe * 100.0).round() as u32))
            .desired_width(bar_w),
    );
    ui.add_space(6.0);

    let mut click_feed = false;
    let mut click_pet = false;
    let mut click_trick: Option<usize> = None;

    ui.horizontal(|ui| {
        if chip_button(ui, "Feed \u{1f34c}", BANANA, Color32::BLACK) {
            click_feed = true;
        }
        ui.add_space(6.0);
        if chip_button(ui, "Pet \u{1f91a}", PANEL, CREAM) {
            click_pet = true;
        }
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        for (i, label) in TRICK_LABELS.iter().enumerate() {
            let need = crate::pet::TRICKS[i].1;
            let unlocked = ripe >= need;
            let btn = egui::Button::new(
                RichText::new(*label)
                    .size(11.0)
                    .strong()
                    .color(if unlocked { Color32::BLACK } else { DIM }),
            )
            .fill(if unlocked { BANANA } else { PANEL })
            .corner_radius(8.0);
            if ui.add_enabled(unlocked, btn).clicked() {
                click_trick = Some(i);
            }
            ui.add_space(6.0);
        }
    });
    ui.add_space(4.0);
    ui.label(
        RichText::new("Peely ripens every time you finish a game or earn coins.")
            .size(10.0)
            .color(DIM),
    );

    // ---- Act ----
    if click_feed {
        if c.pet.feed(now()) && !c.sound.muted {
            crate::orchestra::play_note(523.0);
        }
        c.maybe_save();
    }
    if click_pet {
        c.pet.pet_touch(now());
        if !c.sound.muted {
            crate::orchestra::play_note(659.0);
        }
        c.maybe_save();
    }
    if let Some(i) = click_trick {
        if c.pet.trick(i, now()).is_some() && !c.sound.muted {
            crate::orchestra::play_melody(&[659.0, 784.0, 988.0], 60);
        }
        c.maybe_save();
    }
}
