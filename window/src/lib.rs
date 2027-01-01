//! Fenêtre du jeu : montre l'atelier et transmet les choix du joueur.
//!
//! Aucune règle du jeu ici : tout passe par `objectif_noel::workshop::Game`.

use std::fmt::Display;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::time::Duration;

use eframe::egui::{self, Color32, DragValue, Grid, ProgressBar, RichText, Ui};
use objectif_noel::requirements::{Article, Lot, Quantities, Requirements, amount, requirements};
use objectif_noel::texts;
use objectif_noel::workshop::{self, DEFAULT_ORDER, Error, Game, LotView, Progress, Report, Station, Stop};
use simwright::content::Catalog;
use simwright::localization::Translations;

/// Vitesses proposées, en minutes de jeu par seconde.
const SPEEDS: [NonZeroU32; 4] = [
    NonZeroU32::new(1).unwrap(),
    NonZeroU32::new(5).unwrap(),
    NonZeroU32::new(20).unwrap(),
    NonZeroU32::new(60).unwrap(),
];
const PROBLEM: Color32 = Color32::from_rgb(200, 60, 50);
const SUCCESS: Color32 = Color32::from_rgb(40, 140, 80);

/// La commande en préparation.
#[derive(Debug)]
struct Setup {
    tops: u32,
    cars: u32,
    wood: u32,
    /// Lots à faire, dans l'ordre du joueur. Leur somme vaut toujours les besoins.
    lots: Vec<(Article, u64)>,
    missing_wood: u64,
}

/// Ce que le joueur a demandé pendant l'affichage d'une image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Start,
    New,
    TogglePlay,
    Speed(NonZeroU32),
    End,
    Save,
    Load,
    /// Échange deux lots pendant la partie.
    Swap(usize, usize),
}

/// La fenêtre et la partie qu'elle montre.
#[derive(Debug)]
pub struct App {
    texts: Translations,
    language: String,
    catalog: Catalog,
    setup: Setup,
    game: Option<Game>,
    playing: bool,
    speed: NonZeroU32,
    file: String,
    /// Dernier message, et s'il annonce un problème.
    message: Option<(String, bool)>,
}

impl App {
    /// Prépare la fenêtre dans la langue demandée.
    ///
    /// # Errors
    /// Refuse un contenu ou un fichier de langue invalide.
    pub fn new(request: &str) -> Result<Self, String> {
        let texts = texts::load().map_err(|error| error.to_string())?;
        let language = texts.choose(request).to_owned();
        let catalog = workshop::load(workshop::CONTENT).map_err(|error| error.to_string())?;
        let file = std::env::home_dir()
            .unwrap_or_default()
            .join("objectif-noel.toml");
        let mut app = Self {
            texts,
            language,
            catalog,
            setup: Setup {
                tops: 3,
                cars: 1,
                wood: 180,
                lots: Vec::new(),
                missing_wood: 0,
            },
            game: None,
            playing: false,
            speed: SPEEDS[1],
            file: file.display().to_string(),
            message: None,
        };
        app.count_needs(true);
        Ok(app)
    }

    /// Fichier des sauvegardes.
    pub fn set_file(&mut self, file: String) {
        self.file = file;
    }

    fn say(&self, key: &str) -> String {
        self.texts.text(&self.language, key, &[])
    }

    fn fill(&self, key: &str, arguments: &[(&str, &dyn Display)]) -> String {
        self.texts.text(&self.language, key, arguments)
    }

    fn fail(&mut self, error: &Error) {
        self.message = Some((error.explain(&self.texts, &self.language), true));
    }

