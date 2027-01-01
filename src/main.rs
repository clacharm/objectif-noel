use std::process::ExitCode;

use clap::{Arg, ArgAction, CommandFactory, FromArgMatches, Parser};
use objectif_noel::requirements::{Article, Lot, Quantities, amount, requirements};
use objectif_noel::texts;
use objectif_noel::workshop::{self, Error};
use simwright::localization::{Translations, requested_language};

// Les textes de l'aide viennent de `locales/`, clés `help.<nom du champ>`.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[arg(value_name = "N")]
    demand: u32,
    #[arg(value_name = "CARS", default_value_t = 0)]
    car_demand: u32,
    #[arg(long, visible_alias = "toupies", value_name = "N", default_value_t = 0)]
    tops: u32,
    #[arg(long, visible_alias = "voitures", value_name = "N", default_value_t = 0)]
    cars: u32,
    #[arg(long, visible_alias = "corps", value_name = "N", default_value_t = 0)]
    bodies: u32,
    #[arg(long, visible_alias = "axes", value_name = "N", default_value_t = 0)]
    shafts: u32,
    #[arg(long, visible_alias = "roues", value_name = "N", default_value_t = 0)]
    wheels: u32,
    #[arg(long, value_name = "N", default_value_t = 0)]
    chassis: u32,
    #[arg(long, visible_alias = "bois", value_name = "N", default_value_t = 0)]
    wood: u64,
    #[arg(long)]
    run: bool,
    #[arg(
        long,
        visible_alias = "ordre",
        value_name = "LIST",
        value_delimiter = ',',
        requires = "run"
    )]
    order: Vec<Lot>,
    #[arg(long, value_name = "CODE")]
    lang: Option<String>,
}

/// Remplace les textes de l'aide par ceux de la langue choisie.
fn localized(command: clap::Command, say: impl Fn(&str) -> String) -> clap::Command {
    let template = format!(
        "{{about}}\n\n{} {{usage}}\n\n{}\n{{positionals}}\n\n{}\n{{options}}",
        say("help.usage"),
        say("help.arguments"),
        say("help.options")
    );
    command
        .about(say("help.about"))
        .help_template(template)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(Arg::new("help").short('h').long("help").action(ArgAction::Help))
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version),
        )
        .mut_args(|argument| {
            let key = format!("help.{}", argument.get_id());
            argument.help(say(&key))
        })
}

/// Explique une erreur dans la langue du joueur quand elle vient de ses choix.
fn explain(texts: &Translations, language: &str, error: &Error) -> String {
    match error {
        Error::TooMany { article, needed } => {
            let name = texts.text(language, article.key(), &[]);
            texts.text(
                language,
                "order.too_many",
                &[("article", &name), ("needed", needed)],
            )
        }
        _ => error.to_string(),
    }
}

fn main() -> ExitCode {
    let texts = match texts::load() {
        Ok(texts) => texts,
        Err(error) => {
            eprintln!("locales: {error}");
            return ExitCode::FAILURE;
        }
    };
    let request = requested_language(std::env::args(), |name| std::env::var(name).ok());
    let language = texts.choose(&request);
    let matches = localized(Arguments::command(), |key| texts.text(language, key, &[])).get_matches();
    let args = Arguments::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    match answer(&args, &texts, language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", explain(&texts, language, &error));
            ExitCode::FAILURE
        }
    }
}

/// Affiche les besoins, puis le résultat de l'atelier s'il est demandé.
fn answer(args: &Arguments, texts: &Translations, language: &str) -> Result<(), Error> {
    let count = |key: &str, count: u64| println!("{}", texts.text(language, key, &[("count", &count)]));
    let demand = Quantities::from([
        (Article::Top, args.demand.into()),
        (Article::Car, args.car_demand.into()),
    ]);
    let stock = Quantities::from([
        (Article::Wood, args.wood),
        (Article::Body, args.bodies.into()),
        (Article::Shaft, args.shafts.into()),
        (Article::Wheel, args.wheels.into()),
        (Article::Chassis, args.chassis.into()),
        (Article::Top, args.tops.into()),
        (Article::Car, args.cars.into()),
    ]);
    let catalog = workshop::load(workshop::CONTENT)?;
    let needs = requirements(&catalog, &demand, &stock)?;
    // Sans voiture commandée, ne pas parler de ses pièces.
    let with_cars = args.car_demand > 0;
    count("requirements.bodies", amount(&needs.to_make, Article::Body));
    count("requirements.shafts", amount(&needs.to_make, Article::Shaft));
    if with_cars {
        count("requirements.wheels", amount(&needs.to_make, Article::Wheel));
        count("requirements.chassis", amount(&needs.to_make, Article::Chassis));
    }
    count("requirements.missing_wood", needs.missing_wood);
    if !args.run {
        return Ok(());
    }

    let report = workshop::produce(&catalog, &demand, &stock, &args.order)?;
    println!();
    count("workshop.tops", amount(&report.stock, Article::Top));
    if with_cars {
        count("workshop.cars", amount(&report.stock, Article::Car));
    }
    count("workshop.wood", amount(&report.stock, Article::Wood));
    let (hours, minutes) = (report.minutes / 60, report.minutes % 60);
    println!(
        "{}",
        texts.text(
            language,
            "workshop.time",
            &[("hours", &hours), ("minutes", &minutes)]
        )
    );
    if let Some(stop) = report.stopped {
        let reason = texts.text(language, stop.key(), &[]);
        println!(
            "{}",
            texts.text(language, "workshop.stopped", &[("reason", &reason)])
        );
    }
    Ok(())
}
