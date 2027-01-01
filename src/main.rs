use clap::Parser;
use objectif_noel::top_requirements;

/// Calcule les besoins nets pour une commande de toupies en bois.
#[derive(Debug, Parser)]
#[command(version)]
struct Arguments {
    /// Nombre de toupies demandées
    #[arg(value_name = "COMMANDE")]
    demand: u32,
    /// Toupies déjà prêtes
    #[arg(long = "toupies", default_value_t = 0)]
    tops: u32,
    /// Corps disponibles
    #[arg(long = "corps", default_value_t = 0)]
    bodies: u32,
    /// Axes disponibles
    #[arg(long = "axes", default_value_t = 0)]
    shafts: u32,
    /// Unités de bois disponibles
    #[arg(long = "bois", default_value_t = 0)]
    wood: u64,
}

fn main() {
    let args = Arguments::parse();
    let requirements = top_requirements(args.demand, args.tops, args.bodies, args.shafts, args.wood);
    println!("Corps à fabriquer : {}", requirements.bodies);
    println!("Axes à fabriquer : {}", requirements.shafts);
    println!("Bois manquant : {}", requirements.missing_wood);
}
