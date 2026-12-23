// Unit tests for the calculator, pet, pile, achievements, and v5 systems.
use crate::achv::*;
use crate::app::*;
use crate::audio::*;
use crate::colors::*;
use crate::data::*;
use crate::fx::*;
use crate::pet::*;
use crate::pile::*;
use crate::theme::*;
use crate::orchestra::*;
use eframe::egui;
use eframe::egui::Color32;

fn calc() -> BananaCalc {
let mut c = BananaCalc::default();
        c.sound.muted = true; // no audio during tests
        c
}

fn test_bounds() -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(360.0, 640.0))
}

#[test]
fn pile_spawns_and_caps_at_max() {
        let mut pile = BananaPile::default();
        for i in 0..(PILE_MAX + 5) {
            pile.spawn(i as f64 + 1.0);
        }
        assert_eq!(pile.len(), PILE_MAX);
}

#[test]
fn pile_banana_settles_on_the_floor() {
        let mut pile = BananaPile::default();
        pile.spawn(42.0);
        let bounds = test_bounds();
        let floor = bounds.max.y - 6.0;
        for _ in 0..300 {
            pile.step(0.016, bounds);
        }
        assert!(pile.settled(), "pile should come to rest");
        let b = &pile.bananas[0];
        assert!(
            (b.y + b.r - floor).abs() < 3.0,
            "banana should rest on the floor, y={} r={} floor={}",
            b.y,
            b.r,
            floor
        );
}

#[test]
fn pile_grab_drag_release_flings() {
        let mut pile = BananaPile::default();
        pile.bananas.push(PhysBanana {
            x: 100.0,
            y: 100.0,
            vx: 0.0,
            vy: 0.0,
            angle: 0.0,
            va: 0.0,
            r: 15.0,
            tint: 0,
        });
        assert!(pile.grab_at(egui::pos2(105.0, 102.0), 16.0));
        assert_eq!(pile.grab, Some(0));
        pile.drag_to(egui::pos2(120.0, 90.0), 0.016);
        assert!((pile.bananas[0].x - 120.0).abs() < 0.01);
        pile.release();
        assert_eq!(pile.grab, None);
        assert!(
            pile.bananas[0].vx.abs() > 100.0,
            "release should fling, vx={}",
            pile.bananas[0].vx
        );
}

#[test]
fn pile_grab_misses_when_far() {
        let mut pile = BananaPile::default();
        pile.bananas.push(PhysBanana {
            x: 100.0,
            y: 100.0,
            vx: 0.0,
            vy: 0.0,
            angle: 0.0,
            va: 0.0,
            r: 15.0,
            tint: 0,
        });
        assert!(!pile.grab_at(egui::pos2(300.0, 500.0), 16.0));
        assert_eq!(pile.grab, None);
}

#[test]
fn pet_mood_maps_from_state() {
        let mut pet = Pet::default();
        pet.state.happiness = 0.95;
        pet.state.hunger = 0.0;
        assert_eq!(pet.mood(), PetMood::Ecstatic);
        pet.state.hunger = 0.95;
        assert_eq!(pet.mood(), PetMood::Hungry);
        pet.state.happiness = 0.1;
        pet.state.hunger = 0.5;
        assert_eq!(pet.mood(), PetMood::Sad);
}

#[test]
fn pet_feed_empties_hunger_once() {
        let mut pet = Pet::default();
        pet.state.hunger = 0.5;
        let now = std::time::Instant::now();
        assert!(pet.feed(now));
        assert_eq!(pet.state.hunger, 0.0);
        assert!(!pet.feed(now), "second feed while full returns false");
}

#[test]
fn pet_reacts_to_calcs_and_errors() {
        let mut pet = Pet::default();
        let now = std::time::Instant::now();
        let h0 = pet.state.happiness;
        pet.on_calc(now);
        assert!(pet.state.happiness > h0);
        assert_eq!(pet.state.total_calcs, 1);
        let h1 = pet.state.happiness;
        pet.on_error(now);
        assert!(pet.state.happiness < h1, "error should sour the mood");
}

