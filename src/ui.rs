// Banana Calc UI: display, keypad, pet row, ticker, physics pile, overlays.
use crate::achv::*;
use crate::app::*;
use crate::audio::*;
use crate::data::*;
use crate::fx::*;
use crate::pet::*;
use crate::pile::*;
use crate::theme::*;
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke};

impl eframe::App for BananaCalc {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keys(&ctx);

        // Pick up fresh stock quotes from the background fetcher.
        let batches: Vec<Batch> = self
            .rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for batch in batches {
            self.weather = batch.weather;
            self.quotes = batch.quotes;
            self.fetched_at = Some(std::time::Instant::now());
        }
        // Monkey announcer: speak once when data first arrives, then every
        // ANNOUNCE_SECS. Muted state silences it.
        if !self.serious && !self.quotes.is_empty() && !self.sound.muted {
            let due = !self.announced
                || self
                    .last_announce
                    .map(|t| t.elapsed().as_secs() >= ANNOUNCE_SECS)
                    .unwrap_or(true);
            if due {
                self.announced = true;
                self.last_announce = Some(std::time::Instant::now());
                announce_monkey(&self.quotes, self.weather.as_ref());
            }
        }
        // Keep the UI awake so fresh ticker data shows without user input.
        ctx.request_repaint_after(std::time::Duration::from_secs(2));

