// Banana Calc - a banana-themed calculator.
// The calculator itself lives in app.rs; everything else in focused modules.
mod achv;
mod app;
mod audio;
mod colors;
mod data;
mod expr;
mod scicore;
mod scikeys;
mod fx;
mod pet;
mod konami;
mod orchestra;
mod overlays;
mod pile;
mod rocket;
mod ghost;
mod peely;
mod slots;
mod keypad;
mod stockfeed;
mod v6fx;
mod ninja;
mod volcano;
mod market;
mod band;
mod ufo;
mod costumes;
mod microcalc;
mod radio;
mod v7fx;
mod askpeel;
mod boss;
mod butter;
mod fishing;
mod garden;
mod halloffame;
mod monkeys;
mod snake;
mod talkback;
mod v8fx;
mod theme;
mod ui;
mod serious;
mod daily;
mod peelypet;
mod weatherfx;
mod game2048;
mod evolution;
mod league;
mod timemachine;
mod forge;
mod card;
mod v10hub;
mod economy;
mod weather;
mod settings;
mod savesafe;
mod tycoon;
mod recipe;
mod jukebox;
mod v12fx;
mod bourse;
mod td;
mod rhythm;
mod v13fx;
mod museum;
mod peelylife;
mod bourse2;
mod v14fx;
mod v14hub;
mod caves;
mod casino;
mod codex;
mod v15fx;
mod v15hub;
mod quests;
mod lab;
mod space;
mod v16fx;
mod v16hub;
mod stacker;
mod v18hub;
mod contrast;
mod matchgame;
mod v19hub;
mod challenge;
mod blitz;
mod v20hub;
mod bingo;
mod match3;
mod mines;
mod breakout;
mod pinball;
mod v23hub;
mod v21hub;
mod v22hub;
mod blackjack;
mod skins;
mod palette;
mod v24hub;

#[cfg(test)]
mod app_tests;

use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    // v9: `--pet` runs the desktop-pet personality of this same binary.
    if std::env::args().any(|a| a == "--pet") {
        return run_desktop_pet();
    }
    let mut fonts = egui::FontDefinitions::default();
    // Try to load a color emoji font so emoji render if used.
    let emoji_paths = [
        "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
        "/usr/share/fonts/noto/NotoColorEmoji.ttf",
    ];
    for p in emoji_paths {
        if let Ok(data) = std::fs::read(p) {
            fonts.font_data.insert(
                "emoji".to_owned(),
                Arc::new(egui::FontData::from_owned(data)),
            );
            if let Some(fam) = fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
            {
                // Last in the list: fallback for emoji glyphs only. At the
                // front it would hijack spaces/ASCII with wide bitmap glyphs.
                fam.push("emoji".to_owned());
            }
            break;
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([360.0, 640.0])
            .with_resizable(false)
            .with_title("Banana Calc"),
        ..Default::default()
    };

    eframe::run_native(
        "Banana Calc",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(fonts);
            let (tx, rx) = std::sync::mpsc::channel();
            data::spawn_fetcher(tx);
            let mut app = app::BananaCalc::default();
            app.rx = Some(rx);
            // v4: restore pet/stats/achievements from the last session.
            app.load_save();
            Ok(Box::new(app))
        }),
    )
}

/// v9: the Peely desktop pet — a small frameless, transparent, always-on-top
/// window spawned by the main app (or directly, with `--pet`).
fn run_desktop_pet() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([150.0, 170.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_title("Peely"),
        ..Default::default()
    };
    eframe::run_native(
        "Peely",
        options,
        Box::new(|_cc| Ok(Box::new(peelypet::PeelyPet::default()))),
    )
}