#[test]
fn achievements_unlock_once_with_toast() {
        let mut ach = Achievements::default();
        let mut stats = Stats::default();
        stats.calcs = 1;
        let now = std::time::Instant::now();
        let n = ach.check(&stats, now);
        assert_eq!(n, 1, "only 'Hello, Banana' should unlock");
        assert!(ach.unlocked[0]);
        assert_eq!(ach.toasts.len(), 1);
        // Re-checking the same stats must not duplicate toasts.
        let n2 = ach.check(&stats, now);
        assert_eq!(n2, 0);
        assert_eq!(ach.toasts.len(), 1);
}

#[test]
fn achievements_unlock_multiple_at_once() {
        let mut ach = Achievements::default();
        let mut stats = Stats::default();
        stats.calcs = 3;
        stats.div_zero = 5;
        stats.max_streak = 12;
        let now = std::time::Instant::now();
        let n = ach.check(&stats, now);
        // Hello Banana, Zero Tolerance (div0>=5), Streak Master (streak>=10).
        assert!(n >= 3, "expected several unlocks, got {n}");
        assert_eq!(ach.unlocked_count(), n);
        assert_eq!(ach.toasts.len(), n);
}

#[test]
fn fmt_integers() {
        assert_eq!(fmt(5.0), "5");
        assert_eq!(fmt(-12.0), "-12");
        assert_eq!(fmt(0.0), "0");
}

#[test]
fn fmt_trims_trailing_zeros() {
        assert_eq!(fmt(2.5), "2.5");
        assert_eq!(fmt(1.0 / 3.0), "0.3333333333");
        assert_eq!(fmt(100.0), "100");
}

#[test]
fn simple_addition() {
        let mut c = calc();
        c.press(Key::Digit('2'));
        c.press(Key::Add);
        c.press(Key::Digit('3'));
        c.press(Key::Eq);
        assert_eq!(c.display, "5");
}

#[test]
fn chained_operations() {
        let mut c = calc();
        c.press(Key::Digit('2'));
        c.press(Key::Add);
        c.press(Key::Digit('3'));
        c.press(Key::Add); // should evaluate 2+3 first
        c.press(Key::Digit('4'));
        c.press(Key::Eq);
        assert_eq!(c.display, "9");
}

#[test]
fn multiply_and_divide() {
        let mut c = calc();
        c.press(Key::Digit('6'));
        c.press(Key::Mul);
        c.press(Key::Digit('7'));
        c.press(Key::Eq);
        assert_eq!(c.display, "42");

        let mut c = calc();
        c.press(Key::Digit('9'));
        c.press(Key::Div);
        c.press(Key::Digit('3'));
        c.press(Key::Eq);
        assert_eq!(c.display, "3");
}

#[test]
fn divide_by_zero_errors() {
        let mut c = calc();
        c.press(Key::Digit('5'));
        c.press(Key::Div);
        c.press(Key::Digit('0'));
        c.press(Key::Eq);
        assert!(c.error);
        assert_eq!(c.display, "Div by zero!");
}

#[test]
fn error_recovers_on_next_digit() {
        let mut c = calc();
        c.press(Key::Digit('1'));
        c.press(Key::Div);
        c.press(Key::Digit('0'));
        c.press(Key::Eq);
        assert!(c.error);
        c.press(Key::Digit('7'));
        assert_eq!(c.display, "7");
        assert!(!c.error);
}

#[test]
fn clear_resets_everything() {
        let mut c = calc();
        c.press(Key::Digit('8'));
        c.press(Key::Mul);
        c.press(Key::Digit('2'));
        c.press(Key::Clear);
        assert_eq!(c.display, "0");
        assert!(c.stored.is_none());
        assert!(c.op.is_none());
}

#[test]
fn backspace_removes_last_digit() {
        let mut c = calc();
        c.press(Key::Digit('1'));
        c.press(Key::Digit('2'));
        c.press(Key::Back);
        assert_eq!(c.display, "1");
        c.press(Key::Back);
        assert_eq!(c.display, "0");
}

#[test]
fn decimal_point_only_once() {
        let mut c = calc();
        c.press(Key::Digit('1'));
        c.press(Key::Dot);
        c.press(Key::Dot);
        c.press(Key::Digit('5'));
        assert_eq!(c.display, "1.5");
}

#[test]
fn percent_and_negate() {
        let mut c = calc();
        c.press(Key::Digit('5'));
        c.press(Key::Digit('0'));
        c.press(Key::Pct);
        assert_eq!(c.display, "0.5");
        c.press(Key::Neg);
        assert_eq!(c.display, "-0.5");
}

