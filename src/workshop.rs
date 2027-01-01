//! Atelier de toupies simulé par le moteur : un tour, un établi, un entrepôt.

use simwright::content::{Catalog, Diagnostic};
use simwright::engine::{Engine, Event, SimDuration, SimTime};
use simwright::industry::{Blocked, Status};
use simwright::resources::{InventoryId, Refusal, ResourceId};

use crate::top_requirements;

/// Contenu fourni avec le jeu.
pub const CONTENT: &str = include_str!("../content/workshop.toml");

const MINUTE: u64 = 60;
/// Une campagne dure une année de 365 jours.
const YEAR_MINUTES: u64 = 365 * 24 * 60;

/// Stock de départ, en unités.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stock {
    pub tops: u32,
    pub bodies: u32,
    pub shafts: u32,
    pub wood: u64,
}

/// Résultat d'une commande. L'atelier tourne jour et nuit : les horaires des
/// lutins ne sont pas encore simulés.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Toupies en stock à la fin.
    pub tops: u64,
    /// Bois restant.
    pub wood: u64,
    /// Minutes jusqu'à la dernière pièce finie.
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
}

impl Stop {
    /// Clé du texte à afficher.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Blocked(cause) => cause.key(),
            Self::EndOfYear => "workshop.end_of_year",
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
    /// Quantité refusée par le moteur.
    Stock(Refusal),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Content(errors) => {
                let lines: Vec<_> = errors.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            Self::Missing(key) => write!(f, "missing definition: {key}"),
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

/// Fabrique les toupies qui manquent, puis s'arrête.
///
/// # Errors
/// Refuse un contenu invalide ou incomplet.
pub fn produce(content: &str, demand: u32, stock: Stock) -> Result<Report, Error> {
    let catalog = Catalog::load([("workshop.toml", content)]).map_err(Error::Content)?;
    let find = |key| catalog.resource_id(key).ok_or(Error::Missing(key));
    let [wood, body, shaft, top] = [
        find("noel:wood")?,
        find("noel:top_body")?,
        find("noel:shaft")?,
        find("noel:top")?,
    ];
    let needs = top_requirements(demand, stock.tops, stock.bodies, stock.shafts, stock.wood);

    let mut engine = Engine::new(SimDuration::from_secs(MINUTE).ok_or(Error::Stock(Refusal::Overflow))?);
    let stores = engine.stores_mut();
    let store = stores.add_inventory()?;
    let everything = [
        (wood, stock.wood),
        (body, stock.bodies.into()),
        (shaft, stock.shafts.into()),
        (top, stock.tops.into()),
    ];
    for (resource, amount) in everything {
        // L'entrepôt n'a pas encore de limite de place.
        stores.open(store, resource, u64::MAX, amount)?;
    }
    for station in ["noel:lathe", "noel:bench"] {
        // Deux places pour un poste : il est encore là quand son retour est promis.
        stores.open(store, find(station)?, 2, 1)?;
    }

    let orders = [
        ("noel:turn_top_body", needs.bodies),
        ("noel:turn_shaft", needs.shafts),
        ("noel:assemble_top", demand.saturating_sub(stock.tops)),
    ];
    let mut machines = Vec::new();
    for (key, cycles) in orders {
        let recipe = catalog.recipe(key).ok_or(Error::Missing(key))?;
        let machine = engine.add_machine(recipe.clone(), store, store);
        // La machine vient d'être créée : elle est connue.
        let known = engine.set_cycles(machine, Some(cycles.into()));
        debug_assert!(known.is_ok());
        machines.push(machine);
    }

    let mut last = SimTime(0);
    let end = SimTime(YEAR_MINUTES * MINUTE * 1_000_000_000);
    let advanced = engine.run_until(end, |date, event| {
        if matches!(event, Event::Finished(_)) {
            last = date;
        }
    });
    debug_assert!(advanced.is_ok());

    let total = |engine: &Engine, store: InventoryId, resource: ResourceId| {
        engine
            .stores()
            .balance(store, resource)
            .map_or(0, |balance| balance.total)
    };
    // La première machine bloquée, dans l'ordre de fabrication, explique les suivantes.
    let stopped = machines
        .iter()
        .find_map(|&machine| match engine.machine(machine)? {
            Status::Blocked(cause) => Some(Stop::Blocked(cause)),
            Status::Done => None,
            _ => Some(Stop::EndOfYear),
        });
    Ok(Report {
        tops: total(&engine, store, top),
        wood: total(&engine, store, wood),
        minutes: last.0 / (MINUTE * 1_000_000_000),
        stopped,
    })
}
