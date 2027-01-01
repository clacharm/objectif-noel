//! Atelier simulé par le moteur : un tour, une scie, un établi, un entrepôt.

use std::num::NonZeroU32;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use simwright::content::{Catalog, Diagnostic};
use simwright::engine::{Command, Engine, Event, SimDuration, SimTime};
use simwright::industry::{Blocked, MachineId, Status};
use simwright::localization::Translations;
use simwright::persistence;
use simwright::resources::{InventoryId, Refusal};

use crate::requirements::{Article, Lot, Quantities, amount, recipe, requirements, resource};

/// Contenu fourni avec le jeu.
pub const CONTENT: &str = include_str!("../content/workshop.toml");

const MINUTE: u64 = 60;
const MINUTE_NANOS: u64 = MINUTE * 1_000_000_000;
/// Une campagne dure une année de 365 jours.
const YEAR_MINUTES: u64 = 365 * 24 * 60;
const YEAR_END: SimTime = SimTime(YEAR_MINUTES * MINUTE_NANOS);
const SECONDS_PER_MINUTE: NonZeroU32 = NonZeroU32::new(60).unwrap();

/// Ordre suivi quand le joueur ne choisit pas.
pub const DEFAULT_ORDER: [Article; 6] = [
    Article::Body,
    Article::Shaft,
    Article::Wheel,
    Article::Chassis,
    Article::Top,
    Article::Car,
];

/// Poste de travail. Une recette en prend un, puis le rend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    Lathe,
    Saw,
    Bench,
}

impl Station {
    pub const ALL: [Self; 3] = [Self::Lathe, Self::Saw, Self::Bench];

    /// Identifiant de la ressource dans le contenu.
    pub fn resource(self) -> &'static str {
        match self {
            Self::Lathe => "noel:lathe",
            Self::Saw => "noel:saw",
            Self::Bench => "noel:bench",
        }
    }

    /// Clé du nom à afficher.
    pub fn key(self) -> &'static str {
        match self {
            Self::Lathe => "station.lathe",
            Self::Saw => "station.saw",
            Self::Bench => "station.bench",
        }
    }
}

/// Un lot vu de l'extérieur, dans l'ordre choisi par le joueur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LotView {
    pub article: Article,
    /// Poste pris par la recette.
    pub station: Option<Station>,
    pub planned: u64,
    pub made: u64,
    pub progress: Progress,
}

/// Où en est un lot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// Part de la pièce en cours, en millièmes.
    Working {
        permille: u64,
    },
    WaitsForStation(Station),
    WaitsForArticle(Article),
    /// Attend pour une autre raison, ou n'a pas commencé.
    Waits,
    Done,
}

/// Résultat d'une commande. L'atelier tourne jour et nuit : les horaires des
/// lutins ne sont pas encore simulés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Stock à la fin.
    pub stock: Quantities,
    /// Minutes jusqu'à la dernière pièce finie, ou jusqu'à la pause.
    pub minutes: u64,
    /// Ce qui a empêché de finir la commande.
    pub stopped: Option<Stop>,
}

/// Raison d'une commande incomplète.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Une machine attend, pour cette raison.
    Blocked(Blocked),
    /// L'année est finie.
    EndOfYear,
    /// Le travail continue : la partie est en pause.
    Paused,
}

impl Stop {
    /// Clé du texte à afficher.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Blocked(cause) => cause.key(),
            Self::EndOfYear => "workshop.end_of_year",
            Self::Paused => "workshop.in_progress",
        }
    }
}

