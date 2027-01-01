//! Besoins nets d'une commande, lus dans les recettes du contenu.
//!
//! Provisoire : ce calcul passera au moteur avec le contrat A2 de `docs/moteur.md`.

use std::collections::BTreeMap;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use simwright::content::Catalog;
use simwright::industry::Recipe;
use simwright::resources::Refusal;

use crate::workshop::Error;

/// Ce que l'entrepôt contient. Les pièces viennent avant les jouets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Article {
    Wood,
    Body,
    Shaft,
    Wheel,
    Chassis,
    Top,
    Car,
}

/// Quantités par article. Un article absent vaut zéro.
pub type Quantities = BTreeMap<Article, u64>;

impl Article {
    pub const ALL: [Self; 7] = [
        Self::Wood,
        Self::Body,
        Self::Shaft,
        Self::Wheel,
        Self::Chassis,
        Self::Top,
        Self::Car,
    ];

    /// Identifiant de la ressource dans le contenu.
    pub fn resource(self) -> &'static str {
        match self {
            Self::Wood => "noel:wood",
            Self::Body => "noel:top_body",
            Self::Shaft => "noel:shaft",
            Self::Wheel => "noel:wheel",
            Self::Chassis => "noel:chassis",
            Self::Top => "noel:top",
            Self::Car => "noel:car",
        }
    }

    /// Identifiant de la recette dans le contenu. Le bois ne se fabrique pas.
    pub fn recipe(self) -> Option<&'static str> {
        match self {
            Self::Wood => None,
            Self::Body => Some("noel:turn_top_body"),
            Self::Shaft => Some("noel:turn_shaft"),
            Self::Wheel => Some("noel:turn_wheel"),
            Self::Chassis => Some("noel:saw_chassis"),
            Self::Top => Some("noel:assemble_top"),
            Self::Car => Some("noel:assemble_car"),
        }
    }

    /// Clé du nom à afficher.
    pub fn key(self) -> &'static str {
        match self {
            Self::Wood => "article.wood",
            Self::Body => "article.bodies",
            Self::Shaft => "article.shafts",
            Self::Wheel => "article.wheels",
            Self::Chassis => "article.chassis",
            Self::Top => "article.tops",
            Self::Car => "article.cars",
        }
    }
}

/// Un lot de l'ordre de fabrication, par exemple `shafts=2` ou `axes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lot {
    pub article: Article,
    /// Sans nombre : tout ce qui reste à faire.
    pub amount: Option<u64>,
}

impl FromStr for Lot {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (name, amount) = match text.split_once('=') {
            Some((name, amount)) => (
                name,
                Some(amount.parse().map_err(|error| format!("{amount}: {error}"))?),
            ),
            None => (text, None),
        };
        // Les mêmes noms que les options de la ligne de commande.
        let article = match name {
            "bodies" | "corps" => Article::Body,
            "shafts" | "axes" => Article::Shaft,
            "wheels" | "roues" => Article::Wheel,
            "chassis" => Article::Chassis,
            "tops" | "toupies" => Article::Top,
            "cars" | "voitures" => Article::Car,
            _ => return Err("expected bodies, shafts, wheels, chassis, tops or cars".into()),
        };
        Ok(Self { article, amount })
    }
}

/// Besoins nets d'une commande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirements {
    /// Pièces et jouets à fabriquer.
    pub to_make: Quantities,
    pub missing_wood: u64,
}

/// La recette d'un article. Elle doit en donner un seul par cycle.
pub(crate) fn recipe(catalog: &Catalog, article: Article, key: &'static str) -> Result<Recipe, Error> {
    let resource = resource(catalog, article.resource())?;
    let recipe = catalog.recipe(key).ok_or(Error::Missing(key))?;
    if !recipe.outputs.contains(&(resource, 1)) {
        return Err(Error::Yield(key));
    }
    Ok(recipe.clone())
}

pub(crate) fn resource(
    catalog: &Catalog,
    key: &'static str,
) -> Result<simwright::resources::ResourceId, Error> {
    catalog.resource_id(key).ok_or(Error::Missing(key))
}

/// Additionne les besoins des deux jouets, puis retire une seule fois le stock.
///
/// # Errors
/// Refuse un contenu incomplet ou une quantité trop grande.
pub fn requirements(
    catalog: &Catalog,
    demand: &Quantities,
    stock: &Quantities,
) -> Result<Requirements, Error> {
    let mut needed = demand.clone();
    let mut to_make = Quantities::new();
    // Les jouets d'abord : leurs pièces s'ajoutent avant d'être comptées.
    for article in Article::ALL.into_iter().rev() {
        let net = amount(&needed, article).saturating_sub(amount(stock, article));
        let Some(key) = article.recipe() else {
            continue;
        };
        to_make.insert(article, net);
        let recipe = recipe(catalog, article, key)?;
        for input in Article::ALL {
            let id = resource(catalog, input.resource())?;
            for &(_, quantity) in recipe.inputs.iter().filter(|(used, _)| *used == id) {
                let total = quantity
                    .checked_mul(net)
                    .and_then(|more| more.checked_add(amount(&needed, input)))
                    .ok_or(Error::Stock(Refusal::Overflow))?;
                needed.insert(input, total);
            }
        }
    }
    Ok(Requirements {
        to_make,
        missing_wood: amount(&needed, Article::Wood).saturating_sub(amount(stock, Article::Wood)),
    })
}

/// Quantité d'un article, zéro s'il est absent.
pub fn amount(quantities: &Quantities, article: Article) -> u64 {
    quantities.get(&article).copied().unwrap_or(0)
}