#[test]
fn equals_without_operator_keeps_value() {
        let mut c = calc();
        c.press(Key::Digit('4'));
        c.press(Key::Eq);
        assert_eq!(c.display, "4");
}

#[test]
fn parse_quote_from_json() {
        let json =
            r#"{"chart":{"result":[{"meta":{"regularMarketPrice":328.12,"regularMarketChangePercent":-1.368}}]}}"#;
        let q = parse_quote(json, "AAPL", "Apple").unwrap();
        assert_eq!(q.symbol, "AAPL");
        assert_eq!(q.name, "Apple");
        assert_eq!(q.price, 328.12);
        assert!((q.change_pct + 1.368).abs() < 1e-9);
}

#[test]
fn parse_quote_missing_fields() {
        let json = r#"{"chart":{"result":[{"meta":{}}]}}"#;
        assert!(parse_quote(json, "AAPL", "Apple").is_none());
        assert!(parse_quote("not json", "AAPL", "Apple").is_none());
}

#[test]
fn voice_text_directions() {
        let quotes = vec![
            Quote {
                symbol: "AAPL".into(),
                name: "Apple".into(),
                price: 328.12,
                change_pct: -1.368,
            },
            Quote {
                symbol: "MSFT".into(),
                name: "Microsoft".into(),
                price: 400.0,
                change_pct: 2.0,
            },
        ];
        let text = voice_text(&quotes, None);
        assert!(text.starts_with("Banana news. Banana stock update."));
        assert!(text.contains("Apple 328 dollars, down 1.4 percent."));
        assert!(text.contains("Microsoft 400 dollars, up 2 percent."));
}

#[test]
fn voice_text_empty() {
        assert_eq!(voice_text(&[], None), "Banana news. Banana stock update. ");
}

#[test]
fn weather_in_announcer() {
        let w = Weather { temp: 32.2, feels: 26.0, wind: 4.6, code: 3 };
        let text = voice_text(&[], Some(&w));
        let expected = format!(
            "The weather in {}: 32 degrees, feels like 26 degrees, overcast, wind 5 miles per hour.",
            crate::data::location().city
        );
        assert!(text.contains(&expected));
}

#[test]
fn weather_code_descriptions() {
        let w = Weather { temp: 0.0, feels: 0.0, wind: 0.0, code: 73 };
        assert_eq!(w.desc(), "snowy");
        let w = Weather { temp: 0.0, feels: 0.0, wind: 0.0, code: 95 };
        assert_eq!(w.desc(), "a thunderstorm");
        let w = Weather { temp: 0.0, feels: 0.0, wind: 0.0, code: 42 };
        assert_eq!(w.desc(), "weird weather");
}

#[test]
fn parse_weather_json() {
        let json = r#"{"current":{"temperature_2m":32.2,"apparent_temperature":26.0,"weather_code":3,"wind_speed_10m":4.6}}"#;
        let w = parse_weather(json).unwrap();
        assert!((w.temp - 32.2).abs() < 1e-9);
        assert!((w.wind - 4.6).abs() < 1e-9);
        assert_eq!(w.code, 3);
        assert!(parse_weather("nope").is_none());
}

#[test]
fn banana_conversion() {
        let (l1, l2) = banana_lines(42.0);
        assert_eq!(l1, "42 bananas");
        assert_eq!(l2, "4,410 cal \u{b7} 10.5 bunches");
        let (l1, l2) = banana_lines(0.0);
        assert_eq!(l1, "0 bananas");
        assert_eq!(l2, "0 cal \u{b7} 0 bunches");
        let (l1, _) = banana_lines(-8.0);
        assert_eq!(l1, "-8 bananas");
}

#[test]
fn commas_formatting() {
        assert_eq!(commas(0), "0");
        assert_eq!(commas(999), "999");
        assert_eq!(commas(4410), "4,410");
        assert_eq!(commas(-1234567), "-1,234,567");
}

#[test]
fn rain_trigger_needs_three_fast_presses() {
        let mut rt = RainTrigger::default();
        let now = std::time::Instant::now();
        assert!(!rt.record(now));
        assert!(!rt.record(now));
        assert!(rt.record(now));

        // Slow presses never trigger.
        let mut rt2 = RainTrigger::default();
        let base = std::time::Instant::now();
        assert!(!rt2.record(base - std::time::Duration::from_secs(4)));
        assert!(!rt2.record(base - std::time::Duration::from_secs(2)));
        assert!(!rt2.record(base));
}