/// Le contenu ne permet pas de préparer l'atelier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Fichier invalide, avec la liste des erreurs.
    Content(Vec<Diagnostic>),
    /// Définition absente du contenu.
    Missing(&'static str),
    /// Cette recette doit donner une pièce par cycle.
    Yield(&'static str),
    /// Le joueur demande plus de pièces qu'il n'en faut.
    TooMany { article: Article, needed: u64 },
    /// Quantité refusée par le moteur.
    Stock(Refusal),
    /// La pause demandée est déjà passée.
    Past { now: u64 },
    /// Sauvegarde refusée par le moteur.
    Save(persistence::Error),
    /// L'état du jeu ne correspond pas à la sauvegarde.
    State(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Content(errors) => {
                let lines: Vec<_> = errors.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            Self::Missing(key) => write!(f, "missing definition: {key}"),
            Self::Yield(key) => write!(f, "{key}: must make exactly one piece"),
            Self::TooMany { article, needed } => write!(f, "{}: only {needed} to make", article.resource()),
            Self::Past { now } => write!(f, "already at minute {now}"),
            Self::Save(error) => write!(f, "{error}"),
            Self::State(problem) => write!(f, "invalid game state: {problem}"),
            Self::Stock(refusal) => write!(f, "{refusal}"),
        }
    }
}
impl std::error::Error for Error {}

impl Error {
    /// Explique l'erreur dans la langue du joueur quand elle vient de ses choix.
    pub fn explain(&self, texts: &Translations, language: &str) -> String {
        match self {
            Self::TooMany { article, needed } => {
                let name = texts.text(language, article.key(), &[]);
                texts.text(
                    language,
                    "order.too_many",
                    &[("article", &name), ("needed", needed)],
                )
            }
            Self::Past { now } => texts.text(language, "workshop.past", &[("now", now)]),
            Self::Save(error) => texts.text(language, error.key(), &[]),
            // La cause exacte aide à signaler le problème.
            Self::State(problem) => {
                let reason = texts.text(language, "persistence.error.invalid", &[]);
                format!("{reason}\n{problem}")
            }
            _ => self.to_string(),
        }
    }
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        Self::Stock(refusal)
    }
}

impl From<persistence::Error> for Error {
    fn from(error: persistence::Error) -> Self {
        Self::Save(error)
    }
}

/// Lit le contenu de l'atelier.
///
/// # Errors
/// Refuse un contenu invalide, avec toutes ses erreurs.
pub fn load(content: &str) -> Result<Catalog, Error> {
    Catalog::load([("workshop.toml", content)]).map_err(Error::Content)
}

/// Complète l'ordre du joueur : ce qu'il ne cite pas passe à la fin.
fn schedule(order: &[Lot], mut left: Quantities) -> Result<Vec<(Article, u64)>, Error> {
    let needs = left.clone();
    let rest = DEFAULT_ORDER.map(|article| Lot {
        article,
        amount: None,
    });
    let mut lots = Vec::new();
    for lot in order.iter().chain(&rest) {
        let available = amount(&left, lot.article);
        let taken = lot.amount.unwrap_or(available);
        let after = available.checked_sub(taken).ok_or(Error::TooMany {
            article: lot.article,
            needed: amount(&needs, lot.article),
        })?;
        left.insert(lot.article, after);
        if taken > 0 {
            lots.push((lot.article, taken));
        }
    }
    Ok(lots)
}

/// Version de l'état du jeu dans une sauvegarde.
const STATE_VERSION: u32 = 2;

/// Ce que le jeu ajoute à la sauvegarde du moteur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    version: u32,
    store: InventoryId,
    /// Des voitures sont commandées : en parler dans le résultat.
    with_cars: bool,
    /// Date de la dernière pièce finie, en nanosecondes.
    last_finish: u64,
    /// Dans l'ordre choisi par le joueur.
    lots: Vec<LotState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LotState {
    article: Article,
    machine: MachineId,
    planned: u64,
    made: u64,
}

impl State {
    fn record(&mut self, date: SimTime, event: Event) {
        if let Event::Finished(machine) = event {
            self.last_finish = date.0;
            if let Some(lot) = self.lots.iter_mut().find(|lot| lot.machine == machine) {
                lot.made += 1;
            }
        }
    }
}

/// Une partie : le moteur et l'état propre au jeu.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    engine: Engine,
    state: State,
}

impl Game {
    /// Prépare la fabrication de ce qui manque, dans l'ordre choisi.
    ///
    /// Un poste libre prend le premier lot de la liste qui a ses pièces. Un lot qui
    /// attend laisse donc passer les suivants.
    ///
    /// # Errors
    /// Refuse un contenu incomplet, ou un ordre qui dépasse les besoins.
    pub fn start(
        catalog: &Catalog,
        demand: &Quantities,
        stock: &Quantities,
        order: &[Lot],
    ) -> Result<Self, Error> {
        let lots = schedule(order, requirements(catalog, demand, stock)?.to_make)?;

        let mut engine = Engine::new(SimDuration::from_secs(MINUTE).ok_or(Error::Stock(Refusal::Overflow))?);
        let stores = engine.stores_mut();
        let store = stores.add_inventory()?;
        for article in Article::ALL {
            // L'entrepôt n'a pas encore de limite de place.
            stores.open(
                store,
                resource(catalog, article.resource())?,
                u64::MAX,
                amount(stock, article),
            )?;
        }
        for station in Station::ALL {
            // Deux places pour un poste : il est encore là quand son retour est promis.
            stores.open(store, resource(catalog, station.resource())?, 2, 1)?;
        }

        // Une machine du moteur par lot : il sert les premières ajoutées en premier.
        let mut machines = Vec::new();
        for (article, cycles) in lots {
            let Some(key) = article.recipe() else {
                continue;
            };
            let machine = engine.add_machine(recipe(catalog, article, key)?, store, store);
            // La machine vient d'être créée : elle est connue.
            let known = engine.set_cycles(machine, Some(cycles));
            debug_assert!(known.is_ok());
            machines.push(LotState {
                article,
                machine,
                planned: cycles,
                made: 0,
            });
        }
        Ok(Self {
            engine,
            state: State {
                version: STATE_VERSION,
                store,
                with_cars: amount(demand, Article::Car) > 0,
                last_finish: 0,
                lots: machines,
            },
        })
    }

