//! Atelier simulé par le moteur : un tour, une scie, un établi, un entrepôt.

use simwright::content::{Catalog, Diagnostic};
use simwright::engine::{Engine, Event, SimDuration, SimTime};
use simwright::industry::{Blocked, Status};
use simwright::resources::Refusal;

use crate::requirements::{Article, Lot, Quantities, amount, recipe, requirements, resource};

/// Contenu fourni avec le jeu.
pub const CONTENT: &str = include_str!("../content/workshop.toml");

const MINUTE: u64 = 60;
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
    /// Cette recette doit donner une pièce par cycle.
    Yield(&'static str),
    /// Le joueur demande plus de pièces qu'il n'en faut.
    TooMany { article: Article, needed: u64 },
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
            Self::Yield(key) => write!(f, "{key}: must make exactly one piece"),
            Self::TooMany { article, needed } => write!(f, "{}: only {needed} to make", article.resource()),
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

/// Fabrique ce qui manque dans l'ordre choisi, puis s'arrête.
///
/// Un poste libre prend le premier lot de la liste qui a ses pièces. Un lot qui
/// attend laisse donc passer les suivants.
///
/// # Errors
/// Refuse un contenu incomplet, ou un ordre qui dépasse les besoins.
pub fn produce(
    catalog: &Catalog,
    demand: &Quantities,
    stock: &Quantities,
    order: &[Lot],
) -> Result<Report, Error> {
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
        machines.push((article, machine));
    }

    let mut last = SimTime(0);
    let end = SimTime(YEAR_MINUTES * MINUTE * 1_000_000_000);
    let advanced = engine.run_until(end, |date, event| {
        if matches!(event, Event::Finished(_)) {
            last = date;
        }
    });
    debug_assert!(advanced.is_ok());

    // Une pièce bloquée explique les jouets qui l'attendent : les pièces d'abord.
    machines.sort_by_key(|&(article, _)| article);
    let stopped = machines
        .iter()
        .find_map(|&(_, machine)| match engine.machine(machine)? {
            Status::Blocked(cause) => Some(Stop::Blocked(cause)),
            Status::Done => None,
            _ => Some(Stop::EndOfYear),
        });
    let mut left = Quantities::new();
    for article in Article::ALL {
        let balance = engine
            .stores()
            .balance(store, resource(catalog, article.resource())?);
        left.insert(article, balance.map_or(0, |balance| balance.total));
    }
    Ok(Report {
        stock: left,
        minutes: last.0 / (MINUTE * 1_000_000_000),
        stopped,
    })
}