#[test]
fn facts_are_short_two_liners() {
        assert_eq!(FACTS.len(), 10);
        for f in FACTS {
            for line in f.split('\n') {
                assert!(line.chars().count() <= 24, "line too long: {line:?}");
            }
        }
}

#[test]
fn rain_burst_spawns_instantly() {
        let r = Rain::burst();
        assert!(r.parts.len() >= 100);
        assert!(r.burst);
        assert!(!r.done());
}

#[test]
fn ripeness_starts_fresh_and_clamps() {
        let c = calc();
        let fresh = c.ripeness();
        assert!(fresh >= 0.0 && fresh < 0.05);
        let mut c2 = calc();
        c2.ripe_bonus = 5.0;
        assert_eq!(c2.ripeness(), 1.0);
}

#[test]
fn lerp_color_endpoints_and_clamping() {
        let a = Color32::from_rgb(10, 20, 30);
        let b = Color32::from_rgb(200, 100, 50);
        assert_eq!(lerp_color(a, b, 0.0), a);
        assert_eq!(lerp_color(a, b, 1.0), b);
        assert_eq!(lerp_color(a, b, -1.0), a);
        assert_eq!(lerp_color(a, b, 2.0), b);
}

#[test]
fn streak_builds_and_clear_resets() {
        let mut c = calc();
        c.press(Key::Digit('2'));
        c.press(Key::Add);
        c.press(Key::Digit('3'));
        c.press(Key::Eq);
        assert_eq!(c.streak, 1);
        c.press(Key::Digit('1'));
        c.press(Key::Add);
        c.press(Key::Digit('1'));
        c.press(Key::Eq);
        assert_eq!(c.streak, 2);
        assert!(c.shake_start.is_some());
        assert!(!c.shake_strong);
        assert!(c.ripe_bonus > 0.0);
        c.press(Key::Clear);
        assert_eq!(c.streak, 0);
        assert_eq!(c.voice_level, 0);
        assert_eq!(c.ripe_bonus, 0.0);
}

#[test]
fn divide_by_zero_resets_streak_and_shakes_strong() {
        let mut c = calc();
        c.streak = 5;
        c.press(Key::Digit('5'));
        c.press(Key::Div);
        c.press(Key::Digit('0'));
        c.press(Key::Eq);
        assert!(c.error);
        assert_eq!(c.streak, 0);
        assert!(c.shake_start.is_some());
        assert!(c.shake_strong);
}

#[test]
fn toggle_banana_requires_a_number() {
        let mut c = calc();
        c.press(Key::Digit('4'));
        c.press(Key::Digit('2'));
        c.toggle_banana();
        assert!(c.banana_mode);
        c.toggle_banana();
        assert!(!c.banana_mode);
        // Any keypress exits banana mode.
        c.toggle_banana();
        c.press(Key::Digit('1'));
        assert!(!c.banana_mode);
}

#[test]
fn digit_replaces_fresh_display() {
        let mut c = calc();
        c.press(Key::Digit('1'));
        c.press(Key::Add);
        c.press(Key::Digit('9')); // fresh after operator
        assert_eq!(c.display, "9");
}

// ===================== v5: theme shop =====================

#[test]
fn classic_theme_always_unlocked() {
    let s = Stats::default();
    assert!(theme_unlocked(0, &s));
    assert!(theme_unlocked(99, &s)); // out of range = locked
}

#[test]
fn theme_gates_match_stats() {
    let mut s = Stats::default();
    assert!(!theme_unlocked(1, &s)); // Midnight: 100 calcs
    s.calcs = 100;
    assert!(theme_unlocked(1, &s));
    assert!(!theme_unlocked(2, &s)); // Unripe: 5 peels
    s.peels = 5;
    assert!(theme_unlocked(2, &s));
    assert!(!theme_unlocked(3, &s)); // Frozen: 5 div-by-zero
    s.div_zero = 5;
    assert!(theme_unlocked(3, &s));
    assert!(!theme_unlocked(4, &s)); // Golden: 1M result
    s.max_result = 1_000_000.0;
    assert!(theme_unlocked(4, &s));
}