    /// Avance jusqu'à cette minute depuis le départ, sans dépasser l'année.
    ///
    /// Sans minute, s'arrête à la dernière pièce : après, plus rien ne bouge.
    ///
    /// # Errors
    /// Refuse une minute déjà passée.
    pub fn advance(&mut self, until: Option<u64>) -> Result<(), Error> {
        let now = self.engine.now();
        let Some(minute) = until else {
            // Chercher la fin sur une copie, puis s'y arrêter.
            let mut end = self.clone();
            end.run_until(YEAR_END);
            if end.working() {
                *self = end;
            } else {
                self.run_until(SimTime(end.state.last_finish).max(now));
            }
            return Ok(());
        };
        let target = SimTime(minute.min(YEAR_MINUTES) * MINUTE_NANOS);
        if target < now {
            return Err(Error::Past {
                now: now.0 / MINUTE_NANOS,
            });
        }
        self.run_until(target);
        Ok(())
    }

    /// La date ne doit pas être déjà passée.
    fn run_until(&mut self, target: SimTime) {
        let state = &mut self.state;
        let advanced = self
            .engine
            .run_until(target, |date, event| state.record(date, event));
        debug_assert!(advanced.is_ok());
    }

    /// Avance du temps réel écoulé, à cette vitesse en minutes de jeu par seconde.
    ///
    /// Ne fait rien quand plus rien ne peut bouger.
    pub fn play(&mut self, elapsed: Duration, minutes_per_second: NonZeroU32) {
        if !self.in_progress() {
            return;
        }
        let speed = minutes_per_second.saturating_mul(SECONDS_PER_MINUTE);
        self.engine.set_speed(speed, NonZeroU32::MIN);
        let state = &mut self.state;
        let advanced = self
            .engine
            .drive(elapsed, |date, event| state.record(date, event));
        debug_assert!(advanced.is_ok());
    }

    /// Échange deux lots de l'ordre, désignés par leur rang dans [`Game::lots`].
    ///
    /// La pièce en cours se termine toujours. Ne fait rien si un rang n'existe pas.
    pub fn swap_lots(&mut self, first: usize, second: usize) {
        let lots = &mut self.state.lots;
        if first.max(second) >= lots.len() {
            return;
        }
        lots.swap(first, second);
        // Le moteur n'accepte que des dates futures : la suivante, avant tout autre départ.
        let date = SimTime(self.engine.now().0 + 1);
        for (rank, lot) in lots.iter().enumerate() {
            let priority = u32::try_from(rank).unwrap_or(u32::MAX);
            let sent = self
                .engine
                .submit(date, Command::SetPriority(lot.machine, priority));
            debug_assert!(sent.is_ok());
        }
    }

    /// Secondes de jeu depuis le départ.
    pub fn seconds(&self) -> u64 {
        self.engine.now().0 / 1_000_000_000
    }

    /// Un poste travaille, ou va commencer, et l'année n'est pas finie.
    pub fn in_progress(&self) -> bool {
        self.engine.now().0 < YEAR_MINUTES * MINUTE_NANOS && self.working()
    }

    fn working(&self) -> bool {
        self.state.lots.iter().any(|lot| {
            matches!(
                self.engine.machine(lot.machine),
                Some(Status::Running { .. } | Status::Ready)
            )
        })
    }

