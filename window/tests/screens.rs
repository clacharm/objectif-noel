//! La fenêtre, sans écran : les textes affichés et les clics.
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2};
use objectif_noel_window::App;

struct Screen {
    app: App,
    ctx: egui::Context,
    texts: Vec<(String, Pos2)>,
}

/// Un caractère absent des polices s'afficherait comme un carré vide.
fn check_glyphs(ctx: &egui::Context, shape: &Shape) {
    match shape {
        Shape::Text(text) => {
            let job = &text.galley.job;
            for section in &job.sections {
                let part = &job.text[section.byte_range.start.0..section.byte_range.end.0];
                let known = ctx.fonts_mut(|fonts| fonts.has_glyphs(&section.format.font_id, part));
                assert!(known, "{part}");
            }
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| check_glyphs(ctx, shape)),
        _ => {}
    }
}

fn collect(shape: &Shape, texts: &mut Vec<(String, Pos2)>) {
    match shape {
        Shape::Text(text) => {
            let center = text.pos + text.galley.size() / 2.0;
            texts.push((text.galley.text().to_owned(), center));
        }
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, texts)),
        _ => {}
    }
}

impl Screen {
    fn open(language: &str) -> Self {
        let mut screen = Self {
            app: App::new(language).unwrap(),
            ctx: egui::Context::default(),
            texts: Vec::new(),
        };
        screen.frames(Duration::ZERO);
        screen
    }

    fn frame(&mut self, events: Vec<Event>, elapsed: Duration) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1100.0, 720.0))),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| self.app.show(ui, elapsed));
        // Rien à dessiner : egui veut qu'on le dise.
        output.textures_delta.clear();
        self.texts.clear();
        for clipped in &output.shapes {
            check_glyphs(&self.ctx, &clipped.shape);
            collect(&clipped.shape, &mut self.texts);
        }
        for (text, _) in &self.texts {
            let untranslated = ["window.", "article.", "station.", "workshop.", "requirements."];
            assert!(!untranslated.iter().any(|key| text.starts_with(key)), "{text}");
        }
    }

    /// Plusieurs images : egui place certains éléments à la deuxième.
    fn frames(&mut self, elapsed: Duration) {
        for _ in 0..3 {
            self.frame(Vec::new(), elapsed);
        }
    }

    fn shows(&self, wanted: &str) -> bool {
        self.texts.iter().any(|(text, _)| text.contains(wanted))
    }

    /// Clique sur le n-ième texte exact.
    fn click(&mut self, wanted: &str, rank: usize) {
        let found: Vec<_> = self.texts.iter().filter(|(text, _)| text == wanted).collect();
        let pos = found
            .get(rank)
            .unwrap_or_else(|| panic!("{wanted}: {:?}", self.texts))
            .1;
        let press = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)], Duration::ZERO);
        self.frame(vec![press(true)], Duration::ZERO);
        self.frame(vec![press(false)], Duration::ZERO);
        self.frame(vec![Event::PointerGone], Duration::ZERO);
        self.frames(Duration::ZERO);
    }
}

#[test]
fn an_order_is_played_to_the_end() {
    let mut screen = Screen::open("fr");
    assert!(screen.shows("3 × corps") && screen.shows("Ordre de fabrication"));
    screen.click("Lancer l’atelier", 0);
    assert!(screen.shows("Jour 1, 0 h 00") && screen.shows("Tour") && screen.shows("0 sur 3"));
    // 3 images d'une seconde à 5 minutes par seconde.
    screen.frames(Duration::from_secs(1));
    assert!(screen.shows("Jour 1, 0 h 15"), "{:?}", screen.texts);
    assert!(screen.shows("travail en cours") && screen.shows("attend : Tour"));
    screen.click("Pause", 0);
    screen.frames(Duration::from_secs(1));
    assert!(screen.shows("Jour 1, 0 h 15") && screen.shows("Lecture"));
    screen.click("Aller à la fin", 0);
    assert!(screen.shows("Commande finie en 2 h 50 min") && screen.shows("Jour 1, 2 h 50"));
    screen.click("Nouvelle commande", 0);
    assert!(screen.shows("Lancer l’atelier"));
}

#[test]
fn lots_are_moved_and_split() {
    let mut screen = Screen::open("en");
    assert!(screen.shows("3 × bodies") && screen.shows("5 × shafts"));
    screen.click("½", 0);
    assert!(screen.shows("2 × bodies") && screen.shows("1 × bodies"));
    let height = |screen: &Screen, wanted: &str| {
        let found = screen.texts.iter().find(|(text, _)| text == wanted);
        found.unwrap().1.y
    };
    assert!(height(&screen, "1 × bodies") < height(&screen, "5 × shafts"));
    screen.click("▼", 1);
    assert!(height(&screen, "1 × bodies") > height(&screen, "5 × shafts"));
    screen.click("▲", 2);
    assert!(height(&screen, "1 × bodies") < height(&screen, "5 × shafts"));
}

#[test]
fn a_game_is_saved_and_loaded() {
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("window.toml");
    std::fs::write(&file, "broken").unwrap();
    let mut screen = Screen::open("en");
    screen.app.set_file(file.display().to_string());
    screen.click("Start the workshop", 0);
    screen.frames(Duration::from_secs(1));
    // Un fichier abîmé laisse la partie en cours intacte.
    screen.click("Load", 0);
    assert!(screen.shows("damaged") && screen.shows("Day 1, 0 h 15"));
    screen.click("Save", 0);
    assert!(screen.shows("Game saved"));
    screen.click("Go to the end", 0);
    assert!(screen.shows("Order finished in"));
    screen.click("Load", 0);
    assert!(screen.shows("Game loaded") && screen.shows("Day 1, 0 h 15") && screen.shows("Play"));
    screen.app.set_file("/missing/game.toml".into());
    screen.click("Load", 0);
    assert!(screen.shows("/missing/game.toml:"));
}

#[test]
fn lots_are_moved_during_the_game() {
    let mut screen = Screen::open("fr");
    screen.click("Lancer l’atelier", 0);
    screen.frames(Duration::from_secs(1));
    let height = |screen: &Screen, wanted: &str| {
        let found = screen.texts.iter().find(|(text, _)| text == wanted);
        found.unwrap().1.y
    };
    assert!(height(&screen, "0/3 × corps") < height(&screen, "0/5 × axes"));
    screen.click("▼", 0);
    assert!(height(&screen, "0/3 × corps") > height(&screen, "0/5 × axes"));
    // Le premier corps finit à 20 minutes, puis le tour passe aux axes : deux à 40 minutes.
    screen.frames(Duration::from_millis(1700));
    assert!(
        screen.shows("1/3 × corps") && screen.shows("2/5 × axes"),
        "{:?}",
        screen.texts
    );
    screen.click("Aller à la fin", 0);
    assert!(screen.shows("Commande finie en") && !screen.shows("▼"));
}