#[test]
fn theme_table_is_complete() {
    let ts = themes();
    assert_eq!(ts.len(), 5);
    assert_eq!(ts[0].name, "Classic");
    // Every theme must have distinct panel/key colors (no light-on-light).
    for t in &ts {
        assert_ne!(t.key_fill, t.key_text, "{} keys unreadable", t.name);
        assert_ne!(t.panel, t.text, "{} panel unreadable", t.name);
    }
}

#[test]
fn disco_theme_animates() {
    let start = std::time::Instant::now();
    let a = theme_for(5, start, start);
    let later = start + std::time::Duration::from_millis(500);
    let b = theme_for(5, later, start);
    assert_ne!(a.panel, b.panel);
    // Non-disco themes are static.
    let c = theme_for(0, start, start);
    let d = theme_for(0, later, start);
    assert_eq!(c.panel, d.panel);
}

#[test]
fn panel_fill_blends_with_ripeness() {
    let ts = themes();
    let fresh = panel_fill(&ts[0], 0.0);
    let rotten = panel_fill(&ts[0], 1.0);
    assert_eq!(fresh, ts[0].panel);
    assert_eq!(rotten, ts[0].ripe);
}

#[test]
fn hsv_rgb_basics() {
    assert_eq!(hsv_rgb(0.0, 1.0, 1.0), Color32::from_rgb(255, 0, 0));
    assert_eq!(hsv_rgb(120.0, 1.0, 1.0), Color32::from_rgb(0, 255, 0));
    assert_eq!(hsv_rgb(240.0, 1.0, 1.0), Color32::from_rgb(0, 0, 255));
    assert_eq!(hsv_rgb(0.0, 0.0, 1.0), Color32::WHITE);
    assert_eq!(hsv_rgb(0.0, 0.0, 0.0), Color32::BLACK);
    // Hue wraps around.
    assert_eq!(hsv_rgb(360.0, 1.0, 1.0), hsv_rgb(0.0, 1.0, 1.0));
}

// ===================== v5: monkey orchestra =====================

#[test]
fn note_map_covers_all_keys() {
    use crate::app::Key;
    let keys = [
        Key::Digit('0'), Key::Digit('5'), Key::Digit('9'), Key::Dot, Key::Add,
        Key::Sub, Key::Mul, Key::Div, Key::Eq, Key::Clear, Key::Neg,
        Key::Pct, Key::Back,
    ];
    for k in keys {
        let idx = note_index_for_key(&k).expect("key should map to a note");
        assert!(idx < 8);
        assert!(scale_freq(idx) > 200.0);
    }
}

#[test]
fn synth_note_wav_is_well_formed() {
    let wav = synth_note(440.0, 0.1);
    // RIFF header.
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(&wav[12..16], b"fmt ");
    // Size field matches actual length.
    let size = u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]) as usize;
    assert_eq!(size + 8, wav.len());
    // Non-silent audio.
    assert!(wav.len() > 1000);
    assert!(wav[44..].iter().any(|b| *b != 0));
}

#[test]
fn melody_is_in_scale() {
    let m = melody();
    assert_eq!(m.len(), 7);
    for f in &m {
        assert!(SCALE.iter().any(|s| (s - f).abs() < 0.01));
    }
}

// ===================== v5: konami secret codes =====================

#[test]
fn konami_code_fires_on_exact_sequence() {
    let mut t = crate::konami::KonamiTracker::default();
    use crate::app::Key::Digit;
    let mut fired = None;
    for d in "1357".chars() {
        fired = t.feed(&Digit(d)).or(fired);
    }
    assert!(fired.is_some());
    assert_eq!(fired.unwrap().digits, "1357");
    // Re-feed the full code to confirm it fires again.
    let mut t2 = crate::konami::KonamiTracker::default();
    let mut fired = None;
    for d in "2468".chars() {
        fired = t2.feed(&Digit(d)).or(fired);
    }
    assert!(fired.is_some());
    assert_eq!(fired.unwrap().digits, "2468");
}

#[test]
fn konami_other_key_resets() {
    let mut t = crate::konami::KonamiTracker::default();
    use crate::app::Key;
    t.feed(&Key::Digit('1'));
    t.feed(&Key::Digit('3'));
    t.feed(&Key::Add); // breaks the sequence
    let mut fired = None;
    for d in "57".chars() {
        fired = t.feed(&Key::Digit(d)).or(fired);
    }
    assert!(fired.is_none()); // 13 was wiped, 57 alone is not a code
}

