//! Atelier simulé par le moteur : un tour, une scie, un établi, un entrepôt.

use serde::{Deserialize, Serialize};
use simwright::content::{Catalog, Diagnostic};
use simwright::engine::{Engine, Event, SimDuration, SimTime};
use simwright::industry::{Blocked, MachineId, Status};
use simwright::persistence;
use simwright::resources::{InventoryId, Refusal};

use crate::requirements::{Article, Lot, Quantities, amount, recipe, requirements, resource};

/// Contenu fourni avec le jeu.
pub const CONTENT: &str = include_str!("../content/workshop.toml");

const MINUTE: u64 = 60;
const MINUTE_NANOS: u64 = MINUTE * 1_000_000_000;
/// Une campagne dure une année de 365 jours.
const YEAR_MINUTES: u64 = 365 * 24 * 60;

/// Ordre suivi quand le joueur ne choisit pas.
const DEFAULT_ORDER: [Article; 6] = [
    Article::Body,
    Article::Shaft,
    Article::Wheel,
    Article::Chassis,
    Article::Top,
    Article::Car,
];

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
const STATE_VERSION: u32 = 1;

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
    lots: Vec<LotState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LotState {
    article: Article,
    machine: MachineId,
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
        for station in ["noel:lathe", "noel:saw", "noel:bench"] {
            // Deux places pour un poste : il est encore là quand son retour est promis.
            stores.open(store, resource(catalog, station)?, 2, 1)?;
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
            machines.push(LotState { article, machine });
        }
        // Une pièce bloquée explique les jouets qui l'attendent : les pièces d'abord.
        machines.sort_by_key(|lot| lot.article);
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

    /// Avance jusqu'à cette minute depuis le départ, ou jusqu'à la fin de l'année.
    ///
    /// # Errors
    /// Refuse une minute déjà passée.
    pub fn advance(&mut self, until: Option<u64>) -> Result<(), Error> {
        let minute = until.unwrap_or(YEAR_MINUTES).min(YEAR_MINUTES);
        let target = SimTime(minute * MINUTE_NANOS);
        let now = self.engine.now();
        if target < now {
            return Err(Error::Past {
                now: now.0 / MINUTE_NANOS,
            });
        }
        let last = &mut self.state.last_finish;
        let advanced = self.engine.run_until(target, |date, event| {
            if matches!(event, Event::Finished(_)) {
                *last = date.0;
            }
        });
        debug_assert!(advanced.is_ok());
        Ok(())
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
        let statuses = || {
            self.state
                .lots
                .iter()
                .filter_map(|lot| self.engine.machine(lot.machine))
        };
        let now = self.engine.now().0;
        // Tant qu'un poste travaille, les autres lots attendent sans être en panne.
        let stopped = if statuses().any(|status| matches!(status, Status::Running { .. })) {
            Some(if now < YEAR_MINUTES * MINUTE_NANOS {
                Stop::Paused
            } else {
                Stop::EndOfYear
            })
        } else {
            statuses().find_map(|status| match status {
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