    /// Les lots, dans l'ordre choisi par le joueur.
    ///
    /// # Errors
    /// Refuse un contenu incomplet.
    pub fn lots(&self, catalog: &Catalog) -> Result<Vec<LotView>, Error> {
        let now = self.engine.now().0;
        let mut views = Vec::new();
        for lot in &self.state.lots {
            let mut station = None;
            if let Some(key) = lot.article.recipe() {
                let recipe = recipe(catalog, lot.article, key)?;
                for candidate in Station::ALL {
                    let id = resource(catalog, candidate.resource())?;
                    if recipe.inputs.iter().any(|&(used, _)| used == id) {
                        station = Some(candidate);
                    }
                }
            }
            let progress = match self.engine.machine(lot.machine) {
                Some(Status::Running { since, until }) => Progress::Working {
                    permille: (now - since.0).saturating_mul(1000) / (until.0 - since.0).max(1),
                },
                Some(Status::Done) => Progress::Done,
                Some(Status::Blocked(Blocked::Stores(Refusal::NotEnoughStock { needed, .. }))) => {
                    let key = catalog
                        .resource(needed.resource)
                        .map(|resource| resource.key.as_str());
                    let is = |name| key == Some(name);
                    let article = Article::ALL.into_iter().find(|article| is(article.resource()));
                    let busy = Station::ALL.into_iter().find(|station| is(station.resource()));
                    match (article, busy) {
                        (Some(article), _) => Progress::WaitsForArticle(article),
                        (_, Some(station)) => Progress::WaitsForStation(station),
                        _ => Progress::Waits,
                    }
                }
                _ => Progress::Waits,
            };
            views.push(LotView {
                article: lot.article,
                station,
                planned: lot.planned,
                made: lot.made,
                progress,
            });
        }
        Ok(views)
    }

    /// Des voitures sont commandées dans cette partie.
    pub fn with_cars(&self) -> bool {
        self.state.with_cars
    }

    /// Décrit l'atelier à la date atteinte.
    ///
    /// # Errors
    /// Refuse un contenu incomplet.
    pub fn report(&self, catalog: &Catalog) -> Result<Report, Error> {
        let now = self.engine.now().0;
        // Tant qu'un poste travaille, les autres lots attendent sans être en panne.
        let stopped = if self.working() {
            Some(if now < YEAR_MINUTES * MINUTE_NANOS {
                Stop::Paused
            } else {
                Stop::EndOfYear
            })
        } else {
            // Une pièce bloquée explique les jouets qui l'attendent : les pièces d'abord.
            let mut lots: Vec<_> = self.state.lots.iter().collect();
            lots.sort_by_key(|lot| lot.article);
            lots.iter()
                .find_map(|lot| match self.engine.machine(lot.machine)? {
                    Status::Blocked(cause) => Some(Stop::Blocked(cause)),
                    _ => None,
                })
        };
        let mut stock = Quantities::new();
        for article in Article::ALL {
            let id = resource(catalog, article.resource())?;
            let balance = self.engine.stores().balance(self.state.store, id);
            stock.insert(article, balance.map_or(0, |balance| balance.total));
        }
        let reached = if stopped == Some(Stop::Paused) {
            now
        } else {
            self.state.last_finish
        };
        Ok(Report {
            stock,
            minutes: reached / MINUTE_NANOS,
            stopped,
        })
    }

    /// Texte de la sauvegarde.
    ///
    /// # Errors
    /// Refuse un état que le moteur ne sait pas écrire.
    pub fn save(&self, catalog: &Catalog) -> Result<String, Error> {
        let state = toml::to_string(&self.state).map_err(|error| Error::State(error.to_string()))?;
        Ok(persistence::save(&self.engine, catalog, &state)?)
    }

    /// Reprend une partie sauvegardée.
    ///
    /// # Errors
    /// Refuse un fichier abîmé, d'une autre version, ou qui ne correspond pas au contenu.
    pub fn load(text: &str, catalog: &Catalog) -> Result<Self, Error> {
        let persistence::Loaded { engine, application } = persistence::load(text, catalog)?;
        let state: State = toml::from_str(&application).map_err(|error| Error::State(error.to_string()))?;
        if state.version != STATE_VERSION {
            return Err(Error::State(format!("version {}", state.version)));
        }
        let wood = resource(catalog, Article::Wood.resource())?;
        if engine.stores().balance(state.store, wood).is_none() {
            return Err(Error::State("unknown store".into()));
        }
        if state.lots.iter().any(|lot| engine.machine(lot.machine).is_none()) {
            return Err(Error::State("unknown machine".into()));
        }
        Ok(Self { engine, state })
    }
}

/// Fabrique ce qui manque dans l'ordre choisi, puis s'arrête.
///
/// # Errors
/// Refuse un contenu incomplet, ou un ordre qui dépasse les besoins.
pub fn produce(
    catalog: &Catalog,
    demand: &Quantities,
    stock: &Quantities,
    order: &[Lot],
) -> Result<Report, Error> {
    let mut game = Game::start(catalog, demand, stock, order)?;
    game.advance(None)?;
    game.report(catalog)
}