#[test]
fn konami_all_four_codes_exist() {
    assert_eq!(crate::konami::CODES.len(), 4);
    let mut seen = std::collections::HashSet::new();
    for c in crate::konami::CODES {
        assert!(c.digits.len() == 4);
        assert!(seen.insert(c.digits));
    }
}

#[test]
fn pile_reversed_gravity_falls_up() {
    let mut pile = BananaPile::default();
    pile.gravity_scale = -1.0;
    pile.spawn(100.0);
    let b = &pile.bananas[0];
    assert!(b.y > 600.0, "should spawn below the panel");
    assert!(b.vy < 0.0, "should launch upward");
    // Step: banana should move up (y decreases) and stay in bounds.
    let bounds = test_bounds();
    let y0 = pile.bananas[0].y;
    for _ in 0..30 {
        pile.step(0.016, bounds);
    }
    assert!(pile.bananas[0].y < y0, "reversed gravity lifts the banana");
    assert!(pile.bananas[0].y > bounds.min.y, "ceiling collision holds");
}

#[test]
fn pile_size_mult_scales_bananas() {
    let mut normal = BananaPile::default();
    normal.spawn(100.0);
    let mut tiny = BananaPile::default();
    tiny.size_mult = 0.5;
    tiny.spawn(100.0);
    let mut mega = BananaPile::default();
    mega.size_mult = 2.0;
    mega.spawn(100.0);
    assert!(tiny.bananas[0].r < normal.bananas[0].r);
    assert!(mega.bananas[0].r > normal.bananas[0].r);
    assert!((mega.bananas[0].r / normal.bananas[0].r - 2.0).abs() < 0.01);
}

#[test]
fn secret_achievements_gate_on_secrets() {
    let mut s = Stats::default();
    // Find the two secret achievements by predicate.
    let code_breaker = ACHIEVEMENTS.iter().find(|a| a.title == "Code Breaker").unwrap();
    let society = ACHIEVEMENTS.iter().find(|a| a.title == "Secret Society").unwrap();
    assert!(!(code_breaker.pred)(&s));
    assert!(!(society.pred)(&s));
    s.secrets = 1;
    assert!((code_breaker.pred)(&s));
    assert!(!(society.pred)(&s));
    s.secrets = 4;
    assert!((society.pred)(&s));
    // Total achievement count grew to 28 (v7 added six more).
    assert_eq!(ACHIEVEMENTS.len(), 28);
}

// ===================== v6: Banana Rocket =====================

#[test]
fn rocket_charge_grows_and_clamps() {
    let mut r = crate::rocket::Rocket::default();
    assert_eq!(r.phase, crate::rocket::Phase::Idle);
    assert!(r.begin_charge());
    assert_eq!(r.phase, crate::rocket::Phase::Charging);
    // Charging again does not restart (returns false).
    assert!(!r.begin_charge());
    r.charge_up(1.0);
    assert!((r.charge - 1.0 / crate::rocket::CHARGE_SECS).abs() < 1e-3);
    // Overcharging clamps at 1.0.
    r.charge_up(10.0);
    assert!((r.charge - 1.0).abs() < 1e-6);
}

#[test]
fn rocket_low_charge_fizzles() {
    let mut r = crate::rocket::Rocket::default();
    r.begin_charge();
    r.charge_up(0.01); // well under MIN_CHARGE
    assert!(!r.launch(test_bounds()));
    assert_eq!(r.phase, crate::rocket::Phase::Idle);
}

#[test]
fn rocket_launch_flies_and_explodes_offscreen() {
    let mut r = crate::rocket::Rocket::default();
    r.begin_charge();
    r.charge_up(2.0); // full charge
    assert!(r.launch(test_bounds()));
    assert_eq!(r.phase, crate::rocket::Phase::Flying);
    // Direction is up-and-to-the-right.
    assert!(r.dir.x > 0.0 && r.dir.y < 0.0);
    // Step until it leaves the panel and explodes.
    let mut exploded = false;
    for _ in 0..600 {
        if r.step(0.016, test_bounds()) {
            exploded = true;
            break;
        }
    }
    assert!(exploded, "rocket should explode after leaving the panel");
    assert_eq!(r.phase, crate::rocket::Phase::Exploding);
    assert!(!r.sparks.is_empty(), "explosion spawns sparks");
    // After the boom window it returns to Idle.
    for _ in 0..200 {
        r.step(0.016, test_bounds());
    }
    assert_eq!(r.phase, crate::rocket::Phase::Idle);
    assert!(r.trail.is_empty() && r.sparks.is_empty());
}

