// v24: the hub command palette — Ctrl+K opens a search panel inside the hub
// that jumps to any tab (or runs a couple of quick actions). Pure UI wiring;
// no file I/O.
use crate::app::BananaCalc;
use eframe::egui::{self, RichText};

const BANANA: eframe::egui::Color32 = eframe::egui::Color32::from_rgb(255, 214, 10);
const CREAM: eframe::egui::Color32 = eframe::egui::Color32::from_rgb(255, 248, 220);
const DIM: eframe::egui::Color32 = eframe::egui::Color32::from_rgb(170, 165, 150);
const PANEL: eframe::egui::Color32 = eframe::egui::Color32::from_rgb(60, 48, 22);

/// What a palette entry does when chosen.
pub enum Choice {
    Tab(usize),
    FeedPet,
    ToggleSound,
}

/// All palette entries: every hub tab plus a couple of quick actions.
pub fn entries(c: &BananaCalc) -> Vec<(String, Choice)> {
    let mut v: Vec<(String, Choice)> = crate::v10hub::TABS
        .iter()
        .enumerate()
        .map(|(i, t)| (t.to_string(), Choice::Tab(i)))
        .collect();
    v.push(("Feed Peely \u{1f34c}".to_string(), Choice::FeedPet));
    v.push((
        if c.sound.muted {
            "Unmute sound \u{1f50a}".to_string()
        } else {
            "Mute sound \u{1f507}".to_string()
        },
        Choice::ToggleSound,
    ));
    v
}

/// Subsequence/substring fuzzy match, case-insensitive.
pub fn matches(query: &str, label: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let l = label.to_lowercase();
    if l.contains(&q) {
        return true;
    }
    let mut chars = l.chars();
    for qc in q.chars() {
        let mut found = false;
        for c in chars.by_ref() {
            if c == qc {
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}

/// Apply a choice: jump to a tab or run the action.
pub fn apply(c: &mut BananaCalc, choice: Choice) {
    match choice {
        Choice::Tab(i) => {
            c.v10hub_tab = i;
        }
        Choice::FeedPet => {
            let now = std::time::Instant::now();
            if c.pet.feed(now) && !c.sound.muted {
                crate::orchestra::play_note(523.0);
            }
            c.maybe_save();
        }
        Choice::ToggleSound => {
            c.sound.muted = !c.sound.muted;
            if !c.sound.muted {
                crate::orchestra::play_note(494.0);
            }
            c.maybe_save();
        }
    }
    c.palette_open = false;
}

/// The search panel, drawn inside the hub window in place of the tab bar.
pub fn palette_panel(ui: &mut egui::Ui, c: &mut BananaCalc) {
    // v24: focus the search box so typing works immediately, and let Esc close.
    let search_id = egui::Id::unique("banana_palette_search");
    ui.ctx().memory_mut(|m| m.request_focus(search_id));
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        c.palette_open = false;
        return;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new("\u{1f50d}").size(14.0));
        ui.add(
            egui::TextEdit::singleline(&mut c.palette_query)
                .id(search_id)
                .hint_text("search tabs\u{2026}")
                .desired_width(f32::INFINITY),
        );
        if ui
            .add(
                egui::Button::new(RichText::new("\u{2715}").size(12.0).color(CREAM))
                    .fill(PANEL)
                    .corner_radius(7.0),
            )
            .clicked()
        {
            c.palette_open = false;
        }
    });
    ui.add_space(4.0);
    let q = c.palette_query.clone();
    let all = entries(c);
    let found: Vec<(String, Choice)> = all
        .into_iter()
        .filter(|(label, _)| matches(&q, label))
        .take(8)
        .collect();
    if found.is_empty() {
        ui.label(RichText::new("no tabs match \u{2014} try \u{201c}pin\u{201d}").size(11.0).color(DIM));
        return;
    }
    egui::ScrollArea::vertical()
        .max_height(220.0)
        .show(ui, |ui| {
            for (label, choice) in found {
                let is_tab = matches!(choice, Choice::Tab(_));
                let resp = ui.add(
                    egui::Button::new(
                        RichText::new(label)
                            .size(12.5)
                            .strong()
                            .color(if is_tab { CREAM } else { BANANA }),
                    )
                    .fill(PANEL)
                    .corner_radius(7.0)
                    .min_size(egui::vec2(280.0, 26.0)),
                );
                if resp.clicked() {
                    apply(c, choice);
                    return; // `choice` moved; nothing else to do
                }
            }
        });
    ui.label(
        RichText::new("click to jump \u{2022} esc or Ctrl+K closes")
            .size(10.0)
            .color(DIM),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_substring_and_subsequence() {
        assert!(matches("", "Peel Snake"));
        assert!(matches("jack", "\u{1f923} Peel-jack"));
        assert!(matches("JACK", "Peel-jack"));
        assert!(matches("psn", "Peel Snake")); // subsequence p..s..n
        assert!(!matches("xyz", "Peel Snake"));
        assert!(matches("pin", "\u{1f579} Pinball"));
    }

    #[test]
    fn entries_cover_every_tab_plus_actions() {
        let c = crate::app::BananaCalc::default();
        let e = entries(&c);
        assert_eq!(e.len(), crate::v10hub::TABS.len() + 2);
        assert!(e.iter().any(|(l, _)| l.contains("Pinball")));
        assert!(e.iter().any(|(l, _)| l.contains("Feed Peely")));
    }
}