    /// Recalcule les besoins. Une nouvelle commande remet les lots dans l'ordre habituel.
    fn count_needs(&mut self, new_lots: bool) {
        let (demand, stock) = self.setup.quantities();
        match requirements(&self.catalog, &demand, &stock) {
            Ok(Requirements {
                to_make,
                missing_wood,
            }) => {
                self.setup.missing_wood = missing_wood;
                if new_lots {
                    let lots = DEFAULT_ORDER.map(|article| (article, amount(&to_make, article)));
                    self.setup.lots = lots.into_iter().filter(|&(_, count)| count > 0).collect();
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Start => self.start(),
            Action::New => {
                self.game = None;
                self.playing = false;
                self.message = None;
            }
            Action::TogglePlay => self.playing = !self.playing,
            Action::Speed(speed) => self.speed = speed,
            Action::End => {
                if let Some(Err(error)) = self.game.as_mut().map(|game| game.advance(None)) {
                    self.fail(&error);
                }
            }
            Action::Save => self.save(),
            Action::Load => self.load(),
            Action::Swap(first, second) => {
                if let Some(game) = &mut self.game {
                    game.swap_lots(first, second);
                }
            }
        }
    }

    fn start(&mut self) {
        let (demand, stock) = self.setup.quantities();
        let lots = self.setup.lots.iter().map(|&(article, count)| Lot {
            article,
            amount: Some(count),
        });
        let order: Vec<_> = lots.collect();
        let started = Game::start(&self.catalog, &demand, &stock, &order)
            .and_then(|mut game| game.advance(Some(0)).map(|()| game));
        match started {
            Ok(game) => {
                self.game = Some(game);
                self.playing = true;
                self.message = None;
            }
            Err(error) => self.fail(&error),
        }
    }

    fn save(&mut self) {
        let Some(game) = &self.game else {
            return;
        };
        match game.save(&self.catalog) {
            Ok(text) => {
                let path = PathBuf::from(&self.file);
                self.message = Some(match simwright::persistence::write_file(&path, &text) {
                    Ok(()) => (self.say("window.saved"), false),
                    Err(error) => (format!("{}: {error}", self.file), true),
                });
            }
            Err(error) => self.fail(&error),
        }
    }

    /// Un fichier refusé laisse la partie en cours intacte.
    fn load(&mut self) {
        let text = match std::fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(error) => {
                self.message = Some((format!("{}: {error}", self.file), true));
                return;
            }
        };
        match Game::load(&text, &self.catalog) {
            Ok(game) => {
                self.game = Some(game);
                self.playing = false;
                self.message = Some((self.say("window.loaded"), false));
            }
            Err(error) => self.fail(&error),
        }
    }

    /// Affiche une image, après avoir avancé la partie du temps écoulé.
    pub fn show(&mut self, ui: &mut Ui, elapsed: Duration) {
        if let Some(game) = &mut self.game {
            if self.playing {
                game.play(elapsed, self.speed);
            }
            self.playing &= game.in_progress();
            if self.playing {
                ui.ctx().request_repaint();
            }
        }

        let mut action = None;
        egui::Panel::top("controls").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| self.controls(ui, &mut action));
            ui.add_space(4.0);
        });
        egui::Panel::left("side")
            .resizable(false)
            .exact_size(310.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.game.is_some() {
                        self.stock(ui);
                        self.order_in_play(ui, &mut action);
                    } else {
                        self.preparation(ui, &mut action);
                    }
                });
            });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| self.workshop(ui));
        });
        if let Some(action) = action {
            self.act(action);
            ui.ctx().request_repaint();
        }
    }

    fn controls(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        if let Some(game) = &self.game {
            let seconds = game.seconds();
            let (day, hours, minutes) = (
                seconds / 86_400 + 1,
                seconds / 3600 % 24,
                format!("{:02}", seconds / 60 % 60),
            );
            let clock = self.fill(
                "window.clock",
                &[("day", &day), ("hours", &hours), ("minutes", &minutes)],
            );
            ui.label(RichText::new(clock).heading().monospace());
            ui.separator();
            let moving = game.in_progress();
            let play = if self.playing {
                "window.pause"
            } else {
                "window.play"
            };
            if ui
                .add_enabled(moving, egui::Button::new(self.say(play)))
                .clicked()
            {
                *action = Some(Action::TogglePlay);
            }
            for speed in SPEEDS {
                let label = self.fill("window.speed", &[("count", &speed)]);
                if ui.selectable_label(self.speed == speed, label).clicked() {
                    *action = Some(Action::Speed(speed));
                }
            }
            if ui
                .add_enabled(moving, egui::Button::new(self.say("window.end")))
                .clicked()
            {
                *action = Some(Action::End);
            }
            ui.separator();
            if ui.button(self.say("window.new")).clicked() {
                *action = Some(Action::New);
            }
            if ui.button(self.say("window.save")).clicked() {
                *action = Some(Action::Save);
            }
        }
        if ui.button(self.say("window.load")).clicked() {
            *action = Some(Action::Load);
        }
        let help = self.say("window.file");
        ui.add(egui::TextEdit::singleline(&mut self.file).desired_width(170.0))
            .on_hover_text(help);
    }

    /// Avant le départ : la commande, le bois et l'ordre des lots.
    fn preparation(&mut self, ui: &mut Ui, action: &mut Option<Action>) {
        ui.add_space(6.0);
        ui.heading(self.say("window.order"));
        let (tops, cars, wood) = (
            self.say("article.tops"),
            self.say("article.cars"),
            self.say("article.wood"),
        );
        let (mut demand_changed, mut wood_changed) = (false, false);
        Grid::new("demand").num_columns(2).show(ui, |ui| {
            demand_changed |= number(ui, &tops, &mut self.setup.tops);
            demand_changed |= number(ui, &cars, &mut self.setup.cars);
            wood_changed = number(ui, &wood, &mut self.setup.wood);
        });
        if demand_changed || wood_changed {
            self.message = None;
            self.count_needs(demand_changed);
        }
        if self.setup.missing_wood > 0 {
            let missing = self.fill(
                "requirements.missing_wood",
                &[("count", &self.setup.missing_wood)],
            );
            ui.colored_label(PROBLEM, missing);
        }

        ui.add_space(12.0);
        ui.heading(self.say("window.lots"));
        ui.small(self.say("window.lots_help"));
        ui.add_space(4.0);
        self.lot_list(ui);
        ui.add_space(12.0);
        let start = egui::Button::new(RichText::new(self.say("window.start")).strong());
        if ui.add_enabled(!self.setup.lots.is_empty(), start).clicked() {
            *action = Some(Action::Start);
        }
    }

    fn lot_list(&mut self, ui: &mut Ui) {
        if self.setup.lots.is_empty() {
            ui.label(self.say("window.nothing"));
        }
        let last = self.setup.lots.len().saturating_sub(1);
        let mut change = None;
        Grid::new("lots")
            .num_columns(5)
            .min_col_width(0.0)
            .striped(true)
            .show(ui, |ui| {
                for (rank, &(article, count)) in self.setup.lots.iter().enumerate() {
                    ui.label(format!("{}.", rank + 1));
                    ui.label(format!("{count} × {}", self.say(article.key())));
                    let mut button = |ui: &mut Ui, enabled, text: &str, help, edit| {
                        let button =
                            ui.add_enabled(enabled, egui::Button::new(RichText::new(text).monospace()));
                        if button.on_hover_text(self.say(help)).clicked() {
                            change = Some((rank, edit));
                        }
                    };
                    button(ui, rank > 0, "▲", "window.up", Edit::Up);
                    button(ui, rank < last, "▼", "window.down", Edit::Down);
                    button(ui, count > 1, "½", "window.split", Edit::Split);
                    ui.end_row();
                }
            });
        if let Some((rank, edit)) = change {
            self.setup.edit(rank, edit);
        }
    }

    /// Pendant la partie : les lots qui restent, encore à déplacer.
    fn order_in_play(&self, ui: &mut Ui, action: &mut Option<Action>) {
        let Some(game) = self.game.as_ref().filter(|game| game.in_progress()) else {
            return;
        };
        // Une erreur de contenu est déjà affichée au centre.
        let lots = game.lots(&self.catalog).unwrap_or_default();
        let left: Vec<_> = lots
            .iter()
            .enumerate()
            .filter(|(_, lot)| lot.progress != Progress::Done)
            .collect();
        ui.add_space(12.0);
        ui.heading(self.say("window.lots"));
        ui.small(self.say("window.lots_in_play"));
        ui.add_space(4.0);
        Grid::new("lots in play")
            .num_columns(4)
            .min_col_width(0.0)
            .striped(true)
            .show(ui, |ui| {
                for (row, &(rank, lot)) in left.iter().enumerate() {
                    ui.label(format!("{}.", row + 1));
                    ui.label(format!(
                        "{}/{} × {}",
                        lot.made,
                        lot.planned,
                        self.say(lot.article.key())
                    ));
                    let above = row.checked_sub(1).and_then(|row| left.get(row));
                    for (neighbour, text, help) in
                        [(above, "▲", "window.up"), (left.get(row + 1), "▼", "window.down")]
                    {
                        let button = egui::Button::new(RichText::new(text).monospace());
                        let button = ui.add_enabled(neighbour.is_some(), button);
                        if button.on_hover_text(self.say(help)).clicked()
                            && let Some(&(other, _)) = neighbour
                        {
                            *action = Some(Action::Swap(rank, other));
                        }
                    }
                    ui.end_row();
                }
            });
    }

    fn stock(&self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.heading(self.say("window.stock"));
        let Some(Ok(report)) = self.game.as_ref().map(|game| game.report(&self.catalog)) else {
            return;
        };
        Grid::new("stock").num_columns(2).striped(true).show(ui, |ui| {
            for article in Article::ALL {
                ui.label(self.say(article.key()));
                let count = amount(&report.stock, article).to_string();
                ui.label(RichText::new(count).monospace().strong());
                ui.end_row();
            }
        });
    }

    fn workshop(&self, ui: &mut Ui) {
        if let Some((message, problem)) = &self.message {
            ui.colored_label(if *problem { PROBLEM } else { SUCCESS }, message);
        }
        let Some(game) = &self.game else {
            ui.add_space(6.0);
            ui.label(self.say("window.welcome"));
            return;
        };
        let (lots, report) = match (game.lots(&self.catalog), game.report(&self.catalog)) {
            (Ok(lots), Ok(report)) => (lots, report),
            (Err(error), _) | (_, Err(error)) => {
                ui.colored_label(PROBLEM, error.explain(&self.texts, &self.language));
                return;
            }
        };
        self.outcome(ui, &report);
        ui.columns(Station::ALL.len(), |columns| {
            for (ui, station) in columns.iter_mut().zip(Station::ALL) {
                self.station(ui, station, &lots);
            }
        });
    }

    fn outcome(&self, ui: &mut Ui, report: &Report) {
        match report.stopped {
            Some(Stop::Paused) => {}
            Some(stop) => {
                let reason = self.say(stop.key());
                let text = self.fill("workshop.stopped", &[("reason", &reason)]);
                ui.colored_label(PROBLEM, RichText::new(text).strong());
            }
            None => {
                let (hours, minutes) = (report.minutes / 60, report.minutes % 60);
                let text = self.fill("window.complete", &[("hours", &hours), ("minutes", &minutes)]);
                ui.colored_label(SUCCESS, RichText::new(text).strong());
            }
        }
    }

    fn station(&self, ui: &mut Ui, station: Station, lots: &[LotView]) {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(self.say(station.key()));
            let here = || lots.iter().filter(|lot| lot.station == Some(station));
            let current = here().find_map(|lot| match lot.progress {
                Progress::Working { permille } => Some((lot.article, permille)),
                _ => None,
            });
            // Toujours une barre : la carte garde sa hauteur quand le poste se libère.
            let (name, permille) = match current {
                Some((article, permille)) => (self.say(article.key()), permille),
                None => (self.say("window.idle"), 0),
            };
            let part = f32::from(u16::try_from(permille).unwrap_or(1000)) / 1000.0;
            let mut bar = ProgressBar::new(part).text(name);
            if current.is_none() {
                // egui dessine un bout de barre même à zéro.
                bar = bar.fill(Color32::TRANSPARENT);
            }
            ui.add(bar);
            ui.add_space(6.0);
            for lot in here() {
                self.lot(ui, lot);
            }
        });
    }

    fn lot(&self, ui: &mut Ui, lot: &LotView) {
        let counted = self.fill("window.made", &[("made", &lot.made), ("planned", &lot.planned)]);
        let title = RichText::new(format!("{} : {counted}", self.say(lot.article.key())));
        let waits_for = |key| self.fill("window.waits_for", &[("name", &self.say(key))]);
        let (title, detail) = match lot.progress {
            Progress::Working { .. } => (title.strong(), self.say("workshop.in_progress")),
            Progress::WaitsForStation(station) => (title, waits_for(station.key())),
            Progress::WaitsForArticle(article) => (title, waits_for(article.key())),
            Progress::Waits => (title, self.say("window.waits")),
            Progress::Done => (title.weak(), self.say("window.done")),
        };
        ui.label(title);
        ui.small(detail);
        ui.add_space(4.0);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // Une fenêtre figée un moment ne doit pas faire sauter la partie.
        let elapsed = ui.input(|input| input.stable_dt).clamp(0.0, 0.1);
        self.show(ui, Duration::from_secs_f32(elapsed));
    }
}

#[derive(Debug, Clone, Copy)]
enum Edit {
    Up,
    Down,
    Split,
}

impl Setup {
    fn quantities(&self) -> (Quantities, Quantities) {
        let demand = [(Article::Top, self.tops.into()), (Article::Car, self.cars.into())];
        (
            Quantities::from(demand),
            Quantities::from([(Article::Wood, self.wood.into())]),
        )
    }

    fn edit(&mut self, rank: usize, edit: Edit) {
        match edit {
            Edit::Up => self.lots.swap(rank, rank - 1),
            Edit::Down => self.lots.swap(rank, rank + 1),
            Edit::Split => {
                let (article, count) = self.lots[rank];
                self.lots[rank].1 = count.div_ceil(2);
                self.lots.insert(rank + 1, (article, count / 2));
            }
        }
    }
}

/// Une ligne avec un nombre à régler. Dit s'il a changé.
fn number(ui: &mut Ui, name: &str, value: &mut u32) -> bool {
    let label = ui.label(name);
    let changed = ui
        .add(DragValue::new(value).range(0..=100_000))
        .labelled_by(label.id)
        .changed();
    ui.end_row();
    changed
}
