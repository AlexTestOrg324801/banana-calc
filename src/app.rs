// Banana Calc application: calculator state, input handling, and the UI.
use crate::achv::*;
use crate::audio::*;
use crate::colors::*;
use crate::data::*;
use crate::fx::*;
use crate::pet::*;
use crate::pile::*;
use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "\u{2212}",
            Op::Mul => "\u{00d7}",
            Op::Div => "\u{00f7}",
        }
    }
    pub fn apply(self, a: f64, b: f64) -> Option<f64> {
        match self {
            Op::Add => Some(a + b),
            Op::Sub => Some(a - b),
            Op::Mul => Some(a * b),
            Op::Div => {
                if b == 0.0 {
                    None
                } else {
                    Some(a / b)
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Key {
    Digit(char),
    Dot,
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Clear,
    Neg,
    Pct,
    Back,
    // v17: scientific-mode keys (expression buffer, memory, ANS, DEG).
    LParen,
    RParen,
    Pi,
    Euler,
    Sin,
    Cos,
    Tan,
    Ln,
    Log,
    Sqrt,
    Sq,
    Pow,
    Fact,
    Ans,
    MemAdd,
    MemSub,
    MemRecall,
    MemClear,
    Deg,
}

pub struct BananaCalc {
    pub display: String,
    pub stored: Option<f64>,
    pub op: Option<Op>,
    /// true when the next digit should start a fresh number
    pub fresh: bool,
    pub error: bool,
    /// v17: scientific mode — the ƒx toggle switches the keypad to the
    /// expression calculator (real parsing, functions, memory, ANS).
    pub sci: bool,
    /// v17: the expression being edited in scientific mode.
    pub expr_buf: String,
    /// v17: ANS — last computed answer, usable as `ans` in expressions.
    pub ans: f64,
    /// v17: memory register for M+/M−/MR/MC.
    pub memory: f64,
    /// v17: trig in degrees instead of radians (the DEG key).
    pub deg_mode: bool,
    /// v18: Banana Stack mini-game state (hub tab 24).
    pub stack: crate::stacker::Stacker,
    /// v19: Banana Memory Match state (hub tab 25).
    pub match_game: crate::matchgame::MatchGame,
    /// v20: Daily Banana Challenge board (hub tab 26).
    pub challenge: crate::challenge::ChallengeBoard,
    /// v20: Banana Blitz state (hub tab 27).
    pub blitz: crate::blitz::Blitz,
    /// v21: Banana Bingo state (hub tab 28).
    pub bingo: crate::bingo::Bingo,
    /// v21: Banana Match-3 state (hub tab 29).
    pub match3: crate::match3::Match3,
    /// v22: Banana Minesweeper state (hub tab 30).
    pub mines: crate::mines::Mines,
    /// v22: Banana Breakout state (hub tab 31).
    pub breakout: crate::breakout::Breakout,
    /// v23: Banana Pinball state (hub tab 32).
    pub pinball: crate::pinball::Pinball,
    /// v23: true when the live Peel Snake run was started from the hub tab
    /// (stats bank on death only for hub runs; runtime only, not saved).
    pub snake_hub: bool,
    /// v23: demo-capture freeze for the pinball pose (runtime-only).
    pub demo_pinball_frozen: bool,
    /// v24: Peel-jack state (hub tab 34).
    pub blackjack: crate::blackjack::Blackjack,
    /// v24: equipped pinball table skin (index into skins::SKINS).
    pub skin_idx: usize,
    /// v24: owned pinball skins (parallel to skins::SKINS; weather unlocks
    /// and purchases persist here).
    pub skin_owned: Vec<bool>,
    /// v24: command palette open state + query (runtime only).
    pub palette_open: bool,
    pub palette_query: String,
    /// v19: when a mismatched pair should hide again (runtime only).
    pub match_hide_at: Option<std::time::Instant>,
    pub sound: SoundPlayer,
    pub quotes: Vec<Quote>,
    pub weather: Option<Weather>,
    pub rx: Option<std::sync::mpsc::Receiver<Batch>>,
    pub fetched_at: Option<std::time::Instant>,
    pub announced: bool,
    pub last_announce: Option<std::time::Instant>,
    pub banana_mode: bool,
    pub rain: Option<Rain>,
    pub peel: Option<Peel>,
    pub rain_trigger: RainTrigger,
    pub eq_hold: Option<std::time::Instant>,
    pub eq_btn_rect: Option<egui::Rect>,
    pub peel_click_blocked: bool,
    pub demo_done: bool,
    /// Set when BANANA_CALC_DEMO=tour: the scripted show plays on a timeline.
    pub tour_start: Option<std::time::Instant>,
    pub tour_step: u8,
    /// Consecutive equals without a clear; milestones trigger banana confetti.
    pub streak: u32,
    /// Panel shake on equals; strong = divide-by-zero.
    pub shake_start: Option<std::time::Instant>,
    pub shake_strong: bool,
    /// Voice mode: espeak reads every result with rising excitement.
    pub voice_mode: bool,
    pub voice_level: u32,
    /// Ripeness: browns with time since last C and with calculations.
    pub ripe_reset: std::time::Instant,
    pub ripe_bonus: f32,
    /// Cycling banana facts for peel mode.
    pub fact_index: usize,
    pub peel_fact: &'static str,
    pub last_frame: Option<std::time::Instant>,
    // --- v4 systems ---
    /// Physics bananas that pile up at the bottom on each result.
    pub pile: BananaPile,
    /// The tamagotchi banana companion.
    pub pet: Pet,
    /// Running counters for achievements.
    pub stats: Stats,
    /// Unlocked achievements + active toasts.
    pub achievements: Achievements,
    /// Trophy shelf overlay visibility.
    pub show_trophies: bool,
    /// v5: Monkey Orchestra — keypresses play musical notes.
    pub orchestra: bool,
    /// v5: Konami secret-code tracker (number-pad digit sequences).
    pub konami: crate::konami::KonamiTracker,
    /// v5: how many secret codes have been found.
    pub secrets_found: u32,
    /// v5: selected theme index (5 = DISCO, gated behind the konami code).
    pub theme_idx: usize,
    /// Theme shop overlay visibility.
    pub show_themes: bool,
    /// When DISCO started animating (set when theme 5 is selected).
    pub disco_start: std::time::Instant,
    /// Throttle for persistence writes.
    pub last_save: Option<std::time::Instant>,
    /// v6: Banana Rocket — hold R to charge, release to launch.
    pub rocket: crate::rocket::Rocket,
    /// v6: Weather Wars — snowfall + lightning driven by the live weather.
    pub snow: crate::weatherfx::Snow,
    pub lightning: crate::weatherfx::Lightning,
    /// v6: app launch time, used as a monotonic clock for weather animation.
    pub started: std::time::Instant,
    /// v6: demo mode keeps the lightning flash pulsing for screenshots.
    pub demo_flash: bool,
    /// v6: Talk to Peely — chat box state.
    pub chat_open: bool,
    pub chat_input: String,
    /// True while the chat text box has keyboard focus (mutes calc keys).
    pub chat_focused: bool,
    /// Last answer from Peely + when it was given (for the reply bubble).
    pub chat_answer: Option<(String, std::time::Instant)>,
    /// One-shot: grab keyboard focus for the chat box on the next frame.
    pub chat_need_focus: bool,
    /// v6: Haunted Calc — green glow, ghost bananas, espeak whispers.
    pub haunted: bool,
    pub ghosts: crate::ghost::Ghosts,
    /// True when the app launched between 22:00 and 05:00 local time.
    pub haunted_auto: bool,
    /// v6: Banana Slots — the lever, the reels, the jackpot.
    pub slots: crate::slots::Slots,
    // --- v7 systems ---
    /// v7: Ninja Peel — slash the launched bananas.
    pub ninja: crate::ninja::Ninja,
    /// v7: Volcano Equals — the 10-streak eruption.
    pub volcano: crate::volcano::Volcano,
    /// v7: Banana Futures — peel-coin trading.
    pub market: crate::market::Market,
    /// v7: Achievement Band — auto-plays over the orchestra.
    pub band: crate::band::Band,
    /// v7: UFO Abduction — tractor-beam defense.
    pub ufo: crate::ufo::Ufo,
    /// v7: Pet Costumes — Peely's wardrobe.
    pub costume: crate::costumes::CostumeState,
    /// v7: Calc-in-Calc — the mini draggable calculator.
    pub micro: crate::microcalc::MicroCalc,
    /// v7: Lo-fi Banana Radio — chill beats while you calculate.
    pub radio: crate::radio::Radio,
    /// v7: market window visibility.
    pub show_market: bool,
    /// v7: minutes accumulator for the radio achievement.
    pub radio_secs: f32,
    /// v7: last known display rect (volcano eruptions anchor to it).
    pub display_rect: Option<egui::Rect>,
    /// v7: demo sound suite — fires scheduled v7 sounds for the mic recording.
    pub demo_suite: bool,
    /// v8: demo sound suite — fires scheduled v8 sounds for the mic recording.
    /// Reuses demo_suite_start/demo_suite_step (only one suite runs at a time).
    pub demo_suite_v8: bool,
    /// v9 sound suite: the new features' sounds in sequence (demo hook).
    pub demo_suite_v9: bool,
    pub demo_suite_v10: bool,
    pub demo_suite_v11: bool,
    /// v12: scheduled jukebox sound suite (BANANA_CALC_DEMO=v12sound).
    pub demo_suite_v12: bool,
    pub demo_suite_start: Option<std::time::Instant>,
    pub demo_suite_step: u8,
    /// v8: Ask the Peel state machine (banana magic 8-ball).
    pub ask: crate::askpeel::AskPeel,
    /// v8: fishing window open?
    pub show_fishing: bool,
    /// v8: Banana Fishing state machine.
    pub fishing: crate::fishing::Fishing,
    /// v8: Butter Churn state machine.
    pub butter: crate::butter::ButterChurn,
    /// v8: butter churn window open?
    pub show_butter: bool,
    /// v8: Talkback mode — Peely comments on your math.
    pub talkback: crate::talkback::Talkback,
    /// v8: Hall of Fame — persistent best-of records.
    pub records: crate::halloffame::Records,
    /// v8: Hall of Fame window open?
    pub show_hof: bool,
    /// v8: Monkey Swarm raid troupe.
    pub swarm: crate::monkeys::Swarm,
    /// v8: Banana Garden bed.
    pub garden: crate::garden::Garden,
    /// v8: garden window open?
    pub show_garden: bool,
    /// v8: hidden Peel Snake mini-game (unlock with the SNAKE code).
    pub snake: crate::snake::Snake,
    /// v8: tracker for the hidden SNAKE letter code.
    pub snake_code: crate::snake::SnakeCode,
    /// v8: keeps the snake window (game-over screen) up after death.
    pub snake_just_died: bool,
    /// v8: Boss Battles — mash the giant banana bosses down.
    pub boss: crate::boss::BossFight,
    /// v8: boss arena window open?
    pub show_boss: bool,
    /// v9: Serious Mode — the dual personality; minimal slate UI.
    pub serious: bool,
    /// v9: when the display hold-to-exit began (None = not holding).
    pub serious_hold: Option<std::time::Instant>,
    /// v9: Daily Banana Puzzle persisted state.
    pub daily: crate::daily::DailyState,
    /// v9: Daily Puzzle window open?
    pub show_daily: bool,
    /// v9: the Daily Puzzle answer box contents.
    pub daily_input: String,
    /// v9: true while the answer box has keyboard focus (mutes calc keys).
    pub daily_focused: bool,
    /// v9: one-shot: grab focus for the answer box on the next frame.
    pub daily_need_focus: bool,
    /// v10: the ✨ v10 hub window open?
    pub show_v10hub: bool,
    /// v10: which tab is active in the v10 hub (0..=5).
    pub v10hub_tab: usize,
    /// v10: Peely Evolution state (XP + stage).
    pub evolution: crate::evolution::Evolution,
    /// v10: Weekly League state (tier + points + history).
    pub league: crate::league::League,
    /// v10: Banana Time Machine history (newest first).
    pub history: crate::timemachine::History,
    /// v10: custom themes forged by the player (theme_idx 6+ maps here).
    pub custom_themes: Vec<crate::forge::CustomTheme>,
    /// v23: which coin-shop themes are owned (index-aligned with
    /// `theme::shop_themes()`); old saves default to none owned.
    pub shop_themes: Vec<bool>,
    /// v10: the Theme Forge editing buffer.
    pub forge_edit: Option<crate::forge::CustomTheme>,
    /// v10: Peely 2048 game state.
    pub game2048: crate::game2048::Game2048,
    /// v10: the expression that produced the last result (for Card Studio).
    pub last_expr: String,
    /// v10: last Card Studio save message (path or error), shown in the tab.
    pub card_saved: Option<String>,
    /// v11: Banana Coin wallet.
    pub wallet: crate::economy::Wallet,
    /// v11: shop state (owned titles, mystery boxes bought).
    pub shop: crate::economy::ShopState,
    /// v11: settings (sound families, pet, ticker).
    pub settings: crate::settings::Settings,
    /// v11: last coin earn/spend message, shown in the shop tab.
    pub coin_msg: Option<String>,
    /// v11: last save export/import message, shown in the settings tab.
    pub save_msg: Option<String>,
    /// v12: Banana Tycoon empire state.
    pub tycoon: crate::tycoon::Tycoon,
    /// v12: Banana Recipe Book (pantry + cookbook).
    pub recipe: crate::recipe::RecipeBook,
    /// v12: Peely Jukebox (queue, draft, playback).
    pub jukebox: crate::jukebox::Jukebox,
    /// v13: Banana Bourse exchange state.
    pub bourse: crate::bourse::Bourse,
    /// v13: Monkey Tower Defense state.
    pub td: crate::td::TD,
    /// v13: in-progress rhythm run (not persisted; resets on restart).
    pub rhythm: crate::rhythm::Rhythm,
    /// v13: rhythm leaderboard (persisted).
    pub rhythm_board: crate::rhythm::RhythmBoard,
    /// v13: demo sound suite flag.
    pub demo_suite_v13: bool,
    /// v13: tower kind selected in the TD shop (index into TowerKind::ALL).
    pub td_selected: usize,
    /// v14: Banana Museum curator state.
    pub museum: crate::museum::Museum,
    /// v14: Peely's daily life (journal + care streak).
    pub peely_life: crate::peelylife::PeelyLife,
    /// v14: Bourse 2.0 (news ticker, portfolio history, ape tip).
    pub bourse2: crate::bourse2::Bourse2,
    /// v14: seconds accumulator for portfolio sampling.
    pub sample_t: f32,
    /// v15: Banana Caves delves.
    pub caves: crate::caves::Caves,
    /// v15: Banana Casino (pot + VIP).
    pub casino: crate::casino::Casino,
    /// v15: Banana Codex pages.
    pub codex: crate::codex::Codex,
    /// v15: seconds accumulator for codex sync.
    pub codex_t: f32,
    /// v15: casino bet size (transient UI state).
    pub casino_bet: i64,
    /// v15: selected dice bet kind (transient UI state).
    pub dice_bet_kind: usize,
    /// v15: last slot spin result (transient UI state).
    pub casino_last: Option<crate::casino::SpinResult>,
    /// v15: last dice roll (transient UI state).
    pub dice_last: Option<(u8, u8, i64)>,
    /// v16: Banana Quest Board.
    pub quests: crate::quests::Quests,
    /// v16: Banana Laboratory.
    pub lab: crate::lab::Lab,
    /// v16: Banana Space Program.
    pub space: crate::space::Space,
    /// v16: fractional colony-income accumulator.
    pub colony_acc: f32,
    /// v16: seconds accumulator for reagent grants.
    pub v16_t: f32,
    /// v16: reagent-grant tick (previous counter snapshot).
    pub v16_tick: crate::v16fx::Tick,
}

impl Default for BananaCalc {
    fn default() -> Self {
        Self {
            display: "0".into(),
            stored: None,
            op: None,
            fresh: true,
            error: false,
            sci: false,
            expr_buf: String::new(),
            ans: 0.0,
            memory: 0.0,
            deg_mode: false,
            stack: crate::stacker::Stacker::default(),
            match_game: crate::matchgame::MatchGame::default(),
            challenge: crate::challenge::ChallengeBoard::default(),
            blitz: crate::blitz::Blitz::default(),
            bingo: crate::bingo::Bingo::default(),
            match3: crate::match3::Match3::default(),
            mines: crate::mines::Mines::default(),
            breakout: crate::breakout::Breakout::default(),
            pinball: crate::pinball::Pinball::default(),
            snake_hub: false,
            demo_pinball_frozen: false,
            blackjack: crate::blackjack::Blackjack::default(),
            skin_idx: 0,
            skin_owned: {
                let mut v = vec![false; crate::skins::SKINS.len()];
                v[0] = true; // the classic table is always owned
                v
            },
            palette_open: false,
            palette_query: String::new(),
            match_hide_at: None,
            sound: SoundPlayer::new(),
            quotes: Vec::new(),
            weather: None,
            rx: None,
            fetched_at: None,
            announced: false,
            last_announce: None,
            banana_mode: false,
            rain: None,
            peel: None,
            rain_trigger: RainTrigger::default(),
            eq_hold: None,
            eq_btn_rect: None,
            peel_click_blocked: false,
            demo_done: false,
            tour_start: None,
            tour_step: 0,
            streak: 0,
            shake_start: None,
            shake_strong: false,
            voice_mode: false,
            voice_level: 0,
            ripe_reset: std::time::Instant::now(),
            ripe_bonus: 0.0,
            fact_index: 0,
            peel_fact: "",
            last_frame: None,
            pile: BananaPile::default(),
            pet: Pet::default(),
            stats: Stats::default(),
            achievements: Achievements::default(),
            show_trophies: false,
            orchestra: false,
            konami: crate::konami::KonamiTracker::default(),
            secrets_found: 0,
            theme_idx: 0,
            show_themes: false,
            disco_start: std::time::Instant::now(),
            last_save: None,
            rocket: crate::rocket::Rocket::default(),
            snow: crate::weatherfx::Snow::default(),
            lightning: crate::weatherfx::Lightning::default(),
            started: std::time::Instant::now(),
            demo_flash: false,
            chat_open: false,
            chat_input: String::new(),
            chat_focused: false,
            chat_answer: None,
            chat_need_focus: false,
            haunted: false,
            ghosts: crate::ghost::Ghosts::default(),
            haunted_auto: crate::ghost::is_after_dark(local_hour()),
            slots: crate::slots::Slots::default(),
            ninja: crate::ninja::Ninja::default(),
            volcano: crate::volcano::Volcano::default(),
            market: crate::market::Market::default(),
            band: crate::band::Band::default(),
            ufo: crate::ufo::Ufo::default(),
            costume: crate::costumes::CostumeState::default(),
            micro: crate::microcalc::MicroCalc::default(),
            radio: crate::radio::Radio::default(),
            show_market: false,
            radio_secs: 0.0,
            display_rect: None,
            demo_suite: false,
            demo_suite_v8: false,
            demo_suite_v9: false,
            demo_suite_v10: false,
            demo_suite_v11: false,
            demo_suite_v12: false,
            demo_suite_start: None,
            demo_suite_step: 0,
            ask: crate::askpeel::AskPeel::default(),
            show_fishing: false,
            fishing: crate::fishing::Fishing::default(),
            butter: crate::butter::ButterChurn::default(),
            show_butter: false,
            talkback: crate::talkback::Talkback::default(),
            records: crate::halloffame::Records::default(),
            show_hof: false,
            swarm: crate::monkeys::Swarm::default(),
            garden: crate::garden::Garden::default(),
            show_garden: false,
            snake: crate::snake::Snake::default(),
            snake_code: crate::snake::SnakeCode::default(),
            snake_just_died: false,
            boss: crate::boss::BossFight::default(),
            show_boss: false,
            serious: false,
            serious_hold: None,
            daily: crate::daily::DailyState::default(),
            show_daily: false,
            daily_input: String::new(),
            daily_focused: false,
            daily_need_focus: false,
            show_v10hub: false,
            v10hub_tab: 0,
            evolution: crate::evolution::Evolution::default(),
            league: crate::league::League::default(),
            history: crate::timemachine::History::default(),
            custom_themes: Vec::new(),
            shop_themes: Vec::new(),
            forge_edit: None,
            game2048: crate::game2048::Game2048::default(),
            last_expr: String::new(),
            card_saved: None,
            wallet: crate::economy::Wallet::new(),
            shop: crate::economy::ShopState::default(),
            settings: crate::settings::Settings::default(),
            tycoon: crate::tycoon::Tycoon::new(),
            recipe: crate::recipe::RecipeBook::new(),
            jukebox: crate::jukebox::Jukebox::new(),
            bourse: crate::bourse::Bourse::new(),
            td: crate::td::TD::new(),
            rhythm: crate::rhythm::Rhythm::new(),
            rhythm_board: crate::rhythm::RhythmBoard::default(),
            demo_suite_v13: false,
            td_selected: 0,
            coin_msg: None,
            save_msg: None,
            museum: crate::museum::Museum::default(),
            peely_life: crate::peelylife::PeelyLife::default(),
            bourse2: crate::bourse2::Bourse2::default(),
            sample_t: 0.0,
            caves: crate::caves::Caves::default(),
            casino: crate::casino::Casino::default(),
            codex: crate::codex::Codex::default(),
            codex_t: 0.0,
            casino_bet: 25,
            dice_bet_kind: 2,
            casino_last: None,
            dice_last: None,
            quests: crate::quests::Quests::default(),
            lab: crate::lab::Lab::default(),
            space: crate::space::Space::default(),
            colony_acc: 0.0,
            v16_t: 0.0,
            v16_tick: crate::v16fx::Tick::default(),
        }
    }
}

impl BananaCalc {
    pub fn current(&self) -> f64 {
        self.display.parse().unwrap_or(0.0)
    }

    pub fn set(&mut self, v: f64) {
        if v.is_nan() || v.is_infinite() {
            self.display = "Error".into();
            self.error = true;
            self.stored = None;
            self.op = None;
            self.fresh = true;
            return;
        }
        self.display = fmt(v);
        self.fresh = true;
    }

    pub fn digit(&mut self, d: char) {
        if self.error {
            self.clear();
        }
        if self.fresh {
            self.display = d.to_string();
            self.fresh = false;
        } else {
            if self.display.len() >= 16 {
                return;
            }
            if self.display == "0" {
                self.display = d.to_string();
            } else {
                self.display.push(d);
            }
        }
    }

    pub fn dot(&mut self) {
        if self.error {
            self.clear();
        }
        if self.fresh {
            self.display = "0.".into();
            self.fresh = false;
        } else if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    pub fn clear(&mut self) {
        self.display = "0".into();
        self.stored = None;
        self.op = None;
        self.fresh = true;
        self.error = false;
        self.konami.reset();
        // Fresh bananas: streak, voice excitement, and ripeness all reset.
        self.streak = 0;
        self.voice_level = 0;
        self.ripe_reset = std::time::Instant::now();
        self.ripe_bonus = 0.0;
    }

    /// 0..1 ripeness: advances with time since the last C and with calcs.
    pub fn ripeness(&self) -> f32 {
        let age = self.ripe_reset.elapsed().as_secs_f32();
        (age / RIPE_SECS + self.ripe_bonus).clamp(0.0, 1.0)
    }

    /// Open peel mode and pick the next banana fact for the center.
    pub fn start_peel(&mut self) {
        self.peel_fact = FACTS[self.fact_index % FACTS.len()];
        self.fact_index += 1;
        self.peel = Some(Peel::new());
        self.stats.peels += 1;
        // v20: daily challenge progress.
        self.challenge.today.peels += 1;
        self.check_achievements();
    }

    pub fn negate(&mut self) {
        if self.error {
            return;
        }
        if let Ok(v) = self.display.parse::<f64>() {
            self.set(-v);
        }
    }

    pub fn percent(&mut self) {
        if self.error {
            return;
        }
        let v = self.current() / 100.0;
        self.set(v);
    }

    /// Click the title banana: convert the shown number into banana units.
    pub fn toggle_banana(&mut self) {
        if self.error {
            return;
        }
        if self.banana_mode {
            self.banana_mode = false;
            return;
        }
        if self.display.parse::<f64>().is_ok() {
            self.banana_mode = true;
            self.stats.banana_izes += 1;
            self.check_achievements();
        }
    }

    pub fn backspace(&mut self) {
        if self.error {
            self.clear();
            return;
        }
        if self.fresh {
            return;
        }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".into();
            self.fresh = true;
        }
    }

    pub fn set_op(&mut self, op: Op) {
        if self.error {
            return;
        }
        if let (Some(a), Some(prev)) = (self.stored, self.op) {
            if !self.fresh {
                match prev.apply(a, self.current()) {
                    Some(r) => {
                        self.stored = Some(r);
                        self.display = fmt(r);
                    }
                    None => {
                        self.display = "Div by zero!".into();
                        self.error = true;
                        self.sound.play_div_zero();
                        self.stored = None;
                        self.op = None;
                        return;
                    }
                }
            }
        } else {
            self.stored = Some(self.current());
        }
        self.op = Some(op);
        self.fresh = true;
    }

    pub fn equals(&mut self) {
        if self.error {
            return;
        }
        if let (Some(a), Some(op)) = (self.stored, self.op) {
            let b = self.current();
            let expr = format!("{} {} {}", a, op.symbol(), b);
            match op.apply(a, b) {
                Some(r) => {
                    self.set(r);
                    let now = std::time::Instant::now();
                    // Streak + ripeness + voice excitement all build up.
                    self.streak += 1;
                    self.ripe_bonus += RIPE_PER_CALC;
                    self.voice_level = (self.voice_level + 1).min(12);
                    if self.streak % 10 == 0 {
                        self.rain = Some(Rain::burst());
                        self.stats.confetti += 1;
                        // v7: Volcano Equals — the display is about to erupt.
                        self.volcano.armed = true;
                        self.stats.volcano_erupts += 1;
                    }
                    // v7: Banana Futures — every calc pays peel coins.
                    self.market.earn(self.streak);
                    self.stats.market_best = self.stats.market_best.max(self.market.best_profit);
                    // v11: Banana Coin economy — every calc pays coins too.
                    self.wallet.earn(crate::economy::calc_reward(r, self.streak));
                    if self.voice_mode && !self.sound.muted {
                        speak_result(r, self.voice_level);
                    }
                    self.shake_start = Some(now);
                    self.shake_strong = false;
                    // v4: stats, physics pile, pet reaction, achievements.
                    self.stats.calcs += 1;
                    // v20: daily challenge progress.
                    self.challenge.today.calcs += 1;
                    self.stats.max_streak = self.stats.max_streak.max(self.streak);
                    self.stats.max_result = self.stats.max_result.max(r.abs());
                    if r.abs() >= 1_000_000.0 {
                        self.stats.million += 1;
                    }
                    if r < 0.0 {
                        self.stats.negative += 1;
                    }
                    self.pile.spawn(r);
                    self.stats.pile_max = self.stats.pile_max.max(self.pile.len());
                    self.pet.on_calc(now);
                    // v8: Talkback — Peely comments on a correct result.
                    if let Some(line) = self.talkback.on_result(r, self.streak) {
                        if !self.sound.muted {
                            crate::audio::pet_speak(line);
                        }
                    }
                    // v8: Monkey Swarm — big results and streak milestones
                    // summon the banana-bandits.
                    if r.abs() >= 1_000_000.0 || (self.streak > 0 && self.streak % 10 == 0) {
                        self.swarm.raid(crate::monkeys::RAID_SIZE);
                        if !self.sound.muted {
                            crate::orchestra::play_whoosh();
                        }
                    }
                    // v10: Time Machine record + Card Studio expression.
                    self.last_expr = expr.clone();
                    let kind = if self.streak % 10 == 0 { 2 } else { 0 };
                    self.history
                        .record(&expr, &self.display, crate::pet::now_ms() / 1000, kind);
                    self.check_achievements();
                }
                None => {
                    self.display = "Div by zero!".into();
                    self.error = true;
                    self.sound.play_div_zero();
                    self.streak = 0;
                    let now = std::time::Instant::now();
                    self.shake_start = Some(now);
                    self.shake_strong = true;
                    self.stats.div_zero += 1;
                    self.pet.on_error(now);
                    // v8: Talkback — roast the divide-by-zero.
                    if let Some(line) = self.talkback.on_div_zero() {
                        if !self.sound.muted {
                            crate::audio::pet_speak(line);
                        }
                    }
                    self.check_achievements();
                }
            }
            self.stored = None;
            self.op = None;
        }
    }

    /// Evaluate achievement predicates against the running stats.
    pub fn check_achievements(&mut self) {
        let now = std::time::Instant::now();
        self.achievements.check(&self.stats, now);
    }

    /// v5: apply a completed konami code: physics twist, disco, or both.
    pub fn apply_secret(&mut self, code: &crate::konami::SecretCode) {
        use crate::konami::Effect;
        match code.effect {
            Effect::ReverseGravity => {
                self.pile.gravity_scale *= -1.0;
            }
            Effect::TinyBanana => {
                self.pile.size_mult = 0.5;
            }
            Effect::MegaBanana => {
                self.pile.size_mult = 2.0;
            }
            Effect::Disco => {
                self.theme_idx = 5;
                self.disco_start = std::time::Instant::now();
            }
        }
        self.secrets_found += 1;
        self.stats.secrets += 1;
        self.achievements.toasts.push(crate::achv::Toast {
            title: code.title,
            desc: code.desc,
            icon: "\u{1f579}",
            start: std::time::Instant::now(),
        });
        self.check_achievements();
        self.maybe_save();
    }

    /// Persist pet/stats/unlocks, throttled to at most once every 5 s.
    pub fn maybe_save(&mut self) {
        let due = match self.last_save {
            Some(t) => t.elapsed().as_secs() >= 5,
            None => true,
        };
        if due {
            self.last_save = Some(std::time::Instant::now());
            // v10: pick up desktop-pet boops before saving.
            self.sync_evolution_boops();
            self.save_save();
        }
    }

    /// v23: buy (or re-equip) a coin-shop theme. Returns true when the
    /// theme became active. Deducts coins on first purchase only.
    pub fn buy_shop_theme(&mut self, i: usize) -> bool {
        let price = crate::theme::shop_theme_price(i);
        let owned = self.shop_themes.get(i).copied().unwrap_or(false);
        if !owned {
            if !self.wallet.spend(price) {
                self.coin_msg = Some(format!("not enough coins for {}", crate::theme::shop_themes().get(i).map(|t| t.name).unwrap_or("theme")));
                return false;
            }
            if let Some(slot) = self.shop_themes.get_mut(i) {
                *slot = true;
            }
        }
        self.theme_idx = crate::theme::SHOP_THEME_BASE + i;
        self.maybe_save();
        true
    }

    /// v10: sync Peely Evolution boop XP from the desktop-pet sync file. The
    /// pet process bumps `evo_boops` when booped; we award XP idempotently
    /// (`evolution.boops` is the count we've already converted).
    pub fn sync_evolution_boops(&mut self) {
        if let Some(pf) = crate::peelypet::read_pet_file() {
            while self.evolution.boops < pf.evo_boops {
                self.evolution.award_boop();
            }
        }
    }

    pub fn press(&mut self, key: Key) {
        self.banana_mode = false;
        self.sound.play();
        // v5: Monkey Orchestra — every keypress plays a note.
        if self.orchestra {
            if let Some(idx) = crate::orchestra::note_index_for_key(&key) {
                // v11: settings can mute the keypress-note family.
                if !crate::settings::family_muted(crate::settings::Family::Keys) {
                    crate::orchestra::play_note(crate::orchestra::scale_freq(idx));
                }
            }
        }
        // v5: Konami secret codes — check before the digit lands on the display.
        if let Some(code) = self.konami.feed(&key) {
            self.apply_secret(code);
        }
        // v17: scientific mode routes every key into the expression buffer.
        if self.sci {
            crate::scicore::sci_press(self, key);
            return;
        }
        match key {
            Key::Digit(d) => self.digit(d),
            Key::Dot => self.dot(),
            Key::Add => self.set_op(Op::Add),
            Key::Sub => self.set_op(Op::Sub),
            Key::Mul => self.set_op(Op::Mul),
            Key::Div => self.set_op(Op::Div),
            Key::Eq => self.equals(),
            Key::Clear => self.clear(),
            Key::Neg => self.negate(),
            Key::Pct => self.percent(),
            Key::Back => self.backspace(),
            // v17: scientific keys never reach here (sci mode routes first).
            _ => {}
        }
    }

    pub fn handle_keys(&mut self, ctx: &egui::Context) {
        // v24: Ctrl/Cmd+K toggles the hub command palette. Handled first so it
        // works even while the palette search box has focus (so it can close).
        let mut palette_toggle = false;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    if modifiers.command && *key == egui::Key::K {
                        palette_toggle = true;
                    }
                }
            }
        });
        if palette_toggle {
            self.show_v10hub = true;
            self.palette_open = !self.palette_open;
            self.palette_query.clear();
        }
        if self.chat_focused || self.daily_focused || self.palette_open {
            // v6: typing to Peely must not feed the calculator.
            // v9: same for the Daily Puzzle answer box.
            // v24: same while the command palette is open.
            return;
        }
        // v7: any keypress during a UFO abduction adds zap energy, and the
        // lo-fi radio takes percussive hits on top of the beat.
        // (Serious Mode stays calm: no UFO mashing, no radio hits.)
        if !self.serious && self.ufo.phase == crate::ufo::UfoPhase::Beaming {
            self.ufo.mash();
        }
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } = ev
                {
                    // v9: Serious Mode only lets real calculator keys through;
                    // every chaos shortcut (B/V/N/Q/F/C/T, letters, arrows)
                    // is ignored while the top hat is on.
                    if self.serious
                        && !matches!(
                            key,
                            egui::Key::Num0
                                | egui::Key::Num1
                                | egui::Key::Num2
                                | egui::Key::Num3
                                | egui::Key::Num4
                                | egui::Key::Num5
                                | egui::Key::Num6
                                | egui::Key::Num7
                                | egui::Key::Num8
                                | egui::Key::Num9
                                | egui::Key::Period
                                | egui::Key::Plus
                                | egui::Key::Minus
                                | egui::Key::Slash
                                | egui::Key::Enter
                                | egui::Key::Escape
                                | egui::Key::Backspace
                        )
                    {
                        continue;
                    }
                    let k = match key {
                        egui::Key::Num0 => Key::Digit('0'),
                        egui::Key::Num1 => Key::Digit('1'),
                        egui::Key::Num2 => Key::Digit('2'),
                        egui::Key::Num3 => Key::Digit('3'),
                        egui::Key::Num4 => Key::Digit('4'),
                        egui::Key::Num5 => Key::Digit('5'),
                        egui::Key::Num6 => Key::Digit('6'),
                        egui::Key::Num7 => Key::Digit('7'),
                        egui::Key::Num8 => Key::Digit('8'),
                        egui::Key::Num9 => Key::Digit('9'),
                        egui::Key::Period => Key::Dot,
                        egui::Key::Plus => Key::Add,
                        egui::Key::Minus => Key::Sub,
                        egui::Key::Slash => Key::Div,
                        egui::Key::Enter => Key::Eq,
                        egui::Key::Escape => Key::Clear,
                        egui::Key::Backspace => Key::Back,
                        egui::Key::B => {
                            if self.rain_trigger.record(std::time::Instant::now()) {
                                self.rain = Some(Rain::new());
                                self.sound.play();
                                self.stats.rains += 1;
                                self.check_achievements();
                            }
                            continue;
                        }
                        egui::Key::V => {
                            self.voice_mode = !self.voice_mode;
                            if self.voice_mode {
                                self.stats.voice_on += 1;
                                self.check_achievements();
                            }
                            continue;
                        }
                        // v17: S toggles scientific mode.
                        egui::Key::S => {
                            self.sci = !self.sci;
                            self.expr_buf.clear();
                            self.display = "0".into();
                            self.fresh = true;
                            self.error = false;
                            self.maybe_save();
                            continue;
                        }
                        // v7: N toggles ninja peel mode.
                        egui::Key::N => {
                            self.ninja.active = !self.ninja.active;
                            if self.ninja.active {
                                self.ninja.bananas.clear();
                                self.ninja.combo = 0;
                                self.ninja.next_spawn = 0.2;
                            }
                            continue;
                        }
                        // v8: Q asks the Peel a question (banana magic 8-ball).
                        egui::Key::Q => {
                            crate::v8fx::ask_trigger(self);
                            continue;
                        }
                        // v8: F casts the fishing line, Space reels it in.
                        egui::Key::F => {
                            crate::v8fx::fish_cast(self);
                            continue;
                        }
                        egui::Key::Space => {
                            // v18: Space drops the banana while the Banana
                            // Stack tab is open and a run is live; otherwise it
                            // reels in the fishing line.
                            if self.show_v10hub
                                && self.v10hub_tab == crate::v18hub::STACK_TAB
                                && self.stack.active
                                && !self.stack.over
                            {
                                crate::v18hub::stack_drop(self);
                            } else {
                                crate::v8fx::fish_reel(self);
                            }
                            continue;
                        }
                        // v8: C toggles the butter churn window.
                        egui::Key::C => {
                            crate::v8fx::butter_toggle(self);
                            continue;
                        }
                        // v8: T toggles Talkback mode (Peely commentary).
                        egui::Key::T => {
                            self.talkback.enabled = !self.talkback.enabled;
                            continue;
                        }
                        // v10: Peely 2048 — arrows slide tiles while the hub
                        // is open on the 2048 tab.
                        egui::Key::ArrowUp if self.show_v10hub && self.v10hub_tab == 0 => {
                            crate::v10hub::hub_move(self, crate::game2048::Dir::Up);
                            continue;
                        }
                        egui::Key::ArrowDown if self.show_v10hub && self.v10hub_tab == 0 => {
                            crate::v10hub::hub_move(self, crate::game2048::Dir::Down);
                            continue;
                        }
                        egui::Key::ArrowLeft if self.show_v10hub && self.v10hub_tab == 0 => {
                            crate::v10hub::hub_move(self, crate::game2048::Dir::Left);
                            continue;
                        }
                        egui::Key::ArrowRight if self.show_v10hub && self.v10hub_tab == 0 => {
                            crate::v10hub::hub_move(self, crate::game2048::Dir::Right);
                            continue;
                        }
                        // v8: hidden Peel Snake — arrows steer while live.
                        egui::Key::ArrowUp if self.snake.active => {
                            self.snake.turn(crate::snake::Dir::Up);
                            continue;
                        }
                        egui::Key::ArrowDown if self.snake.active => {
                            self.snake.turn(crate::snake::Dir::Down);
                            continue;
                        }
                        egui::Key::ArrowLeft if self.snake.active => {
                            self.snake.turn(crate::snake::Dir::Left);
                            continue;
                        }
                        egui::Key::ArrowRight if self.snake.active => {
                            self.snake.turn(crate::snake::Dir::Right);
                            continue;
                        }
                        _ => {
                            // v8: hidden unlock — any letter feeds the SNAKE
                            // code; other keys fall through to the keypad.
                            if let Some(ch) = key_char(*key) {
                                if self.snake_code.feed(ch) && !self.snake.active {
                                    self.snake.reset();
                                    if !self.sound.muted {
                                        crate::orchestra::play_melody(
                                            &[392.0, 523.0, 659.0, 784.0],
                                            80,
                                        );
                                    }
                                }
                                continue;
                            }
                            continue;
                        }
                    };
                    // v7: lo-fi radio takes a percussive hit per keypress
                    // (silent while Serious Mode is on).
                    if !self.serious {
                        self.radio.hit(matches!(k, Key::Eq));
                    }
                    self.press(k);
                }
            }
        });
    }
}
/// Map an egui letter Key (A..=Z) to its lowercase char, if any.
fn key_char(k: egui::Key) -> Option<char> {
    match k {
        egui::Key::A => Some('a'),
        egui::Key::B => Some('b'),
        egui::Key::C => Some('c'),
        egui::Key::D => Some('d'),
        egui::Key::E => Some('e'),
        egui::Key::F => Some('f'),
        egui::Key::G => Some('g'),
        egui::Key::H => Some('h'),
        egui::Key::I => Some('i'),
        egui::Key::J => Some('j'),
        egui::Key::K => Some('k'),
        egui::Key::L => Some('l'),
        egui::Key::M => Some('m'),
        egui::Key::N => Some('n'),
        egui::Key::O => Some('o'),
        egui::Key::P => Some('p'),
        egui::Key::Q => Some('q'),
        egui::Key::R => Some('r'),
        egui::Key::S => Some('s'),
        egui::Key::T => Some('t'),
        egui::Key::U => Some('u'),
        egui::Key::V => Some('v'),
        egui::Key::W => Some('w'),
        egui::Key::X => Some('x'),
        egui::Key::Y => Some('y'),
        egui::Key::Z => Some('z'),
        _ => None,
    }
}

