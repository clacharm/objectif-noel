//! Calcul des besoins de l'atelier à partir du stock disponible.

pub mod texts;
pub mod workshop;

/// Besoins nets pour un lot de toupies.
#[derive(Debug, PartialEq, Eq)]
pub struct Requirements {
    pub bodies: u32,
    pub shafts: u32,
    pub missing_wood: u64,
}

/// Une toupie utilise un corps (deux unités de bois) et un axe (une unité).
pub fn top_requirements(demand: u32, tops: u32, bodies: u32, shafts: u32, wood: u64) -> Requirements {
    let to_assemble = demand.saturating_sub(tops);
    let bodies = to_assemble.saturating_sub(bodies);
    let shafts = to_assemble.saturating_sub(shafts);
    let required_wood = 2 * u64::from(bodies) + u64::from(shafts);
    Requirements {
        bodies,
        shafts,
        missing_wood: required_wood.saturating_sub(wood),
    }
}