#[test]
fn rocket_whoosh_and_boom_wavs_are_valid() {
    let w = synth_whoosh(0.5);
    assert!(w.len() > 44);
    assert_eq!(&w[0..4], b"RIFF");
    let b = synth_boom(0.5);
    assert!(b.len() > 44);
    assert_eq!(&b[0..4], b"RIFF");
    // The note synth still works after the refactor.
    let n = synth_note(440.0, 0.1);
    assert_eq!(&n[0..4], b"RIFF");
}

// ===================== v6: Weather Wars =====================

#[test]
fn weather_code_classification() {
    use crate::weatherfx::*;
    assert!(is_snowy(71));
    assert!(is_snowy(86));
    assert!(!is_snowy(95));
    assert!(!is_snowy(0));
    assert!(is_stormy(95));
    assert!(is_stormy(99));
    assert!(!is_stormy(71));
    // Snow shows when snowy OR below freezing.
    assert!(snow_active(0, 20.0)); // cold but clear
    assert!(snow_active(71, 40.0)); // snowy but warm
    assert!(!snow_active(0, 60.0)); // warm and clear
    assert!(!snow_active(95, 70.0)); // storm, not cold, not snowy
}

#[test]
fn wind_force_scales_and_gusts() {
    use crate::weatherfx::wind_force;
    // Calm days produce no push.
    assert_eq!(wind_force(1.0, 0.0), 0.0);
    assert_eq!(wind_force(2.9, 1.0), 0.0);
    // Strong wind produces a force that swings with the gust sine.
    let a = wind_force(30.0, 0.0); // sin(0)=0 -> no instantaneous push
    assert_eq!(a, 0.0);
    let b = wind_force(30.0, std::f32::consts::FRAC_PI_2 / 0.4); // sin(t*0.4)=1 peak
    assert!(b > 0.0);
    assert!((b - 150.0).abs() < 1.0); // 30 mph * 5 = 150 at peak
    // The force is bounded by wind*5.
    for t in 0..20 {
        let f = wind_force(25.0, t as f32);
        assert!(f.abs() <= 125.0 + 0.01);
    }
}

#[test]
fn snow_flakes_fall_and_recycle() {
    use crate::weatherfx::Snow;
    let mut snow = Snow::default();
    let bounds = test_bounds();
    snow.top_up(20, bounds);
    assert_eq!(snow.flakes.len(), 20);
    // top_up is idempotent once at target.
    snow.top_up(20, bounds);
    assert_eq!(snow.flakes.len(), 20);
    // Step: flakes move down and stay within a sane range (recycled at top).
    let y0 = snow.flakes[0].y;
    for i in 0..200 {
        snow.step(0.05, i as f32 * 0.05, bounds);
    }
    assert_eq!(snow.flakes.len(), 20); // none lost
    assert!(snow.flakes.iter().all(|f| f.y < bounds.max.y + 20.0));
    assert!(snow.flakes.iter().any(|f| f.y != y0)); // they moved
}

#[test]
fn lightning_fires_on_schedule_and_decays() {
    use crate::weatherfx::Lightning;
    let mut lt = Lightning::default();
    // First bolt fires once next_in elapses.
    let mut fired = 0;
    for _ in 0..600 {
        // 600 steps * 0.05 = 30 s, enough for several bolts.
        if lt.tick(0.05) {
            fired += 1;
        }
    }
    assert!(fired >= 3, "storm should produce multiple bolts, got {}", fired);
    // Flash decays to zero between bolts.
    for _ in 0..100 {
        lt.tick(0.05);
    }
    assert!(lt.flash <= 1.0);
}

#[test]
fn thunder_wav_is_valid() {
    let t = synth_thunder(0.5);
    assert!(t.len() > 44);
    assert_eq!(&t[0..4], b"RIFF");
}