        // Animation timing + state updates.
        let now = std::time::Instant::now();
        let dt = self
            .last_frame
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.016)
            .min(0.05);
        self.last_frame = Some(now);
        // v4: pet idle animation + toast expiry tick every frame.
        self.pet.tick(dt, now);
        self.achievements.prune_toasts(now);
        // v24: live weather unlocks free pinball table skins (fires once).
        {
            let code = self.weather.as_ref().map(|w| w.code);
            if let Some(code) = code {
                if let Some(idx) = crate::skins::check_weather_unlocks(&mut self.skin_owned, code) {
                    let sk = crate::skins::skin(idx);
                    self.achievements.toasts.push(crate::achv::Toast {
                        title: "Weather skin unlocked!",
                        desc: "A free table skin — equip it in the Table Gallery.",
                        icon: sk.icon,
                        start: now,
                    });
                    self.coin_msg = Some(format!("Unlocked {} {}!", sk.icon, sk.name));
                    if !self.sound.muted {
                        crate::orchestra::play_melody(&[523.0, 659.0, 784.0], 80);
                    }
                    self.maybe_save();
                }
            }
        }
        // v18: Banana Stack slides while its hub tab is open and a run is live.
        if crate::v18hub::stack_tick(self, dt) {
            ctx.request_repaint();
        }
        // v19: Memory Match hides mismatched cards after the beat delay.
        if crate::v19hub::match_tick(self) {
            ctx.request_repaint();
        }
        // v20: Daily board midnight rollover + Banana Blitz countdown.
        {
            let today = crate::challenge::today_str();
            if self.challenge.maybe_roll(&today, self.casino.wins) {
                self.maybe_save();
            }
            if self.blitz.running {
                if self.blitz.tick(dt) {
                    // Run ended: pay any new-best bonus exactly once.
                    crate::v20hub::blitz_payout(self);
                }
                ctx.request_repaint(); // keep the timer smooth mid-run
            }
        }
        // v22: Banana Breakout physics while its hub tab is open.
        if crate::v22hub::breakout_tick(self, dt) {
            ctx.request_repaint();
        }
        // v23: Banana Pinball physics while its hub tab is open.
        if crate::v23hub::pinball_tick(self, dt) {
            ctx.request_repaint();
        }
        // v23: bank a hub-run Peel Snake death (the sim itself is stepped by
        // the v8 layer's single global stepper).
        crate::v23hub::snake_bank(self);
        if let Some(rain) = self.rain.as_mut() {
            rain.step(dt);
            if rain.done() {
                self.rain = None;
            }
        }
        if let Some(peel) = self.peel.as_ref() {
            if peel.done() {
                self.peel = None;
            }
        }
        // v6: Banana Rocket — hold R to charge, release to launch.
        {
            let r_held = ctx.input(|i| i.key_down(egui::Key::R));
            let rocket_active = !matches!(self.rocket.phase, crate::rocket::Phase::Idle);
            if r_held {
                self.rocket.begin_charge();
                self.rocket.charge_up(dt);
            } else if self.rocket.phase == crate::rocket::Phase::Charging {
                // Released: launch with whatever charge we built.
                let bounds = egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(360.0, 640.0),
                );
                if self.rocket.launch(bounds) && !self.sound.muted {
                    crate::orchestra::play_whoosh();
                }
            }
            if rocket_active {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            }
            // Advance the rocket physics (flight, trail, sparks, boom).
            let bounds =
                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
            let exploded = self.rocket.step(dt, bounds);
            if exploded && !self.sound.muted {
                crate::orchestra::play_boom();
            }
        }
        // v6 features (weather/haunted/slots) frame stepping.
        crate::v6fx::step_v6(self, &ctx, dt);
        // v7 features (ninja/volcano/market/band/ufo/costume/micro/radio).
        crate::v7fx::step_v7(self, &ctx, dt);
        // v8 features (ask the peel / fishing / butter churn).
        crate::v8fx::step_v8(self, &ctx, dt);
        // v12 features (tycoon income / jukebox playback / wave idle).
        crate::v12fx::step_v12(self, &ctx, dt);
        // v13 features (banana bourse / monkey tower defense / peely rhythm).
        crate::v13fx::step_v13(self, &ctx, dt);
        crate::v14fx::step_v14(self, &ctx, dt);
        // v15 features (banana caves / casino / codex sync).
        crate::v15fx::step_v15(self, &ctx, dt);
        // v16 features (quest board / lab reagents / space colonies).
        crate::v16fx::step_v16(self, &ctx, dt);
        // Hold-to-peel on the = key: pointer held on it for 800 ms.
        let pointer_down = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
        let ppos = ctx.input(|i| i.pointer.latest_pos());
        // (Serious Mode disables hold-to-peel: the = key is just = there.)
        let holding_eq = if self.serious {
            false
        } else {
            match (pointer_down, ppos, self.eq_btn_rect) {
                (true, Some(p), Some(r)) => r.contains(p),
                _ => false,
            }
        };
        if holding_eq {
            if self.eq_hold.is_none() {
                self.eq_hold = Some(std::time::Instant::now());
            }
        } else if let Some(t) = self.eq_hold.take() {
            if t.elapsed() >= std::time::Duration::from_millis(800) && self.peel.is_none() {
                self.start_peel();
                self.peel_click_blocked = true;
            }
        }
        if self.rain.is_some() || self.peel.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        // Guided tour (BANANA_CALC_DEMO=tour): the whole show on a timeline,
        // timed from the first frame so a screen recording catches every beat.
        if let Some(start) = self.tour_start {
            let t = start.elapsed().as_secs_f32();
            ctx.request_repaint_after(std::time::Duration::from_millis(66));
            match self.tour_step {
                0 if t >= 4.0 => {
                    // banana-ize 42
                    self.display = "42".into();
                    self.banana_mode = true;
                    self.sound.play();
                    self.tour_step = 1;
                    eprintln!("[tour] step 0 at t={:.2}", t);
                }
                1 if t >= 9.5 => {
                    // banana rain
                    self.clear();
                    self.banana_mode = false;
                    self.rain = Some(Rain::new());
                    self.tour_step = 2;
                    eprintln!("[tour] step 1 at t={:.2}", t);
                }
                2 if t >= 16.0 => {
                    // peel mode (fact reveal; now lasts 4.6 s)
                    self.start_peel();
                    self.tour_step = 3;
                    eprintln!("[tour] step 2 at t={:.2}", t);
                }
                3 if t >= 21.3 => {
                    // 5 / 0 = : slide whistle + monkey
                    self.clear();
                    self.digit('5');
                    self.set_op(Op::Div);
                    self.digit('0');
                    self.equals();
                    self.tour_step = 4;
                    eprintln!("[tour] step 3 at t={:.2}", t);
                }
                4 if t >= 25.2 => {
                    // back to normal for the weather ticker outro
                    self.clear();
                    self.tour_step = 5;
                    eprintln!("[tour] step 4 at t={:.2}", t);
                }
                _ => {}
            }
        }

        // Screen shake on equals: content wiggles inside the static panel.
        let mut shake_dx = 0.0;
        let mut shake_dy = 0.0;
        if let Some(start) = self.shake_start {
            let e = start.elapsed().as_secs_f32();
            let (dur, amp) = if self.shake_strong {
                (0.7, 11.0)
            } else {
                (0.45, 5.0)
            };
            if e < dur {
                let decay = 1.0 - e / dur;
                shake_dx = (e * 47.0).sin() * amp * decay;
                shake_dy = (e * 39.0).cos() * amp * 0.5 * decay;
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            } else {
                self.shake_start = None;
            }
        }
        // Ripeness: the panel browns as the calc gets neglected.
        let ripe = self.ripeness();
        let ripe_smooth = ripe * ripe * (3.0 - 2.0 * ripe);
        // v5: active theme (DISCO animates every frame).
        // v9: Serious Mode swaps in the slate palette instead.
        let th = if self.serious {
            crate::serious::theme()
        } else if self.theme_idx >= 6 {
            // v10: a custom theme forged in the Theme Forge (idx 6+ maps to
            // custom_themes; fall back to classic if the index is stale).
            match self.custom_themes.get(self.theme_idx - 6) {
                Some(ct) => ct.to_theme(),
                None => theme_for(self.theme_idx, now, self.disco_start),
            }
        } else {
            theme_for(self.theme_idx, now, self.disco_start)
        };
        // v19: high-contrast accessibility mode boosts every theme's text.
        let th = if self.settings.high_contrast {
            crate::contrast::boost_contrast(&th)
        } else {
            th
        };
        let panel_fill = panel_fill(&th, ripe_smooth);
        // DISCO keeps the UI awake so the colors actually cycle.
        if self.theme_idx == 5 {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        let m = |base: f32, d: f32| (base + d).round().clamp(0.0, 24.0) as i8;
        let panel_frame = egui::Frame::new()
            .fill(panel_fill)
            .inner_margin(egui::Margin {
                left: m(14.0, shake_dx),
                right: m(14.0, -shake_dx),
                top: m(14.0, shake_dy),
                bottom: m(14.0, -shake_dy),
            });
        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                // v9: Serious Mode takes over the whole panel — minimal slate
                // UI, no badges, no overlays, no nonsense.
                if !self.demo_done
                    && std::env::var("BANANA_CALC_DEMO").ok().as_deref() == Some("serious")
                {
                    self.demo_done = true;
                    self.serious = true;
                }
                if self.serious {
                    crate::serious::draw_serious_ui(ui, self);
                    return;
                }
                // Theme-aware palette: lowercase locals hold the active
                // theme; the UI body below uses them in place of the classic
                // color constants.
                let t_banana = th.banana;
                let t_banana_dark = th.banana_dark;
                let t_text = th.text;
                let t_text_dim = th.text_dim;
                let t_cream = th.cream;
                let t_display_bg = th.display_bg;
                let t_tip = th.tip;
                let panel_area = ui.available_rect_before_wrap();

                // v7: ninja slicing via pointer drag (needs panel_area).
                crate::v7fx::ninja_input(self, &ctx, panel_area);

                // Ripeness spots: brown freckles appear as the calc overripens.
                if ripe > 0.30 {
                    let strength = (ripe - 0.30) / 0.70;
                    let n = (strength * 34.0) as usize + 4;
                    let alpha = (strength * 170.0) as u8;
                    let mut seed = 0x51ed1234u32;
                    let mut lcg = move || {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        (seed >> 8) as f32 / 16777216.0
                    };
                    for _ in 0..n {
                        let pos = egui::pos2(
                            panel_area.min.x + 10.0 + lcg() * (panel_area.width() - 20.0),
                            panel_area.min.y + 10.0 + lcg() * (panel_area.height() - 20.0),
                        );
                        let r = 3.0 + lcg() * 6.0;
                        ui.painter().circle_filled(
                            pos,
                            r,
                            Color32::from_rgba_unmultiplied(74, 50, 18, alpha),
                        );
                    }
                }

                // Screenshot/demo hooks: banana|rain|peel|streak|ripe|confetti|tour.
                if !self.demo_done {
                    self.demo_done = true;
                    match std::env::var("BANANA_CALC_DEMO").ok().as_deref() {
                        Some("banana") => {
                            self.display = "42".into();
                            self.banana_mode = true;
                        }
                        Some("rain") => {
                            self.rain = Some(Rain::new());
                        }
                        Some("peel") => {
                            self.start_peel();
                        }
                        Some("streak") => {
                            self.display = "128".into();
                            self.streak = 7;
                        }
                        Some("ripe") => {
                            self.ripe_reset = std::time::Instant::now()
                                - std::time::Duration::from_secs(300);
                        }
                        Some("confetti") => {
                            self.rain = Some(Rain::burst());
                        }
                        Some("tour") => {
                            self.tour_start = Some(std::time::Instant::now());
                            eprintln!("[tour] start");
                        }
                        // v17: scientific mode, expression mid-typing.
                        Some("sci") => {
                            self.sci = true;
                            self.deg_mode = true;
                            self.memory = 42.0;
                            self.expr_buf =
                                "(2+3)\u{00d7}4^2\u{2212}sqrt(16)\u{00f7}2!+10%".into();
                            self.display = self.expr_buf.clone();
                            self.fresh = false;
                            self.streak = 3;
                        }
                        // v17: scientific mode inside Serious Mode.
                        Some("sciall") => {
                            self.serious = true;
                            self.sci = true;
                            self.deg_mode = true;
                            self.memory = 42.0;
                            self.expr_buf =
                                "(2+3)\u{00d7}4^2\u{2212}sqrt(16)\u{00f7}2!+10%".into();
                            self.display = self.expr_buf.clone();
                            self.fresh = false;
                        }
                        // v18: Banana Stack mid-run (hub, Stack tab), frozen
                        // for a clean capture pose.
                        Some("stack") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v18hub::STACK_TAB;
                            self.stack.best = 18;
                            self.stack.reset();
                            // Four clean peels, then a slight alternating wobble
                            // so the tower reads as hand-played.
                            for _ in 0..4 {
                                self.stack.active_x = self.stack.top().center;
                                self.stack.drop();
                            }
                            for &w in &[12.0f32, -12.0, 12.0] {
                                let c = self.stack.top().center;
                                self.stack.active_x =
                                    (c + w).clamp(30.0, crate::stacker::PLAY_W - 30.0);
                                self.stack.drop();
                            }
                            // Park the sliding banana off-center, then freeze.
                            self.stack.active_x = crate::stacker::PLAY_W / 2.0 + 45.0;
                            self.stack.frozen = true;
                        }
                        // v19: Memory Match mid-run (hub, Match tab).
                        Some("match") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v19hub::MATCH_TAB;
                            self.match_game = crate::matchgame::MatchGame::new(42);
                            self.match_game.best_moves = Some(14);
                            // Pose: one matched pair + one card flipped.
                            let (partner, free) = {
                                let g = &self.match_game;
                                let p = (1..crate::matchgame::CARDS)
                                    .find(|&i| g.cards[i].pair == g.cards[0].pair)
                                    .unwrap();
                                let f = (0..crate::matchgame::CARDS)
                                    .find(|&i| i != 0 && i != p)
                                    .unwrap();
                                (p, f)
                            };
                            self.match_game.flip(0);
                            self.match_game.flip(partner);
                            self.match_game.flip(free);
                        }
                        // v20: Daily Challenge board mid-progress (hub, Daily tab).
                        Some("board") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v20hub::DAILY_TAB;
                            let today = crate::challenge::today_str();
                            let mut board =
                                crate::challenge::ChallengeBoard::fresh(&today, 3);
                            board.today.calcs = 14;
                            board.today.peels = 5;
                            board.today.stack_best = 6;
                            board.today.match_wins = 1;
                            board.streak = 2;
                            board.best_streak = 5;
                            board.total_claimed = 2;
                            board.last_claim_day =
                                crate::challenge::yesterday_str(&today);
                            // Guarantee challenges 0 and 2 are complete;
                            // challenge 2 also shows the claimed state.
                            for i in [0usize, 2] {
                                let (kind, goal) =
                                    (board.challenges[i].kind, board.challenges[i].goal);
                                match kind {
                                    crate::challenge::Kind::Calcs => {
                                        board.today.calcs = goal;
                                    }
                                    crate::challenge::Kind::Peels => {
                                        board.today.peels = goal;
                                    }
                                    crate::challenge::Kind::StackRun => {
                                        board.today.stack_best = goal;
                                    }
                                    crate::challenge::Kind::MatchWin => {
                                        board.today.match_wins = goal;
                                    }
                                    crate::challenge::Kind::CasinoWins => {
                                        self.casino.wins =
                                            board.today.casino_baseline + goal;
                                    }
                                }
                            }
                            board.challenges[2].claimed = true;
                            self.challenge = board;
                        }
                        // v20: Banana Blitz mid-run (hub, Blitz tab).
                        Some("blitz") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v20hub::BLITZ_TAB;
                            self.blitz.best = 84;
                            self.blitz.start(20261223);
                            self.blitz.tick(6.0);
                            // One correct answer (streak 1), then a partial
                            // second answer in the buffer.
                            let ans = self.blitz.question.answer().to_string();
                            for ch in ans.chars() {
                                self.blitz.push_digit(ch);
                            }
                            let _ = self.blitz.submit();
                            let next = self.blitz.question.answer().to_string();
                            for ch in next.chars().take(2) {
                                self.blitz.push_digit(ch);
                            }
                        }
                        // v21: Banana Bingo mid-card (hub, Bingo tab).
                        Some("bingo") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v21hub::BINGO_TAB;
                            self.bingo.new_card(crate::v21hub::daily_seed());
                            self.bingo.cards_played = 3;
                            self.bingo.best_lines = 7;
                            self.bingo.blackouts = 1;
                            self.bingo.lifetime_lines = 19;
                            // Pose: top row + left column nearly complete
                            // (they share the top-left square), plus a few
                            // balls drawn. Marked by hand for the pose; the
                            // line counter is synced to match.
                            for col in 0..crate::bingo::GRID {
                                self.bingo.marked[0][col] = true;
                            }
                            for r in 0..crate::bingo::GRID {
                                self.bingo.marked[r][0] = true;
                            }
                            for _ in 0..6 {
                                let _ = self.bingo.draw_ball();
                            }
                            self.bingo.lines = self.bingo.line_count();
                        }
                        // v21: Banana Match-3 mid-game (hub, Match3 tab).
                        Some("match3") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v21hub::MATCH3_TAB;
                            crate::v21hub::clear_match3_selection();
                            self.match3.best = 1450;
                            self.match3.games = 4;
                            self.match3.best_cascade = 3;
                            self.match3.start(20261223);
                            // Play a few legal swaps so the board looks lived-in.
                            for _ in 0..3 {
                                let mut played = false;
                                'outer: for r in 0..crate::match3::H {
                                    for col in 0..crate::match3::W {
                                        for &(dr, dc) in
                                            [(0usize, 1usize), (1usize, 0)]
                                                .iter()
                                        {
                                            let br = r + dr;
                                            let bc = col + dc;
                                            if br >= crate::match3::H
                                                || bc >= crate::match3::W
                                            {
                                                continue;
                                            }
                                            let mut probe =
                                                self.match3.board.clone();
                                            if probe.try_swap(
                                                (r, col),
                                                (br, bc),
                                            ) {
                                                self.match3
                                                    .swap((r, col), (br, bc));
                                                played = true;
                                                break 'outer;
                                            }
                                        }
                                    }
                                }
                                if !played {
                                    break;
                                }
                            }
                        }
                        // v22: Banana Minesweeper mid-game (hub, Mines tab).
                        Some("mines") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v22hub::MINES_TAB;
                            self.mines.games = 6;
                            self.mines.wins = 2;
                            self.mines.best_moves = Some(21);
                            self.mines.new_game(20261223);
                            // Open a realistic patch of the field (safe cells
                            // only, so the run stays in play).
                            let mut opened = 0;
                            for i in 0..crate::mines::W * crate::mines::H {
                                if opened >= 13 {
                                    break;
                                }
                                if !self.mines.cells[i].revealed
                                    && !self.mines.cells[i].mine
                                    && !self.mines.cells[i].flagged
                                {
                                    if let Some(res) = self.mines.reveal(i) {
                                        opened += res.flooded;
                                    }
                                }
                            }
                            // Plant two suspicion flags on hidden squares.
                            let mut flagged = 0;
                            for i in (0..crate::mines::W * crate::mines::H).rev() {
                                if flagged >= 2 {
                                    break;
                                }
                                if !self.mines.cells[i].revealed
                                    && !self.mines.cells[i].flagged
                                {
                                    let _ = self.mines.toggle_flag(i);
                                    flagged += 1;
                                }
                            }
                        }
                        // v22: Banana Breakout mid-run (hub, Breakout tab).
                        Some("breakout") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v22hub::BREAKOUT_TAB;
                            self.breakout.best = 640;
                            self.breakout.games = 3;
                            self.breakout.wins = 1;
                            self.breakout.new_game(20261223);
                            // Launch and keep the paddle under the ball so the
                            // run stays alive while it chews through bricks.
                            // If the ball drops, relaunch; stop once enough
                            // bricks are gone and the ball is mid-flight.
                            self.breakout.launch();
                            let start_left = self.breakout.bricks_left();
                            for _ in 0..600 {
                                if self.breakout.state
                                    == crate::breakout::State::Ready
                                {
                                    self.breakout.launch();
                                }
                                if self.breakout.state
                                    != crate::breakout::State::Playing
                                {
                                    break;
                                }
                                self.breakout
                                    .set_paddle(self.breakout.ball_x);
                                self.breakout.tick(0.016);
                                let cleared =
                                    start_left - self.breakout.bricks_left();
                                if cleared >= 6
                                    && self.breakout.ball_y < 120.0
                                {
                                    break;
                                }
                            }
                        }
                        // v23: Banana Pinball mid-game (hub, Pinball tab).
                        Some("pinball") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v23hub::PINBALL_TAB;
                            self.pinball.best = 512;
                            self.pinball.games = 4;
                            self.pinball.new_game(20261223);
                            self.pinball.jackpots = 1;
                            self.pinball.launch();
                            // Fly the ball into the playfield, tapping the
                            // flippers to keep it alive, until it has scored
                            // and is bouncing mid-table. Then hold the pose.
                            for frame in 0..400 {
                                if self.pinball.state == crate::pinball::State::Ready {
                                    self.pinball.launch();
                                }
                                if self.pinball.state != crate::pinball::State::Playing {
                                    break;
                                }
                                let tap = (frame / 12) % 2 == 0;
                                self.pinball.hold_left(tap);
                                self.pinball.hold_right(!tap);
                                self.pinball.tick(0.016);
                                if self.pinball.score >= 75
                                    && self.pinball.ball_y < 150.0
                                    && self.pinball.ball_y > 40.0
                                {
                                    break;
                                }
                            }
                            self.pinball.hold_left(false);
                            self.pinball.hold_right(false);
                            // Freeze the posed frame so the live tick can't
                            // drain the ball before the screenshot lands.
                            self.demo_pinball_frozen = true;
                        }
                        // v23: public Peel Snake mid-run (hub, Snake tab).
                        Some("snake") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v23hub::SNAKE_TAB;
                            self.snake.games = 3;
                            self.snake.best = Some(9);
                            self.snake.new_game(20261223);
                            // Pose a tidy mid-run S-curve for the capture and
                            // freeze it so the pose holds while we screenshot.
                            self.snake.body = vec![
                                (4, 2),
                                (3, 2),
                                (2, 2),
                                (2, 3),
                                (2, 4),
                                (3, 4),
                                (4, 4),
                            ];
                            self.snake.dir = crate::snake::Dir::Right;
                            self.snake.food = (7, 6);
                            self.snake.score = 5;
                            self.snake.frozen = true;
                            self.snake_hub = false;
                            self.snake_just_died = false;
                        }
                        // v24: Peel-jack mid-hand (hub, Peel-jack tab).
                        Some("blackjack") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v24hub::PEELJACK_TAB;
                            self.wallet.coins = 250;
                            self.blackjack.new_game(20261229);
                            self.blackjack.bet = 10;
                            // Pose a tidy mid-hand: 10\u{2660} 9\u{2665} vs a hidden-ish dealer.
                            self.blackjack.player = vec![(10, 0), (9, 1)];
                            self.blackjack.dealer = vec![(13, 2), (4, 3)];
                            self.blackjack.pos = 4;
                            self.blackjack.state = crate::blackjack::State::Player;
                            self.blackjack.games = 6;
                            self.blackjack.wins = 3;
                            self.blackjack.blackjacks = 1;
                            self.blackjack.streak = 2;
                            self.blackjack.best_streak = 4;
                        }
                        // v24: Table Gallery with a bought skin (hub, Gallery tab).
                        Some("gallery") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v24hub::GALLERY_TAB;
                            self.wallet.coins = 100;
                            self.skin_owned[1] = true;
                            self.skin_idx = 1;
                        }
                        // v24: Peely's Den mid-visit (hub, Den tab).
                        Some("den") => {
                            self.show_v10hub = true;
                            self.v10hub_tab = crate::v24hub::DEN_TAB;
                            self.pet.state.happiness = 0.85;
                            self.pet.state.hunger = 0.2;
                            self.pet.state.ripeness = 0.55;
                            self.pet
                                .say("welcome to my den! \u{1f34c}", std::time::Instant::now());
                        }
                        // v24: command palette open (hub, search panel).
                        Some("palette") => {
                            self.show_v10hub = true;
                            self.palette_open = true;
                            self.palette_query = String::new();
                        }
                        // v19: high-contrast mode over the sci keypad.
                        Some("contrast") => {
                            self.settings.high_contrast = true;
                            self.sci = true;
                            self.deg_mode = true;
                            self.expr_buf =
                                "(2+3)\u{00d7}4^2\u{2212}sqrt(16)\u{00f7}2!+10%".into();
                            self.display = self.expr_buf.clone();
                            self.fresh = false;
                        }
                        Some("pet") => {
                            self.pet.state.happiness = 0.92;
                            self.pet.state.hunger = 0.08;
                            self.pet.state.ripeness = 0.3;
                            self.pet.say("hey friend! \u{1f34c}", std::time::Instant::now());
                        }
                        Some("pile") => {
                            for k in 0..14 {
                                self.pile.spawn((k as f64 + 1.0) * 37.0);
                            }
                            self.stats.pile_max = self.stats.pile_max.max(self.pile.len());
                        }
                        Some("trophy") => {
                            self.stats.calcs = 42;
                            self.stats.max_streak = 12;
                            self.stats.div_zero = 6;
                            self.stats.peels = 11;
                            self.stats.banana_izes = 30;
                            self.stats.rains = 3;
                            self.stats.confetti = 2;
                            self.stats.feeds = 4;
                            self.stats.pets = 30;
                            self.stats.max_result = 2_000_000.0;
                            self.stats.million = 1;
                            self.stats.negative = 1;
                            self.stats.voice_on = 1;
                            self.stats.pile_max = 25;
                            self.achievements.check(&self.stats, std::time::Instant::now());
                            self.achievements.toasts.clear();
                            self.show_trophies = true;
                        }
                        // v5: theme shop / disco / konami demo hooks.
                        Some("themes") => {
                            self.stats.calcs = 150;
                            self.stats.peels = 6;
                            self.stats.div_zero = 5;
                            self.stats.max_result = 1_500_000.0;
                            self.theme_idx = 1;
                            self.show_themes = true;
                        }
                        Some("disco") => {
                            self.theme_idx = 5;
                            self.disco_start = std::time::Instant::now();
                        }
                        Some("orchestra") => {
                            self.orchestra = true;
                            if !self.sound.muted {
                                crate::orchestra::play_melody(
                                    &crate::orchestra::melody(),
                                    180,
                                );
                            }
                        }
                        // v5: konami demo hooks — apply the real codes.
                        Some("reverse") => {
                            let code = crate::konami::CODES
                                .iter()
                                .find(|c| c.effect == crate::konami::Effect::ReverseGravity)
                                .unwrap();
                            self.apply_secret(code);
                            for k in 0..10 {
                                self.pile.spawn((k as f64 + 1.0) * 25.0);
                            }
                        }
                        Some("mega") => {
                            let code = crate::konami::CODES
                                .iter()
                                .find(|c| c.effect == crate::konami::Effect::MegaBanana)
                                .unwrap();
                            self.apply_secret(code);
                            for k in 0..8 {
                                self.pile.spawn((k as f64 + 1.0) * 40.0);
                            }
                        }
                        Some("tiny") => {
                            let code = crate::konami::CODES
                                .iter()
                                .find(|c| c.effect == crate::konami::Effect::TinyBanana)
                                .unwrap();
                            self.apply_secret(code);
                            for k in 0..12 {
                                self.pile.spawn((k as f64 + 1.0) * 30.0);
                            }
                        }
                        // v6: banana rocket demo — launch at full charge.
                        Some("rocket") => {
                            self.rocket.phase = crate::rocket::Phase::Charging;
                            self.rocket.charge = 1.0;
                            let bounds =
                                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                            self.rocket.launch(bounds);
                            if !self.sound.muted {
                                crate::orchestra::play_whoosh();
                            }
                        }
                        // v6: force a snowy thunderstorm for weather screenshots.
                        Some("weather") => {
                            self.weather = Some(crate::data::Weather {
                                temp: 28.0,
                                feels: 20.0,
                                wind: 34.0,
                                code: 95, // thunderstorm
                            });
                            self.snow.top_up(
                                70,
                                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0)),
                            );
                            // Pre-fall the flakes so they're spread down the panel.
                            let b = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                            for _ in 0..40 {
                                self.snow.step(0.05, 0.0, b);
                            }
                            self.lightning.flash = 1.0;
                            self.lightning.next_in = 5.0;
                            self.demo_flash = true;
                            for k in 0..10 {
                                self.pile.spawn((k as f64 + 1.0) * 25.0);
                            }
                        }
                        // v6: rigged jackpot spin for a slots screenshot.
                        Some("slots") => {
                            self.display = "500".to_string();
                            self.slots.spin();
                            self.slots.final_reels = [0, 0, 0];
                            self.slots.t = crate::slots::STOP_AT[2] + 0.1;
                        }
                        // v6: summon the ghosts for a haunted screenshot.
                        Some("haunted") => {
                            self.haunted = true;
                            let b = egui::Rect::from_min_size(
                                egui::pos2(0.0, 0.0),
                                egui::vec2(360.0, 640.0),
                            );
                            self.ghosts.top_up(5, b);
                            // Pre-drift so ghosts are spread across the panel.
                            for i in 0..60 {
                                self.ghosts.step(0.05, i as f32 * 0.05, b);
                            }
                            // Fire a whisper shortly after launch (audio demo).
                            self.ghosts.next_whisper = 0.6;
                        }
                        // v6: Peely mid-answer for a talk-to-Peely screenshot.
                        Some("peely") => {
                            let mut seed = 0x5eedu32;
                            let a =
                                crate::peely::answer("peely, what is the meaning of life?", &mut seed);
                            self.chat_open = true;
                            self.chat_input = "what is the meaning of life?".to_string();
                            self.chat_answer = Some((a, std::time::Instant::now()));
                        }
                        // v6: frozen mid-explosion for a reliable boom screenshot.
                        Some("rocketboom") => {
                            let bounds =
                                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                            self.rocket.demo_boom(bounds);
                            if !self.sound.muted {
                                crate::orchestra::play_boom();
                            }
                        }
                        // ---- v7 demo hooks ----
                        Some("ninja") => {
                            let bounds =
                                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                            self.ninja.active = true;
                            for _ in 0..5 {
                                self.ninja.launch(bounds);
                            }
                        }
                        Some("volcano") => {
                            // armed: erupt() fires on the next frame once the
                            // display rect is known.
                            self.volcano.armed = true;
                        }
                        Some("market") => {
                            self.show_market = true;
                            // Two starter buys with the default 100 peel coins.
                            self.market.buy();
                            self.market.buy();
                        }
                        Some("band") => {
                            self.band.enabled = true;
                        }
                        Some("ufo") => {
                            let bounds =
                                egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0));
                            self.ufo.visit(bounds);
                        }
                        Some("costume") => {
                            self.costume.worn = Some(3); // crown
                        }
                        Some("micro") => {
                            self.micro.open = true;
                        }
                        Some("radio") => {
                            self.radio.on = true;
                            self.radio.track = 0;
                        }
                        Some("v7sound") => {
                            // Scheduled v7 sound suite for the mic recording.
                            self.demo_suite = true;
                        }
                        Some("v8sound") => {
                            // Scheduled v8 sound suite for the mic recording.
                            self.demo_suite_v8 = true;
                        }
                        Some("v9sound") => {
                            // Scheduled v9 sound suite for the mic recording.
                            self.demo_suite_v9 = true;
                        }
                        Some("v10sound") => {
                            // Scheduled v10 sound suite for the mic recording.
                            self.demo_suite_v10 = true;
                        }
                        Some("askpeel") => {
                            // Ask the Peel demo: typed question, reading in flight.
                            self.display = "should I launch v8?".into();
                            crate::v8fx::ask_trigger(self);
                        }
                        Some("fishing") => {
                            // Deterministic waiting scene for the screenshot.
                            self.show_fishing = true;
                            self.fishing.phase = crate::fishing::FishPhase::Waiting;
                            self.fishing.wait_len = 999.0;
                            self.fishing.timer = 999.0;
                            self.fishing.bob_t = 0.0;
                        }
                        Some("butter") => {
                            // Mid-churn butter scene for the screenshot.
                            self.show_butter = true;
                            self.butter.phase = crate::butter::ButterPhase::Churning;
                            self.butter.progress = 0.72;
                            self.butter.mashes = 8;
                            self.butter.wobble = 1.0;
                        }
                        Some("talkback") => {
                            // Talkback scene: a roast already on the tongue.
                            self.display = "0".into();
                            if let Some(line) = self.talkback.on_div_zero() {
                                let line = line.to_string();
                                self.pet.say(&line, std::time::Instant::now());
                            }
                        }
                        Some("hof") => {
                            // Hall of Fame with a little history behind it.
                            self.records.note_catch("Golden Banana", 2);
                            self.records.note_catch("Peely Kraken", 3);
                            self.records.note_butter();
                            self.records.note_butter();
                            self.records.note_question();
                            self.stats.max_streak = 23;
                            self.stats.max_result = 4_200_000.0;
                            self.show_hof = true;
                        }
                        Some("monkeys") => {
                            // Monkey Swarm mid-raid.
                            self.swarm.raid(crate::monkeys::RAID_SIZE);
                            for _ in 0..30 {
                                self.swarm.step(0.05);
                            }
                        }
                        Some("garden") => {
                            // Garden with plants at various stages.
                            self.show_garden = true;
                            self.garden.plant(0);
                            self.garden.plant(1);
                            self.garden.plant(2);
                            self.garden.plots[1].stage = crate::garden::Stage::Shoot;
                            self.garden.plots[2].stage = crate::garden::Stage::Banana;
                            self.garden.plots[0].water = 4.0;
                            self.garden.plots[1].water = 4.0;
                            self.garden.harvested = 6;
                        }
                        Some("daily") => {
                            // Daily Puzzle window open, mid-streak, one guess in.
                            self.show_daily = true;
                            self.daily_need_focus = true;
                            self.daily.streak = 3;
                            self.daily.best_streak = 5;
                            self.daily.total_solved = 3;
                            self.daily.attempts = 1;
                            self.daily.solved_today = false;
                            self.daily.last_day = crate::daily::day_number();
                            self.daily.last_guess = "7".to_string();
                        }
                        Some("snake") => {
                            // Peel Snake mid-run: a few steps in, mid-board,
                            // then frozen so the capture pose holds.
                            self.snake.reset();
                            for _ in 0..4 {
                                self.snake.step(crate::snake::STEP_SECS);
                            }
                            self.snake.frozen = true;
                        }
                        Some("boss") => {
                            // Boss arena: mid-fight against the first boss.
                            self.show_boss = true;
                            self.boss.start(0);
                            self.boss.hp = 38;
                            self.boss.mash = 4;
                            self.boss.stamina = 72.0;
                        }
                        // ---- v10 hub demo hooks ----
                        Some("v10hub") | Some("2048") => {
                            // Peely 2048 mid-game: a board with a big 128 in it.
                            self.show_v10hub = true;
                            self.v10hub_tab = 0;
                            let g = &mut self.game2048;
                            g.cells = [0i64; 16];
                            g.cells[0] = 2;
                            g.cells[1] = 2;
                            g.cells[3] = 64;
                            g.cells[5] = 2;
                            g.cells[6] = 4;
                            g.cells[9] = 8;
                            g.cells[10] = 16;
                            g.cells[12] = 128;
                            g.score = 420;
                            g.best = 1024;
                            g.merges = 12;
                        }
                        Some("timemachine") => {
                            // Banana Time Machine: four entries, oldest first.
                            self.show_v10hub = true;
                            self.v10hub_tab = 1;
                            let now = crate::pet::now_ms() / 1000;
                            self.history.record("9 / 0", "Div by zero!", now - 600, 1);
                            self.history.record("100 - 1", "99", now - 300, 2);
                            self.history.record("6 * 7", "42", now - 120, 0);
                            self.history.record("2 + 2", "4", now - 30, 0);
                        }
                        Some("forge") => {
                            // Theme Forge with the sunset starter loaded.
                            self.show_v10hub = true;
                            self.v10hub_tab = 2;
                            self.forge_edit = Some(crate::forge::CustomTheme::starter());
                        }
                        Some("league") => {
                            // Weekly League: mid-week, Gold tier, 34 points.
                            self.show_v10hub = true;
                            self.v10hub_tab = 3;
                            self.league.week = crate::league::week_of(crate::daily::day_number());
                            self.league.tier = 1;
                            self.league.points = 34;
                        }
                        Some("evolution") => {
                            // Peely Evolution: Prime stage, well-fed.
                            self.show_v10hub = true;
                            self.v10hub_tab = 4;
                            self.evolution.xp = 180;
                            self.evolution.boops = 40;
                            self.evolution.puzzles_solved = 6;
                            self.evolution.feedings = 3;
                        }
                        Some("card") => {
                            // Banana Card Studio: a 42 card in the preview.
                            self.show_v10hub = true;
                            self.v10hub_tab = 5;
                            self.display = "42".into();
                            self.last_expr = "6 * 7".into();
                            self.streak = 7;
                        }
                        // ---- v11 demo hooks ----
                        Some("v11") | Some("shop") => {
                            // Banana Coin Shop: a healthy purse, one title owned.
                            self.show_v10hub = true;
                            self.v10hub_tab = 6;
                            self.wallet.coins = 320;
                            self.wallet.lifetime = 875;
                            self.wallet.spent = 555;
                            self.shop.titles.push("Golden Peely".into());
                            self.shop.active_title = "Golden Peely".into();
                            self.shop.boxes_bought = 2;
                            self.coin_msg = Some("+42 coins for 6 * 7".into());
                        }
                        Some("forecast") => {
                            // Banana Weather: a fine day for snacking.
                            // ( temps are °F app-wide; 70°F = 21°C = Peely Perfect )
                            self.show_v10hub = true;
                            self.v10hub_tab = 7;
                            self.weather = Some(crate::data::Weather {
                                temp: 70.0,
                                feels: 68.0,
                                wind: 6.0,
                                code: 1,
                            });
                        }
                        Some("settings") => {
                            // Settings panel.
                            self.show_v10hub = true;
                            self.v10hub_tab = 8;
                        }
                        Some("v11sound") => {
                            // Scheduled v11 sound suite for the mic recording.
                            self.demo_suite_v11 = true;
                        }
                        // ---- v12 demo hooks ----
                        Some("v12") | Some("tycoon") => {
                            // Banana Tycoon: a small but humming empire.
                            self.show_v10hub = true;
                            self.v10hub_tab = 9;
                            self.wallet.coins = 2500;
                            self.wallet.lifetime = 6100;
                            self.tycoon.owned = [3, 1, 0, 0, 0, 0];
                            self.tycoon.bank = 137;
                            self.tycoon.empire_lifetime = 5000;
                            self.tycoon.prestiges = 1;
                            self.tycoon.golden_peels = 1;
                        }
                        Some("recipe") => {
                            // Recipe Book: a stocked pantry, two recipes found.
                            self.show_v10hub = true;
                            self.v10hub_tab = 10;
                            use crate::recipe::Ingredient;
                            self.recipe.pantry.add(Ingredient::Banana, 8);
                            self.recipe.pantry.add(Ingredient::Butter, 3);
                            self.recipe.pantry.add(Ingredient::Kelp, 2);
                            self.recipe.pantry.add(Ingredient::Golden, 1);
                            self.recipe.pantry.add(Ingredient::Pearl, 1);
                            self.recipe.pantry.add(Ingredient::Sneaker, 1);
                            self.recipe.discovered[0] = true;
                            self.recipe.cooked[0] = 3;
                            self.recipe.discovered[1] = true;
                            self.recipe.cooked[1] = 1;
                            self.recipe.kitchen_lifetime = 250;
                            self.coin_msg = Some("\u{1f373} recipe cooked! +60 coins".into());
                        }
                        Some("jukebox") => {
                            // Peely Jukebox: two saved tunes + a draft.
                            self.show_v10hub = true;
                            self.v10hub_tab = 11;
                            self.jukebox.queue.push(crate::jukebox::Song {
                                name: "Banana Anthem".into(),
                                notes: vec![0, 2, 4, 5, 4, 2, 1, 0],
                            });
                            self.jukebox.queue.push(crate::jukebox::Song {
                                name: "Peel Winds".into(),
                                notes: vec![4, 4, 5, 6, 5, 4],
                            });
                            for n in [0usize, 2, 4] {
                                let _ = self.jukebox.add_note(n);
                            }
                            self.jukebox.name_buf = "My Peely Tune".into();
                        }
                        Some("v12sound") => {
                            // Scheduled v12 sound suite for the mic recording.
                            self.demo_suite_v12 = true;
                        }
                        // ---- v13 demo hooks ----
                        Some("bourse") => {
                            // Banana Bourse: a live portfolio mid-trade.
                            self.show_v10hub = true;
                            self.v10hub_tab = 12;
                            self.wallet.coins = 1800;
                            self.wallet.lifetime = 9000;
                            let _ = self.bourse.buy(0, &mut self.wallet);
                            let _ = self.bourse.buy(0, &mut self.wallet);
                            let _ = self.bourse.buy(2, &mut self.wallet);
                            let _ = self.bourse.buy(3, &mut self.wallet);
                            for _ in 0..12 {
                                self.bourse.tick(1.0);
                            }
                        }
                        Some("td") => {
                            // Monkey Tower Defense: two lanes fortified.
                            self.show_v10hub = true;
                            self.v10hub_tab = 13;
                            self.wallet.coins = 900;
                            self.wallet.lifetime = 4000;
                            self.td.wave = 3;
                            self.td.best_wave = 3;
                            self.td.score = 340;
                            self.td.kills = 34;
                            let _ = self.td.place_paid(
                                1, 2, crate::td::TowerKind::Slinger, &mut self.wallet,
                            );
                            let _ = self.td.place_paid(
                                2, 1, crate::td::TowerKind::Butter, &mut self.wallet,
                            );
                            let _ = self.td.place_paid(
                                3, 3, crate::td::TowerKind::Cannon, &mut self.wallet,
                            );
                        }
                        Some("rhythm") => {
                            // Peely Rhythm Game: idle picker + a board to beat.
                            self.show_v10hub = true;
                            self.v10hub_tab = 14;
                            self.rhythm_board.record(crate::rhythm::ScoreEntry {
                                song: "Peely Serenade".into(),
                                score: 860,
                                acc: 0.93,
                                day: crate::daily::day_number(),
                            });
                            self.rhythm_board.record(crate::rhythm::ScoreEntry {
                                song: "Monkey Swing".into(),
                                score: 620,
                                acc: 0.78,
                                day: crate::daily::day_number(),
                            });
                        }
                        Some("v13sound") => {
                            // Scheduled v13 sound suite for the mic recording.
                            self.demo_suite_v13 = true;
                        }
                        // ---- v14 demo hooks ----
                        Some("museum") => {
                            // The Banana Museum: a hall with trophies earned.
                            self.show_v10hub = true;
                            self.v10hub_tab = 15;
                            self.stats.calcs = 342;
                            self.stats.max_streak = 12;
                            self.stats.div_zero = 3;
                            for i in 0..6.min(self.achievements.unlocked.len()) {
                                self.achievements.unlocked[i] = true;
                            }
                            self.game2048.best = 2048;
                            self.td.best_wave = 7;
                            self.td.score = 540;
                            self.rhythm_board.record(crate::rhythm::ScoreEntry {
                                song: "Peely Serenade".into(),
                                score: 910,
                                acc: 0.95,
                                day: crate::daily::day_number(),
                            });
                            self.fishing.total = 14;
                            self.league.points = 220;
                            self.tycoon.empire_lifetime = 12_000;
                            self.bourse.lifetime_profit = 850;
                            self.wallet.lifetime = 20_000;
                            self.museum.selected = 3;
                        }
                        Some("dream") => {
                            // Peely's Daily Life: a journal + an active streak.
                            self.show_v10hub = true;
                            self.v10hub_tab = 16;
                            let day = crate::daily::day_number();
                            self.peely_life.journal.record(
                                day - 2,
                                "I dreamed the bananas rained upward.".into(),
                            );
                            self.peely_life.journal.record(
                                day - 1,
                                "I dreamed a monkey stole my peel and then apologized.".into(),
                            );
                            self.peely_life.journal.record(
                                day,
                                "I dreamed I was exhibited in the museum. The plaque said 'Delicious'.".into(),
                            );
                            self.peely_life.care.streak = 4;
                            self.peely_life.care.best = 9;
                            self.peely_life.care.fed_today = true;
                            self.peely_life.care.booped_today = false;
                        }
                        Some("news") => {
                            // Banana News Network: ticker + portfolio + ape tip.
                            self.show_v10hub = true;
                            self.v10hub_tab = 17;
                            self.wallet.coins = 2500;
                            for _ in 0..18 {
                                self.bourse2.portfolio.push(
                                    self.bourse.portfolio_value() + (self.bourse2.portfolio.points.len() as i64) * 40,
                                );
                            }
                            let idx = crate::bourse2::pick_news(1234);
                            self.bourse2.ticker.push(crate::bourse2::news_item(idx));
                            let idx2 = crate::bourse2::pick_news(777);
                            self.bourse2.ticker.push(crate::bourse2::news_item(idx2));
                            let (asset, direction) =
                                crate::bourse2::tip_for_day(crate::daily::day_number(), 42);
                            self.bourse2.tip = Some(crate::bourse2::ApeTip {
                                day: crate::daily::day_number(),
                                asset,
                                direction,
                                entry_price: self.bourse.prices[asset],
                                resolved: None,
                                hits: 0,
                                misses: 0,
                            });
                            self.bourse2.ape_hits = 5;
                            self.bourse2.ape_misses = 8;
                        }
                        // ---- v15 demo hooks ----
                        Some("caves") => {
                            // Banana Caves: mid-delve at a boss floor.
                            self.show_v10hub = true;
                            self.v10hub_tab = 18;
                            let run = self.caves.start_run(20261216);
                            let _ = run;
                            if let Some(r) = self.caves.run.as_mut() {
                                r.depth = 5;
                                r.hp = 22;
                                r.coins = 180;
                                r.kills = 4;
                                r.plan = crate::caves::floor_plan(r.seed, 5);
                                r.log = vec![
                                    "\u{1f4a5} Tomato Titan crushed! +41 coins.".into(),
                                    "\u{1f3c6} artifact found: Golden Peel (Rare).".into(),
                                    "\u{2b07}\u{fe0f} depth 5 \u{2014} a Eggplant Empress blocks the way.".into(),
                                ];
                                r.artifacts = vec![
                                    crate::caves::Artifact { name: "Golden Peel".into(), rarity: 1, depth: 3 },
                                    crate::caves::Artifact { name: "Cracked Peel".into(), rarity: 0, depth: 2 },
                                ];
                            }
                            self.caves.deepest = 9;
                            self.caves.runs = 3;
                            self.caves.deaths = 2;
                            self.caves.tombstones = vec![
                                crate::caves::Tombstone { depth: 7, kills: 6, coins: 220, day: 20260101 },
                                crate::caves::Tombstone { depth: 9, kills: 8, coins: 310, day: 20260102 },
                            ];
                        }
                        Some("casino") => {
                            // Banana Casino: a hot streak + a fresh jackpot.
                            self.show_v10hub = true;
                            self.v10hub_tab = 19;
                            self.wallet.coins = 3000;
                            self.casino.pot = 1250;
                            self.casino.wagered = 12500;
                            self.casino.spins = 47;
                            self.casino.wins = 12;
                            self.casino.jackpots = 1;
                            self.casino.best_win = 800;
                            self.casino_bet = 50;
                            self.casino_last = Some(crate::casino::SpinResult {
                                win: 1250,
                                jackpot: true,
                                label: "\u{1f38a} JACKPOT! Three bananas \u{2014} the pot is yours!".into(),
                                reels: [0, 0, 0],
                            });
                            self.dice_last = Some((3, 4, 137));
                        }
                        Some("codex") => {
                            // Banana Codex: a well-travelled save unlocks pages.
                            self.show_v10hub = true;
                            self.v10hub_tab = 20;
                            self.stats.calcs = 1200;
                            self.stats.max_streak = 22;
                            self.stats.div_zero = 12;
                            self.fishing.total = 12;
                            self.wallet.lifetime = 30000;
                            self.td.best_wave = 6;
                            self.game2048.best = 2048;
                            self.rhythm_board.record(crate::rhythm::ScoreEntry {
                                song: "Peely Serenade".into(),
                                score: 900,
                                acc: 0.93,
                                day: crate::daily::day_number(),
                            });
                            self.peely_life.care.best = 8;
                            let day = crate::daily::day_number();
                            self.peely_life.journal.record(day, "I dreamed the codex read me back.".into());
                            for i in 0..8.min(self.achievements.unlocked.len()) {
                                self.achievements.unlocked[i] = true;
                            }
                            self.caves.runs = 3;
                            self.caves.deepest = 9;
                            self.caves.deaths = 2;
                            self.caves.artifacts = vec![
                                crate::caves::Artifact { name: "Golden Peel".into(), rarity: 1, depth: 3 },
                            ];
                            self.casino.spins = 47;
                            self.casino.jackpots = 1;
                            self.casino.wagered = 12500;
                            self.bourse.lifetime_profit = 1200;
                            self.tycoon.empire_lifetime = 12000;
                            crate::v15fx::sync_codex(self);
                        }
                        // ---- v16 demo hooks ----
                        Some("quests") => {
                            // Quest board: one turn-in ready, one in progress, one offered.
                            self.show_v10hub = true;
                            self.v10hub_tab = 21;
                            self.wallet.coins = 1500;
                            self.stats.calcs = 30;
                            self.fishing.total = 5;
                            self.quests.claimed = 2;
                            self.quests.quest_coins = 210;
                            self.quests.accept(crate::quests::Giver::Mayor);
                            self.quests.accept(crate::quests::Giver::Professor);
                        }
                        Some("lab") => {
                            // Lab: stocked shelf, two hybrids discovered, one mix ready.
                            self.show_v10hub = true;
                            self.v10hub_tab = 22;
                            use crate::lab::Reagent;
                            self.lab.reagents[Reagent::Sap.index()] = 4;
                            self.lab.reagents[Reagent::Slime.index()] = 3;
                            self.lab.reagents[Reagent::Dew.index()] = 2;
                            self.lab.reagents[Reagent::Dust.index()] = 5;
                            self.lab.reagents[Reagent::Butter.index()] = 1;
                            self.lab.reagents[Reagent::Essence.index()] = 3;
                            let _ = self.lab.mix(Reagent::Sap, Reagent::Slime);
                            let _ = self.lab.mix(Reagent::Dust, Reagent::Essence);
                        }
                        Some("space") => {
                            // Space: Moon colony up, Mars mid-mission, rest locked.
                            self.show_v10hub = true;
                            self.v10hub_tab = 23;
                            self.wallet.coins = 5000;
                            self.space.established[0] = true;
                            self.space.launched[0] = 3;
                            self.space.built[1] = true;
                            self.space.launched[1] = 2;
                            self.space.launches = 5;
                            self.space.golden_peels = 1;
                        }
                        _ => {}
                    }
                    eprintln!("[demo] hook applied");
                }

                // ---- Header: a clean title row + a control row. The title
                // gets the full width and the icons live on their own reserved
                // row, so nothing can ever overlap the name. ----
                let title_row_h = 44.0;

                // Title row: banana + name (flow, left-aligned).
                ui.horizontal_top(|ui| {
                    let (banana_rect, banana_resp) = ui.allocate_exact_size(
                        egui::vec2(44.0, title_row_h),
                        egui::Sense::click(),
                    );
                    paint_banana(&ui.painter(), banana_rect);
                    let banana_resp = banana_resp.on_hover_text(
                        "click: banana-ize the result\nB B B: banana rain\nhold =: peel mode\nV: voice mode\nC: fresh bananas (reset)",
                    );
                    if banana_resp.clicked() {
                        self.sound.play();
                        self.toggle_banana();
                    }
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("Banana Calc")
                                    .size(20.0)
                                    .color(if ripe > 0.55 { t_cream } else { t_text })
                                    .strong(),
                            )
                            .extend(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new("peel into some numbers")
                                    .size(12.0)
                                    .color(if ripe > 0.55 { t_cream } else { t_text_dim })
                                    .italics(),
                            )
                            .extend(),
                        );
                    });
                });

                // Control row: reserve a band, then place the buttons inside it
                // with deterministic right-aligned rects (put).
                let (ctrl_band, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 30.0),
                    egui::Sense::hover(),
                );
                let ctrl_top = ctrl_band.min.y;
                let right = ctrl_band.max.x;

                // v17: scientific mode toggle (far left of the control row).
                // Active state is a dark pill so it reads on any theme panel
                // (the classic theme's accent color IS the panel color).
                let sci_btn = if self.sci {
                    egui::Button::new(
                        egui::RichText::new("\u{0192}x \u{25cf}")
                            .size(14.0)
                            .strong()
                            .color(t_banana),
                    )
                    .fill(t_display_bg)
                    .stroke(Stroke::new(1.0, t_banana))
                    .corner_radius(8.0)
                } else {
                    egui::Button::new(
                        egui::RichText::new("\u{0192}x")
                            .size(14.0)
                            .strong()
                            .color(t_text_dim),
                    )
                    .frame(false)
                };
                let sci_rect = egui::Rect::from_min_size(
                    egui::pos2(ctrl_band.min.x, ctrl_top),
                    egui::vec2(46.0, 30.0),
                );
                if ui
                    .put(sci_rect, sci_btn)
                    .on_hover_text(
                        "scientific mode: real expressions, functions,\nmemory keys, and ANS (or press S)",
                    )
                    .clicked()
                {
                    self.sci = !self.sci;
                    self.expr_buf.clear();
                    self.display = "0".into();
                    self.fresh = true;
                    self.error = false;
                    self.sound.play();
                    self.maybe_save();
                }

                // Mute (far right).
                let mute_label = if self.sound.muted { "\u{1f507}" } else { "\u{1f50a}" };
                let mute_btn =
                    egui::Button::new(egui::RichText::new(mute_label).size(16.0)).frame(false);
                let mute_rect =
                    egui::Rect::from_min_size(egui::pos2(right - 34.0, ctrl_top), egui::vec2(34.0, 30.0));
                if ui.put(mute_rect, mute_btn).clicked() {
                    self.sound.muted = !self.sound.muted;
                }
                // v5: theme shop.
                let theme_btn =
                    egui::Button::new(egui::RichText::new("\u{1f3a8}").size(16.0)).frame(false);
                let theme_rect =
                    egui::Rect::from_min_size(egui::pos2(right - 72.0, ctrl_top), egui::vec2(36.0, 30.0));
                if ui
                    .put(theme_rect, theme_btn)
                    .on_hover_text("theme shop: pick your banana flavor")
                    .clicked()
                {
                    self.show_themes = !self.show_themes;
                }
                // Voice mode toggle.
                let voice_btn = egui::Button::new(
                    egui::RichText::new("voice")
                        .size(13.0)
                        .color(if self.voice_mode {
                            if ripe > 0.55 { t_cream } else { t_text }
                        } else {
                            t_text_dim
                        })
                        .strong(),
                )
                .frame(false);
                let voice_rect =
                    egui::Rect::from_min_size(egui::pos2(right - 122.0, ctrl_top), egui::vec2(48.0, 30.0));
                if ui
                    .put(voice_rect, voice_btn)
                    .on_hover_text("voice mode (V): read results aloud")
                    .clicked()
                {
                    self.voice_mode = !self.voice_mode;
                    if self.voice_mode {
                        self.stats.voice_on += 1;
                        self.check_achievements();
                    }
                }
                // v9: Serious Mode (the top hat).
                let serious_btn =
                    egui::Button::new(egui::RichText::new("\u{1f3a9}").size(16.0)).frame(false);
                let serious_rect =
                    egui::Rect::from_min_size(egui::pos2(right - 160.0, ctrl_top), egui::vec2(36.0, 30.0));
                if ui
                    .put(serious_rect, serious_btn)
                    .on_hover_text(
                        "Serious Mode: a very professional calculator\n(hold the display to exit)",
                    )
                    .clicked()
                {
                    self.serious = true;
                    self.serious_hold = None;
                    self.show_trophies = false;
                    self.show_themes = false;
                    self.show_market = false;
                    self.show_fishing = false;
                    self.show_butter = false;
                    self.show_hof = false;
                    self.show_garden = false;
                    self.show_boss = false;
                    self.show_daily = false;
                    self.chat_open = false;
                    self.daily_focused = false;
                    self.sound.play();
                }
                // Trophy / streak badge (leftmost of the control row).
                let trophy_label = format!(
                    "\u{1f3c6} {}/{}",
                    self.achievements.unlocked_count(),
                    ACHIEVEMENTS.len()
                );
                let trophy_btn = egui::Button::new(
                    egui::RichText::new(trophy_label)
                        .size(12.0)
                        .strong()
                        .color(if ripe > 0.55 { t_cream } else { t_text }),
                )
                .frame(false);
                let trophy_rect =
                    egui::Rect::from_min_size(egui::pos2(right - 240.0, ctrl_top), egui::vec2(78.0, 30.0));
                if ui
                    .put(trophy_rect, trophy_btn)
                    .on_hover_text("trophy shelf: your banana achievements")
                    .clicked()
                {
                    self.show_trophies = !self.show_trophies;
                }                ui.add_space(6.0);

                // Display
                let display_text = if self.error {
                    self.display.clone()
                } else {
                    match (self.stored, self.op) {
                        (Some(a), Some(op)) if self.fresh => {
                            format!("{} {}", fmt(a), op.symbol())
                        }
                        _ => self.display.clone(),
                    }
                };
                let desired = egui::vec2(ui.available_width(), 66.0);
                let (resp, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
                // v7: remember the display rect so volcano eruptions can anchor.
                self.display_rect = Some(resp);
                ui.painter().rect(
                    resp,
                    16.0,
                    t_display_bg,
                    Stroke::new(2.0, t_tip),
                    egui::epaint::StrokeKind::Middle,
                );
                let text_color = if self.error {
                    Color32::from_rgb(255, 120, 90)
                } else {
                    t_cream
                };
                if self.banana_mode && !self.error {
                    // Two-line banana conversion of the current number.
                    if let Ok(v) = self.display.parse::<f64>() {
                        let (l1, l2) = banana_lines(v);
                        ui.painter().text(
                            egui::pos2(resp.center().x, resp.center().y - 15.0),
                            egui::Align2::CENTER_CENTER,
                            &l1,
                            FontId {
                                size: 22.0,
                                family: FontFamily::Monospace,
                            },
                            text_color,
                        );
                        ui.painter().text(
                            egui::pos2(resp.center().x, resp.center().y + 17.0),
                            egui::Align2::CENTER_CENTER,
                            &l2,
                            FontId {
                                size: 15.0,
                                family: FontFamily::Monospace,
                            },
                            t_banana,
                        );
                    }
                } else {
                    // v17: shrink the font so long expressions stay readable.
                    let nchars = display_text.chars().count() as f32;
                    let size = if nchars > 24.0 {
                        14.0
                    } else if nchars > 16.0 {
                        20.0
                    } else {
                        28.0
                    };
                    ui.painter().text(
                        resp.center(),
                        egui::Align2::CENTER_CENTER,
                        display_text,
                        FontId {
                            size,
                            family: FontFamily::Monospace,
                        },
                        text_color,
                    );
                }
                // v17: memory + angle-mode indicators over the display, left.
                if self.sci && !self.error {
                    let mut ix = resp.min.x + 10.0;
                    if self.memory != 0.0 {
                        ui.painter().text(
                            egui::pos2(ix, resp.min.y + 8.0),
                            egui::Align2::LEFT_TOP,
                            "M",
                            FontId {
                                size: 11.0,
                                family: FontFamily::Monospace,
                            },
                            t_banana,
                        );
                        ix += 14.0;
                    }
                    if self.deg_mode {
                        ui.painter().text(
                            egui::pos2(ix, resp.min.y + 8.0),
                            egui::Align2::LEFT_TOP,
                            "DEG",
                            FontId {
                                size: 11.0,
                                family: FontFamily::Monospace,
                            },
                            t_text_dim,
                        );
                    }
                }
                // Streak badge over the display, top-right.
                if self.streak >= 2 {
                    let label = format!("🍌 ×{} streak", self.streak);
                    let w = label.chars().count() as f32 * 7.2 + 16.0;
                    let chip = egui::Rect::from_min_size(
                        egui::pos2(resp.max.x - w - 8.0, resp.min.y + 6.0),
                        egui::vec2(w, 20.0),
                    );
                    ui.painter().rect(
                        chip,
                        9.0,
                        Color32::from_rgba_unmultiplied(62, 42, 15, 210),
                        Stroke::new(1.0, t_banana),
                        egui::epaint::StrokeKind::Middle,
                    );
                    ui.painter().text(
                        chip.center(),
                        egui::Align2::CENTER_CENTER,
                        &label,
                        FontId {
                            size: 12.0,
                            family: FontFamily::Monospace,
                        },
                        t_banana,
                    );
                }
                ui.add_space(6.0);

                // Pet row: the tamagotchi banana + feed button + speech bubble.
                let pet_now = std::time::Instant::now();
                let pet_mood = self.pet.mood();
                let mut pet_face_rect = egui::Rect::NOTHING;
                let mut feed_clicked = false;
                let mut pet_petted = false;
                let pet_row = egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(62, 42, 15, 80))
                    .inner_margin(egui::Margin::same(4))
                    .corner_radius(12.0);
                pet_row.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (pface, presp) = ui.allocate_exact_size(
                            egui::vec2(34.0, 34.0),
                            egui::Sense::click(),
                        );
                        pet_face_rect = pface;
                        paint_pet(
                            &ui.painter(),
                            pface,
                            pet_mood,
                            self.pet.wobble,
                            self.pet.state.ripeness,
                        );
                        if presp.on_hover_text("pet your banana").clicked() {
                            pet_petted = true;
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(self.pet.state.name.as_str())
                                        .size(14.0)
                                        .color(t_banana)
                                        .strong(),
                                ),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(pet_mood.label())
                                        .size(11.0)
                                        .color(pet_mood.color()),
                                ),
                            );
                        });
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                crate::v6fx::v6_buttons(ui, self, t_banana);
                                // v5: Monkey Orchestra toggle.
                                let orch_btn = egui::Button::new(
                                    egui::RichText::new("\u{1f3b9}").size(15.0),
                                )
                                .fill(if self.orchestra {
                                    t_banana
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .corner_radius(10.0);
                                if ui
                                    .add(orch_btn)
                                    .on_hover_text("monkey orchestra: keys play notes")
                                    .clicked()
                                {
                                    self.orchestra = !self.orchestra;
                                    if self.orchestra && !self.sound.muted {
                                        crate::orchestra::play_melody(
                                            &crate::orchestra::melody(),
                                            180,
                                        );
                                    }
                                    self.maybe_save();
                                }
                                let feed_btn = egui::Button::new(
                                    egui::RichText::new("feed \u{1f34c}").size(13.0).strong(),
                                )
                                .fill(t_banana_dark)
                                .corner_radius(10.0);
                                if ui.add(feed_btn).clicked() {
                                    feed_clicked = true;
                                }
                            },
                        );
                    });
                });
                // v7: draw Peely's worn costume hovering over his face.
                self.costume.draw(&ui.painter(), pet_face_rect);
                crate::v6fx::chat_row(ui, self, pet_now, t_cream);
                // v7 arcade deck: ninja / market / band / micro / radio / costume.
                crate::v7fx::v7_deck(ui, self, t_banana, t_cream);
                // v8 deck: ask the peel (soon: fish / churn).
                crate::v8fx::v8_deck(ui, self, t_banana);
                if feed_clicked {
                    self.sound.play();
                    let fed = self.pet.feed(pet_now);
                    if fed {
                        self.stats.feeds += 1;
                        self.check_achievements();
                        if !self.sound.muted {
                            pet_speak("yum! banana for me!");
                        }
                        // v14: feed counts toward Peely's daily care streak.
                        crate::v14fx::care_event(self, true, false);
                    } else if !self.sound.muted {
                        pet_speak("I'm full thanks");
                    }
                    self.maybe_save();
                }
                if pet_petted {
                    self.sound.play();
                    self.pet.pet_touch(pet_now);
                    self.stats.pets += 1;
                    self.check_achievements();
                    if !self.sound.muted {
                        pet_speak("hehe that tickles");
                    }
                    // v14: boop counts toward Peely's daily care streak.
                    crate::v14fx::care_event(self, false, true);
                    self.maybe_save();
                }
                // Speech bubble next to the pet's face.
                if self.pet.bubble_active(pet_now) && pet_face_rect != egui::Rect::NOTHING {
                    let text = self.pet.bubble.clone();
                    let tw = text.chars().count() as f32 * 6.2 + 16.0;
                    let bub = egui::Rect::from_min_size(
                        egui::pos2(pet_face_rect.max.x + 6.0, pet_face_rect.center().y - 12.0),
                        egui::vec2(tw, 24.0),
                    );
                    ui.painter().rect(
                        bub,
                        8.0,
                        t_cream,
                        Stroke::new(1.0, t_text),
                        egui::epaint::StrokeKind::Middle,
                    );
                    ui.painter().text(
                        bub.center(),
                        egui::Align2::CENTER_CENTER,
                        &text,
                        FontId {
                            size: 11.0,
                            family: FontFamily::Proportional,
                        },
                        t_text,
                    );
                }
                ui.add_space(2.0);

                // v17: scientific mode swaps in the expression keypad.
                if self.sci {
                    crate::scikeys::draw_sci_keypad(ui, self, &th);
                } else {
                    crate::keypad::draw_keypad(ui, self, &th);
                }

                ui.add_space(6.0);
                // v11: settings can hide the stock/weather ticker strip.
                // v17: the ticker hides in scientific mode to save height.
                if self.settings.ticker_enabled && !self.sci {
                    crate::stockfeed::draw_stock_strip(
                        ui,
                        self,
                        t_display_bg,
                        t_banana,
                        t_cream,
                        t_text_dim,
                    );
                }

                // Physics banana pile: flickable, steps each frame, drawn on top.
                {
                    let pressed =
                        ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary));
                    let pdown = ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary));
                    let released =
                        ctx.input(|i| i.pointer.button_released(egui::PointerButton::Primary));
                    let ppos = ctx.input(|i| i.pointer.latest_pos());
                    if let (true, Some(p)) = (pressed, ppos) {
                        let rel = egui::pos2(p.x - panel_area.min.x, p.y - panel_area.min.y);
                        // Only grab in the lower zone so button clicks aren't stolen.
                        if rel.y > panel_area.height() * 0.6 {
                            self.pile.grab_at(rel, 16.0);
                        }
                    }
                    if pdown {
                        if let Some(pp) = ppos {
                            let rel = egui::pos2(pp.x - panel_area.min.x, pp.y - panel_area.min.y);
                            self.pile.drag_to(rel, dt);
                        }
                    }
                    if released {
                        self.pile.release();
                    }
                    let bounds = egui::Rect::from_min_size(
                        egui::pos2(0.0, 0.0),
                        egui::vec2(panel_area.width(), panel_area.height()),
                    );
                    self.pile.step(dt, bounds);
                    if !self.pile.settled() || self.pile.grab.is_some() {
                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                    }
                    for b in &self.pile.bananas {
                        let fill = lerp_color(
                            t_banana,
                            Color32::from_rgb(196, 148, 58),
                            (b.tint as f32 / 60.0) * 0.55,
                        );
                        paint_banana_rot(
                            &ui.painter(),
                            panel_area.min + egui::vec2(b.x, b.y),
                            b.r,
                            b.angle,
                            fill,
                        );
                    }
                }

                // Banana rain + peel-mode overlays (drawn on top).
                if let Some(rain) = &self.rain {
                    for p in &rain.parts {
                        paint_banana(
                            &ui.painter(),
                            egui::Rect::from_center_size(
                                egui::pos2(panel_area.min.x + p.x, panel_area.min.y + p.y),
                                egui::vec2(p.size, p.size),
                            ),
                        );
                    }
                }
                if let Some(peel) = &self.peel {
                    let t = peel.openness();
                    if t > 0.0 {
                        draw_peel(&ui.painter(), panel_area, t, self.peel_fact);
                    }
                }

                // v6: banana rocket — charge bar, flight, trail, explosion.
                {
                    let bounds = egui::Rect::from_min_size(
                        panel_area.min,
                        egui::vec2(panel_area.width(), panel_area.height()),
                    );
                    if self.rocket.phase == crate::rocket::Phase::Charging {
                        let wobble = self.last_frame.map(|t| t.elapsed().as_secs_f32()).unwrap_or(0.0);
                        crate::rocket::draw_charge(&ui.painter(), bounds, self.rocket.charge, wobble * 6.0);
                    } else if matches!(
                        self.rocket.phase,
                        crate::rocket::Phase::Flying | crate::rocket::Phase::Exploding
                    ) {
                        crate::rocket::draw_flight(&ui.painter(), &self.rocket, panel_area.min);
                    }
                }

                crate::v6fx::draw_v6(&ui.painter(), panel_area, self);
                // v7 overlays: ninja bananas + splats, UFO, volcano lava/ash.
                crate::v7fx::draw_v7(&ui.painter(), panel_area, self);
                crate::v8fx::draw_v8(&ui.painter(), panel_area, self);
                // v8: Monkey Swarm troupe paints over everything.
                crate::v8fx::draw_monkeys(&ui.painter(), panel_area, self);
                // v7 windows: banana futures + mini calc.
                if self.show_market {
                    crate::v7fx::market_window(&ctx, self);
                }
                if self.micro.open {
                    crate::v7fx::micro_window(&ctx, self);
                }
                // v8 windows: Peel Ocean fishing + butter churn.
                if self.show_fishing {
                    crate::v8fx::fishing_window(&ctx, self);
                }
                if self.show_butter {
                    crate::v8fx::butter_window(&ctx, self);
                }
                // v8: Hall of Fame trophy wall.
                if self.show_hof {
                    crate::v8fx::hof_window(&ctx, self);
                }
                // v9: Daily Banana Puzzle.
                if self.show_daily {
                    crate::daily::daily_window(&ctx, self);
                }
                // v8: Banana Garden bed.
                if self.show_garden {
                    crate::v8fx::garden_window(&ctx, self);
                }
                // v8: hidden Peel Snake (SNAKE code on the letter keys).
                // v23: suppressed while the hub's public Snake tab is open so
                // the run is rendered once, in the tab.
                let on_snake_tab =
                    self.show_v10hub && self.v10hub_tab == crate::v23hub::SNAKE_TAB;
                if (self.snake.active || self.snake_just_died) && !on_snake_tab {
                    crate::v8fx::snake_window(&ctx, self);
                }
                // v8: Boss Battles arena.
                if self.show_boss {
                    crate::v8fx::boss_window(&ctx, self);
                }
                // v10: the ✨ v10 hub (2048 / Time Machine / Forge / League /
                // Evolution / Card Studio).
                if self.show_v10hub {
                    crate::v10hub::v10hub_window(&ctx, self);
                }
                // Overlays: theme shop, trophy shelf, achievement toasts.
                crate::overlays::draw_overlays(
                    &ctx,
                    self,
                    panel_area,
                    t_text,
                    t_text_dim,
                    t_banana,
                    t_cream,
                );
            });
    }
}