/// Seconds of neglect (per calculation bonus aside) until fully brown.
pub const RIPE_SECS: f32 = 240.0;
/// Ripeness gained per equals press.
pub const RIPE_PER_CALC: f32 = 0.02;
/// Local hour (0-23), read once via `date` at startup.
pub fn local_hour() -> u32 {
    std::process::Command::new("date")
        .arg("+%H")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(12)
}

/// Integer with thousands separators: 4410 -> "4,410".
pub fn commas(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Two display lines converting `v` bananas into calories and bunches.
pub fn banana_lines(v: f64) -> (String, String) {
    let n = v.round() as i64;
    let cal = (v * BANANA_CALORIES).round() as i64;
    (
        format!("{} bananas", commas(n)),
        format!("{} cal \u{b7} {} bunches", commas(cal), fmt(v / BANANAS_PER_BUNCH)),
    )
}

pub fn fmt(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let mut s = format!("{:.10}", v);
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
        s
    }
}
// ===================== Persistence =====================

#[derive(Serialize, Deserialize, Default)]
pub struct SaveFile {
    pub pet: Option<PetState>,
    #[serde(default)]
    pub stats: Option<Stats>,
    pub unlocked: Vec<bool>,
    /// v5: persisted theme choice; old saves deserialize to 0 (classic).
    #[serde(default)]
    pub theme_idx: usize,
    /// v5: orchestra toggle; old saves default to off.
    #[serde(default)]
    pub orchestra: bool,
    /// v8: Hall of Fame records; old saves default to empty.
    #[serde(default)]
    pub records: crate::halloffame::Records,
    /// v9: Serious Mode toggle; old saves default to off.
    #[serde(default)]
    pub serious: bool,
    /// v9: Daily Banana Puzzle state; old saves default to fresh.
    #[serde(default)]
    pub daily: crate::daily::DailyState,
    /// v10: Peely Evolution state; old saves default to fresh.
    #[serde(default)]
    pub evolution: crate::evolution::Evolution,
    /// v10: Weekly League state; old saves default to fresh.
    #[serde(default)]
    pub league: crate::league::League,
    /// v10: Time Machine history; old saves default to empty.
    #[serde(default)]
    pub history: crate::timemachine::History,
    /// v10: custom themes; old saves default to none.
    #[serde(default)]
    pub custom_themes: Vec<crate::forge::CustomTheme>,
    /// v23: owned coin-shop themes; old saves default to none owned.
    #[serde(default)]
    pub shop_themes: Vec<bool>,
    /// v10: Peely 2048 state; old saves default to a fresh board.
    #[serde(default)]
    pub game2048: crate::game2048::Game2048,
    /// v10: last expression (Card Studio); old saves default to empty.
    #[serde(default)]
    pub last_expr: String,
    /// v11: Banana Coin wallet; old saves default to empty.
    #[serde(default)]
    pub wallet: crate::economy::Wallet,
    /// v11: shop state; old saves default to fresh.
    #[serde(default)]
    pub shop: crate::economy::ShopState,
    /// v11: settings; old saves default to permissive.
    #[serde(default)]
    pub settings: crate::settings::Settings,
    /// v12: Banana Tycoon empire; old saves default to an empty lot.
    #[serde(default)]
    pub tycoon: crate::tycoon::Tycoon,
    /// v12: Recipe Book; old saves default to an empty pantry.
    #[serde(default)]
    pub recipe: crate::recipe::RecipeBook,
    /// v12: Peely Jukebox; old saves default to a silent jukebox.
    #[serde(default)]
    pub jukebox: crate::jukebox::Jukebox,
    /// v13: Banana Bourse; old saves default to a fresh exchange.
    #[serde(default)]
    pub bourse: crate::bourse::Bourse,
    /// v13: Monkey Tower Defense; old saves default to an empty field.
    #[serde(default)]
    pub td: crate::td::TD,
    /// v13: rhythm leaderboard; old saves default to an empty board.
    #[serde(default)]
    pub rhythm_board: crate::rhythm::RhythmBoard,
    /// v14: Banana Museum curator state; old saves default to fresh.
    #[serde(default)]
    pub museum: crate::museum::Museum,
    /// v14: Peely's daily life; old saves default to fresh.
    #[serde(default)]
    pub peely_life: crate::peelylife::PeelyLife,
    /// v14: Bourse 2.0 news + portfolio history; old saves default to fresh.
    #[serde(default)]
    pub bourse2: crate::bourse2::Bourse2,
    /// v15: Banana Caves; old saves default to no delves.
    #[serde(default)]
    pub caves: crate::caves::Caves,
    /// v15: Banana Casino; old saves default to a fresh pot.
    #[serde(default)]
    pub casino: crate::casino::Casino,
    /// v15: Banana Codex; old saves default to all pages locked.
    #[serde(default)]
    pub codex: crate::codex::Codex,
    /// v16: Banana Quest Board; old saves default to fresh chains.
    #[serde(default)]
    pub quests: crate::quests::Quests,
    /// v16: Banana Laboratory; old saves default to an empty shelf.
    #[serde(default)]
    pub lab: crate::lab::Lab,
    /// v16: Banana Space Program; old saves default to no rockets.
    #[serde(default)]
    pub space: crate::space::Space,
    /// v17: scientific mode toggle; old saves default to off.
    #[serde(default)]
    pub sci: bool,
    /// v17: ANS (last answer); old saves default to 0.
    #[serde(default)]
    pub ans: f64,
    /// v17: memory register; old saves default to 0.
    #[serde(default)]
    pub memory: f64,
    /// v17: degrees-vs-radians trig; old saves default to radians.
    #[serde(default)]
    pub deg_mode: bool,
    /// v18: Banana Stack state; old saves default to an idle tower.
    #[serde(default)]
    pub stack: crate::stacker::Stacker,
    /// v19: Banana Memory Match state; old saves default to a fresh deal.
    #[serde(default)]
    pub match_game: crate::matchgame::MatchGame,
    /// v20: Daily Banana Challenge board; old saves default to a fresh board.
    #[serde(default)]
    pub challenge: crate::challenge::ChallengeBoard,
    /// v20: Banana Blitz state; old saves default to idle.
    #[serde(default)]
    pub blitz: crate::blitz::Blitz,
    /// v21: Banana Bingo state; old saves default to a fresh card.
    #[serde(default)]
    pub bingo: crate::bingo::Bingo,
    /// v21: Banana Match-3 state; old saves default to a fresh board.
    #[serde(default)]
    pub match3: crate::match3::Match3,
    /// v22: Banana Minesweeper state; old saves default to a fresh field.
    #[serde(default)]
    pub mines: crate::mines::Mines,
    /// v22: Banana Breakout state; old saves default to a fresh run.
    #[serde(default)]
    pub breakout: crate::breakout::Breakout,
    /// v23: Banana Pinball state; old saves default to a fresh table.
    #[serde(default)]
    pub pinball: crate::pinball::Pinball,
    /// v24: Peel-jack state; old saves default to a fresh shoe.
    #[serde(default)]
    pub blackjack: crate::blackjack::Blackjack,
    /// v24: equipped pinball table skin.
    #[serde(default)]
    pub skin_idx: usize,
    /// v24: owned pinball table skins.
    #[serde(default)]
    pub skin_owned: Vec<bool>,
}