#[test]
fn slots_spin_reels_and_pay() {
    use crate::slots::*;
    let mut s = Slots::default();
    assert!(!s.spinning);
    s.spin();
    assert!(s.spinning);
    // Reel 0 has locked by 1.0s (stops at 0.6), reel 2 still cycling.
    assert_eq!(s.face(0, 1.0), s.final_reels[0] as usize);
    // The spin finishes after the last stop time.
    let done = s.step(2.0);
    assert_eq!(done, Some(s.final_reels));
    assert!(!s.spinning);
    // Stepping again is a no-op.
    assert_eq!(s.step(0.1), None);
    // Payouts and matching.
    assert_eq!(matches(&[1, 1, 1]), 3);
    assert_eq!(matches(&[0, 0, 1]), 2);
    assert_eq!(matches(&[1, 0, 1]), 2);
    assert_eq!(matches(&[0, 1, 2]), 0);
    assert_eq!(payout_mult(3), 2.0);
    assert_eq!(payout_mult(2), 1.0);
    assert_eq!(payout_mult(0), 1.0);
    assert!(outcome_msg(3).contains("JACKPOT"));
    // Symbols stay in range across many spins.
    let mut s2 = Slots::default();
    for _ in 0..50 {
        s2.spin();
        for r in s2.final_reels {
            assert!((r as usize) < SYMBOLS.len());
        }
    }
}

#[test]
fn ghost_mode_basics() {
    use crate::ghost::*;
    assert!(is_after_dark(23));
    assert!(is_after_dark(0));
    assert!(is_after_dark(4));
    assert!(!is_after_dark(12));
    assert!(!is_after_dark(21));
    // Ghosts drift, recycle, and never disappear.
    let mut gs = Ghosts::default();
    let bounds = test_bounds();
    gs.top_up(4, bounds);
    assert_eq!(gs.list.len(), 4);
    let mut whispered = 0;
    for i in 0..400 {
        if gs.step(0.05, i as f32 * 0.05, bounds) {
            whispered += 1;
        }
    }
    assert_eq!(gs.list.len(), 4);
    assert!(whispered >= 2, "20s of haunting, got {whispered} whispers");
    // Whispers are never empty.
    let mut s = 3u32;
    let w1 = whisper(&mut s);
    assert!(!w1.is_empty());
}

#[test]
fn peely_answers_questions() {
    // Keyword routing is stable and never empty.
    let mut s1 = 1u32;
    let a = crate::peely::answer("what is the meaning of life?", &mut s1);
    assert!(a.contains("42"), "got: {a}");
    let mut s2 = 2u32;
    let b = crate::peely::answer("i feel sad and lonely", &mut s2);
    assert!(b.to_lowercase().contains("bunch"), "got: {b}");
    let mut s3 = 3u32;
    let c = crate::peely::answer("tell me a joke", &mut s3);
    let mut s4 = 3u32;
    let d = crate::peely::answer("joke", &mut s4);
    assert_eq!(c, d, "routing must not depend on the seed");
    // Fallback wisdom rotates with the seed but is never empty.
    let mut s = 7u32;
    let e = crate::peely::answer("asdf qqq zzz", &mut s);
    assert!(!e.is_empty());
    let mut s = 8u32;
    let f = crate::peely::answer("qwerty uiop", &mut s);
    assert!(!f.is_empty());
    // Case-insensitive.
    let mut s5 = 5u32;
    let g = crate::peely::answer("TELL ME ABOUT MONEY", &mut s5);
    assert!(g.to_lowercase().contains("peel"), "got: {g}");
}

#[test]
fn pile_wind_pushes_sideways() {
    let mut pile = BananaPile::default();
    pile.spawn(100.0);
    let bounds = test_bounds();
    // Let it settle on the floor first.
    for _ in 0..100 {
        pile.step(0.016, bounds);
    }
    // Place it on the left so a rightward wind has room to push it.
    pile.bananas[0].x = 60.0;
    pile.bananas[0].vx = 0.0;
    let x_before = pile.bananas[0].x;
    // Apply a strong rightward wind for a while.
    pile.wind = 600.0;
    for _ in 0..40 {
        pile.step(0.016, bounds);
    }
    pile.wind = 0.0;
    assert!(
        pile.bananas[0].x > x_before,
        "wind should push the banana right: {} -> {}",
        x_before,
        pile.bananas[0].x
    );
}
