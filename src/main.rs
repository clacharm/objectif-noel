use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Arg, ArgAction, CommandFactory, FromArgMatches, Parser};
use objectif_noel::requirements::{Article, Lot, Quantities, Requirements, amount, requirements};
use objectif_noel::texts;
use objectif_noel::workshop::{self, Error, Game, Report, Stop};
use simwright::localization::{Translations, requested_language};

// Les textes de l'aide viennent de `locales/`, clés `help.<nom du champ>`.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    #[arg(
        value_name = "N",
        required_unless_present = "resume",
        default_value_t = 0,
        hide_default_value = true
    )]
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
    #[arg(long, group = "play")]
    run: bool,
    #[arg(
        long,
        visible_alias = "ordre",
        value_name = "LIST",
        value_delimiter = ',',
        requires = "run"
    )]
    order: Vec<Lot>,
    #[arg(
        long,
        visible_alias = "reprendre",
        value_name = "FILE",
        group = "play",
        conflicts_with_all = ["demand", "car_demand", "tops", "cars", "bodies", "shafts", "wheels", "chassis", "wood", "order"]
    )]
    resume: Option<PathBuf>,
    #[arg(long, visible_alias = "jusqu-a", value_name = "MIN", requires = "play")]
    until: Option<u64>,
    #[arg(long, visible_alias = "sauver", value_name = "FILE", requires = "play")]
    save: Option<PathBuf>,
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

/// Ce qui empêche de répondre.
enum Failure {
    Game(Error),
    /// Fichier de sauvegarde illisible ou impossible à écrire.
    File(PathBuf, std::io::Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Game(error)
    }
}

/// Explique une erreur dans la langue du joueur quand elle vient de ses choix.
fn explain(texts: &Translations, language: &str, error: &Failure) -> String {
    let error = match error {
        Failure::Game(error) => error,
        Failure::File(path, error) => return format!("{}: {error}", path.display()),
    };
    match error {
        Error::TooMany { article, needed } => {
            let name = texts.text(language, article.key(), &[]);
            texts.text(
                language,
                "order.too_many",
                &[("article", &name), ("needed", needed)],
            )
        }
        Error::Past { now } => texts.text(language, "workshop.past", &[("now", now)]),
        Error::Save(error) => texts.text(language, error.key(), &[]),
        // La cause exacte aide à signaler le problème.
        Error::State(problem) => {
            format!(
                "{}\n{problem}",
                texts.text(language, "persistence.error.invalid", &[])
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
fn answer(args: &Arguments, texts: &Translations, language: &str) -> Result<(), Failure> {
    let catalog = workshop::load(workshop::CONTENT)?;
    let mut game = if let Some(path) = &args.resume {
        let text = std::fs::read_to_string(path).map_err(|error| Failure::File(path.clone(), error))?;
        Game::load(&text, &catalog)?
    } else {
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
        show_requirements(
            &requirements(&catalog, &demand, &stock)?,
            args.car_demand > 0,
            texts,
            language,
        );
        if !args.run {
            return Ok(());
        }
        println!();
        Game::start(&catalog, &demand, &stock, &args.order)?
    };
    game.advance(args.until)?;
    // Sauver d'abord : ne rien annoncer si le fichier n'est pas écrit.
    if let Some(path) = &args.save {
        write(path, &game.save(&catalog)?)?;
    }
    show_report(&game.report(&catalog)?, game.with_cars(), texts, language);
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<(), Failure> {
    simwright::persistence::write_file(path, text).map_err(|error| Failure::File(path.into(), error))
}

fn show_count(texts: &Translations, language: &str, key: &str, count: u64) {
    println!("{}", texts.text(language, key, &[("count", &count)]));
}

fn show_requirements(needs: &Requirements, with_cars: bool, texts: &Translations, language: &str) {
    let show = |key, count| show_count(texts, language, key, count);
    show("requirements.bodies", amount(&needs.to_make, Article::Body));
    show("requirements.shafts", amount(&needs.to_make, Article::Shaft));
    // Sans voiture commandée, ne pas parler de ses pièces.
    if with_cars {
        show("requirements.wheels", amount(&needs.to_make, Article::Wheel));
        show("requirements.chassis", amount(&needs.to_make, Article::Chassis));
    }
    show("requirements.missing_wood", needs.missing_wood);
}

fn show_report(report: &Report, with_cars: bool, texts: &Translations, language: &str) {
    let show = |key, count| show_count(texts, language, key, count);
    show("workshop.tops", amount(&report.stock, Article::Top));
    if with_cars {
        show("workshop.cars", amount(&report.stock, Article::Car));
    }
    show("workshop.wood", amount(&report.stock, Article::Wood));
    let (hours, minutes) = (report.minutes / 60, report.minutes % 60);
    let time = if report.stopped == Some(Stop::Paused) {
        "workshop.paused"
    } else {
        "workshop.time"
    };
    println!(
        "{}",
        texts.text(language, time, &[("hours", &hours), ("minutes", &minutes)])
    );
    if let Some(stop) = report.stopped {
        let reason = texts.text(language, stop.key(), &[]);
        println!(
            "{}",
            texts.text(language, "workshop.stopped", &[("reason", &reason)])
        );
    }
}