pub fn save_dir() -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    Some(
        std::path::PathBuf::from(home)
            .join(".config")
            .join("banana-calc"),
    )
}

pub fn save_path() -> Option<std::path::PathBuf> {
    Some(save_dir()?.join("save.json"))
}

impl BananaCalc {
    pub fn load_save(&mut self) {
        // v11: try the live save, then fall back to backups (newest first).
        let Some((txt, _which)) = crate::savesafe::load_with_backups() else {
            return;
        };
        let Ok(sf) = serde_json::from_str::<SaveFile>(&txt) else {
            return;
        };
        if let Some(ps) = sf.pet {
            self.pet.state = ps;
        }
        if let Some(st) = sf.stats {
            self.stats = st;
        }
        // v10: custom themes load BEFORE the theme guard (idx 6+ maps here).
        self.custom_themes = sf.custom_themes;
        // v23: shop themes load BEFORE the theme guard too (idx 100+).
        self.shop_themes = sf.shop_themes;
        if sf.theme_idx < 6 || sf.theme_idx < 6 + self.custom_themes.len() {
            self.theme_idx = sf.theme_idx;
        } else if sf.theme_idx >= crate::theme::SHOP_THEME_BASE {
            // Only allow a shop theme if it was actually bought.
            let owned = self
                .shop_themes
                .get(sf.theme_idx - crate::theme::SHOP_THEME_BASE)
                .copied()
                .unwrap_or(false);
            if owned {
                self.theme_idx = sf.theme_idx;
            }
        }
        self.orchestra = sf.orchestra;
        self.records = sf.records;
        self.serious = sf.serious;
        self.daily = sf.daily;
        // v10: persisted state.
        self.evolution = sf.evolution;
        self.league = sf.league;
        self.history = sf.history;
        self.game2048 = sf.game2048;
        self.last_expr = sf.last_expr;
        // Roll the daily puzzle onto the current day at startup.
        crate::daily::rollover(&mut self.daily, crate::daily::day_number());
        // v10: roll the league onto the current week; sync evolution boops.
        // v11: bank the finished week's points as coins before the reset.
        let banked = self.league.points as i64;
        self.league.rollover(crate::daily::day_number());
        if banked > 0 {
            self.wallet.earn(crate::economy::league_reward(banked));
        }
        self.sync_evolution_boops();
        // v11: settings load + push sound-family gates.
        self.settings = sf.settings;
        self.settings.apply(&mut self.sound);
        for (i, u) in sf.unlocked.into_iter().enumerate() {
            if i < self.achievements.unlocked.len() {
                self.achievements.unlocked[i] = u;
            }
        }
        self.pet.offline_catchup();
        // v11/v12: economy + empire state (was missing: these saved but
        // never restored, silently resetting wallet/tycoon/recipes/jukebox
        // on every restart — fixed in v13).
        self.wallet = sf.wallet;
        self.shop = sf.shop;
        self.tycoon = sf.tycoon;
        self.recipe = sf.recipe;
        self.jukebox = sf.jukebox;
        // v13: bourse + tower defense + rhythm board.
        self.bourse = sf.bourse;
        self.td = sf.td;
        self.rhythm_board = sf.rhythm_board;
        // v14: museum + peely daily life + bourse 2.0.
        self.museum = sf.museum;
        self.peely_life = sf.peely_life;
        self.bourse2 = sf.bourse2;
        // v15: caves + casino + codex.
        self.caves = sf.caves;
        self.casino = sf.casino;
        self.codex = sf.codex;
        // v16: quest board + lab + space program.
        self.quests = sf.quests;
        self.lab = sf.lab;
        self.space = sf.space;
        // v17: scientific mode state (ANS + memory + angle mode persist).
        self.sci = sf.sci;
        self.ans = sf.ans;
        self.memory = sf.memory;
        self.deg_mode = sf.deg_mode;
        self.stack = sf.stack;
        self.match_game = sf.match_game;
        self.challenge = sf.challenge;
        self.blitz = sf.blitz;
        self.bingo = sf.bingo;
        self.match3 = sf.match3;
        self.mines = sf.mines;
        self.breakout = sf.breakout;
        self.pinball = sf.pinball;
        self.blackjack = sf.blackjack;
        // v24: skin guards — keep the owned vector in sync with SKINS, the
        // classic skin is always owned, and only an owned skin may be
        // equipped (locked weather skins fall back to classic).
        self.skin_owned.resize(crate::skins::SKINS.len(), false);
        self.skin_owned[0] = true;
        self.skin_idx = sf.skin_idx.min(crate::skins::SKINS.len() - 1);
        if !self.skin_owned[self.skin_idx] && self.skin_idx != 0 {
            self.skin_idx = 0;
        }
        // v12: credit tycoon offline income (half rate, 8h cap), then
        // re-stamp last_seen for the next session.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        if self.tycoon.last_seen > 0 && now > self.tycoon.last_seen {
            let rate = crate::tycoon::eff_rate(
                &self.tycoon.owned,
                0,
                0,
                self.tycoon.golden_peels,
            );
            let earned = crate::tycoon::offline_earn(now - self.tycoon.last_seen, rate);
            if earned > 0 {
                self.tycoon.bank = self.tycoon.bank.saturating_add(earned);
                self.tycoon.empire_lifetime =
                    self.tycoon.empire_lifetime.saturating_add(earned);
                self.coin_msg = Some(format!(
                    "\u{1f3e0} your empire earned {} coins while you were away!",
                    earned
                ));
            }
        }
        self.tycoon.last_seen = now;
    }

    pub fn save_save(&mut self) {
        let Some(p) = save_path() else { return };
        let sf = SaveFile {
            pet: Some(self.pet.state.clone()),
            stats: Some(self.stats),
            unlocked: self.achievements.unlocked.clone(),
            theme_idx: self.theme_idx,
            orchestra: self.orchestra,
            records: self.records.clone(),
            serious: self.serious,
            daily: self.daily.clone(),
            evolution: self.evolution.clone(),
            league: self.league.clone(),
            history: self.history.clone(),
            custom_themes: self.custom_themes.clone(),
            shop_themes: self.shop_themes.clone(),
            game2048: self.game2048.clone(),
            last_expr: self.last_expr.clone(),
            wallet: self.wallet.clone(),
            shop: self.shop.clone(),
            settings: self.settings.clone(),
            tycoon: {
                // Stamp the save time so offline income can be credited
                // on the next startup.
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                let mut t = self.tycoon.clone();
                t.last_seen = now;
                t
            },
            recipe: self.recipe.clone(),
            jukebox: self.jukebox.clone(),
            bourse: self.bourse.clone(),
            td: self.td.clone(),
            rhythm_board: self.rhythm_board.clone(),
            museum: self.museum.clone(),
            peely_life: self.peely_life.clone(),
            bourse2: self.bourse2.clone(),
            caves: self.caves.clone(),
            casino: self.casino.clone(),
            codex: self.codex.clone(),
            quests: self.quests.clone(),
            lab: self.lab.clone(),
            space: self.space.clone(),
            sci: self.sci,
            ans: self.ans,
            memory: self.memory,
            deg_mode: self.deg_mode,
            stack: self.stack.clone(),
            match_game: self.match_game.clone(),
            challenge: self.challenge.clone(),
            blitz: self.blitz.clone(),
            bingo: self.bingo.clone(),
            match3: self.match3.clone(),
            mines: self.mines.clone(),
            breakout: self.breakout.clone(),
            pinball: self.pinball.clone(),
            blackjack: self.blackjack.clone(),
            skin_idx: self.skin_idx,
            skin_owned: self.skin_owned.clone(),
        };
        if let Ok(txt) = serde_json::to_string(&sf) {
            // v11: rotate backups + atomic write (falls back to plain write
            // if the safe path is unavailable, e.g. no HOME).
            if crate::savesafe::safe_save(&txt).is_err() {
                if let Some(dir) = save_dir() {
                    let _ = std::fs::create_dir_all(&dir);
                }
                let _ = std::fs::write(&p, txt);
            }
        }
        // v9: keep the desktop-pet sync file fresh (pid 0 = keep existing).
        crate::peelypet::write_pet_file(&self.pet.state, 0);
    }
}


